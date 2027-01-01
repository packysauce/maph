//! The Metal dialect and the grid canonicaliser kernel it assembles.

use maph::gl::{metal, metal_roots};
use maph::search::kernel::grid_canonical_metal_source;
use maph::search::pivot::canonical_mask_by_grid;

fn popcount(x: u64) -> u32 {
    x.count_ones()
}

/// The same kind of body the mangler is, in MSL: 64-bit integers, the bitwise operators, a while.
#[metal(node = "bit_mix")]
pub fn bit_mix(a: u64, b: u64, n: u32) -> u64 {
    let mut x: u64 = a;
    let mut i: u32 = 0;
    while i < n {
        x = (x >> 1) | ((x & 1) << 15);
        i = i + 1;
    }
    x ^ b
}

/// A popcount call: MSL has `popcount` for integers.
#[metal(node = "bits_of")]
pub fn bits_of(x: u64) -> u32 {
    popcount(x)
}

#[test]
fn a_metal_body_uses_ulong_and_the_bitwise_operators() {
    let text = metal_roots();
    assert!(
        text.contains("ulong bit_mix(ulong a, ulong b, uint n)"),
        "the signature is not MSL's: {text}"
    );
    assert!(text.contains("(x >> 1)"), "{text}");
    assert!(text.contains("(x & 1)"), "{text}");
    assert!(text.contains("(x ^ b)"), "{text}");
    assert!(text.contains("while ((i < n))"), "MSL has a while: {text}");
}

#[test]
fn the_grid_canonical_metal_source_assembles() {
    let source = grid_canonical_metal_source().expect("the target has a grid group");
    assert!(source.contains("#include <metal_stdlib>"), "{source}");
    assert!(
        source.contains("ulong mangle_row(ulong w, ulong sigma, ulong p0, ulong p1)"),
        "{source}"
    );
    assert!(source.contains("ulong candidate_word("), "{source}");
    assert!(source.contains("bool candidate_less("), "{source}");
    assert!(
        source.contains("constant ushort kRowPerm[1152][16]"),
        "the row table is missing or mis-shaped"
    );
    assert!(
        source.contains("constant ulong kColRecipe[1152][3]"),
        "the recipe table is missing or mis-shaped"
    );
    assert!(source.contains("kernel void grid_canonical("), "{source}");
    assert!(
        source.contains("threadgroup ulong shared[4][256]"),
        "{source}"
    );
    assert!(
        source.contains("threadgroup_barrier(mem_flags::mem_threadgroup)"),
        "{source}"
    );
    assert!(
        source.contains("[[buffer(0)]]") && source.contains("[[threadgroup_position_in_grid]]")
    );
}

