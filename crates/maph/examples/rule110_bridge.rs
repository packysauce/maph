//! THE RULE-110 BRIDGE — the faithful-CA experiment: can the machine's own
//! two layers carry rule-110's local rule, bit for bit?
//!
//! The architecture fact under test: rule-110 = a linear GF(2) core (the
//! rule-90 XOR shape) + the NON-LINEAR correction (the AND terms that make
//! it universal). The machine's own architecture is the same two pieces
//! with the halves swapped: a thin delta-XOR linear lane (12% of its state
//! space by GF(2)-rank) + the selection bulk (88% — the answer-spitter's
//! structure: the alphabet-gated family templates of
//! `structure/vanishing.rs`, the exact-integer zero-set evaluator and the
//! tight-mask selection of `search/spitter.rs`).
//!
//! THE BRIDGE, in the machine's own primitives:
//!
//! * PIECE 1 — the delta-XOR core: the machine's own registered rule-90
//!   step evaluated on (center, right) — `c + r - 2cr`, the XOR closure
//!   the rewrite vocabulary already owns. No new code, no new operations.
//!
//! * PIECE 2 — the selection lane's correction: rule-110's AND terms are
//!   outside every GF(2)-affine form (the exhaustive census below: the
//!   unique best affine form is exactly `c XOR r`, agreeing on 7 of the 8
//!   rows), so the correction rides the machine's VALUE-indexed selection
//!   primitive — the zero-set/tight-mask lane. The integer functional
//!   `phi(l, c, r) = l + 2c - 3r + 1` (coefficients inside the certified
//!   facet alphabet |c| <= 3, the spitter's own gate) is evaluated at
//!   every vertex of the 8-neighbourhood bit cube by exact integer
//!   arithmetic; its tight set is exactly the case (0, 1, 1) — the
//!   value-AND `c AND r AND NOT l`, the whole non-linear half of
//!   rule-110. The bridge then composes the two lanes by XOR — rule-110's
//!   algebraic normal form `c XOR r XOR (c AND r) XOR (l AND c AND r)`
//!   with the AND monomials carried by the selection lane instead of the
//!   MUL lane (the MUL lane is the #244 closure, the whole rule as the
//!   polynomial `center + right - center*right - left*center*right`).
//!
//! The honest caveat on the selection lane: the machine's POSITION-indexed
//! selection tables — the wheel-arc T-sets and J-staircases of
//! `structure/vanishing.rs`, the mode radii and the antipode-collapsed
//! rings of `search/mode_law.rs` — select lattice structure, not input
//! values; they do not transfer to a value-indexed correction. The
//! value-indexed zero-set selector does, and it suffices: the experiment
//! grades the correction lane against the explicit AND table
//! (`(c AND r) XOR (l AND c AND r)`) and finds zero residue.
//!
//! THE FAITHFULNESS CHECK: 64 cells x 64 generations on a periodic ring,
//! two seeds — the bridge's evolution must match BOTH canonical references
//! at every cell of every generation: the inline Wolfram lookup (bit
//! `4l + 2c + r` of 110) and the #244 module's own rule-110 step (the
//! oracle-verified polynomial closure, graded bit-exact against an
//! independent Haskell rule-110 in `tests/rule110.rs`).
//!
//! THE COVERAGE SPLIT — the 12%/88% architecture claim's first concrete
//! test, and the inversion it finds: rule-110's table is 87.5% linear
//! core / 12.5% AND correction, while the machine's space is 12% linear
//! / 88% selection. The halves swap, and the bridge is bit-faithful
//! through both: the machine's thin linear core carries rule-110's
//! linear bulk (7/8 rows, the unique best affine approximation —
//! measured), and the machine's selection bulk carries rule-110's thin
//! correction (1/8 row, alphabet-legal, zero-set-native). Nothing outside
//! the machine's own lanes is needed.
//!
//! THE NCA PRIMITIVE MAP (the second half of the ask): the
//! neural-cellular-automata work is ON DISK, in the sibling `agents/mrna`
//! worktree (a READ-ONLY reference — NOT merged into this branch): the
//! module `crates/maph/src/pipeline/nca.rs` (the neuralpatterns.io 3x3
//! NCA) with `play/src/nca_verify.rs` (the GPU-vs-CPU wgpu verification)
//! and `play/src/bevy_nca.rs` (the Bevy carrier). Its two pieces map
//! onto the machine's two lanes:
//!   * perception — the 3x3 stencil kernel (nine floats, the D4 mirror
//!     symmetry forms), a LINEAR dot product over the wrapped torus:
//!     the machine's linear lane (the exact-integer dot products of the
//!     zero-set evaluator; the delta-XOR core is rule-110's
//!     one-dimensional radius-one binary instance of the same stencil);
//!   * update — the pointwise activation on the linear sum: tanh, sin,
//!     `x^2`, the gaussians, and the `Indicator(&[f32])` value-set
//!     activation: the machine's selection bulk (the tight-mask
//!     zero-set is the binary instance; the Indicator activation is the
//!     same explicit selection-table-over-values shape as the
//!     correction's case table).
//! The same two-piece architecture — linear stencil, non-linear pointwise
//! gate — on all three: the NCA, the machine, rule-110. No code is
//! imported from that lane here; the map is stated, not borrowed.
//!
//! The sibling CRT lanes (read-only, branch `agents/zn-split`): N = 137
//! totally splits `x^4 + 1` — four roots and the 100-generation
//! projection to four `F_137` rule-110s; N = 17's four-lane closures
//! carry the four-way CRT law (transient = max, period = lcm). This
//! bridge does not touch that lane.
//!
//! `cargo run -p maph --example rule110_bridge`

