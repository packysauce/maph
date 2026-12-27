//! The debugger's data emitter: the (2,4,2,4) checkpoint as the donut
//! PC's machine code — the 34 classes' states (the masks, the norm
//! inventories, the primitivity) and the transition edges (the pair
//! deltas: the gated-derivative instructions, the moved-bits lists).
//! The ISA: the state = the 256-bit mask, the instruction = the delta,
//! the execution = the XOR, the program = the class graph. The output:
//! donut_pc_data.js, the inline <script src> the page loads.
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (scenario, rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let (sa, oa, sb, ob) = scenario;
    // the norms per class (the Gaussian block read, the norm_court's
    // convention)
    let gnorm = |c1: i128, c2: i128, c3: i128| -> i128 {
        let a = -c2;
        let b = c1 - c3;
        a * a + b * b
    };
    let gcd = |mut x: i128, mut y: i128| -> i128 {
        while y != 0 {
            let t = x % y;
            x = y;
            y = t;
        }
        x.abs()
    };
    let mut out = String::new();
    out.push_str("// the donut PC's machine code: the (2,4,2,4) certified\n");
    out.push_str("// checkpoint as the ISA — the states, the norm inventories,\n");
    out.push_str("// the primitivity, and the transition edges (the deltas).\n");
    out.push_str("// Generated from the checkpoint by emit_machine.rs; do not\n");
    out.push_str("// hand-edit — regenerate.\n");
    out.push_str("var MACHINE = {\n");
    out.push_str(&format!("  scenario: [{}, {}, {}, {}],\n", sa, oa, sb, ob));
    // the states
    out.push_str("  states: [\n");
    for (ci, mask) in masks.iter().enumerate() {
        let m: usize = mask.iter().map(|w| w.count_ones() as usize).sum();
        // the mask as the hex words
        let hex: Vec<String> = mask.iter().map(|w| format!("{:016x}", w)).collect();
        // the norms
        let ray = &rays[ci];
        let mut norms: Vec<i128> = Vec::new();
        let mut base = 0usize;
        for _s in 0..sa {
            norms.push(gnorm(ray[base], ray[base + 1], ray[base + 2]));
            base += oa - 1;
        }
        for _s in 0..sb {
            norms.push(gnorm(ray[base], ray[base + 1], ray[base + 2]));
            base += ob - 1;
        }
        for _j in 0..(sa * sb) {
            for _r in 0..(oa - 1) {
                norms.push(gnorm(ray[base], ray[base + 1], ray[base + 2]));
                base += ob - 1;
            }
        }
        // the primitivity: every nonzero block gcd(a,b) = 1?
        let mut all_primitive = true;
        base = 0;
        for _s in 0..(sa + sb) {
            let a = -ray[base + 1];
            let b = ray[base] - ray[base + 2];
            if !(a == 0 && b == 0) && gcd(a, b) != 1 {
                all_primitive = false;
            }
            base += 3;
        }
        for _j in 0..(sa * sb) {
            for _r in 0..(oa - 1) {
                let a = -ray[base + 1];
                let b = ray[base] - ray[base + 2];
                if !(a == 0 && b == 0) && gcd(a, b) != 1 {
                    all_primitive = false;
                }
                base += ob - 1;
            }
        }
        let levels: std::collections::BTreeSet<i128> = norms.iter().cloned().collect();
        let levels_js: Vec<String> = levels.iter().map(|n| n.to_string()).collect();
        // the lit modes: the clock's falling edge — the transform4d's
        // nonzero spectrum positions, the [index, a0, a1, b0, b1, r2]
        // tuples (the extract's address form)
        let lit_js = match ob {
            2 => lit_js::<2>(ray),
            4 => lit_js::<4>(ray),
            _ => "[]".to_string(),
        };
        out.push_str(&format!(
            "    {{ id: {}, m: {}, prim: {}, levels: [{}], mask: \"{}\", modes: {} }},\n",
            ci,
            m,
            if all_primitive { "true" } else { "false" },
            levels_js.join(","),
            hex.join(""),
            lit_js
        ));
    }
    out.push_str("  ],\n");
    // the edges: every pair's delta, the moved-bit cells (v indices)
    out.push_str("  edges: [\n");
    let mut n_edges = 0usize;
    for i in 0..masks.len() {
        for j in 0..masks.len() {
            if i == j {
                continue;
            }
            // the delta cells
            let mut cells = Vec::new();
            for v in 0..256usize {
                let a = masks[i]
                    .get(v / 64)
                    .map(|w| (w >> (v % 64)) & 1 == 1)
                    .unwrap_or(false);
                let b = masks[j]
                    .get(v / 64)
                    .map(|w| (w >> (v % 64)) & 1 == 1)
                    .unwrap_or(false);
                if a != b {
                    cells.push(v);
                }
            }
            if cells.is_empty() {
                continue;
            }
            let cells_js: Vec<String> = cells.iter().map(|c| c.to_string()).collect();
            out.push_str(&format!(
                "    {{ from: {}, to: {}, d: [{}] }},\n",
                i,
                j,
                cells_js.join(",")
            ));
            n_edges += 1;
        }
    }
    out.push_str("  ]\n};\n");
    let path = "/Users/packy/src/maph.worktrees/pivot-isa/playground/visual/donut_pc_data.js";
    std::fs::write(path, out).expect("the data writes");
    println!("wrote {path}: {} states, {} edges", masks.len(), n_edges);
}

/// The state's lit modes: the transform4d's nonzero positions — the
/// clock's falling edge, the spectrum in the address form.
fn lit_js<const Q: usize>(ray: &[i128]) -> String {
    use maph::number::frac::Frac;
    use maph::search::cyclo::{Cyclo, transform4d};
    let (sa, oa, sb, ob) = (2usize, 4usize, 2usize, Q);
    let verts = maph::search::facets::behaviours(sa, oa, sb, ob);
    let n = 4 * Q * Q;
    // the dot: the ray against each behaviour vertex (the i128
    // integer dot — the transform4d's input is the Cyclo values from
    // the dot's coefficients)
    let mut fs: Vec<Cyclo<Q>> = Vec::with_capacity(n);
    for vert in &verts {
        let mut acc = 0i128;
        for (r, x) in ray.iter().zip(vert.iter()) {
            acc += r * (*x as i128);
        }
        fs.push(Cyclo::<Q>::from_frac(Frac::new(acc, 1)));
    }
    let fwd = transform4d(&fs, Cyclo::<Q>::root());
    let mut out = Vec::new();
    for (mi, e) in fwd.iter().enumerate() {
        let c = &e.coeffs;
        let mlen = c.len();
        let mut e2 = 0f64;
        let mut nonzero = false;
        for i in 0..mlen {
            let av = c[i].numerator();
            if av != 0 {
                nonzero = true;
            }
            let bv = c[(mlen - i) % mlen].numerator();
            e2 += (av * av + bv * bv) as f64;
        }
        if !nonzero {
            continue;
        }
        let a0 = (mi / (Q * Q)) % 2;
        let a1 = (mi / (Q * Q)) / 2;
        let b0 = mi % Q;
        let b1 = (mi / Q) % Q;
        out.push(format!(
            "[{}, {}, {}, {}, {}, {}]",
            mi, a0, a1, b0, b1, e2 as i64
        ));
    }
    format!("[{}]", out.join(","))
}