/// The masks and their canonical forms for the GPU check: `METAL_CHECK_DIR` set writes `grid.metal` and
/// `input.bin` (a `u32` count, then count x 4 `u64` masks, then count x 4 `u64` expected forms, all
/// little-endian) for `tools/metal/grid_check.swift` to run.
#[test]
fn write_the_metal_check_inputs() {
    let Ok(dir) = std::env::var("METAL_CHECK_DIR") else {
        return;
    };
    let source = grid_canonical_metal_source().expect("the target has a grid group");
    std::fs::write(format!("{dir}/grid.metal"), &source).unwrap();
    let mut state = 0x0123_4567_89ab_cdefu64;
    let count = 96usize;
    let mut masks: Vec<[u64; 4]> = Vec::with_capacity(count);
    for _ in 0..count {
        let mut mask = [0u64; 4];
        for word in &mut mask {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *word = state;
        }
        // blobby like the tight sets: the low sixteen bits are always set
        mask[0] |= 0xFFFF;
        masks.push(mask);
    }
    // the real masks of the walk, when given: one per line, four hex words (`METAL_CHECK_MASKS`)
    if let Ok(path) = std::env::var("METAL_CHECK_MASKS") {
        let text = std::fs::read_to_string(path).unwrap();
        for line in text.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            if words.len() != 4 {
                continue;
            }
            let mask: [u64; 4] = [
                u64::from_str_radix(words[0], 16).unwrap(),
                u64::from_str_radix(words[1], 16).unwrap(),
                u64::from_str_radix(words[2], 16).unwrap(),
                u64::from_str_radix(words[3], 16).unwrap(),
            ];
            masks.push(mask);
        }
    }
    let count = masks.len();
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(&(count as u32).to_le_bytes());
    for mask in &masks {
        for word in mask {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
    }
    for mask in &masks {
        let expected = canonical_mask_by_grid(2, 4, 2, 4, mask).expect("grid group");
        for word in expected {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
    }
    std::fs::write(format!("{dir}/input.bin"), &bytes).unwrap();
    println!("wrote {dir}/grid.metal and {dir}/input.bin ({count} masks)");
}

/// The batch path through the external runner: `METAL_GRID_RUNNER` names the compiled `grid_batch`
/// (`swiftc -O tools/metal/grid_batch.swift -o grid_batch`). Absent the runner, nothing to check.
#[test]
fn the_metal_batch_runner_agrees_with_the_cpu() {
    if std::env::var("METAL_GRID_RUNNER").is_err() && std::env::var("METAL_GRID_DAEMON").is_err() {
        return;
    }
    let mut state = 0x0fed_cba9_8765_4321u64;
    let mut masks: Vec<[u64; 4]> = Vec::new();
    for _ in 0..40 {
        let mut mask = [0u64; 4];
        for word in &mut mask {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *word = state;
        }
        masks.push(mask);
    }
    let done = maph::search::kernel::canonical_masks_metal(&masks).expect("the runner answered");
    assert_eq!(done.len(), masks.len());
    for (mask, got) in masks.iter().zip(&done) {
        let want = canonical_mask_by_grid(2, 4, 2, 4, mask).expect("grid group");
        assert_eq!(got.to_vec(), want);
    }
    // the empty batch is the empty answer
    assert!(
        maph::search::kernel::canonical_masks_metal(&[])
            .unwrap()
            .is_empty()
    );
}

/// γ and its family are leaves for CUDA and Metal like any other row: the same Rust body carries four rows.
#[test]
fn the_complex_rows_are_leaves_for_cuda_and_metal() {
    use maph::operators::{OPS, targets_of};
    for (algebra, name) in [
        ("Complex2", "gamma"),
        ("Complex2", "zeta"),
        ("Complex2", "chi"),
        ("Complex2", "zeta_prime"),
        ("Complex2", "zeta_series"),
        ("Complex2", "sin"),
        ("Complex2", "powr"),
        ("Complex2", "exp"),
        ("Complex2", "log"),
        ("Complex2", "compose"),
        ("Complex2", "act"),
        ("Complex2", "reverse"),
        ("Complex2", "norm"),
        ("Complex2", "normalize"),
        ("Complex2", "inverse"),
        ("Complex2", "inner"),
        ("Quaternion", "compose"),
        ("Quaternion", "act"),
        ("Quaternion", "reverse"),
        ("Quaternion", "norm"),
        ("Quaternion", "normalize"),
        ("Quaternion", "inverse"),
        ("Quaternion", "gproduct"),
        ("Quaternion", "inner"),
    ] {
        let spec = OPS
            .iter()
            .find(|spec| spec.algebra == algebra && spec.name == name)
            .unwrap_or_else(|| panic!("no row {algebra}/{name}"));
        let targets =
            targets_of(spec).unwrap_or_else(|| panic!("{algebra}/{name} is not in the table"));
        assert!(
            targets.cuda.is_some(),
            "{algebra}/{name} has no CUDA spelling"
        );
        assert!(
            targets.metal.is_some(),
            "{algebra}/{name} has no MSL spelling"
        );
    }
    // the bodies are in the CUDA and MSL modules
    let cuda = maph::gl::cuda_roots();
    let metal = maph::gl::metal_roots();
    for needle in ["cgamma", "zeta_series", "cmul", "cdiv", "clog"] {
        assert!(cuda.contains(needle), "CUDA roots lack {needle}");
        assert!(metal.contains(needle), "MSL roots lack {needle}");
    }
}

/// A renamed body resolves: `gamma`'s row spells `cgamma` (the emitted function), and the definition comes with
/// the call. Before the spelling was the node name the emitted body called a name with no definition.
#[test]
fn a_renamed_body_emits_its_own_definition() {
    use maph::lower::{Emit, Metal};
    use maph::operators::OPS;
    use maph::rewrite::{BodyGraph, Parameter, Source};
    let gamma = OPS
        .iter()
        .find(|spec| spec.algebra == "Complex2" && spec.name == "gamma")
        .expect("the gamma row");
    let mut graph = BodyGraph::new();
    graph.parameters.push(Parameter {
        name: "z",
        algebra: "Complex2",
    });
    graph.output = graph.add_node(gamma, vec![Source::Parameter(0)]);
    let text = Metal
        .emit(&graph)
        .expect("the gamma graph writes for Metal");
    assert!(text.contains("cgamma("), "no call to cgamma: {text}");
    assert!(
        !text.contains(" gamma("),
        "the node name leaked into the call: {text}"
    );
    assert!(
        text.contains("float2 cgamma(float2 z)"),
        "no cgamma definition: {text}"
    );
    assert!(
        text.contains("cmul("),
        "the gamma definition's own dependencies (cmul) are missing: {text}"
    );
}

/// An existing const fn over a fixed-size array (`moment::second_moment`) is a MSL body: array parameter,
/// array indexing, compound assignment, and the const generic length folded to its value.
#[test]
fn a_const_fn_over_an_array_emits_for_metal_and_cuda() {
    let metal = maph::gl::metal_roots();
    assert!(
        metal.contains("long second_moment(long family[3])"),
        "the MSL body is missing or mis-shaped:\n{metal}"
    );
    assert!(
        metal.contains("total += (family[index] * family[index]);"),
        "{metal}"
    );
    assert!(metal.contains("while ((index < 3))"), "{metal}");
    let cuda = maph::gl::cuda_roots();
    assert!(
        cuda.contains("long long second_moment(long long family[3])"),
        "{cuda}"
    );
    assert!(
        cuda.contains("total += (family[index] * family[index]);"),
        "{cuda}"
    );
}

#[test]
fn const_generic_parameters_are_cli_bindings() {
    use maph::number::limbs::METAL_BLOCK_PAIR_RAY;
    assert_eq!(METAL_BLOCK_PAIR_RAY.params, &["DIM"]);
    assert!(METAL_BLOCK_PAIR_RAY.defaults.is_empty());
    let bindings = vec![("DIM".to_string(), "39".to_string())];
    let source = METAL_BLOCK_PAIR_RAY
        .with_dependencies_bound(&bindings)
        .expect("DIM=39 renders");
    assert!(source.contains("void block_pair_ray(ulong row_lo[39]"));
    assert!(source.contains("void combine_rays(ulong dp_lo, ulong dp_hi, ulong q_lo[39]"));
    assert!(source.contains("void normalise_ray(ulong lo[39]"));
    assert!(!source.contains("{{"));
    assert!(
        METAL_BLOCK_PAIR_RAY
            .with_dependencies_bound(&[])
            .unwrap_err()
            .contains("missing value for const parameter `DIM`")
    );
}

#[test]
fn the_generated_cyclotomic_bodies_equal_the_hand_bodies() {
    // #[cyclotomic(N)] fills the body from Φ_N at expansion time, so the
    // walker sees a literal: the rung-8 instances are byte-identical to the
    // hand-written `zeta8_phase` / `zeta8_conjugate`, in MSL and CUDA.
    let text = metal_roots();
    for (hand, made) in [
        (
            "float4 zeta8_phase(float4 a)",
            "float4 cyclotomic_phase_8(float4 a)",
        ),
        (
            "float4 zeta8_conjugate(float4 a)",
            "float4 cyclotomic_conjugate_8(float4 a)",
        ),
    ] {
        let body_of = |sig: &str| {
            let at = text.find(sig).unwrap_or_else(|| panic!("missing {sig}"));
            let open = text[at..].find('{').unwrap() + at;
            let close = text[open..].find("}\n").unwrap() + open + 2;
            text[open..close].to_string()
        };
        assert_eq!(body_of(hand), body_of(made), "{made} must equal {hand}");
    }
    // the rung-12 body from Φ_12 = x⁴ − x² + 1: z⁴ = z² − 1
    assert!(
        text.contains("float4 cyclotomic_phase_12(float4 a) {\n    return float4((-a.w), a.x, (a.y + a.w), a.z);\n}"),
        "rung 12 phase body"
    );
    assert!(
        text.contains("float4 cyclotomic_conjugate_12(float4 a) {\n    return float4((a.x + a.z), a.y, (-a.z), ((-a.y) - a.w));\n}"),
        "rung 12 conjugate body"
    );
    let cuda = maph::gl::cuda_roots();
    assert!(
        cuda.contains("cyclotomic_phase_8"),
        "cuda: the generated rung is missing"
    );
    assert!(
        cuda.contains("cyclotomic_conjugate_12"),
        "cuda: the rung-12 conjugate is missing"
    );
    // numeric check: the generated maps act as advertised at ζ = e^{2πi/N}
    type C = (f64, f64);
    let cmul = |z: C, w: C| (z.0 * w.0 - z.1 * w.1, z.0 * w.1 + z.1 * w.0);
    let cadd = |z: C, w: C| (z.0 + w.0, z.1 + w.1);
    let eval = |a: [f64; 4], z: C| -> C {
        let mut acc = (0.0, 0.0);
        let mut p = (1.0, 0.0);
        for v in a {
            acc = cadd(acc, (v * p.0, v * p.1));
            p = cmul(p, z);
        }
        acc
    };
    let a = [0.3, 0.5, -0.7, 0.11];
    for n in [8usize, 12] {
        let theta = 2.0 * std::f64::consts::PI / n as f64;
        let z = (theta.cos(), theta.sin());
        let (phase, conjugate) = if n == 8 {
            ([-a[3], a[0], a[1], a[2]], [a[0], -a[3], -a[2], -a[1]])
        } else {
            (
                [-a[3], a[0], a[1] + a[3], a[2]],
                [a[0] + a[2], a[1], -a[2], -a[1] - a[3]],
            )
        };
        let want = cmul(z, eval(a, z));
        let got = eval(phase, z);
        assert!(
            (got.0 - want.0).abs() < 1e-12 && (got.1 - want.1).abs() < 1e-12,
            "N={n}: generated phase body != x·ζ"
        );
        let want = eval(a, (z.0, -z.1));
        let got = eval(conjugate, z);
        assert!(
            (got.0 - want.0).abs() < 1e-12 && (got.1 - want.1).abs() < 1e-12,
            "N={n}: generated conjugate body != ζ → ζ⁻¹"
        );
    }
}