use maph::pipeline::cells::{Rule90, Rule110};
use maph::step::{Evaluator, ToStep};

const WIDTH: usize = 64;
const GENERATIONS: usize = 64;

/// The canonical reference, inline: bit `4l + 2c + r` of the Wolfram code 110.
fn canonical_wolfram(left: u8, center: u8, right: u8) -> u8 {
    ((110u32 >> (4 * left as u32 + 2 * center as u32 + right as u32)) & 1) as u8
}

/// A value the machine's steps produce must be exactly 0 or 1 — the bridge
/// never tolerates drift.
fn as_bit(value: f32) -> u8 {
    assert!(
        value == 0.0 || value == 1.0,
        "the step left the bits: {value}"
    );
    value as u8
}

/// PIECE 1 — the delta-XOR core: the machine's own rule-90 step on
/// (center, right).
///
/// `c + r - 2cr` is XOR on the bits. The step is the machine's registered,
/// GPU-lowering primitive — the linear half of rule-110's table needs no
/// new code at all.
fn delta_xor_core(step: &maph::step::Step, center: u8, right: u8) -> u8 {
    as_bit(
        step.evaluate(&[center as f32, right as f32])
            .expect("the rule-90 step evaluates on two bits"),
    )
}

/// PIECE 2 — the selection lane: the AND correction as the machine's
/// zero-set indicator.
///
/// `phi`'s coefficients `[1, 2, -3, 1]` sit inside the certified facet
/// alphabet |c| <= 3 (the spitter's alphabet gate); the functional is
/// evaluated at every vertex of the 8-neighbourhood bit cube by exact
/// integer arithmetic — the zero-set evaluator's discipline, no floats —
/// and the tight set (`phi == 0`) is the case (0, 1, 1): the value-AND
/// `c AND r AND NOT l`, the whole non-linear half of rule-110's table.
const PHI: [i32; 4] = [1, 2, -3, 1]; // [left, center, right, homogeneous]

fn phi(left: u8, center: u8, right: u8) -> i32 {
    PHI[0] * left as i32 + PHI[1] * center as i32 + PHI[2] * right as i32 + PHI[3]
}

/// The correction: the tight-set indicator — 1 iff the functional vanishes.
fn selection_correction(left: u8, center: u8, right: u8) -> u8 {
    (phi(left, center, right) == 0) as u8
}

/// The explicit AND table — the honest fallback, read off the ANF's two
/// monomials directly: `(c AND r) XOR (l AND c AND r)`. The experiment
/// grades the machine's zero-set lane against this table; the residue is
/// the part no machine-native primitive covers.
fn explicit_correction(left: u8, center: u8, right: u8) -> u8 {
    (center & right) ^ (left & center & right)
}

/// The exhaustive GF(2)-affine census: every form `a*l ^ b*c ^ d*r ^ e`
/// (16 forms) walked against the canonical table. Returns the best row
/// agreement and the winners — the linear lane's measured ceiling on
/// rule-110's table.
fn affine_census() -> (usize, Vec<[u8; 4]>) {
    let mut best = 0usize;
    let mut winners: Vec<[u8; 4]> = Vec::new();
    for a in 0..2u8 {
        for b in 0..2u8 {
            for d in 0..2u8 {
                for e in 0..2u8 {
                    let mut agree = 0usize;
                    for n in 0..8u8 {
                        let (l, c, r) = ((n >> 2) & 1, (n >> 1) & 1, n & 1);
                        if (a * l ^ b * c ^ d * r ^ e) == canonical_wolfram(l, c, r) {
                            agree += 1;
                        }
                    }
                    if agree > best {
                        best = agree;
                        winners.clear();
                    }
                    if agree == best {
                        winners.push([a, b, d, e]);
                    }
                }
            }
        }
    }
    (best, winners)
}

