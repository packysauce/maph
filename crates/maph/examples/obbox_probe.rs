//! Temporary probe for the outer-box port. Measures the certified checkpoint's
//! cover identity and the (2,2,2,2) const-instance arithmetic before any claim
//! is written. Deleted before commit.

use maph::search::gale_dd::{
    checkpoint_classes, enumerate_ns_vertices, parse_checkpoint_file, walk_classes, HoloPolicy,
};

fn main() {
    // ---- 1. the certified (2,4,2,4) checkpoint: admit, integrity, cover ----
    let dir = std::env::var("MAPH_CERT_DIR")
        .unwrap_or_else(|_| "/Users/packy/haskell-playground/cert".to_string());
    let ckpt = std::path::Path::new(&dir).join("bell_2244_34classes.masks");
    let (scenario, stored_rays, stored_masks) = parse_checkpoint_file(&ckpt).expect("parse");
    let (_s, coords, _hom, dim, classes) = checkpoint_classes(&ckpt).expect("classes");
    let nv = coords.len();
    let width = dim + 1;
    println!(
        "scenario {:?} dim {} rays {} masks {} classes {} vertices {}",
        scenario,
        dim,
        stored_rays.len(),
        stored_masks.len(),
        classes.len(),
        nv
    );
    assert_eq!(scenario, (2, 4, 2, 4));
    assert_eq!(stored_rays.len(), 34);
    assert_eq!(classes.len(), 34);
    let mut violations = 0usize;
    let mut mask_mismatch = 0usize;
    let mut not_parallel = 0usize;
    let mut covered = vec![false; nv];
    let mut tight_counts = vec![0usize; nv];
    for (c, (ray, tight_recomputed)) in classes.iter().enumerate() {
        assert_eq!(ray.len(), width, "ray width");
        // the stored out ray and the mask-reconstructed ray must be the same facet
        let parallel = {
            let r2 = &stored_rays[c];
            let mut ok = true;
            for i in 0..width {
                for j in 0..width {
                    if ray[i] * r2[j] != ray[j] * r2[i] {
                        ok = false;
                    }
                }
            }
            ok
        };
        if !parallel {
            not_parallel += 1;
        }
        // recompute tightness from the stored ray over the affine coords
        let mut recomputed = vec![0u64; nv.div_ceil(64)];
        for (v, point) in coords.iter().enumerate() {
            let mut side = ray[dim];
            for (n, x) in ray[..dim].iter().zip(point.iter()) {
                side += n * x.numerator();
                assert_eq!(x.denominator(), 1, "affine coords integral");
            }
            if side < 0 {
                violations += 1;
                eprintln!("VIOLATION class {c} vertex {v} slack {side}");
            }
            if side == 0 {
                recomputed[v / 64] |= 1u64 << (v % 64);
                covered[v] = true;
                tight_counts[v] += 1;
            }
        }
        if recomputed != stored_masks[c] {
            mask_mismatch += 1;
            eprintln!("MASK MISMATCH class {c}");
        }
        // the recomputed tight set from checkpoint_classes must match too
        if tight_recomputed != stored_masks[c] {
            eprintln!("CK TIGHT MISMATCH class {c}");
        }
    }
    let uncovered = covered.iter().filter(|&&x| !x).count();
    let min_tight = *tight_counts.iter().min().unwrap();
    let max_tight = *tight_counts.iter().max().unwrap();
    println!(
        "checkpoint: violations {violations} mask_mismatch {mask_mismatch} not_parallel {not_parallel} uncovered {uncovered} min_tight {min_tight} max_tight {max_tight}"
    );

    // ---- 2. the (2,2,2,2) const-instance arithmetic ----
    // cell order (matches the core): cell(x,y,a,b) = ((x*2+y)*2+a)*2+b
    let cell = |x: usize, y: usize, a: usize, b: usize| ((x * 2 + y) * 2 + a) * 2 + b;
    // the 16 locals' doubled tables, core order
    let vertices = maph::search::facets::behaviours(2, 2, 2, 2);
    assert_eq!(vertices.len(), 16);
    let locals: Vec<[i128; 16]> = vertices
        .iter()
        .map(|v| {
            let mut r = [0i128; 16];
            for i in 0..16 {
                r[i] = 2 * v[i];
            }
            r
        })
        .collect();
    // my const encoding of the same locals (s = fa*4 + fb, a0 = bit0, a1 = bit1, b0 = bit2, b1 = bit3)
    let my_p2 = |s: usize, x: usize, y: usize, a: usize, b: usize| -> i128 {
        let a0 = s & 1;
        let a1 = (s >> 1) & 1;
        let b0 = (s >> 2) & 1;
        let b1 = (s >> 3) & 1;
        let ax = if x == 0 { a0 } else { a1 };
        let by = if y == 0 { b0 } else { b1 };
        if a == ax && b == by {
            2
        } else {
            0
        }
    };
    let mut encoding_mismatch = 0usize;
    for (s, r) in locals.iter().enumerate() {
        for x in 0..2 {
            for y in 0..2 {
                for a in 0..2 {
                    for b in 0..2 {
                        if r[cell(x, y, a, b)] != my_p2(s, x, y, a, b) {
                            encoding_mismatch += 1;
                        }
                    }
                }
            }
        }
    }
    println!("encoding mismatch cells: {encoding_mismatch}");

    // the 24 certified walls: 16 positivity (e_cell) + 8 CHSH (4 sigma patterns x +-)
    // CHSH wall (doubled scale): 4 - sigma.E2 >= 0, E2 = sum (−1)^{a+b} 2p
    let sigmas: [[i128; 4]; 4] = [[1, 1, 1, -1], [1, 1, -1, 1], [1, -1, 1, 1], [-1, 1, 1, 1]];
    let mut walls: Vec<([i128; 16], i128)> = Vec::new();
    for i in 0..16 {
        let mut w = [0i128; 16];
        w[i] = 1;
        walls.push((w, 0));
    }
    for sg in &sigmas {
        for sign in [1i128, -1] {
            let mut w = [0i128; 16];
            for x in 0..2 {
                for y in 0..2 {
                    for a in 0..2 {
                        for b in 0..2 {
                            let ab = if (a + b) % 2 == 0 { 1 } else { -1 };
                            w[cell(x, y, a, b)] = sign * sg[x * 2 + y] * ab * -2;
                        }
                    }
                }
            }
            // wall form: const + sum w_i p2_i >= 0 ; want 4 - sign*sigma.E2 >= 0
            // sum w_i p2_i = -sign * sigma.E2 (since p2 = 2p, E2 = sum (−1)^{a+b} 2p)
            walls.push((w, 4));
        }
    }
    println!("walls: {}", walls.len());
    // slacks over the locals: admit + tight sets + cover
    let mut w_tight: Vec<Vec<usize>> = Vec::new();
    let mut admits = true;
    for (w, c) in &walls {
        let mut ts = Vec::new();
        for (s, r) in locals.iter().enumerate() {
            let slack = c + (0..16).map(|i| w[i] * r[i]).sum::<i128>();
            if slack < 0 {
                admits = false;
                eprintln!("local {s} violated, slack {slack}");
            }
            if slack == 0 {
                ts.push(s);
            }
        }
        w_tight.push(ts);
    }
    println!("walls admit all locals: {admits}");
    // cover of the locals by the walls
    let mut covered16 = vec![false; 16];
    for ts in &w_tight {
        for &s in ts {
            covered16[s] = true;
        }
    }
    println!(
        "local cover: uncovered {} min_wall_tight {} max_wall_tight {}",
        covered16.iter().filter(|&&x| !x).count(),
        w_tight.iter().map(|t| t.len()).min().unwrap(),
        w_tight.iter().map(|t| t.len()).max().unwrap()
    );

    // fresh walk cross-validation: 2 classes, tight sets match my wall families
    let report = walk_classes(2, 2, 2, 2, 100_000, HoloPolicy::Auto, None).expect("walk");
    println!(
        "fresh walk: classes {} orbits {:?} facets {}",
        report.classes.len(),
        report.classes.iter().map(|c| (c.id, c.orbit)).collect::<Vec<_>>(),
        report.facets
    );
    // match each walk class mask against my walls' tight sets
    for cls in &report.classes {
        let mk = &report.masks[cls.id - 1];
        let mut hits = Vec::new();
        for (wi, ts) in w_tight.iter().enumerate() {
            let mut same = true;
            for s in 0..16 {
                let bit = (mk[s / 64] >> (s % 64)) & 1 == 1;
                if bit != ts.contains(&s) {
                    same = false;
                }
            }
            if same {
                hits.push(wi);
            }
        }
        println!(
            "walk class {} orbit {}: matches my walls {:?}",
            cls.id, cls.orbit, hits
        );
    }

    // ---- 3. the NS(2,2,2,2) extreme-point census ----
    let ns = enumerate_ns_vertices(2, 2, 2, 2, 100_000).expect("ns");
    println!(
        "ns: total {} k {} hist {:?}",
        ns.total_vertices, ns.k, ns.support_histogram
    );

    // ---- 4. the deduction census over the 24 points ----
    // the 8 PR boxes: a+b = f(x,y), f = the weight-1 and weight-3 truth tables, k bits in cell order
    let pr_fs: [usize; 8] = [0b0001, 0b0010, 0b0100, 0b1000, 0b1110, 0b1101, 0b1011, 0b0111];
    let pr_p2 = |k: usize, x: usize, y: usize, a: usize, b: usize| -> i128 {
        let f = (pr_fs[k] >> (x * 2 + y)) & 1;
        let s = (a ^ b) as usize;
        if s == f {
            1
        } else {
            0
        }
    };
    let mut escape = 0usize;
    let mut pr_violations = 0usize;
    let mut pr_violation_walls = 0usize;
    let mut local_chsh_tight = 0usize;
    let mut tight_on_chsh_nonlocal = 0usize;
    for s in 0..16usize {
        // locals: no violation anywhere, tight somewhere, tight on >=1 CHSH wall
        let mut tight_any = false;
        let mut tight_chsh = false;
        for (wi, (w, c)) in walls.iter().enumerate() {
            let slack = c + (0..16).map(|i| w[i] * locals[s][i]).sum::<i128>();
            assert!(slack >= 0, "local {s} violated");
            if slack == 0 {
                tight_any = true;
                if wi >= 16 {
                    tight_chsh = true;
                }
            }
        }
        assert!(tight_any, "local {s} not covered");
        if tight_chsh {
            local_chsh_tight += 1;
        }
    }
    for k in 0..8usize {
        let mut pr = [0i128; 16];
        for x in 0..2 {
            for y in 0..2 {
                for a in 0..2 {
                    for b in 0..2 {
                        pr[cell(x, y, a, b)] = pr_p2(k, x, y, a, b);
                    }
                }
            }
        }
        let mut viol = 0usize;
        let mut tight_chsh = false;
        for (wi, (w, c)) in walls.iter().enumerate() {
            let slack = c + (0..16).map(|i| w[i] * pr[i]).sum::<i128>();
            if slack < 0 {
                viol += 1;
                eprintln!("pr {k} violates wall {wi} slack {slack}");
                if wi >= 16 {
                    pr_violation_walls += 1;
                }
            }
            if slack == 0 && wi >= 16 {
                tight_chsh = true;
            }
        }
        if viol == 0 {
            escape += 1;
            eprintln!("ESCAPE: pr {k} violates nothing");
        }
        pr_violations += viol;
        if tight_chsh {
            tight_on_chsh_nonlocal += 1;
        }
    }
    println!(
        "deduction: escape {escape} pr_violations_total {pr_violations} pr_chsh_violation_walls {pr_violation_walls} locals_tight_on_chsh {local_chsh_tight} tight_on_chsh_nonlocal {tight_on_chsh_nonlocal}"
    );
}
