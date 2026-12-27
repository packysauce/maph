//! The norm-level court: the (2,4,2,4)'s 34 classes decoded block by
//! block into Gaussian integers (the IPv6 session's dense scheme), the
//! norm inventory per class. The pending questions from that session,
//! now runnable: (1) does the pure pairing stay at the units and the
//! norm-2 zeta_8 level? (2) the sharp falsifier: norm 3 is IMPOSSIBLE
//! for Z[i] (3 is not a sum of two squares) — any norm-3 block kills
//! the shell model. (3) does anything reach norm 5 (the Gaussian
//! primes above 5, the next ramified level)?
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (scenario, rays, _masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    println!("the scenario: {:?}", scenario);
    let width = rays[0].len();
    println!("the ray width: {} (+1 tail stripped by the parser)", width);
    // the layout per the IPv6 session's convention: the CG form = the
    // A marginals (sa * (oa-1)), the B marginals (sb * (ob-1)), then
    // the sa*sb joint blocks of (oa-1)*(ob-1) entries each
    let (sa, oa, sb, ob) = scenario;
    let a_marg = sa * (oa - 1);
    let b_marg = sb * (ob - 1);
    let joint_entries = (oa - 1) * (ob - 1);
    let cg_width = a_marg + b_marg + sa * sb * joint_entries;
    println!(
        "the CG layout: the A marginals {}, the B {}, the joints {} x {} = {}; the CG total {}",
        a_marg,
        b_marg,
        sa * sb,
        joint_entries,
        sa * sb * joint_entries,
        cg_width
    );
    // the Gaussian read of a (oa-1)=3-coefficient row: (c1, c2, c3) ->
    // (−c2, c1 − c3), the norm a^2 + b^2
    let gnorm = |c1: i128, c2: i128, c3: i128| -> i128 {
        let a = -c2;
        let b = c1 - c3;
        a * a + b * b
    };
    // the norm inventory across all classes and all blocks
    let mut norms: std::collections::BTreeMap<i128, usize> = Default::default();
    let mut per_class: Vec<(usize, Vec<i128>)> = Vec::new();
    for (ci, ray) in rays.iter().enumerate() {
        let mut norms_i: Vec<i128> = Vec::new();
        // the A marginal: the 3-coefficient rows over sa settings
        let mut base = 0usize;
        for _s in 0..sa {
            norms_i.push(gnorm(ray[base], ray[base + 1], ray[base + 2]));
            base += 3;
        }
        // the B marginal
        for _s in 0..sb {
            norms_i.push(gnorm(ray[base], ray[base + 1], ray[base + 2]));
            base += 3;
        }
        // the joints: sa*sb blocks, each (oa-1) rows x (ob-1) = 3 cols;
        // the block's norm per row: the row-read
        for _j in 0..(sa * sb) {
            for _r in 0..(oa - 1) {
                norms_i.push(gnorm(ray[base], ray[base + 1], ray[base + 2]));
                base += ob - 1;
            }
        }
        let _ = cg_width;
        for &n in &norms_i {
            *norms.entry(n).or_insert(0) += 1;
        }
        let m: usize = _masks[ci].iter().map(|w| w.count_ones() as usize).sum();
        per_class.push((m, norms_i));
    }
    println!();
    println!("== the norm inventory across the 34 classes ==");
    for (n, c) in &norms {
        let tag = match n {
            0 => "the silence",
            1 => "the units",
            2 => "the zeta_8 level",
            3 => "IMPOSSIBLE for Z[i] — the falsifier fires!",
            4 => "the doubled unit",
            5 => "the Gaussian prime above 5!!",
            _ => "",
        };
        println!("  norm {:>3}: {:>5} blocks  {}", n, c, tag);
    }
    // the primitive census: is every nonzero block a PRIMITIVE
    // Gaussian point (gcd(a, b) = 1)? The c27 reading: the primitive
    // only class — the levels {0, 1, 2, 5, 10} are all primitive
    // norms (1 = (1,0), 2 = (1,1), 5 = (1,2), 10 = (1,3)), and the
    // absent 4 = (2,0), 8 = (2,2), 9 = (3,0) are all imprimitive.
    println!();
    println!("== the primitive census: gcd(a, b) per block ==");
    let gcd = |mut a: i128, mut b: i128| -> i128 {
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        a.abs()
    };
    for (ci, ray) in rays.iter().enumerate() {
        let mut all_primitive = true;
        let mut imprimitive = 0usize;
        let mut base = 0usize;
        for _s in 0..sa {
            let a = -ray[base + 1];
            let b = ray[base] - ray[base + 2];
            if !(a == 0 && b == 0) && gcd(a, b) != 1 {
                all_primitive = false;
                imprimitive += 1;
            }
            base += 3;
        }
        for _s in 0..sb {
            let a = -ray[base + 1];
            let b = ray[base] - ray[base + 2];
            if !(a == 0 && b == 0) && gcd(a, b) != 1 {
                all_primitive = false;
                imprimitive += 1;
            }
            base += 3;
        }
        for _j in 0..(sa * sb) {
            for _r in 0..(oa - 1) {
                let a = -ray[base + 1];
                let b = ray[base] - ray[base + 2];
                if !(a == 0 && b == 0) && gcd(a, b) != 1 {
                    all_primitive = false;
                    imprimitive += 1;
                }
                base += ob - 1;
            }
        }
        if all_primitive {
            println!("  c{}: PRIMITIVE-ONLY", ci);
        }
    }
    // c27's block detail: the actual (a, b) Gaussian points — the
    // divisor-lattice reading says the levels {0, 1, 2, 5, 10} are the
    // (1, -j) family: 1 + j^2 for j = 0..3
    println!();
    println!("== c27's blocks: the (a, b) points ==");
    {
        let ray = &rays[27];
        let mut base = 0usize;
        let mut pts: Vec<(String, i128, i128)> = Vec::new();
        for side in ["A", "B"] {
            for s in 0..sa {
                let a = -ray[base + 1];
                let b = ray[base] - ray[base + 2];
                pts.push((format!("{}{}", side, s), a, b));
                base += 3;
            }
        }
        for j in 0..(sa * sb) {
            for r in 0..(oa - 1) {
                let a = -ray[base + 1];
                let b = ray[base] - ray[base + 2];
                pts.push((format!("J{}r{}", j, r), a, b));
                base += ob - 1;
            }
        }
        for (slot, a, b) in &pts {
            let n = a * a + b * b;
            if n > 0 {
                println!(
                    "  {:>4}: ({}, {}) norm {}{}",
                    slot,
                    a,
                    b,
                    n,
                    if {
                        let g = {
                            let (mut x, mut y) = (a.abs(), b.abs());
                            while y != 0 {
                                let t = x % y;
                                x = y;
                                y = t;
                            }
                            x
                        };
                        g == 1
                    } {
                        ""
                    } else {
                        " IMPRIMITIVE"
                    }
                );
            }
        }
        let nonzero = pts.iter().filter(|(_, a, b)| a * a + b * b > 0).count();
        let silent = pts.len() - nonzero;
        println!("  ({} nonzero blocks, {} silent)", nonzero, silent);
    }
    // the per-class signature: the norm multiset sorted
    println!();
    println!("== the per-class norm signatures ==");
    for (ci, (m, ns)) in per_class.iter().enumerate() {
        let mut sorted = ns.clone();
        sorted.sort();
        let uniq: Vec<String> = sorted
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(",")
            .split(',')
            .map(|s| s.to_string())
            .collect();
        let _ = uniq;
        let levels: std::collections::BTreeSet<i128> = sorted.iter().cloned().collect();
        let lv: Vec<String> = levels.iter().map(|n| n.to_string()).collect();
        println!("  c{} (m = {}): the levels {{ {} }}", ci, m, lv.join(", "));
    }
}