/// One local-rule run on the WIDTH-cell periodic ring: the seed row, then
/// GENERATIONS update rows — the owned evaluation order a lattice actually
/// uses, one `Evaluator` per run.
fn evolve<F>(mut local: F, seed: [u8; WIDTH]) -> Vec<[u8; WIDTH]>
where
    F: FnMut(u8, u8, u8) -> u8,
{
    let mut row = seed;
    let mut rows = vec![row];
    for _ in 0..GENERATIONS {
        let mut next = [0u8; WIDTH];
        for cell in 0..WIDTH {
            next[cell] = local(
                row[(cell + WIDTH - 1) % WIDTH],
                row[cell],
                row[(cell + 1) % WIDTH],
            );
        }
        row = next;
        rows.push(row);
    }
    rows
}

/// One live cell in the middle of a dead ring.
fn centre_seed() -> [u8; WIDTH] {
    let mut seed = [0u8; WIDTH];
    seed[WIDTH / 2] = 1;
    seed
}

/// A xorshift bit pattern — a second, less symmetric trajectory.
fn pseudo_random_seed() -> [u8; WIDTH] {
    let mut state = 0x5eed_cafe_f00d_u64;
    let mut seed = [0u8; WIDTH];
    for slot in &mut seed {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        *slot = (state & 1) as u8;
    }
    seed
}

fn main() {
    println!("=== the rule-110 bridge: the machine's two lanes vs rule-110's two halves ===");
    println!("grid: {WIDTH} cells x {GENERATIONS} generations, periodic ring\n");

    let rule90 = <Rule90 as ToStep>::STEP;
    let rule110 = <Rule110 as ToStep>::STEP;

    // ---- the static faithfulness: the whole 8-case table, case by case ----
    for n in 0..8u8 {
        let (l, c, r) = ((n >> 2) & 1, (n >> 1) & 1, n & 1);
        let expected = canonical_wolfram(l, c, r);
        // the #244 step pins the inline reference
        let via_step = as_bit(
            rule110
                .evaluate(&[l as f32, c as f32, r as f32])
                .expect("the #244 step evaluates"),
        );
        assert_eq!(
            via_step, expected,
            "case {n}: the #244 closure vs the Wolfram code"
        );
        // the selection lane reproduces the explicit AND table
        assert_eq!(
            selection_correction(l, c, r),
            explicit_correction(l, c, r),
            "case {n}: the zero-set lane vs the explicit AND table"
        );
        // the bridge pins the rule
        let core = delta_xor_core(&rule90, c, r);
        assert_eq!(
            core ^ selection_correction(l, c, r),
            expected,
            "case {n}: the bridge vs the canonical rule"
        );
    }
    println!("the 8-case table: bridge == inline Wolfram 110 == the #244 step, case by case;");
    println!("the zero-set lane reproduces the explicit AND table with zero residue");

    // ---- the affine census: the linear lane's measured ceiling ----
    let (best, winners) = affine_census();
    assert_eq!(
        best, 7,
        "no affine form covers the table: rule-110 is not affine"
    );
    assert_eq!(
        winners,
        vec![[0, 1, 1, 0]],
        "the unique best affine form is c XOR r -- the delta-XOR core's own shape"
    );
    println!("\n-- the affine census (the linear lane's ceiling, measured) --");
    println!("16 GF(2)-affine forms walked; best agreement {best}/8 rows");
    println!("the unique winner is c XOR r -- the machine's own rule-90 shape on (center, right)");
    println!(
        "the AND terms sit outside every affine form: the correction cannot ride the linear lane"
    );

    // ---- the correction's shape, measured over the cube ----
    let zeros: Vec<u8> = (0..8u8)
        .filter(|&n| phi((n >> 2) & 1, (n >> 1) & 1, n & 1) == 0)
        .collect();
    assert_eq!(
        zeros,
        vec![3],
        "phi's tight set is exactly the case (0,1,1)"
    );
    println!("\n-- the selection lane --");
    println!(
        "phi = l + 2c - 3r + 1 (alphabet |c| <= 3): tight set = {{case 3}} = (l,c,r) = (0,1,1)"
    );
    println!("the correction is the value-AND c AND r AND NOT l -- the whole non-linear half");
    println!("the position-indexed tables (wheel arcs, J-staircases, mode rings) do not transfer;");
    println!("the value-indexed zero-set selector does, and it suffices");

    // ---- the dynamic faithfulness: two runs, both canonical references ----
    for (name, seed) in [
        ("centre", centre_seed()),
        ("pseudo-random", pseudo_random_seed()),
    ] {
        // the bridge, through the machine's own owned evaluation order
        let mut core = Evaluator::new(&rule90);
        let bridge_rows = evolve(
            |l, c, r| {
                as_bit(
                    core.value(&[c as f32, r as f32])
                        .expect("the core evaluates"),
                ) ^ selection_correction(l, c, r)
            },
            seed,
        );
        // canonical 1: the inline Wolfram lookup
        let inline_rows = evolve(canonical_wolfram, seed);
        // canonical 2: the #244 module's own step
        let mut canonical = Evaluator::new(&rule110);
        let step_rows = evolve(
            |l, c, r| {
                as_bit(
                    canonical
                        .value(&[l as f32, c as f32, r as f32])
                        .expect("the canonical evaluates"),
                )
            },
            seed,
        );

        let updates = WIDTH * GENERATIONS;
        assert_eq!(bridge_rows.len(), GENERATIONS + 1);
        for (t, ((bridge_row, inline_row), step_row)) in bridge_rows
            .iter()
            .zip(inline_rows.iter())
            .zip(step_rows.iter())
            .enumerate()
        {
            assert_eq!(
                bridge_row, inline_row,
                "{name} seed, generation {t}: the bridge vs the inline canonical"
            );
            assert_eq!(
                bridge_row, step_row,
                "{name} seed, generation {t}: the bridge vs the #244 step"
            );
        }

        // the dynamic coverage: re-walk the bridge's own trajectory and
        // measure which updates each lane actually carried
        let mut core_only = 0usize;
        let mut corrections = 0usize;
        for row in bridge_rows.iter().take(GENERATIONS) {
            for cell in 0..WIDTH {
                let (l, c, r) = (
                    row[(cell + WIDTH - 1) % WIDTH],
                    row[cell],
                    row[(cell + 1) % WIDTH],
                );
                let core_bit = as_bit(
                    core.value(&[c as f32, r as f32])
                        .expect("the core evaluates"),
                );
                let correction = selection_correction(l, c, r);
                assert_eq!(
                    correction,
                    explicit_correction(l, c, r),
                    "{name} seed, cell {cell}: the zero-set lane vs the explicit AND table"
                );
                let expected = canonical_wolfram(l, c, r);
                assert_eq!(
                    core_bit ^ correction,
                    expected,
                    "{name} seed, cell {cell}: the bridge discipline"
                );
                if core_bit == expected {
                    core_only += 1;
                }
                if correction == 1 {
                    corrections += 1;
                }
            }
        }

        println!("\n-- the {name} run --");
        if name == "centre" {
            // the visual receipt: the first twelve generations
            for row in bridge_rows.iter().take(12) {
                let line: String = row
                    .iter()
                    .map(|&b| if b == 1 { '#' } else { '.' })
                    .collect();
                println!("{line}");
            }
        }
        println!("{updates} cell-updates; the bridge matched the inline canonical AND the");
        println!("#244 step at every cell of every generation: bit-for-bit");
        println!(
            "the delta-XOR core alone carried {core_only}/{updates} updates ({:.2}%)",
            100.0 * core_only as f64 / updates as f64
        );
        println!(
            "the selection lane fired {corrections}/{updates} times ({:.2}%)",
            100.0 * corrections as f64 / updates as f64
        );
    }

    // ---- the verdict ----
    println!("\n-- the coverage split (the experiment's verdict) --");
    println!("static: 7/8 rows machine-native in the delta-XOR lane (the unique best affine");
    println!("        form, measured); 1/8 row -- the AND correction -- outside every affine");
    println!("        form, carried natively by the zero-set selection lane (alphabet |c| <= 3);");
    println!("        zero rows need anything outside the machine's own lanes");
    println!("the inversion: rule-110's table is 87.5% linear core / 12.5% correction, while the");
    println!("               machine's space is 12% delta-XOR / 88% selection -- the halves swap,");
    println!("               and the bridge is bit-faithful through both");
}
