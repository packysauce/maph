//! How big is the K-sweep over the class list? And the digit-block witnesses for the positivity facet's ridges.
use maph::search::pivot::{
    class_masks_for, order_compression_report, seed_across_classes, seed_block_ridge_hits,
    seed_ridge_rank_histogram, seed_ridge_scan_report_g, shifted_family_test,
};

fn checkpoint() -> (Vec<Vec<i128>>, Vec<Vec<u64>>) {
    let text = std::fs::read_to_string("/tmp/ckpt2424").expect("checkpoint");
    let rays: Vec<Vec<i128>> = text
        .lines()
        .filter(|l| l.split_whitespace().count() == 49)
        .map(|l| {
            l.split_whitespace()
                .map(|x| x.parse::<i128>().unwrap())
                .collect()
        })
        .collect();
    let masks: Vec<Vec<u64>> = text
        .lines()
        .filter(|l| l.split_whitespace().count() == 4)
        .map(|l| {
            l.split_whitespace()
                .map(|w| u64::from_str_radix(w, 16).unwrap())
                .collect()
        })
        .collect();
    (rays, masks)
}

#[test]
#[ignore = "measurement probe"]
fn k_sweep_report() {
    let masks = class_masks_for(2, 3, 2, 4);
    eprintln!("{}", seed_ridge_scan_report_g(2, 3, 2, 4, &masks));
    eprintln!("rank: {}", seed_ridge_rank_histogram(2, 3, 2, 4, &masks));
    eprintln!("{}", order_compression_report(2, 3, 2, 4, &masks));
    eprintln!(
        "shifted (2,2,2,2): {}",
        shifted_family_test(2, 2, 2, 2, &class_masks_for(2, 2, 2, 2))
    );
    eprintln!(
        "shifted (2,3,2,4): {}",
        shifted_family_test(2, 3, 2, 4, &masks)
    );
    let (_, masks24) = checkpoint();
    eprintln!("target class masks {}", masks24.len());
    eprintln!("{}", seed_ridge_scan_report_g(2, 4, 2, 4, &masks24));
}

/// The positivity facet's ridge closure on the target, by the digit-block complement: every class must have a
/// block whose deletion drops its tight-set rank to dim - 1 (exact Frac rank).
#[test]
#[ignore = "exact Frac ranks over 34 x 64 blocks; run explicitly"]
fn the_positivity_facets_ridge_closure_covers_every_class() {
    let (_, masks) = checkpoint();
    assert_eq!(masks.len(), 34);
    let t0 = std::time::Instant::now();
    let hits = seed_block_ridge_hits(2, 4, 2, 4, &masks);
    let mut covered: Vec<usize> = hits.iter().map(|h| h.0).collect();
    covered.sort_unstable();
    covered.dedup();
    eprintln!(
        "seed block closure: {} classes with a rank-47 witness, of {}  t {:.1}s",
        covered.len(),
        masks.len(),
        t0.elapsed().as_secs_f64()
    );
    let mut per_class: Vec<usize> = vec![0; masks.len()];
    for h in &hits {
        per_class[h.0] += 1;
    }
    eprintln!("witnesses per class {:?}", per_class);
    assert_eq!(covered.len(), 34);
    assert!(hits.len() > 34);
}

/// The across-facet check: every witness ridge's other facet must land on a listed class.
#[test]
#[ignore = "needs a checkpoint with rays and masks"]
fn the_positivity_facets_ridge_witnesses_land_on_listed_classes() {
    let (rays, masks) = checkpoint();
    assert_eq!(rays.len(), 34);
    assert_eq!(masks.len(), 34);
    let report = seed_across_classes(2, 4, 2, 4, &rays, &masks);
    eprintln!("{report}");
    assert!(
        report.contains("unlisted 0"),
        "unlisted across classes:\n{report}"
    );
}

/// Row orbits under the facet stabiliser for the checkpoint classes at (2,4,2,4).
#[test]
#[ignore = "reads /tmp/ckpt2424; run explicitly"]
fn the_checkpoint_classes_row_orbit_probe() {
    let (_rays, masks) = checkpoint();
    for (k, m) in masks.iter().enumerate() {
        let words: Vec<u64> = m.clone();
        let pop: u32 = words.iter().map(|w| w.count_ones()).sum();
        let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, &words);
        let sizes: Vec<usize> = orbits.iter().map(|o| o.len()).collect();
        println!(
            "class {k}: tight {pop}, orbits {} {:?}",
            orbits.len(),
            sizes
        );
        for o in orbits.iter() {
            let set: std::collections::HashSet<usize> = o.iter().copied().collect();
            let mut free: Vec<usize> = Vec::new();
            let mut half: Vec<(usize, usize)> = Vec::new();
            for b in 0..8 {
                let flipped: std::collections::HashSet<usize> =
                    set.iter().map(|v| v ^ (1 << b)).collect();
                if flipped == set {
                    free.push(b);
                } else {
                    let inside = set
                        .iter()
                        .filter(|v| set.contains(&(*v ^ (1 << b))))
                        .count();
                    if inside > 0 {
                        half.push((b, inside));
                    }
                }
            }
            println!(
                "  orbit {} free bits {:?} partial {:?}",
                o.len(),
                free,
                half
            );
        }
    }
}

/// The positivity class's ridge double description in natural row order vs orbit-blocked order.
/// Prints the ray count after every row (FACETS_TRACE for CPU, SWEEP_RUNNER_TRACE for GPU rows).
#[test]
#[ignore = "target facet ridge DD; reads /tmp/ckpt2424 and runs the sweep"]
fn the_positivity_ridge_orbit_block_probe() {
    use maph::Frac;
    use maph::search::facets::{affine_coordinates, behaviours, sweep_state};

    let (_rays, masks) = checkpoint();
    // the checkpoint class with 240 tight vertices is the positivity facet
    let mut idx = None;
    for (k, m) in masks.iter().enumerate() {
        let pop: u32 = m.iter().map(|w| w.count_ones()).sum();
        if pop == 240 {
            idx = Some(k);
        }
    }
    let k = idx.expect("a 240-tight class");
    let mask = &masks[k];
    let vertices = behaviours(2, 4, 2, 4);
    let tight: Vec<usize> = (0..vertices.len())
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let points: Vec<Vec<i128>> = tight.iter().map(|i| vertices[*i].clone()).collect();
    let (coordinates, _) = affine_coordinates(&points);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    println!("rows {} dim {}", rows.len(), rows[0].len());

    let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, mask);
    let mut orbit_of: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for (o, list) in orbits.iter().enumerate() {
        for v in list {
            orbit_of.insert(*v, o);
        }
    }
    // row position -> vertex index is `tight[pos]`
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by_key(|pos| {
        (
            orbit_of.get(&tight[*pos]).copied().unwrap_or(usize::MAX),
            *pos,
        )
    });
    if std::env::var_os("ORBIT_REVERSE").is_some() {
        // order orbit blocks in the other order (144-orbit first)
        let mut blocks: Vec<Vec<usize>> = Vec::new();
        for p in order.iter() {
            let o = orbit_of.get(&tight[*p]).copied().unwrap_or(usize::MAX);
            if blocks
                .last()
                .map(|b| orbit_of.get(&tight[b[0]]).copied().unwrap_or(usize::MAX) == o)
                .unwrap_or(false)
            {
                blocks.last_mut().unwrap().push(*p);
            } else {
                blocks.push(vec![*p]);
            }
        }
        blocks.reverse();
        order = blocks.into_iter().flatten().collect();
    }
    let rows_blocked: Vec<Vec<Frac>> = order.iter().map(|p| rows[*p].clone()).collect();
    println!("orbit order: {:?}", order);
    let cap: usize = 2_000_000;
    let only_orbit = std::env::var_os("ORBIT_ONLY").is_some();
    let modes: Vec<(&str, &Vec<Vec<Frac>>)> = if only_orbit {
        vec![("orbit-blocked", &rows_blocked)]
    } else {
        vec![("natural", &rows), ("orbit-blocked", &rows_blocked)]
    };
    for (name, rs) in modes {
        println!("=== {name} ===");
        let (_rays, _masks, done, exceeded) = sweep_state(rs, usize::MAX, cap);
        println!("{name}: done {} exceeded {exceeded}", done.len());
    }
}

/// Orbit sizes of the intermediate rays under the facet's stabiliser, from a full mask dump
/// (/tmp/sweep_masks.bin written by SWEEP_DUMP_ROW=135 in the positivity ridge sweep).
#[test]
#[ignore = "reads /tmp/ckpt2424 and /tmp/sweep_masks.bin; no sweep"]
fn the_intermediate_rays_orbit_sizes_under_the_facet_stabiliser() {
    let (_rays, masks) = checkpoint();
    let mask = masks
        .iter()
        .find(|m| m.iter().map(|w| w.count_ones()).sum::<u32>() == 240)
        .expect("the 240-tight class")
        .clone();
    let tight: Vec<usize> = (0..256)
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let mut position = vec![usize::MAX; 256];
    for (p, &v) in tight.iter().enumerate() {
        position[v] = p;
    }
    let gens_full = maph::search::pivot::stabiliser_generators_of(2, 4, 2, 4, &mask)
        .expect("stabiliser generators");
    let gens: Vec<Vec<usize>> = gens_full
        .iter()
        .map(|g| (0..240).map(|p| position[g[tight[p]]]).collect())
        .collect();
    println!("K generators: {}", gens.len());

    let bytes = std::fs::read("/tmp/sweep_masks.bin").expect("mask dump");
    let n = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let masks_all: Vec<[u64; 8]> = (0..n)
        .map(|i| {
            let mut m = [0u64; 8];
            for w in 0..8 {
                m[w] = u64::from_le_bytes(
                    bytes[4 + 64 * i + 8 * w..4 + 64 * i + 8 * w + 8]
                        .try_into()
                        .unwrap(),
                );
            }
            m
        })
        .collect();
    println!("rays in dump: {n}");

    let apply = |m: &[u64; 8], g: &[usize]| -> [u64; 8] {
        let mut out = [0u64; 8];
        for p in 0..240 {
            if (m[p / 64] >> (p % 64)) & 1 == 1 {
                let q = g[p];
                out[q / 64] |= 1u64 << (q % 64);
            }
        }
        out
    };
    // orbit of the first `sample` rays
    let sample = n.min(200);
    let mut seen: std::collections::HashSet<[u64; 8]> = std::collections::HashSet::new();
    let mut orbit_sizes: Vec<usize> = Vec::new();
    let mut orbits_covering = 0usize;
    for i in 0..sample {
        if seen.contains(&masks_all[i]) {
            continue;
        }
        let mut stack = vec![masks_all[i]];
        seen.insert(masks_all[i]);
        let mut count = 0usize;
        while let Some(m) = stack.pop() {
            count += 1;
            for g in gens.iter() {
                let m2 = apply(&m, g);
                if seen.insert(m2) {
                    stack.push(m2);
                }
            }
        }
        orbit_sizes.push(count);
        orbits_covering += count;
    }
    println!(
        "first {sample} rays: {} orbits, sizes {:?}",
        orbit_sizes.len(),
        orbit_sizes
    );
    println!("covered rays {orbits_covering} (sample {sample})");
}

/// The cone of the 96-row stabiliser orbit alone (a K-invariant slice of the positivity ridge DD):
/// how many rays it has, and how they fall into K-orbits.
#[test]
#[ignore = "reads /tmp/ckpt2424; runs the sweep on the 96-row orbit"]
fn the_96_row_orbit_cone_ray_orbits() {
    use maph::Frac;
    use maph::search::facets::{affine_coordinates, behaviours, sweep_state};

    let (_rays, masks) = checkpoint();
    let mask = masks
        .iter()
        .find(|m| m.iter().map(|w| w.count_ones()).sum::<u32>() == 240)
        .expect("the 240-tight class")
        .clone();
    let tight: Vec<usize> = (0..256)
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, &mask);
    let orbit96: std::collections::HashSet<usize> = orbits
        .iter()
        .find(|o| o.len() == 96)
        .expect("a 96-row orbit")
        .iter()
        .copied()
        .collect();

    let vertices = behaviours(2, 4, 2, 4);
    let subset_positions: Vec<usize> = (0..tight.len())
        .filter(|p| orbit96.contains(&tight[*p]))
        .collect();
    let points: Vec<Vec<i128>> = subset_positions
        .iter()
        .map(|p| vertices[tight[*p]].clone())
        .collect();
    let (coordinates, _) = affine_coordinates(&points);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    println!("cone rows {} dim {}", rows.len(), rows[0].len());
    let t0 = std::time::Instant::now();
    let (rays, masks_out, done, exceeded) = sweep_state(&rows, usize::MAX, 500_000);
    println!(
        "rays {} masks {} done {} exceeded {exceeded} in {:.1}s",
        rays.len(),
        masks_out.len(),
        done.len(),
        t0.elapsed().as_secs_f64()
    );
    // K generators restricted to the 96-subset order
    let gens_full = maph::search::pivot::stabiliser_generators_of(2, 4, 2, 4, &mask)
        .expect("stabiliser generators");
    let mut pos = std::collections::HashMap::new();
    for (i, &p) in subset_positions.iter().enumerate() {
        pos.insert(tight[p], i);
    }
    let gens: Vec<Vec<usize>> = gens_full
        .iter()
        .map(|g| {
            subset_positions
                .iter()
                .map(|p| pos[&g[tight[*p]]])
                .collect()
        })
        .collect();
    // The same K-orbits computed through the contragredient linear action on the rays themselves,
    // not just on their zero-set masks.
    let (reps, ray_sizes, orbit_of) =
        maph::search::pivot::orbit_reduce_rays(&rows, &gens, &rays).expect("rays are K-invariant");
    let mut sorted_sizes = ray_sizes.clone();
    sorted_sizes.sort_unstable();
    println!(
        "K-orbits by ray coordinate action: {} reps, sizes {:?}, covering {} rays (all assigned: {})",
        reps.len(),
        sorted_sizes,
        ray_sizes.iter().sum::<usize>(),
        orbit_of.iter().all(|&o| o != usize::MAX)
    );
    // Exact Wide matrix action inside the kernel (no precomputed image table, no Frac).
    {
        use maph::search::wide::Wide;
        type W8 = Wide<8>;
        const D: usize = 39;
        const CAP: usize = 244;
        const G: usize = 11;
        assert_eq!(rows[0].len(), D);
        assert_eq!(rays.len(), CAP);
        assert_eq!(gens.len(), G);
        let mut mats = [[[W8::zero(); D]; D]; G];
        for (gi, g) in gens.iter().enumerate() {
            let m = maph::search::pivot::ray_action(&rows, g);
            let mut lcm = W8::from_i128(1);
            for row in m.iter() {
                for f in row.iter() {
                    let d = W8::from_i128(f.denominator());
                    if !d.is_zero() {
                        let gg = lcm.gcd(d);
                        lcm = lcm.div_exact(gg).mul(d);
                    }
                }
            }
            for r in 0..D {
                for c in 0..D {
                    let num = W8::from_i128(m[r][c].numerator());
                    let den = W8::from_i128(m[r][c].denominator());
                    mats[gi][r][c] = num.mul(lcm.div_exact(den));
                }
            }
            println!(
                "gen {gi}: lcm bits {:?}",
                lcm.mag.iter().rposition(|x| *x != 0)
            );
        }
        let mut rays_fixed = [[W8::zero(); D]; CAP];
        for (i, ray) in rays.iter().enumerate() {
            for c in 0..D {
                rays_fixed[i][c] = W8::from_i128(ray[c]);
            }
        }
        // compare one image with the Frac path
        let img0 = maph::search::pivot::ray_action_on_rays(&rows, &gens[0], &rays);
        let got0 = maph::search::orbits::apply_wide::<D, 8>(&mats[0], &rays_fixed[0]);
        let want0: [W8; D] = {
            let mut w = [W8::zero(); D];
            for c in 0..D {
                w[c] = W8::from_i128(img0[0][c]);
            }
            w
        };
        println!("ray0 gen0 matches Wide: {}", got0 == want0);
        if got0 != want0 {
            for c in 0..6 {
                println!(
                    "c{c}: got neg {} mag {:?} want neg {} mag {:?}",
                    got0[c].neg,
                    &got0[c].mag[..2],
                    want0[c].neg,
                    &want0[c].mag[..2]
                );
            }
        }
        let mut bad = 0usize;
        for (gi, g) in gens.iter().enumerate() {
            let img = maph::search::pivot::ray_action_on_rays(&rows, g, &rays);
            for (ri, ray) in img.iter().enumerate() {
                let got = maph::search::orbits::apply_wide::<D, 8>(&mats[gi], &rays_fixed[ri]);
                let mut ok = true;
                for c in 0..D {
                    let want = W8::from_i128(ray[c]);
                    if got[c] != want {
                        ok = false;
                    }
                }
                if !ok {
                    if bad < 3 {
                        println!("mismatch gen {gi} ray {ri}");
                        for c in 0..D {
                            let want = W8::from_i128(ray[c]);
                            if got[c] != want {
                                println!(
                                    " c{c} got neg {} limbs {:?} want neg {} limbs {:?}",
                                    got[c].neg,
                                    &got[c].mag[..3],
                                    want.neg,
                                    &want.mag[..3]
                                );
                                break;
                            }
                        }
                    }
                    bad += 1;
                }
            }
        }
        println!("Wide apply mismatches: {bad}");
        let table =
            maph::search::orbits::orbit_reduce_wide::<D, CAP, G, 8>(CAP, &rays_fixed, &mats);
        let mut sizes: Vec<u32> = table.size_of[..table.rep_count].to_vec();
        sizes.sort_unstable();
        println!(
            "Wide orbit_reduce_wide: {} orbits, sizes {:?}, complete {}",
            table.rep_count, sizes, table.complete
        );
    }
    // The same orbit reduction in fixed-size, no-Vec form (search::orbits): the generator images are
    // tabulated once, then the kernel is counted loops over arrays only.
    {
        const CAP: usize = 244;
        const G: usize = 11;
        assert_eq!(rays.len(), CAP);
        assert_eq!(gens.len(), G);
        let index_of: std::collections::HashMap<Vec<i128>, u32> = rays
            .iter()
            .enumerate()
            .map(|(i, r)| (r.clone(), i as u32))
            .collect();
        let mut images = [[u32::MAX; CAP]; G];
        for (gi, g) in gens.iter().enumerate() {
            let img = maph::search::pivot::ray_action_on_rays(&rows, g, &rays);
            for (i, ray) in img.iter().enumerate() {
                if let Some(&j) = index_of.get(ray) {
                    images[gi][i] = j;
                }
            }
        }
        let table = maph::search::orbits::orbit_reduce_actions::<CAP, G>(CAP, &images);
        let mut sizes: Vec<u32> = table.size_of[..table.rep_count].to_vec();
        sizes.sort_unstable();
        println!(
            "fixed-size orbit_reduce_actions: {} orbits, sizes {:?}, complete {}",
            table.rep_count, sizes, table.complete
        );
    }
    let apply = |m: &[u64; 8], g: &[usize]| -> [u64; 8] {
        let mut out = [0u64; 8];
        for p in 0..rows.len() {
            if (m[p / 64] >> (p % 64)) & 1 == 1 {
                let q = g[p];
                out[q / 64] |= 1u64 << (q % 64);
            }
        }
        out
    };
    let mut seen: std::collections::HashSet<[u64; 8]> = std::collections::HashSet::new();
    let mut sizes = Vec::new();
    let mut sum = 0usize;
    let mut orbit_of_mask: Vec<usize> = vec![0; masks_out.len()];
    for m in masks_out.iter() {
        if seen.contains(m) {
            continue;
        }
        let orbit_id = sizes.len();
        let mut stack = vec![*m];
        seen.insert(*m);
        let mut count = 0usize;
        let mut members: Vec<[u64; 8]> = Vec::new();
        while let Some(x) = stack.pop() {
            count += 1;
            members.push(x);
            for g in gens.iter() {
                let y = apply(&x, g);
                if seen.insert(y) {
                    stack.push(y);
                }
            }
        }
        sizes.push(count);
        sum += count;
        for (i, m0) in masks_out.iter().enumerate() {
            if members.contains(m0) {
                orbit_of_mask[i] = orbit_id;
            }
        }
    }
    println!(
        "K-orbits of rays: {} covering masks {sum}; sizes {:?}",
        sizes.len(),
        sizes
    );

    // Orientation sheet: sign of row_i . ray_j, as a second 96-bit sheet at bit 128+.
    // Check: zero iff mask bit set; then compare K-orbit partitions of presence-only vs doubled masks.
    let integer_rows: Vec<Vec<i128>> = rows
        .iter()
        .map(|r| {
            let mut common: i128 = 1;
            for f in r.iter() {
                let d = f.denominator();
                let g = {
                    let (mut a, mut b) = (common, d);
                    while b != 0 {
                        let t = a % b;
                        a = b;
                        b = t;
                    }
                    a
                };
                common = common / g * d;
            }
            r.iter()
                .map(|f| f.numerator() * (common / f.denominator()))
                .collect()
        })
        .collect();
    let mut doubled: Vec<[u64; 8]> = Vec::new();
    let mut mismatches = 0usize;
    for (ri, ray) in rays.iter().enumerate() {
        let mut d = masks_out[ri];
        for i in 0..rows.len() {
            let dot: i128 = integer_rows[i]
                .iter()
                .zip(ray.iter())
                .map(|(a, b)| a * b)
                .sum();
            let zero = dot == 0;
            let bit = (masks_out[ri][i / 64] >> (i % 64)) & 1 == 1;
            if zero != bit {
                mismatches += 1;
            }
            if dot > 0 {
                d[(128 + i) / 64] |= 1u64 << ((128 + i) % 64);
            }
        }
        doubled.push(d);
    }
    println!("sign/presence mismatches: {mismatches}");
    let apply_d = |m: &[u64; 8], g: &[usize]| -> [u64; 8] {
        let mut out = [0u64; 8];
        for p in 0..rows.len() {
            if (m[p / 64] >> (p % 64)) & 1 == 1 {
                let q = g[p];
                out[q / 64] |= 1u64 << (q % 64);
            }
            let sp = 128 + p;
            if (m[sp / 64] >> (sp % 64)) & 1 == 1 {
                let sq = 128 + g[p];
                out[sq / 64] |= 1u64 << (sq % 64);
            }
        }
        out
    };
    let mut seen_d: std::collections::HashSet<[u64; 8]> = std::collections::HashSet::new();
    let mut sizes_d = Vec::new();
    for m in doubled.iter() {
        if seen_d.contains(m) {
            continue;
        }
        let mut stack = vec![*m];
        seen_d.insert(*m);
        let mut count = 0usize;
        while let Some(x) = stack.pop() {
            count += 1;
            for g in gens.iter() {
                let y = apply_d(&x, g);
                if seen_d.insert(y) {
                    stack.push(y);
                }
            }
        }
        sizes_d.push(count);
    }
    println!(
        "doubled-mask K-orbits: {} sizes {:?}",
        sizes_d.len(),
        sizes_d
    );
    let mutual: std::collections::HashSet<[u64; 8]> = doubled.iter().copied().collect();
    println!("distinct doubled masks: {}", mutual.len());
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(&(masks_out.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(sizes.len() as u32).to_le_bytes());
    for s in sizes.iter() {
        bytes.extend_from_slice(&(*s as u32).to_le_bytes());
    }
    for o in orbit_of_mask.iter() {
        bytes.push(*o as u8);
    }
    for m in masks_out.iter() {
        for w in m.iter() {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
    }
    std::fs::write("/tmp/cone96.bin", &bytes).expect("write cone96 dump");
}

/// The cone of the 144-row stabiliser orbit alone (a K-invariant slice of the positivity ridge DD):
/// how many rays it has, and how they fall into K-orbits.
#[test]
#[ignore = "reads /tmp/ckpt2424; runs the sweep on the 96-row orbit"]
fn the_144_row_orbit_cone_ray_orbits() {
    use maph::Frac;
    use maph::search::facets::{affine_coordinates, behaviours, sweep_state};

    let (_rays, masks) = checkpoint();
    let mask = masks
        .iter()
        .find(|m| m.iter().map(|w| w.count_ones()).sum::<u32>() == 240)
        .expect("the 240-tight class")
        .clone();
    let tight: Vec<usize> = (0..256)
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, &mask);
    let orbit96: std::collections::HashSet<usize> = orbits
        .iter()
        .find(|o| o.len() == 144)
        .expect("a 144-row orbit")
        .iter()
        .copied()
        .collect();

    let vertices = behaviours(2, 4, 2, 4);
    let subset_positions: Vec<usize> = (0..tight.len())
        .filter(|p| orbit96.contains(&tight[*p]))
        .collect();
    let points: Vec<Vec<i128>> = subset_positions
        .iter()
        .map(|p| vertices[tight[*p]].clone())
        .collect();
    let (coordinates, _) = affine_coordinates(&points);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    println!("cone rows {} dim {}", rows.len(), rows[0].len());
    let t0 = std::time::Instant::now();
    let (rays, masks_out, done, exceeded) = sweep_state(&rows, usize::MAX, 500_000);
    println!(
        "rays {} masks {} done {} exceeded {exceeded} in {:.1}s",
        rays.len(),
        masks_out.len(),
        done.len(),
        t0.elapsed().as_secs_f64()
    );
    // K generators restricted to the 96-subset order
    let gens_full = maph::search::pivot::stabiliser_generators_of(2, 4, 2, 4, &mask)
        .expect("stabiliser generators");
    let mut pos = std::collections::HashMap::new();
    for (i, &p) in subset_positions.iter().enumerate() {
        pos.insert(tight[p], i);
    }
    let gens: Vec<Vec<usize>> = gens_full
        .iter()
        .map(|g| {
            subset_positions
                .iter()
                .map(|p| pos[&g[tight[*p]]])
                .collect()
        })
        .collect();
    let apply = |m: &[u64; 8], g: &[usize]| -> [u64; 8] {
        let mut out = [0u64; 8];
        for p in 0..rows.len() {
            if (m[p / 64] >> (p % 64)) & 1 == 1 {
                let q = g[p];
                out[q / 64] |= 1u64 << (q % 64);
            }
        }
        out
    };
    let mut seen: std::collections::HashSet<[u64; 8]> = std::collections::HashSet::new();
    let mut sizes = Vec::new();
    let mut sum = 0usize;
    let mut orbit_of_mask: Vec<usize> = vec![0; masks_out.len()];
    for m in masks_out.iter() {
        if seen.contains(m) {
            continue;
        }
        let orbit_id = sizes.len();
        let mut stack = vec![*m];
        seen.insert(*m);
        let mut count = 0usize;
        let mut members: Vec<[u64; 8]> = Vec::new();
        while let Some(x) = stack.pop() {
            count += 1;
            members.push(x);
            for g in gens.iter() {
                let y = apply(&x, g);
                if seen.insert(y) {
                    stack.push(y);
                }
            }
        }
        sizes.push(count);
        sum += count;
        for (i, m0) in masks_out.iter().enumerate() {
            if members.contains(m0) {
                orbit_of_mask[i] = orbit_id;
            }
        }
    }
    println!(
        "K-orbits of rays: {} covering masks {sum}; sizes {:?}",
        sizes.len(),
        sizes
    );
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(&(masks_out.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(sizes.len() as u32).to_le_bytes());
    for s in sizes.iter() {
        bytes.extend_from_slice(&(*s as u32).to_le_bytes());
    }
    for o in orbit_of_mask.iter() {
        bytes.push(*o as u8);
    }
    for m in masks_out.iter() {
        for w in m.iter() {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
    }
    std::fs::write("/tmp/cone144.bin", &bytes).expect("write cone96 dump");
}

/// Dump the 144-row cone's initial basis state + all 144 rows in block_sweep's text format
/// (`/tmp/block144.in`), for the 32k-block Metal sweep (`tools/metal/block_sweep.swift`).
#[test]
#[ignore = "reads /tmp/ckpt2424; writes /tmp/block144.in"]
fn dump_block144_input() {
    use maph::Frac;
    use maph::search::facets::{affine_coordinates, behaviours, integer_ray, sweep_state};

    let (_rays, masks) = checkpoint();
    let mask = masks
        .iter()
        .find(|m| m.iter().map(|w| w.count_ones()).sum::<u32>() == 240)
        .expect("the 240-tight class")
        .clone();
    let tight: Vec<usize> = (0..256)
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, &mask);
    let orbit144: std::collections::HashSet<usize> = orbits
        .iter()
        .find(|o| o.len() == 144)
        .expect("a 144-row orbit")
        .iter()
        .copied()
        .collect();
    let vertices = behaviours(2, 4, 2, 4);
    let subset_positions: Vec<usize> = (0..tight.len())
        .filter(|p| orbit144.contains(&tight[*p]))
        .collect();
    let points: Vec<Vec<i128>> = subset_positions
        .iter()
        .map(|p| vertices[tight[*p]].clone())
        .collect();
    let (coordinates, _) = affine_coordinates(&points);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let dim = rows[0].len();
    let (init_rays, init_masks, done, _exceeded) = sweep_state(&rows, dim, 1_000_000);
    println!(
        "block144 input: dim {dim} rows {} init rays {} done {}",
        rows.len(),
        init_rays.len(),
        done.len()
    );
    let mut text = String::new();
    text.push_str(&format!("{} {} {}\n", dim, init_rays.len(), rows.len()));
    for r in rows.iter() {
        let ir = integer_ray(r);
        let line: Vec<String> = ir.iter().map(|v| v.to_string()).collect();
        text.push_str(&line.join(" "));
        text.push('\n');
    }
    for (i, r) in init_rays.iter().enumerate() {
        let line: Vec<String> = r.iter().map(|v| v.to_string()).collect();
        text.push_str(&line.join(" "));
        for w in 0..4 {
            text.push(' ');
            text.push_str(&format!("{:x}", init_masks[i][w]));
        }
        text.push('\n');
    }
    std::fs::write("/tmp/block144.in", text).expect("write block144 input");
}

/// Compare the 144-cone GPU block sweep output masks against `/tmp/cone144.bin`.
#[test]
#[ignore = "reads /tmp/block144_gpu.out and /tmp/cone144.bin"]
fn block144_gpu_masks_match_cone144() {
    let bytes = std::fs::read("/tmp/cone144.bin").expect("cone144 dump");
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let off = 8 + 4 * norbit + count;
    let mut want: Vec<[u64; 4]> = Vec::with_capacity(count);
    for i in 0..count {
        let mut m = [0u64; 4];
        for w in 0..4 {
            let p = off + i * 64 + w * 8;
            m[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        want.push(m);
    }
    let text = std::fs::read_to_string("/tmp/block144_gpu.out").expect("block144 out");
    let mut lines = text.lines();
    let got_count: usize = lines.next().unwrap().trim().parse().unwrap();
    let mut got: Vec<[u64; 4]> = Vec::with_capacity(got_count);
    for line in lines {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 4 {
            continue;
        }
        let dim_len = parts.len() - 4;
        let mut m = [0u64; 4];
        for w in 0..4 {
            m[w] = u64::from_str_radix(parts[dim_len + w], 16).unwrap();
        }
        got.push(m);
    }
    want.sort();
    got.sort();
    println!(
        "block144 GPU masks: want {count}, got {} (parsed {}) equal {}",
        got.len(),
        got_count,
        want == got
    );
    assert_eq!(count, got_count);
    assert_eq!(want, got);
}

/// Suborbits of the seed stabiliser on its 144-row orbit after fixing one row: the sizes of the
/// row-blocks available to a stabiliser-chain orbit-wise DD.
#[test]
#[ignore = "reads /tmp/ckpt2424"]
fn the_seed_stabiliser_suborbits_on_the_144_row_orbit() {
    let (_rays, masks) = checkpoint();
    let mask = masks
        .iter()
        .find(|m| m.iter().map(|w| w.count_ones()).sum::<u32>() == 240)
        .expect("the 240-tight class")
        .clone();
    let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, &mask);
    let orbit144: Vec<usize> = orbits
        .iter()
        .find(|o| o.len() == 144)
        .expect("a 144-row orbit")
        .clone();
    let gens = maph::search::pivot::stabiliser_generators_of(2, 4, 2, 4, &mask)
        .expect("stabiliser generators");
    let v0 = orbit144[0];
    let h = maph::search::pivot::stabiliser_of_point(&gens, v0, 256);
    assert!(
        h.iter().all(|g| g[v0] == v0),
        "point stabiliser does not fix the point"
    );
    let in_orbit: std::collections::HashSet<usize> = orbit144.iter().copied().collect();
    let mut visited = std::collections::HashSet::new();
    let mut sizes = Vec::new();
    for &start in orbit144.iter() {
        if visited.contains(&start) {
            continue;
        }
        let mut stack = vec![start];
        visited.insert(start);
        let mut count = 0usize;
        while let Some(x) = stack.pop() {
            count += 1;
            for g in h.iter() {
                let y = g[x];
                if in_orbit.contains(&y) && !visited.contains(&y) {
                    visited.insert(y);
                    stack.push(y);
                }
            }
        }
        sizes.push(count);
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    println!(
        "K generators {}; point stabiliser generators {}; suborbit sizes on 144-orbit: {:?}",
        gens.len(),
        h.len(),
        sizes
    );
    let plan = maph::search::pivot::orbit_block_plan(&gens, &orbit144, 256);
    let mut plan_sizes: Vec<usize> = plan.iter().map(|b| b.len()).collect();
    plan_sizes.sort_unstable_by(|a, b| b.cmp(a));
    println!(
        "orbit block plan: {} blocks, sizes {:?}, total {}",
        plan.len(),
        plan_sizes,
        plan.iter().map(|b| b.len()).sum::<usize>()
    );
}

#[test]
fn the_wide_bit_array_matches_u128_arithmetic() {
    use maph::search::wide::Wide;
    type W8 = Wide<8>;
    let cases: [(u128, u128); 8] = [
        (0, 1),
        (1, 2),
        (123456789, 987654321),
        (u64::MAX as u128, 3),
        ((1u128 << 100) + 7, (1u128 << 40) + 3),
        ((1u128 << 127) - 1, 13),
        (0xdeadbeefcafebabe, 0x123456789abcdef),
        (999999999999999999999999999999u128, 12345678901234567890),
    ];
    for (a, b) in cases {
        let x = W8::from_u128(a);
        let y = W8::from_u128(b);
        // round-trip through gcd/div on products that stay inside the wide width
        let g = x.gcd(y);
        let qa = x.div_exact(g);
        let qb = y.div_exact(g);
        assert_eq!(W8::cmp_mag(&qa.mul(g).mag, &x.mag), 0);
        assert_eq!(W8::cmp_mag(&qb.mul(g).mag, &y.mag), 0);
        let _ = (a, b);
    }
    // combine_wide matches the i128 combination formula on small vectors
    let p = [
        W8::from_i128(2),
        W8::from_i128(-1),
        W8::from_i128(5),
        W8::from_i128(0),
    ];
    let q = [
        W8::from_i128(-3),
        W8::from_i128(4),
        W8::from_i128(1),
        W8::from_i128(7),
    ];
    let a = [
        W8::from_i128(1),
        W8::from_i128(2),
        W8::from_i128(-1),
        W8::from_i128(3),
    ];
    let dp = maph::search::orbits::dot_wide::<4, 8>(&a, &p);
    let dq = maph::search::orbits::dot_wide::<4, 8>(&a, &q);
    let _ = (dp, dq);
    let fresh = maph::search::orbits::combine_wide::<4, 8>(&p, &q, dp, dq);
    assert_eq!(maph::search::orbits::sign_wide(&fresh[0]), -1);
    assert!(!maph::search::orbits::sign_wide(&fresh[0]) == 0);
    // gcd of the fresh coordinates is 1
    let mut g = W8::zero();
    for x in fresh.iter() {
        g = g.gcd(*x);
    }
    assert_eq!(g.mag[0], 1);
    // one Wide row step in 2-D: +x kept, zeros on y kept with the row bit, negative dropped
    let rays = [
        [W8::from_i128(1), W8::from_i128(0)],
        [W8::from_i128(-1), W8::from_i128(0)],
        [W8::from_i128(0), W8::from_i128(1)],
        [W8::from_i128(0), W8::from_i128(-1)],
    ];
    let masks = [[0u64; 1]; 4];
    let row = [W8::from_i128(1), W8::from_i128(0)];
    let mut out_rays = [[W8::zero(); 2]; 8];
    let mut out_masks = [[0u64; 1]; 8];
    let (next, ok) = maph::search::orbits::row_step_wide::<2, 4, 8, 8, 1>(
        &rays,
        &masks,
        4,
        &row,
        0,
        &mut out_rays,
        &mut out_masks,
    );
    assert!(ok);
    assert_eq!(next, 3, "positive x plus the two zero y rays");
    assert_eq!(out_masks[1][0], 1u64, "the two y rays are tight on row 0");
    // bitset sign split over the 2-D rays: +x bit0, -x bit1, +y bit2 -> zero on row (1,0)
    let mut pos = [0u64; 1];
    let mut neg = [0u64; 1];
    let mut zero = [0u64; 1];
    maph::search::block::row_split::<2, 8>(&rays, 4, &row, &mut pos, &mut neg, &mut zero);
    assert_eq!((pos[0], neg[0], zero[0]), (0b0001, 0b0010, 0b1100));
}

#[test]
fn wide_row_step_matches_sweep_state_in_2d() {
    use maph::Frac;
    use maph::search::facets::sweep_state;
    use maph::search::wide::Wide;
    type W8 = Wide<8>;
    let f = |x: i128| Frac::new(x, 1);
    let rows = vec![
        vec![f(1), f(0), f(0)],
        vec![f(0), f(1), f(0)],
        vec![f(0), f(0), f(1)],
        vec![f(1), f(-1), f(0)],
        vec![f(0), f(1), f(-1)],
    ];
    let (want_rays, _wm, _done, _ex) = sweep_state(&rows, usize::MAX, 100);
    let mut want: Vec<Vec<i128>> = want_rays.iter().map(|r| r.clone()).collect();
    want.sort();
    let init_rays = [
        [W8::from_i128(1), W8::from_i128(0), W8::from_i128(0)],
        [W8::from_i128(0), W8::from_i128(1), W8::from_i128(0)],
        [W8::from_i128(0), W8::from_i128(0), W8::from_i128(1)],
    ];
    let init_masks = [[0b110u64], [0b101u64], [0b011u64]];
    let row3 = [W8::from_i128(1), W8::from_i128(-1), W8::from_i128(0)];
    let row4 = [W8::from_i128(0), W8::from_i128(1), W8::from_i128(-1)];
    let mut a_rays = [[W8::zero(); 3]; 16];
    let mut a_masks = [[0u64; 1]; 16];
    let (n1, ok1) = maph::search::orbits::row_step_wide::<3, 3, 16, 8, 1>(
        &init_rays,
        &init_masks,
        3,
        &row3,
        3,
        &mut a_rays,
        &mut a_masks,
    );
    assert!(ok1);
    let mut b_rays = [[W8::zero(); 3]; 16];
    let mut b_masks = [[0u64; 1]; 16];
    let (n2, ok2) = maph::search::orbits::row_step_wide::<3, 16, 16, 8, 1>(
        &a_rays,
        &a_masks,
        n1,
        &row4,
        4,
        &mut b_rays,
        &mut b_masks,
    );
    assert!(ok2);
    let mut got: Vec<Vec<i128>> = Vec::new();
    for i in 0..n2 {
        let mut v = Vec::new();
        for c in 0..3 {
            let x = if b_rays[i][c].neg {
                -(b_rays[i][c].mag[0] as i128)
            } else {
                b_rays[i][c].mag[0] as i128
            };
            v.push(x);
        }
        got.push(v);
    }
    got.sort();
    assert_eq!(got, want);
}

#[test]
#[ignore = "runs the fixed-size Wide row step over all 96 cone rows"]
fn the_96_cone_wide_sweep_matches_sweep_state() {
    use maph::Frac;
    use maph::search::facets::{affine_coordinates, behaviours, integer_ray, sweep_state};
    use maph::search::wide::Wide;
    type W2 = Wide<2>;
    const D: usize = 39;
    const CAP: usize = 600;
    let mask = vec![0u64; 4];
    let _ = mask;
    // Load the 240-tight positivity mask from the checkpoint
    let text = std::fs::read_to_string("/tmp/ckpt2424").expect("checkpoint");
    let masks_ck: Vec<Vec<u64>> = text
        .lines()
        .filter(|l| l.split_whitespace().count() == 4)
        .map(|l| {
            l.split_whitespace()
                .map(|w| u64::from_str_radix(w, 16).unwrap())
                .collect()
        })
        .collect();
    let mask = masks_ck
        .iter()
        .find(|m| m.iter().map(|w| w.count_ones()).sum::<u32>() == 240)
        .expect("the 240-tight class")
        .clone();
    let tight: Vec<usize> = (0..256)
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, &mask);
    let orbit96: std::collections::HashSet<usize> = orbits
        .iter()
        .find(|o| o.len() == 96)
        .expect("a 96-row orbit")
        .iter()
        .copied()
        .collect();
    let vertices = behaviours(2, 4, 2, 4);
    let subset_positions: Vec<usize> = (0..tight.len())
        .filter(|p| orbit96.contains(&tight[*p]))
        .collect();
    let points: Vec<Vec<i128>> = subset_positions
        .iter()
        .map(|p| vertices[tight[*p]].clone())
        .collect();
    let (coordinates, _) = affine_coordinates(&points);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    assert_eq!(rows.len(), 96);
    assert_eq!(rows[0].len(), D);
    let int_rows: Vec<[W2; D]> = rows
        .iter()
        .map(|r| {
            let ir = integer_ray(r);
            let mut w = [W2::from_i128(0); D];
            for c in 0..D {
                w[c] = W2::from_i128(ir[c]);
            }
            w
        })
        .collect();
    // sweep_state's full result and the initial basis state
    let (want_rays, _wm, _, _) = sweep_state(&rows, usize::MAX, 1_000_000);
    let (init_rays, init_masks, _done, _) = sweep_state(&rows, D, 1_000_000);
    let mut a_rays = [[W2::zero(); D]; CAP];
    let mut a_masks = [[0u64; 4]; CAP];
    let cur = init_rays.len();
    for (i, ray) in init_rays.iter().enumerate() {
        for c in 0..D {
            a_rays[i][c] = W2::from_i128(ray[c]);
        }
        for w in 0..4 {
            a_masks[i][w] = init_masks[i][w];
        }
    }
    let mut b_rays = [[W2::zero(); D]; CAP];
    let mut b_masks = [[0u64; 4]; CAP];
    let (cur, complete) = maph::search::orbits::sweep_wide::<D, CAP, 2, 4>(
        &mut a_rays,
        &mut a_masks,
        cur,
        &int_rows,
        0,
        &mut b_rays,
        &mut b_masks,
    );
    let peak = cur;
    println!("wide 96-cone sweep: final {cur} rays, peak {peak}, complete {complete}");
    assert!(complete, "arena overflowed");
    let mut got: Vec<Vec<i128>> = Vec::new();
    for i in 0..cur {
        let mut v = vec![0i128; D];
        for c in 0..D {
            let mag = (a_rays[i][c].mag[0] as i128) | ((a_rays[i][c].mag[1] as i128) << 64);
            v[c] = if a_rays[i][c].neg { -mag } else { mag };
        }
        got.push(v);
    }
    got.sort();
    let mut want: Vec<Vec<i128>> = want_rays.clone();
    want.sort();
    assert_eq!(got, want);
    // The same 96-row sweep through the 32k block slices (heap buffers, 32768 slots, bitset row split)
    {
        const BCAP: usize = 32768;
        let mut rays_v = vec![[W2::zero(); D]; BCAP];
        let mut masks_v = vec![[0u64; 4]; BCAP];
        for (i, ray) in init_rays.iter().enumerate() {
            for c in 0..D {
                rays_v[i][c] = W2::from_i128(ray[c]);
            }
            for w in 0..4 {
                masks_v[i][w] = init_masks[i][w];
            }
        }
        let mut wr_v = vec![[W2::zero(); D]; BCAP];
        let mut wm_v = vec![[0u64; 4]; BCAP];
        let mut posb = vec![0u64; BCAP / 64];
        let mut negb = vec![0u64; BCAP / 64];
        let mut zerob = vec![0u64; BCAP / 64];
        let mut cand = vec![0u64; BCAP / 64];
        let t1 = std::time::Instant::now();
        let (bc, bok) = maph::search::block::sweep_block_slices::<D, 2, 4>(
            &mut rays_v,
            &mut masks_v,
            init_rays.len(),
            &int_rows,
            0,
            &mut wr_v,
            &mut wm_v,
            &mut posb,
            &mut negb,
            &mut zerob,
            &mut cand,
        );
        println!(
            "block 32768 sweep: {bc} rays, complete {bok}, {:.2}s",
            t1.elapsed().as_secs_f64()
        );
        assert!(bok);
        assert_eq!(bc, 244);
        // Same 96-cone sweep with the fixed-size open-addressed dedupe table.
        let mut rays_t = vec![[W2::zero(); D]; BCAP];
        let mut masks_t = vec![[0u64; 4]; BCAP];
        for (i, ray) in init_rays.iter().enumerate() {
            for c in 0..D {
                rays_t[i][c] = W2::from_i128(ray[c]);
            }
            for w in 0..4 {
                masks_t[i][w] = init_masks[i][w];
            }
        }
        let mut wr_t = vec![[W2::zero(); D]; BCAP];
        let mut wm_t = vec![[0u64; 4]; BCAP];
        let mut table = vec![u32::MAX; maph::search::block::BLOCK_TABLE];
        let mut posb_t = vec![0u64; BCAP / 64];
        let mut negb_t = vec![0u64; BCAP / 64];
        let mut zerob_t = vec![0u64; BCAP / 64];
        let mut cand_t = vec![0u64; BCAP / 64];
        let t2 = std::time::Instant::now();
        let (bc_t, bok_t) = maph::search::block::sweep_block_slices_table::<D, 2, 4>(
            &mut rays_t,
            &mut masks_t,
            init_rays.len(),
            &int_rows,
            0,
            &mut wr_t,
            &mut wm_t,
            &mut posb_t,
            &mut negb_t,
            &mut zerob_t,
            &mut cand_t,
            &mut table,
        );
        println!(
            "block table sweep: {bc_t} rays, complete {bok_t}, {:.2}s",
            t2.elapsed().as_secs_f64()
        );
        assert!(bok_t);
        assert_eq!(bc_t, bc);
        for i in 0..bc {
            assert_eq!(rays_t[i], rays_v[i], "ray {i} differs with table dedupe");
            assert_eq!(masks_t[i], masks_v[i], "mask {i} differs with table dedupe");
        }
        // Same sweep with the posting-indexed adjacency scan.
        let mut rays_p = vec![[W2::zero(); D]; BCAP];
        let mut masks_p = vec![[0u64; 4]; BCAP];
        for (i, ray) in init_rays.iter().enumerate() {
            for c in 0..D {
                rays_p[i][c] = W2::from_i128(ray[c]);
            }
            for w in 0..4 {
                masks_p[i][w] = init_masks[i][w];
            }
        }
        let mut wr_p = vec![[W2::zero(); D]; BCAP];
        let mut wm_p = vec![[0u64; 4]; BCAP];
        let mut table_p = vec![u32::MAX; maph::search::block::BLOCK_TABLE];
        let mut postings = vec![0u64; 256 * maph::search::block::BLOCK_WORDS];
        let mut post_counts = vec![0u32; 256];
        let mut posb_p = vec![0u64; BCAP / 64];
        let mut negb_p = vec![0u64; BCAP / 64];
        let mut zerob_p = vec![0u64; BCAP / 64];
        let mut cand_p = vec![0u64; BCAP / 64];
        let t3 = std::time::Instant::now();
        let (bc_p, bok_p) = maph::search::block::sweep_block_slices_indexed::<D, 2, 4>(
            &mut rays_p,
            &mut masks_p,
            init_rays.len(),
            &int_rows,
            0,
            &mut wr_p,
            &mut wm_p,
            &mut posb_p,
            &mut negb_p,
            &mut zerob_p,
            &mut cand_p,
            &mut table_p,
            &mut postings,
            &mut post_counts,
        );
        println!(
            "block posted sweep: {bc_p} rays, complete {bok_p}, {:.2}s",
            t3.elapsed().as_secs_f64()
        );
        assert!(bok_p);
        assert_eq!(bc_p, bc);
        for i in 0..bc {
            assert_eq!(rays_p[i], rays_v[i], "ray {i} differs with posted scan");
            assert_eq!(masks_p[i], masks_v[i], "mask {i} differs with posted scan");
        }
    }
    // Orbit-reduce the fixed-size sweep's final 244 rays under K (generator matrices in Wide)
    let gens_full = maph::search::pivot::stabiliser_generators_of(2, 4, 2, 4, &mask)
        .expect("stabiliser generators");
    let mut pos = std::collections::HashMap::new();
    for (i, &p) in subset_positions.iter().enumerate() {
        pos.insert(tight[p], i);
    }
    let gens: Vec<Vec<usize>> = gens_full
        .iter()
        .map(|g| {
            subset_positions
                .iter()
                .map(|p| pos[&g[tight[*p]]])
                .collect()
        })
        .collect();
    const G: usize = 11;
    assert_eq!(gens.len(), G);
    let mut mats = [[[W2::zero(); D]; D]; G];
    for (gi, g) in gens.iter().enumerate() {
        let m = maph::search::pivot::ray_action(&rows, g);
        let mut lcm = W2::from_u128(1);
        for row in m.iter() {
            for f in row.iter() {
                let d = W2::from_i128(f.denominator());
                if !d.is_zero() {
                    let gg = lcm.gcd(d);
                    lcm = lcm.div_exact(gg).mul(d);
                }
            }
        }
        for r in 0..D {
            for c in 0..D {
                let num = W2::from_i128(m[r][c].numerator());
                let den = W2::from_i128(m[r][c].denominator());
                mats[gi][r][c] = num.mul(lcm.div_exact(den));
            }
        }
    }
    let table = maph::search::orbits::orbit_reduce_wide::<D, CAP, G, 2>(cur, &a_rays, &mats);
    let mut sizes: Vec<u32> = table.size_of[..table.rep_count].to_vec();
    sizes.sort_unstable();
    println!(
        "96-cone fixed-size sweep orbits: {} reps, sizes {:?}, complete {}",
        table.rep_count, sizes, table.complete
    );
    assert!(table.complete);
    assert_eq!(table.rep_count, 9);
    assert_eq!(sizes, vec![8, 16, 16, 16, 24, 32, 36, 48, 48]);
}

#[test]
#[ignore = "runs the GPU block sweep on a 48-D synthetic cone; needs /tmp/block_* sources and /tmp/block_sweep"]
fn the_block_metal_sweep_matches_sweep_state_in_48d() {
    use maph::Frac;
    use maph::search::facets::sweep_state;
    let mut rows: Vec<Vec<Frac>> = Vec::new();
    for i in 0..48 {
        let mut r = vec![Frac::zero(); 48];
        r[i] = Frac::one();
        rows.push(r);
    }
    for i in 0..8 {
        let mut r = vec![Frac::zero(); 48];
        r[i] = Frac::new(-1, 1);
        r[i + 1] = Frac::one();
        rows.push(r);
    }
    let int_rows: Vec<Vec<i128>> = rows
        .iter()
        .map(|r| maph::search::facets::integer_ray(r))
        .collect();
    let (want_rays, _wm, _, _) = sweep_state(&rows, usize::MAX, 1_000_000);
    let (init_rays, init_masks, _done, _) = sweep_state(&rows, 48, 1_000_000);
    let mut inp = String::new();
    inp += &format!("48 {} {}\n", init_rays.len(), int_rows.len());
    for row in &int_rows {
        inp += &(row
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" ")
            + "\n");
    }
    for (i, ray) in init_rays.iter().enumerate() {
        inp += &(ray
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" ")
            + " ");
        inp += &(init_masks[i]
            .iter()
            .map(|w| format!("{w:x}"))
            .collect::<Vec<_>>()
            .join(" ")
            + "\n");
    }
    std::fs::write("/tmp/block48.in", inp).unwrap();
    let status = std::process::Command::new("/tmp/block_sweep")
        .args(["/tmp/block48.in", "/tmp/block48.out"])
        .status()
        .expect("run block_sweep");
    assert!(status.success(), "block_sweep failed");
    let out = std::fs::read_to_string("/tmp/block48.out").unwrap();
    let mut lines = out.lines();
    let n: usize = lines.next().unwrap().parse().unwrap();
    let mut got: Vec<Vec<i128>> = Vec::new();
    for line in lines.take(n) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let v: Vec<i128> = parts[..48].iter().map(|x| x.parse().unwrap()).collect();
        got.push(v);
    }
    let mut want = want_rays.clone();
    got.sort();
    want.sort();
    println!("got {} want {}", got.len(), want.len());
    if got != want {
        for w in &want {
            if !got.contains(w) {
                println!("missing: {w:?}");
            }
        }
        for g in &got {
            if !want.contains(g) {
                println!("extra: {g:?}");
            }
        }
    }
    assert_eq!(got, want);
}

#[test]
#[ignore = "runs the GPU block sweep on the 96-cone; needs /tmp/block_*_{39,48}.metal and /tmp/block_sweep"]
fn the_96_cone_block_metal_sweep_matches() {
    use maph::Frac;
    use maph::search::facets::{affine_coordinates, behaviours, sweep_state};
    let text = std::fs::read_to_string("/tmp/ckpt2424").expect("checkpoint");
    let masks_ck: Vec<Vec<u64>> = text
        .lines()
        .filter(|l| l.split_whitespace().count() == 4)
        .map(|l| {
            l.split_whitespace()
                .map(|w| u64::from_str_radix(w, 16).unwrap())
                .collect()
        })
        .collect();
    let mask = masks_ck
        .iter()
        .find(|m| m.iter().map(|w| w.count_ones()).sum::<u32>() == 240)
        .expect("the 240-tight class")
        .clone();
    let tight: Vec<usize> = (0..256)
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, &mask);
    let orbit96: std::collections::HashSet<usize> = orbits
        .iter()
        .find(|o| o.len() == 96)
        .expect("a 96-row orbit")
        .iter()
        .copied()
        .collect();
    let vertices = behaviours(2, 4, 2, 4);
    let subset_positions: Vec<usize> = (0..tight.len())
        .filter(|p| orbit96.contains(&tight[*p]))
        .collect();
    let points: Vec<Vec<i128>> = subset_positions
        .iter()
        .map(|p| vertices[tight[*p]].clone())
        .collect();
    let (coordinates, _) = affine_coordinates(&points);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let int_rows: Vec<Vec<i128>> = rows
        .iter()
        .map(|r| maph::search::facets::integer_ray(r))
        .collect();
    let dim = rows[0].len();
    let (want_rays, _wm, _, _) = sweep_state(&rows, usize::MAX, 1_000_000);
    let (init_rays, init_masks, _done, _) = sweep_state(&rows, dim, 1_000_000);
    let mut inp = format!("{dim} {} {}\n", init_rays.len(), int_rows.len());
    for row in &int_rows {
        inp += &(row
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" ")
            + "\n");
    }
    for (i, ray) in init_rays.iter().enumerate() {
        inp += &(ray
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" ")
            + " ");
        inp += &(init_masks[i]
            .iter()
            .map(|w| format!("{w:x}"))
            .collect::<Vec<_>>()
            .join(" ")
            + "\n");
    }
    std::fs::write("/tmp/block96.in", inp).unwrap();
    let status = std::process::Command::new("/tmp/block_sweep")
        .args(["/tmp/block96.in", "/tmp/block96.out"])
        .status()
        .expect("run block_sweep");
    assert!(status.success(), "block_sweep failed");
    let out = std::fs::read_to_string("/tmp/block96.out").unwrap();
    let mut lines = out.lines();
    let n: usize = lines.next().unwrap().parse().unwrap();
    let mut got: Vec<Vec<i128>> = Vec::new();
    for line in lines.take(n) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        got.push(parts[..dim].iter().map(|x| x.parse().unwrap()).collect());
    }
    let mut want = want_rays.clone();
    got.sort();
    want.sort();
    println!("dim {dim}: got {} want {}", got.len(), want.len());
    if got != want {
        println!(
            "missing first: {:?}",
            want.iter().find(|w| !got.contains(w))
        );
        println!("extra first: {:?}", got.iter().find(|g| !want.contains(g)));
    }
    assert_eq!(got, want);
}

#[test]
#[ignore = "reads /tmp/gens96.txt and /tmp/cone96.bin; writes /tmp/sylow2_orbit*.bmp"]
fn render_96_masks_on_sylow2_orbits() {
    use maph::search::group;
    let raw = std::fs::read_to_string("/tmp/gens96.txt").expect("gens96 dump");
    let mut lines = raw.lines();
    let n: usize = lines.next().unwrap().parse().unwrap();
    let gens: Vec<Vec<usize>> = lines
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    let bytes = std::fs::read("/tmp/cone96.bin").expect("cone96 dump");
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut off = 8 + 4 * norbit;
    let k_orbit: Vec<u8> = bytes[off..off + count].to_vec();
    off += count;
    let mut masks = Vec::new();
    for i in 0..count {
        let mut words = [0u64; 8];
        for w in 0..8 {
            let p = off + i * 64 + w * 8;
            words[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        masks.push(words);
    }
    let sylow2 = group::sylow_p_subgroup(&gens, n, 2);
    let orbits = group::orbits_of_group(&sylow2, n);
    let palette: [(u8, u8, u8); 12] = [
        (255, 90, 90),
        (255, 180, 60),
        (255, 240, 80),
        (140, 255, 90),
        (80, 240, 160),
        (70, 220, 240),
        (90, 160, 255),
        (150, 110, 255),
        (230, 110, 255),
        (255, 110, 190),
        (200, 200, 200),
        (160, 255, 220),
    ];
    for orbit in &orbits {
        let rows = orbit.len() / 8;
        let cols = 8usize;
        let cell = 6usize;
        let gap = 3usize;
        let tile_w = cols * cell;
        let tile_h = rows * cell;
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by_key(|&i| {
            let mut pop = 0u32;
            for li in 0..orbit.len() {
                let r = orbit[li];
                pop += ((masks[i][r / 64] >> (r % 64)) & 1) as u32;
            }
            (k_orbit[i], pop, masks[i])
        });
        let grid_cols = 16usize;
        let grid_rows = (count + grid_cols - 1) / grid_cols;
        let sw = tile_w + gap;
        let sh = tile_h + gap;
        let width = grid_cols * sw + gap;
        let height = grid_rows * sh + gap;
        let mut rgb = vec![0u8; width * height * 3];
        for (yy, xx) in rgb.chunks_exact_mut(3).enumerate() {
            let _ = yy;
            xx[0] = 8;
            xx[1] = 8;
            xx[2] = 12;
        }
        for (t, &i) in order.iter().enumerate() {
            let ox = (t % grid_cols) * sw + gap;
            let oy = (t / grid_cols) * sh + gap;
            let color = palette[(k_orbit[i] as usize) % palette.len()];
            for li in 0..orbit.len() {
                let r = orbit[li];
                let bit = (masks[i][r / 64] >> (r % 64)) & 1 == 1;
                let c = if bit { color } else { (22, 24, 34) };
                let bx = ox + (li % cols) * cell;
                let by = oy + (li / cols) * cell;
                for dy in 0..cell {
                    for dx in 0..cell {
                        let ix = (by + dy) * width + (bx + dx);
                        rgb[ix * 3] = c.0;
                        rgb[ix * 3 + 1] = c.1;
                        rgb[ix * 3 + 2] = c.2;
                    }
                }
            }
        }
        let path = format!("/tmp/sylow2_orbit{}.bmp", orbit.len());
        group::write_bmp(&path, width, height, &rgb).unwrap();
        println!(
            "wrote {path} ({width}x{height}) for orbit rows {}",
            orbit.len()
        );
    }
}

#[test]
#[ignore = "reads /tmp/gens96.txt and /tmp/cone96.bin; prints a tile from the orbit-64 sheet"]
fn print_sylow2_orbit64_tile() {
    use maph::search::group;
    let raw = std::fs::read_to_string("/tmp/gens96.txt").expect("gens96 dump");
    let mut lines = raw.lines();
    let n: usize = lines.next().unwrap().parse().unwrap();
    let gens: Vec<Vec<usize>> = lines
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    let bytes = std::fs::read("/tmp/cone96.bin").expect("cone96 dump");
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut off = 8 + 4 * norbit;
    let k_orbit: Vec<u8> = bytes[off..off + count].to_vec();
    off += count;
    let mut masks = Vec::new();
    for i in 0..count {
        let mut words = [0u64; 8];
        for w in 0..8 {
            let p = off + i * 64 + w * 8;
            words[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        masks.push(words);
    }
    let sylow2 = group::sylow_p_subgroup(&gens, n, 2);
    let orbits = group::orbits_of_group(&sylow2, n);
    let orbit64 = orbits.iter().find(|o| o.len() == 64).unwrap();
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&i| {
        let mut pop = 0u32;
        for &r in orbit64 {
            pop += ((masks[i][r / 64] >> (r % 64)) & 1) as u32;
        }
        (k_orbit[i], pop, masks[i])
    });
    let t = 4 * 16 + 8;
    let i = order[t];
    println!("tile {} mask {} K-orbit {}", t, i, k_orbit[i]);
    for y in 0..8 {
        let mut row = String::new();
        for x in 0..8 {
            let r = orbit64[y * 8 + x];
            let bit = (masks[i][r / 64] >> (r % 64)) & 1 == 1;
            row.push(if bit { '#' } else { '.' });
        }
        println!("{row}");
    }
}

#[test]
#[ignore = "reads /tmp/gens96.txt and /tmp/cone96.bin; writes /tmp/sylow3_coordinate_sheet.bmp"]
fn render_96_masks_in_p3_coordinates() {
    use maph::search::group;
    let raw = std::fs::read_to_string("/tmp/gens96.txt").expect("gens96 dump");
    let mut lines = raw.lines();
    let n: usize = lines.next().unwrap().parse().unwrap();
    let gens: Vec<Vec<usize>> = lines
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    let bytes = std::fs::read("/tmp/cone96.bin").expect("cone96 dump");
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut off = 8 + 4 * norbit;
    let k_orbit: Vec<u8> = bytes[off..off + count].to_vec();
    off += count;
    let mut masks = Vec::new();
    for i in 0..count {
        let mut words = [0u64; 8];
        for w in 0..8 {
            let p = off + i * 64 + w * 8;
            words[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        masks.push(words);
    }
    let sylow3 = group::sylow_p_subgroup(&gens, n, 3);
    let orbits = group::orbits_of_group(&sylow3, n);
    let mut row_order: Vec<usize> = Vec::new();
    let mut coord_lines = String::new();
    for (oi, orbit) in orbits.iter().enumerate() {
        let (action, index) = group::action_on_orbit(&sylow3, orbit);
        let rank = {
            let mut r = 0usize;
            let mut v = orbit.len();
            while v > 1 {
                v /= 3;
                r += 1;
            }
            r
        };
        println!(
            "p3 orbit {oi}: len {} action {} abelian {} rank {}",
            orbit.len(),
            action.len(),
            group::is_abelian(&action),
            rank
        );
        match group::regular_fp_coordinates(&action, orbit.len(), 3, rank) {
            Some((_basis, labels)) => {
                let mut local: Vec<(usize, usize)> =
                    index.iter().map(|(&row, &i)| (labels[&i], row)).collect();
                local.sort_unstable();
                for (label, row) in local {
                    coord_lines += &format!("{row} orbit{oi} label{label}\n");
                    row_order.push(row);
                }
            }
            None => {
                println!("  no F3 coordinates");
                let mut sorted = orbit.clone();
                sorted.sort_unstable();
                row_order.extend(sorted);
            }
        }
    }
    assert_eq!(row_order.len(), n);
    std::fs::write("/tmp/p3_row_coords.txt", coord_lines).unwrap();
    let palette: [(u8, u8, u8); 12] = [
        (255, 90, 90),
        (255, 180, 60),
        (255, 240, 80),
        (140, 255, 90),
        (80, 240, 160),
        (70, 220, 240),
        (90, 160, 255),
        (150, 110, 255),
        (230, 110, 255),
        (255, 110, 190),
        (200, 200, 200),
        (160, 255, 220),
    ];
    let cols = 12usize;
    let rows = 8usize;
    let cell = 6usize;
    let gap = 3usize;
    let tile_w = cols * cell;
    let tile_h = rows * cell;
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&i| {
        let mut pop = 0u32;
        for &r in &row_order {
            pop += ((masks[i][r / 64] >> (r % 64)) & 1) as u32;
        }
        (k_orbit[i], pop, masks[i])
    });
    let grid_cols = 16usize;
    let grid_rows = (count + grid_cols - 1) / grid_cols;
    let sw = tile_w + gap;
    let sh = tile_h + gap;
    let width = grid_cols * sw + gap;
    let height = grid_rows * sh + gap;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_exact_mut(3) {
        px[0] = 8;
        px[1] = 8;
        px[2] = 12;
    }
    for (t, &i) in order.iter().enumerate() {
        let ox = (t % grid_cols) * sw + gap;
        let oy = (t / grid_cols) * sh + gap;
        let color = palette[(k_orbit[i] as usize) % palette.len()];
        for (li, &r) in row_order.iter().enumerate() {
            let bit = (masks[i][r / 64] >> (r % 64)) & 1 == 1;
            let c = if bit { color } else { (22, 24, 34) };
            let bx = ox + (li % cols) * cell;
            let by = oy + (li / cols) * cell;
            for dy in 0..cell {
                for dx in 0..cell {
                    let ix = (by + dy) * width + (bx + dx);
                    rgb[ix * 3] = c.0;
                    rgb[ix * 3 + 1] = c.1;
                    rgb[ix * 3 + 2] = c.2;
                }
            }
        }
    }
    group::write_bmp("/tmp/sylow3_coordinate_sheet.bmp", width, height, &rgb).unwrap();
    println!("wrote /tmp/sylow3_coordinate_sheet.bmp ({width}x{height})");
}

#[test]
#[ignore = "reads /tmp/p3_row_coords.txt and /tmp/cone96.bin; writes /tmp/p3_orbit0_sheet.bmp"]
fn render_p3_orbit27_tic_tac_toe_sheet() {
    use maph::search::group;
    let coords = std::fs::read_to_string("/tmp/p3_row_coords.txt").expect("p3 coords");
    let rows27: Vec<usize> = coords
        .lines()
        .filter(|l| l.contains("orbit0"))
        .map(|l| l.split_whitespace().next().unwrap().parse().unwrap())
        .collect();
    assert_eq!(rows27.len(), 27);
    let bytes = std::fs::read("/tmp/cone96.bin").expect("cone96 dump");
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut off = 8 + 4 * norbit;
    let k_orbit: Vec<u8> = bytes[off..off + count].to_vec();
    off += count;
    let mut masks = Vec::new();
    for i in 0..count {
        let mut words = [0u64; 8];
        for w in 0..8 {
            let p = off + i * 64 + w * 8;
            words[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        masks.push(words);
    }
    let palette: [(u8, u8, u8); 12] = [
        (255, 90, 90),
        (255, 180, 60),
        (255, 240, 80),
        (140, 255, 90),
        (80, 240, 160),
        (70, 220, 240),
        (90, 160, 255),
        (150, 110, 255),
        (230, 110, 255),
        (255, 110, 190),
        (200, 200, 200),
        (160, 255, 220),
    ];
    let cols = 9usize;
    let rows = 3usize;
    let cell = 7usize;
    let gap = 3usize;
    let tile_w = cols * cell;
    let tile_h = rows * cell;
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&i| {
        let pop: u32 = rows27
            .iter()
            .map(|r| ((masks[i][r / 64] >> (r % 64)) & 1) as u32)
            .sum();
        (k_orbit[i], pop, masks[i])
    });
    let grid_cols = 16usize;
    let grid_rows = (count + grid_cols - 1) / grid_cols;
    let sw = tile_w + gap;
    let sh = tile_h + gap;
    let width = grid_cols * sw + gap;
    let height = grid_rows * sh + gap;
    let mut rgb = vec![0u8; width * height * 3];
    for px in rgb.chunks_exact_mut(3) {
        px[0] = 8;
        px[1] = 8;
        px[2] = 12;
    }
    for (t, &i) in order.iter().enumerate() {
        let ox = (t % grid_cols) * sw + gap;
        let oy = (t / grid_cols) * sh + gap;
        let color = palette[(k_orbit[i] as usize) % palette.len()];
        for (li, &r) in rows27.iter().enumerate() {
            let bit = (masks[i][r / 64] >> (r % 64)) & 1 == 1;
            let c = if bit { color } else { (22, 24, 34) };
            let bx = ox + (li % cols) * cell;
            let by = oy + (li / cols) * cell;
            for dy in 0..cell {
                for dx in 0..cell {
                    let ix = (by + dy) * width + (bx + dx);
                    rgb[ix * 3] = c.0;
                    rgb[ix * 3 + 1] = c.1;
                    rgb[ix * 3 + 2] = c.2;
                }
            }
        }
    }
    group::write_bmp("/tmp/p3_orbit0_sheet.bmp", width, height, &rgb).unwrap();
    println!("wrote /tmp/p3_orbit0_sheet.bmp ({width}x{height})");
}

/// The Collatz step on a label modulo an odd `m = 3^k`: divide even labels by two, send odd
/// labels through `(3x + 1) / 2`, reduce modulo `m`. `2` is invertible modulo `m`, so this is a
/// well-defined map on the ternary coordinate.
fn collatz_ternary_step(x: usize, m: usize) -> usize {
    if x % 2 == 0 {
        (x / 2) % m
    } else {
        ((3 * x + 1) / 2) % m
    }
}

#[test]
#[ignore = "reads /tmp/p3_row_coords.txt and /tmp/cone96.bin; tests Collatz on ternary coordinates"]
fn collatz_on_ternary_coordinates() {
    // Parse the p3 coordinate map row -> (orbit, label).
    let coords = std::fs::read_to_string("/tmp/p3_row_coords.txt").expect("p3 coords");
    let mut by_orbit: std::collections::BTreeMap<usize, Vec<(usize, usize)>> =
        std::collections::BTreeMap::new();
    for line in coords.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let row: usize = parts[0].parse().unwrap();
        let oi: usize = parts[1].trim_start_matches("orbit").parse().unwrap();
        let label: usize = parts[2].trim_start_matches("label").parse().unwrap();
        by_orbit.entry(oi).or_default().push((label, row));
    }
    for (_, rows) in by_orbit.iter_mut() {
        rows.sort_unstable();
    }
    println!(
        "p3 orbits: {:?}",
        by_orbit.values().map(|v| v.len()).collect::<Vec<_>>()
    );
    let bytes = std::fs::read("/tmp/cone96.bin").expect("cone96 dump");
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut off = 8 + 4 * norbit;
    let k_orbit: Vec<u8> = bytes[off..off + count].to_vec();
    off += count;
    let mut masks = Vec::new();
    for i in 0..count {
        let mut words = [0u64; 8];
        for w in 0..8 {
            let p = off + i * 64 + w * 8;
            words[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        masks.push(words);
    }
    // Cycle structure of the Collatz step on each ternary orbit size.
    for (&oi, rows) in &by_orbit {
        let m = rows.len();
        let mut seen = vec![false; m];
        let mut cycles = Vec::new();
        for start in 0..m {
            if seen[start] {
                continue;
            }
            let mut x = start;
            let mut len = 0usize;
            while !seen[x] {
                seen[x] = true;
                x = collatz_ternary_step(x, m);
                len += 1;
            }
            cycles.push(len);
        }
        cycles.sort_unstable();
        println!("orbit {oi} (m={m}) collatz cycles: {cycles:?}");
    }
    // Correlation between a mask bit and the bit after one / two / three Collatz steps.
    for (&oi, rows) in &by_orbit {
        let m = rows.len();
        let mut agree = [0f64; 4];
        let mut base = 0f64;
        let mut nbits = 0usize;
        for mask in &masks {
            let bits: Vec<u8> = rows
                .iter()
                .map(|&(_, row)| ((mask[row / 64] >> (row % 64)) & 1) as u8)
                .collect();
            let pop: usize = bits.iter().map(|&b| b as usize).sum();
            let p1 = pop as f64 / m as f64;
            base += p1 * p1 + (1.0 - p1) * (1.0 - p1);
            for k in 0..4 {
                for x in 0..m {
                    let mut y = x;
                    for _ in 0..k {
                        y = collatz_ternary_step(y, m);
                    }
                    if bits[x] == bits[y] {
                        agree[k] += 1.0;
                    }
                }
            }
            nbits += m;
        }
        let scale = (masks.len() * m) as f64;
        println!(
            "orbit {oi} (m={m}): collatz agreement k=0..3 = [{:.3}, {:.3}, {:.3}, {:.3}], random baseline {:.3}",
            agree[0] / scale,
            agree[1] / scale,
            agree[2] / scale,
            agree[3] / scale,
            base / masks.len() as f64
        );
    }
    let _ = k_orbit;
}

#[test]
#[ignore = "reads /tmp/p3_row_coords.txt and /tmp/cone96.bin; prints orbit-7/8 tiles"]
fn inspect_purple_band_masks() {
    let coords = std::fs::read_to_string("/tmp/p3_row_coords.txt").expect("p3 coords");
    let rows27: Vec<(usize, usize)> = coords
        .lines()
        .filter(|l| l.contains("orbit0"))
        .map(|l| {
            let p: Vec<&str> = l.split_whitespace().collect();
            (
                p[2].trim_start_matches("label").parse().unwrap(),
                p[0].parse().unwrap(),
            )
        })
        .collect();
    let bytes = std::fs::read("/tmp/cone96.bin").expect("cone96 dump");
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut off = 8 + 4 * norbit;
    let k_orbit: Vec<u8> = bytes[off..off + count].to_vec();
    off += count;
    let mut masks = Vec::new();
    for i in 0..count {
        let mut words = [0u64; 8];
        for w in 0..8 {
            let p = off + i * 64 + w * 8;
            words[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        masks.push(words);
    }
    let mut shown = 0;
    for i in 0..count {
        if k_orbit[i] == 7 || k_orbit[i] == 8 {
            println!("mask {i} K-orbit {}", k_orbit[i]);
            for y in 0..3 {
                let mut s = String::new();
                for x in 0..9 {
                    let label = x + 9 * y;
                    let row = rows27.iter().find(|(l, _)| *l == label).unwrap().1;
                    let bit = (masks[i][row / 64] >> (row % 64)) & 1 == 1;
                    s.push(if bit { '#' } else { '.' });
                }
                println!("{s}");
            }
            shown += 1;
            if shown >= 12 {
                break;
            }
        }
    }
}

/// Enumerate all affine linear forms over F3^k: returns for each form and c the truth table
/// indexed by base-3 digit labels `0..3^k`.
fn f3_hyperplane_patterns(k: usize) -> Vec<(Vec<u8>, Vec<u8>)> {
    let m = 3usize.pow(k as u32);
    let digits: Vec<Vec<u8>> = (0..m)
        .map(|x| {
            let mut v = Vec::new();
            let mut y = x;
            for _ in 0..k {
                v.push((y % 3) as u8);
                y /= 3;
            }
            v
        })
        .collect();
    let mut out = Vec::new();
    let total_forms = 3usize.pow(k as u32);
    for a_code in 1..total_forms {
        let mut a = Vec::new();
        let mut y = a_code;
        for _ in 0..k {
            a.push((y % 3) as u8);
            y /= 3;
        }
        for c in 0..3u8 {
            let mut eq = vec![0u8; m];
            let mut neq = vec![0u8; m];
            for x in 0..m {
                let mut s = c;
                for i in 0..k {
                    s = (s + a[i] * digits[x][i]) % 3;
                }
                eq[x] = (s == 0) as u8;
                neq[x] = (s != 0) as u8;
            }
            out.push((eq, neq));
        }
    }
    out
}

#[test]
#[ignore = "builds charts for the vertex groups of other rungs to test the Pascal hypothesis"]
fn chart_strata_on_other_rungs() {
    use maph::search::chart;
    use maph::search::facets::vertex_generators;
    for (sa, oa, sb, ob) in [(2usize, 2usize, 2usize, 2usize), (2, 3, 2, 3)] {
        let gens = vertex_generators(sa, oa, sb, ob);
        let n = oa.pow(sa as u32) * ob.pow(sb as u32);
        let config = chart::ChartConfig::new(&gens, n);
        let c = config.build();
        println!(
            "scenario ({sa},{oa},{sb},{ob}) vertices {n} order {} primes {:?}",
            c.order, c.primes
        );
        for layer in &c.layers {
            let counts = chart::stratum_counts(layer);
            println!(
                "  p={} sylow={} orbits={:?} poly={} row={:?} fp={}",
                layer.prime,
                layer.sylow_order,
                layer.orbits.iter().map(|o| o.len()).collect::<Vec<_>>(),
                chart::stratum_polynomial(layer),
                chart::normalised_stratum_row(layer),
                layer.has_fp_coordinates
            );
            println!("    counts {:?}", counts);
            println!("    blocks {:?}", chart::stratum_blocks(layer));
        }
    }
}

#[test]
#[ignore = "reads /tmp/cone96.bin and /tmp/cone144.bin; writes /tmp/cone_orbits.bmp and /tmp/cone144_sample.bmp"]
fn render_cone_ray_mosaics() {
    use maph::search::group::write_bmp;
    fn load(path: &str) -> (usize, Vec<u32>, Vec<u8>, Vec<[u64; 8]>) {
        let bytes = std::fs::read(path).expect("cone dump");
        let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
        let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        let mut off = 8;
        let mut sizes = Vec::new();
        for _ in 0..norbit {
            sizes.push(u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap()));
            off += 4;
        }
        let ids: Vec<u8> = bytes[off..off + count].to_vec();
        off += count;
        let mut masks = Vec::new();
        for i in 0..count {
            let mut w = [0u64; 8];
            for j in 0..8 {
                let p = off + i * 64 + j * 8;
                w[j] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
            }
            masks.push(w);
        }
        (count, sizes, ids, masks)
    }
    fn draw_mask(
        canvas: &mut [u8],
        cw: usize,
        tile_x: usize,
        tile_y: usize,
        scale: usize,
        cols: usize,
        rows: usize,
        mask: &[u64; 8],
        color: [u8; 3],
    ) {
        for y in 0..rows {
            for x in 0..cols {
                let bit = x + y * cols;
                let on = (mask[bit / 64] >> (bit % 64)) & 1 == 1;
                let px = tile_x + x * scale;
                let py = tile_y + y * scale;
                for dy in 0..scale {
                    for dx in 0..scale {
                        let idx = ((py + dy) * cw + (px + dx)) * 3;
                        let c = if on { color } else { [22, 24, 30] };
                        canvas[idx] = c[0];
                        canvas[idx + 1] = c[1];
                        canvas[idx + 2] = c[2];
                    }
                }
            }
        }
    }
    let palette = [
        [90, 200, 255],
        [255, 170, 70],
        [150, 230, 120],
        [255, 110, 150],
        [180, 140, 255],
        [255, 225, 100],
        [100, 235, 210],
        [255, 130, 90],
        [160, 200, 120],
        [200, 160, 255],
        [255, 100, 220],
        [120, 180, 255],
        [240, 200, 120],
        [120, 240, 150],
        [255, 150, 200],
        [140, 220, 255],
        [230, 180, 110],
        [190, 150, 230],
        [160, 255, 130],
    ];
    // 96-cone: 9 orbit reps, 12x8 tile (96 row bits)
    let (_count96, sizes96, ids96, masks96) = load("/tmp/cone96.bin");
    let norbit = sizes96.len();
    let scale = 8usize;
    let cols = 8usize;
    let rows = 12usize;
    let grid_cols = 3usize;
    let grid_rows = (norbit + grid_cols - 1) / grid_cols;
    let gap = 2usize;
    let cw = (cols * scale + gap) * grid_cols + gap;
    let ch = (rows * scale + gap) * grid_rows + gap;
    let mut canvas = vec![0u8; cw * ch * 3];
    for o in 0..norbit {
        let idx = (0..ids96.len()).find(|&i| ids96[i] as usize == o).unwrap();
        let tx = gap + (o % grid_cols) * (cols * scale + gap);
        let ty = gap + (o / grid_cols) * (rows * scale + gap);
        draw_mask(
            &mut canvas,
            cw,
            tx,
            ty,
            scale,
            cols,
            rows,
            &masks96[idx],
            palette[o % palette.len()],
        );
    }
    write_bmp("/tmp/cone96_orbits.bmp", cw, ch, &canvas).unwrap();
    // 144-cone: 19 orbit reps, 12x12 tile (144 row bits), 5 columns
    let (count144, sizes144, ids144, masks144) = load("/tmp/cone144.bin");
    let norbit = sizes144.len();
    let cols = 12usize;
    let rows = 12usize;
    let grid_cols = 5usize;
    let grid_rows = (norbit + grid_cols - 1) / grid_cols;
    let cw = (cols * scale + gap) * grid_cols + gap;
    let ch = (rows * scale + gap) * grid_rows + gap;
    let mut canvas = vec![0u8; cw * ch * 3];
    for o in 0..norbit {
        let idx = (0..ids144.len())
            .find(|&i| ids144[i] as usize == o)
            .unwrap();
        let tx = gap + (o % grid_cols) * (cols * scale + gap);
        let ty = gap + (o / grid_cols) * (rows * scale + gap);
        draw_mask(
            &mut canvas,
            cw,
            tx,
            ty,
            scale,
            cols,
            rows,
            &masks144[idx],
            palette[o % palette.len()],
        );
    }
    write_bmp("/tmp/cone144_orbits.bmp", cw, ch, &canvas).unwrap();
    // 32 sampled 144-cone rays as an 8x4 contact sheet (12x12 each, 4x scale)
    let scale = 4usize;
    let grid_cols = 8usize;
    let grid_rows = 4usize;
    let cw = (cols * scale + gap) * grid_cols + gap;
    let ch = (rows * scale + gap) * grid_rows + gap;
    let mut canvas = vec![0u8; cw * ch * 3];
    for k in 0..32usize {
        let idx = (k * count144 / 32) % count144;
        let tx = gap + (k % grid_cols) * (cols * scale + gap);
        let ty = gap + (k / grid_cols) * (rows * scale + gap);
        let col = palette[ids144[idx] as usize % palette.len()];
        draw_mask(
            &mut canvas,
            cw,
            tx,
            ty,
            scale,
            cols,
            rows,
            &masks144[idx],
            col,
        );
    }
    write_bmp("/tmp/cone144_sample.bmp", cw, ch, &canvas).unwrap();
    println!(
        "wrote /tmp/cone96_orbits.bmp ({cw:?}) and /tmp/cone144_orbits.bmp and /tmp/cone144_sample.bmp"
    );
}

/// Canonical orbit representative + orbit size for the 96-cone's 9 K-orbits (fixed Wide<2> matrices
/// from `ray_action_matrix_wide` + `canonical_orbit_wide`).
#[test]
#[ignore = "reads /tmp/ckpt2424; runs the 96-cone sweep"]
fn canonical_orbit_reps_96_cone() {
    use maph::Frac;
    use maph::search::facets::{affine_coordinates, behaviours, sweep_state};
    use maph::search::orbits::{QuotientState, canonical_orbit_wide};
    use maph::search::wide::Wide;
    const D: usize = 39;
    const G: usize = 11;
    type W = Wide<2>;
    let (_rays, masks) = checkpoint();
    let mask = masks
        .iter()
        .find(|m| m.iter().map(|w| w.count_ones()).sum::<u32>() == 240)
        .expect("the 240-tight class")
        .clone();
    let tight: Vec<usize> = (0..256)
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, &mask);
    let orbit96: std::collections::HashSet<usize> = orbits
        .iter()
        .find(|o| o.len() == 96)
        .expect("a 96-row orbit")
        .iter()
        .copied()
        .collect();
    let vertices = behaviours(2, 4, 2, 4);
    let subset_positions: Vec<usize> = (0..tight.len())
        .filter(|p| orbit96.contains(&tight[*p]))
        .collect();
    let points: Vec<Vec<i128>> = subset_positions
        .iter()
        .map(|p| vertices[tight[*p]].clone())
        .collect();
    let (coordinates, _) = affine_coordinates(&points);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    assert_eq!(rows[0].len(), D);
    let gens_full = maph::search::pivot::stabiliser_generators_of(2, 4, 2, 4, &mask)
        .expect("stabiliser generators");
    let mut pos = std::collections::HashMap::new();
    for (i, &p) in subset_positions.iter().enumerate() {
        pos.insert(tight[p], i);
    }
    let gens: Vec<Vec<usize>> = gens_full
        .iter()
        .map(|g| {
            subset_positions
                .iter()
                .map(|p| pos[&g[tight[*p]]])
                .collect()
        })
        .collect();
    assert_eq!(gens.len(), G);
    let mut mats = [[[W::zero(); D]; D]; G];
    for gi in 0..G {
        mats[gi] = maph::search::pivot::ray_action_matrix_wide::<D, 2>(&rows, &gens[gi]);
    }
    let (final_rays, final_masks, _done, _) = sweep_state(&rows, usize::MAX, 1_000_000);
    assert_eq!(final_rays.len(), 244);
    let mut raws: Vec<[W; D]> = Vec::new();
    for r in final_rays.iter() {
        let mut w = [W::zero(); D];
        for c in 0..D {
            w[c] = W::from_i128(r[c]);
        }
        raws.push(w);
    }
    let mut seen_canon: Vec<[W; D]> = Vec::new();
    let mut sizes: Vec<usize> = Vec::new();
    for r in raws.iter() {
        let mut ws = Box::new([[W::zero(); D]; 64]);
        let (canon, size, complete) = canonical_orbit_wide::<D, 64, G, 2>(r, &mats, &mut *ws);
        assert!(complete);
        if !seen_canon.contains(&canon) {
            seen_canon.push(canon);
            sizes.push(size);
        }
    }
    sizes.sort_unstable();
    println!(
        "canonical 96-cone orbits: {} reps, sizes {:?}",
        seen_canon.len(),
        sizes
    );
    assert_eq!(seen_canon.len(), 9);
    assert_eq!(sizes, vec![8, 16, 16, 16, 24, 32, 36, 48, 48]);
    // Fixed-size quotient state: insert all 244 rays keyed by canonical representative.
    let mut state: Box<QuotientState<D, 256, 8, 2>> =
        Box::new(QuotientState::<D, 256, 8, 2>::empty());
    let mut ws = Box::new([[W::zero(); D]; 64]);
    for (i, r) in raws.iter().enumerate() {
        let (_, complete) = state.insert::<64, G>(r, final_masks[i], &mats, &mut *ws);
        assert!(complete);
    }
    let mut qs: Vec<u32> = state.iter().map(|(_, _, s)| s).collect();
    qs.sort_unstable();
    println!(
        "quotient_insert 96-cone: {} reps, sizes {:?}",
        state.count, qs
    );
    assert_eq!(state.count, 9);
    assert_eq!(qs, vec![8, 16, 16, 16, 24, 32, 36, 48, 48]);
    // Quotient row step with H = identity on the final 96-cone state: adding an already-processed
    // row must carry all 244 rays unchanged (sizes 1 under identity).
    let mut idmat = Box::new([[W::zero(); D]; D]);
    for i in 0..D {
        idmat[i][i] = W::from_i128(1);
    }
    let idmats = [*idmat];
    let idperm: Vec<usize> = (0..96).collect();
    let perms: [&[usize]; 1] = [idperm.as_slice()];
    let mut rr = Box::new([[W::zero(); D]; 256]);
    let mut rm = Box::new([[0u64; 8]; 256]);
    let mut rs = Box::new([1u32; 256]);
    let mut cur_count = 0usize;
    for i in 0..final_rays.len() {
        rr[i] = raws[i];
        rm[i] = final_masks[i];
    }
    cur_count = final_rays.len();
    let row_int = maph::search::facets::integer_ray(&rows[0]);
    let mut row_w = [W::zero(); D];
    for c in 0..D {
        row_w[c] = W::from_i128(row_int[c]);
    }
    let mut out_r = Box::new([[W::zero(); D]; 256]);
    let mut out_m = Box::new([[0u64; 8]; 256]);
    let mut out_s = Box::new([0u32; 256]);
    let mut out_count = 0usize;
    let mut ws = Box::new([[W::zero(); D]; 64]);
    let complete = maph::search::orbits::quotient_row_step_wide::<D, 256, 64, 1, 2, 8>(
        &row_w,
        0,
        &idmats,
        &perms,
        &*rr,
        &*rm,
        &*rs,
        cur_count,
        &mut *out_r,
        &mut *out_m,
        &mut *out_s,
        &mut out_count,
        &mut *ws,
    );
    assert!(complete);
    println!("quotient_row_step identity on 96-cone final: {out_count} reps");
    assert_eq!(out_count, 244);
    let mut got_masks: Vec<[u64; 8]> = out_m[..out_count].to_vec();
    let mut want_masks: Vec<[u64; 8]> = final_masks.clone();
    got_masks.sort();
    want_masks.sort();
    assert_eq!(got_masks, want_masks);
    // Ternary sign sheets: exact dot signs as trits/bitplanes reproduce the zero-set masks.
    use maph::search::ternary::{SignPlanes, Trit};
    let int_rows: Vec<Vec<i128>> = rows
        .iter()
        .map(|r| maph::search::facets::integer_ray(r))
        .collect();
    let mut zero_total = 0usize;
    let mut pos_total = 0usize;
    let mut neg_total = 0usize;
    for (ray_i, ray) in final_rays.iter().enumerate() {
        let mut planes = SignPlanes::<2>::empty();
        for (ri, row) in int_rows.iter().enumerate() {
            let mut dot: i128 = 0;
            for c in 0..D {
                dot += row[c] * ray[c];
            }
            let t = Trit::from_sign(if dot > 0 {
                1
            } else if dot < 0 {
                -1
            } else {
                0
            });
            planes.set(ri, t);
            match t {
                Trit::Zero => zero_total += 1,
                Trit::Pos => pos_total += 1,
                Trit::Neg => neg_total += 1,
            }
        }
        let zm = planes.zero_mask(96);
        assert_eq!(zm[0], final_masks[ray_i][0]);
        assert_eq!(zm[1], final_masks[ray_i][1]);
    }
    println!(
        "96-cone trit sheet over all rays: zero {zero_total}, pos {pos_total}, neg {neg_total}"
    );
    assert_eq!(zero_total + pos_total + neg_total, final_rays.len() * 96);
}

#[test]
fn quotient_row_step_synthetic_pair() {
    use maph::search::orbits::quotient_row_step_wide;
    use maph::search::wide::Wide;
    type W = Wide<2>;
    const DIM: usize = 2;
    const CAP: usize = 4;
    const OC: usize = 4;
    let mats = [[[W::from_i128(1), W::zero()], [W::zero(), W::from_i128(1)]]];
    let perm0 = [0usize, 1];
    let perms = [&perm0[..]];
    let mut reps = [[W::zero(); DIM]; CAP];
    reps[0] = [W::from_i128(1), W::zero()];
    reps[1] = [W::from_i128(-2), W::from_i128(1)];
    let mut masks = [[0u64; 1]; CAP];
    masks[0] = [2u64];
    masks[1] = [1u64];
    let sizes = [1u32; CAP];
    let row = [W::from_i128(1), W::from_i128(1)];
    let mut out_reps = [[W::zero(); DIM]; CAP];
    let mut out_masks = [[0u64; 1]; CAP];
    let mut out_sizes = [0u32; CAP];
    let mut out_count = 0usize;
    let mut ws = [[W::zero(); DIM]; OC];
    let complete = quotient_row_step_wide::<DIM, CAP, OC, 1, 2, 1>(
        &row,
        2,
        &mats,
        &perms,
        &reps,
        &masks,
        &sizes,
        2,
        &mut out_reps,
        &mut out_masks,
        &mut out_sizes,
        &mut out_count,
        &mut ws,
    );
    assert!(complete);
    assert_eq!(out_count, 2);
    // exact vectors: carry (1,0) mask 2; fresh (-1,1) mask 4
    assert_eq!(out_reps[0], [W::from_i128(1), W::zero()]);
    assert_eq!(out_masks[0], [2u64]);
    assert_eq!(out_reps[1], [W::from_i128(-1), W::from_i128(1)]);
    assert_eq!(out_masks[1], [4u64]);
    assert_eq!(out_sizes[0], 1);
    assert_eq!(out_sizes[1], 1);
}

#[test]
#[ignore = "builds the (2,4,2,4) certificate from /tmp/ckpt2424 with block closure for the 240-tight class"]
fn certificate_from_checkpoint_classes() {
    use maph::search::certificate::certificate_of;
    let (rays, _masks) = checkpoint();
    let t0 = std::time::Instant::now();
    let text = certificate_of(2, 4, 2, 4, &rays);
    std::fs::write("/tmp/cert2424.txt", &text).expect("write certificate");
    let closed = text.contains("closed under adjacency: yes");
    println!(
        "certificate classes {} chars {} closed {} in {:.2}s",
        rays.len(),
        text.len(),
        closed,
        t0.elapsed().as_secs_f64()
    );
    assert!(closed, "certificate is not adjacency-closed");
}

#[test]
#[ignore = "runs ridges on the smallest-tight checkpoint class (class 21, 55 tight)"]
fn small_seed_ridges_report() {
    use maph::search::facets::behaviours;
    use maph::search::pivot::ridges_with_retry;
    let (_rays, masks) = checkpoint();
    let idx = 21usize;
    let vertices = behaviours(2, 4, 2, 4);
    let tight: Vec<usize> = (0..256)
        .filter(|i| (masks[idx][i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    println!("class {idx}: tight {}", tight.len());
    let t0 = std::time::Instant::now();
    let ridges = ridges_with_retry(&tight, &vertices, None, 1).expect("ridges");
    println!(
        "class {idx} ridges: {}, in {:.2}s",
        ridges.len(),
        t0.elapsed().as_secs_f64()
    );
    for (ci, m) in masks.iter().enumerate() {
        let n: usize = m.iter().map(|w| w.count_ones()).sum::<u32>() as usize;
        if n != 160 {
            continue;
        }
        let t: Vec<usize> = (0..256)
            .filter(|i| (m[i / 64] >> (i % 64)) & 1 == 1)
            .collect();
        let tt = std::time::Instant::now();
        let r = ridges_with_retry(&t, &vertices, None, 1).expect("ridges");
        println!(
            "class {ci}: tight {n} ridges {} in {:.2}s",
            r.len(),
            tt.elapsed().as_secs_f64()
        );
    }
}

#[test]
#[ignore = "prints tight-set sizes of the 34 checkpoint classes"]
fn small_seed_tight_counts() {
    let (_rays, masks) = checkpoint();
    let mut counts: Vec<(usize, usize)> = masks
        .iter()
        .enumerate()
        .map(|(i, m)| (m.iter().map(|w| w.count_ones()).sum::<u32>() as usize, i))
        .collect();
    counts.sort();
    for (n, i) in &counts {
        println!("class {i}: tight {n}");
    }
    println!("smallest: class {} tight {}", counts[0].1, counts[0].0);
}

#[test]
#[ignore = "reads /tmp/cone144.bin; row frequency of zero sets (camera/row-knockout probe)"]
fn cone144_row_frequency_probe() {
    let bytes = std::fs::read("/tmp/cone144.bin").expect("cone144 dump");
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let word_off = 8 + 4 * norbit + count;
    let rows = 144usize;
    let mut freq = vec![0usize; rows];
    for i in 0..count {
        let mut words = [0u64; 8];
        for w in 0..8 {
            let p = word_off + i * 64 + w * 8;
            words[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        for r in 0..rows {
            if (words[r / 64] >> (r % 64)) & 1 == 1 {
                freq[r] += 1;
            }
        }
    }
    let mut order: Vec<usize> = (0..rows).collect();
    order.sort_by_key(|&r| std::cmp::Reverse(freq[r]));
    println!("cone144 rays {count}; row zero-set frequencies top 16:");
    for &r in order.iter().take(16) {
        println!(
            "  row {r}: {} ({:.2}%)",
            freq[r],
            100.0 * freq[r] as f64 / count as f64
        );
    }
    println!("bottom 8:");
    for &r in order.iter().rev().take(8) {
        println!(
            "  row {r}: {} ({:.2}%)",
            freq[r],
            100.0 * freq[r] as f64 / count as f64
        );
    }
    let total: usize = freq.iter().sum();
    println!(
        "mean zero-set size {:.2}, nonzero rows {}, zero rows {}",
        total as f64 / count as f64,
        freq.iter().filter(|&&f| f > 0).count(),
        freq.iter().filter(|&&f| f == 0).count()
    );
    // Pair co-occurrence: how often two rows are both in a ray's zero set.
    let mut co = vec![0usize; rows * rows];
    for i in 0..count {
        let mut words = [0u64; 8];
        for w in 0..8 {
            let p = word_off + i * 64 + w * 8;
            words[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        let mut bits: Vec<usize> = Vec::new();
        for r in 0..rows {
            if (words[r / 64] >> (r % 64)) & 1 == 1 {
                bits.push(r);
            }
        }
        for a in 0..bits.len() {
            for b in a + 1..bits.len() {
                co[bits[a] * rows + bits[b]] += 1;
                co[bits[b] * rows + bits[a]] += 1;
            }
        }
    }
    let mut min = usize::MAX;
    let mut max = 0usize;
    for r in 0..rows {
        for c in 0..rows {
            if r != c {
                min = min.min(co[r * rows + c]);
                max = max.max(co[r * rows + c]);
            }
        }
    }
    println!("pair co-occurrence min {min}, max {max} ({min}..={max} out of {count})");
}

#[test]
#[ignore = "generator-only Schreier-Sims order/orbits"]
fn bsgs_generator_only_order_and_orbits() {
    use maph::search::group;
    // S_12 generated by a transposition and a 12-cycle.
    let n = 12usize;
    let mut swap = (0..n).collect::<Vec<_>>();
    swap.swap(0, 1);
    let mut cycle = vec![0usize; n];
    for i in 0..n {
        cycle[i] = (i + 1) % n;
    }
    let order = group::order_from_generators(&[swap.clone(), cycle.clone()], n);
    assert_eq!(order, 479_001_600, "order of S_12");
    let orbits = group::orbits_from_generators(&[swap, cycle], n);
    assert_eq!(orbits, vec![(0..n).collect::<Vec<_>>()]);
    println!("S_12 order {order}, orbits {}", orbits.len());
    if let Ok(raw) = std::fs::read_to_string("/tmp/gens96.txt") {
        let mut lines = raw.lines();
        let n = lines.next().unwrap().parse::<usize>().unwrap();
        let gens: Vec<Vec<usize>> = lines
            .map(|l| {
                l.split_whitespace()
                    .map(|x| x.parse::<usize>().unwrap())
                    .collect()
            })
            .collect();
        let order = group::order_from_generators(&gens, n);
        assert_eq!(order, 41472, "order of the 96-row stabiliser");
        println!("96-row stabiliser BSGS order {order}");
    }
}

#[test]
#[ignore = "reads /tmp/gens96.txt; checks ChartConfig layers iterator and the Pascal hypothesis"]
fn chart_config_layers_test_pascal_hypothesis() {
    use maph::search::chart;
    let raw = std::fs::read_to_string("/tmp/gens96.txt").expect("gens96 dump");
    let mut lines = raw.lines();
    let n: usize = lines.next().unwrap().parse().unwrap();
    let gens: Vec<Vec<usize>> = lines
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    let config = chart::ChartConfig::new(&gens, n);
    let primes = config.primes();
    assert_eq!(primes, vec![2, 3]);
    let strata: Vec<(usize, Vec<usize>)> = config
        .strata()
        .map(|(p, counts)| {
            let mut v = Vec::new();
            for (&r, &c) in counts.iter().rev() {
                v.push(c);
                let _ = r;
            }
            (p, v)
        })
        .collect();
    println!("strata iterator: {strata:?}");
    let layers: Vec<chart::Layer> = config.layers().collect();
    let pascal2 = chart::CoeffRow::from_slice(&chart::pascal_row::<3>()).unwrap();
    let pascal1 = chart::CoeffRow::from_slice(&chart::pascal_row::<2>()).unwrap();
    for layer in &layers {
        let row = chart::normalised_stratum_row(layer);
        println!(
            "p={} row={:?} pascal2={:?} pascal1={:?}",
            layer.prime,
            row.as_ref().map(|r| r.as_slice()),
            pascal2.as_slice(),
            pascal1.as_slice()
        );
        if layer.prime == 3 {
            assert_eq!(row, Some(pascal2), "p=3 must be Pascal row 2");
        }
        if layer.prime == 2 && n == 96 {
            assert_eq!(row, Some(pascal1), "p=2 on 96 must be Pascal row 1");
        }
    }
    let only3 = chart::ChartConfig {
        generators: &gens,
        n,
        primes: Some(&[3]),
    };
    assert_eq!(only3.layers().count(), 1);
    assert_eq!(config.joint_cells().len(), 16);
}

#[test]
#[ignore = "reads /tmp/gens96.txt and /tmp/cone96.bin; builds the generic p-adic chart"]
fn the_96_stabiliser_has_a_mixed_p_adic_chart() {
    use maph::search::chart;
    let raw = std::fs::read_to_string("/tmp/gens96.txt").expect("gens96 dump");
    let mut lines = raw.lines();
    let n: usize = lines.next().unwrap().parse().unwrap();
    let gens: Vec<Vec<usize>> = lines
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    let c = chart::build(&gens, n);
    println!(
        "chart order {} primes {:?} layers {}",
        c.order,
        c.primes,
        c.layers.len()
    );
    for line in chart::strata_report(&c) {
        println!("{line}");
    }
    for layer in &c.layers {
        println!(
            "p={} sylow {} orbits {:?} ranks {:?} fp_coords {}",
            layer.prime,
            layer.sylow_order,
            layer.orbits.iter().map(|o| o.len()).collect::<Vec<_>>(),
            layer.orbit_rank,
            layer.has_fp_coordinates
        );
    }
    let cells = chart::joint_cells(&c);
    println!(
        "joint cells {} sizes {:?}",
        cells.len(),
        cells.iter().map(|x| x.len()).collect::<Vec<_>>()
    );
    let bytes = std::fs::read("/tmp/cone96.bin").expect("cone96 dump");
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut off = 8 + 4 * norbit + count;
    let mut masks = Vec::new();
    for i in 0..count {
        let mut words = [0u64; 8];
        for w in 0..8 {
            let p = off + i * 64 + w * 8;
            words[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        masks.push(words);
    }
    let constant = masks
        .iter()
        .filter(|mask| {
            cells.iter().all(|cell| {
                let first = ((*mask)[cell[0] / 64] >> (cell[0] % 64)) & 1;
                cell.iter()
                    .all(|&r| (((*mask)[r / 64] >> (r % 64)) & 1) == first)
            })
        })
        .count();
    println!("masks constant on joint p2 x p3 cells: {constant} / {count}");
    let _ = off;
}

#[test]
#[ignore = "reads /tmp/p3_row_coords.txt and /tmp/cone96.bin; classifies mask restrictions on F3^k orbits"]
fn classify_96_masks_on_p3_orbits() {
    let coords = std::fs::read_to_string("/tmp/p3_row_coords.txt").expect("p3 coords");
    let mut by_orbit: std::collections::BTreeMap<usize, Vec<(usize, usize)>> =
        std::collections::BTreeMap::new();
    for line in coords.lines() {
        let p: Vec<&str> = line.split_whitespace().collect();
        let row: usize = p[0].parse().unwrap();
        let oi: usize = p[1].trim_start_matches("orbit").parse().unwrap();
        let label: usize = p[2].trim_start_matches("label").parse().unwrap();
        by_orbit.entry(oi).or_default().push((label, row));
    }
    for v in by_orbit.values_mut() {
        v.sort_unstable();
    }
    let bytes = std::fs::read("/tmp/cone96.bin").expect("cone96 dump");
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let norbit = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut off = 8 + 4 * norbit;
    let k_orbit: Vec<u8> = bytes[off..off + count].to_vec();
    off += count;
    let mut masks = Vec::new();
    for i in 0..count {
        let mut words = [0u64; 8];
        for w in 0..8 {
            let p = off + i * 64 + w * 8;
            words[w] = u64::from_le_bytes(bytes[p..p + 8].try_into().unwrap());
        }
        masks.push(words);
    }
    let mut total = 0usize;
    let mut summary = [0usize; 5]; // zero, one, hyperplane, complement, other
    for (&oi, rows) in &by_orbit {
        let m = rows.len();
        let k = {
            let mut k = 0;
            let mut v = m;
            while v > 1 {
                v /= 3;
                k += 1;
            }
            k
        };
        let patterns = f3_hyperplane_patterns(k);
        let mut counts = [0usize; 5];
        for mask in &masks {
            let bits: Vec<u8> = rows
                .iter()
                .map(|&(_, row)| ((mask[row / 64] >> (row % 64)) & 1) as u8)
                .collect();
            let cls = if bits.iter().all(|&b| b == 0) {
                0
            } else if bits.iter().all(|&b| b == 1) {
                1
            } else if patterns.iter().any(|(eq, _)| eq == &bits) {
                2
            } else if patterns.iter().any(|(_, neq)| neq == &bits) {
                3
            } else {
                4
            };
            counts[cls] += 1;
            summary[cls] += 1;
            total += 1;
        }
        println!(
            "p3 orbit {oi} (m={m}, k={k}): zero {} one {} hyperplane {} complement {} other {}",
            counts[0], counts[1], counts[2], counts[3], counts[4]
        );
    }
    println!(
        "TOTAL restrictions {total}: zero {} one {} hyperplane {} complement {} other {} ({:.1}% affine)",
        summary[0],
        summary[1],
        summary[2],
        summary[3],
        summary[4],
        100.0 * (summary[0] + summary[1] + summary[2] + summary[3]) as f64 / total as f64
    );
    let _ = k_orbit;
}

#[test]
#[ignore = "reads /tmp/ckpt2424; builds the p-adic chart of the 144-row orbit"]
fn the_144_stabiliser_has_a_mixed_p_adic_chart() {
    use maph::search::chart;
    let text = std::fs::read_to_string("/tmp/ckpt2424").expect("checkpoint");
    let masks_ck: Vec<Vec<u64>> = text
        .lines()
        .filter(|l| l.split_whitespace().count() == 4)
        .map(|l| {
            l.split_whitespace()
                .map(|w| u64::from_str_radix(w, 16).unwrap())
                .collect()
        })
        .collect();
    let mask = masks_ck
        .iter()
        .find(|m| m.iter().map(|w| w.count_ones()).sum::<u32>() == 240)
        .expect("the 240-tight class")
        .clone();
    let tight: Vec<usize> = (0..256)
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, &mask);
    let orbit144: std::collections::HashSet<usize> = orbits
        .iter()
        .find(|o| o.len() == 144)
        .expect("a 144-row orbit")
        .iter()
        .copied()
        .collect();
    let subset_positions: Vec<usize> = (0..tight.len())
        .filter(|p| orbit144.contains(&tight[*p]))
        .collect();
    let gens_full = maph::search::pivot::stabiliser_generators_of(2, 4, 2, 4, &mask)
        .expect("stabiliser generators");
    let mut pos = std::collections::HashMap::new();
    for (i, &p) in subset_positions.iter().enumerate() {
        pos.insert(tight[p], i);
    }
    let gens: Vec<Vec<usize>> = gens_full
        .iter()
        .map(|g| {
            subset_positions
                .iter()
                .map(|p| pos[&g[tight[*p]]])
                .collect()
        })
        .collect();
    let c = chart::build(&gens, subset_positions.len());
    println!(
        "144 chart order {} primes {:?} layers {}",
        c.order,
        c.primes,
        c.layers.len()
    );
    for line in chart::strata_report(&c) {
        println!("{line}");
    }
    for layer in &c.layers {
        println!(
            "p={} row={:?} fp_coords {}",
            layer.prime,
            chart::normalised_stratum_row(layer),
            layer.has_fp_coordinates
        );
        if layer.prime == 3 {
            assert_eq!(
                chart::normalised_stratum_row(layer),
                chart::CoeffRow::from_slice(&chart::pascal_row::<3>()),
                "144 p=3 must be Pascal row 2"
            );
        } else {
            assert_eq!(
                chart::normalised_stratum_row(layer),
                None,
                "144 nonabelian p=2 has a gap, not a Pascal row"
            );
            let sylow2 = maph::search::group::sylow_p_subgroup(&gens, subset_positions.len(), 2);
            let mut order_hist = std::collections::BTreeMap::new();
            let mut fixed_hist = std::collections::BTreeMap::new();
            for g in &sylow2 {
                *order_hist
                    .entry(maph::search::group::order(g))
                    .or_insert(0usize) += 1;
                let f = (0..subset_positions.len()).filter(|&i| g[i] == i).count();
                *fixed_hist.entry(f).or_insert(0usize) += 1;
            }
            let center = sylow2
                .iter()
                .filter(|g| {
                    sylow2.iter().take(8).all(|h| {
                        maph::search::group::compose(g, h) == maph::search::group::compose(h, g)
                    })
                })
                .count();
            println!(
                "144 sylow2 order={} orders={:?} fixed_hist={:?} center_possible>={} ",
                sylow2.len(),
                order_hist,
                fixed_hist,
                center
            );
        }
    }
}

#[test]
#[ignore = "reads /tmp/gens96.txt"]
fn the_96_row_stabiliser_has_p3_orbit_coordinates() {
    use maph::search::group;
    let raw = std::fs::read_to_string("/tmp/gens96.txt").expect("gens96 dump");
    let mut lines = raw.lines();
    let n: usize = lines.next().unwrap().parse().unwrap();
    let gens: Vec<Vec<usize>> = lines
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    let sylow3 = group::sylow_p_subgroup(&gens, n, 3);
    println!("Sylow 3 order {}", sylow3.len());
    let orbits = group::orbits_of_group(&sylow3, n);
    println!(
        "Sylow 3 orbits {:?}",
        orbits.iter().map(|o| o.len()).collect::<Vec<_>>()
    );
    for orbit in &orbits {
        let (action, _index) = group::action_on_orbit(&sylow3, orbit);
        let id: Vec<usize> = (0..orbit.len()).collect();
        let naive: Vec<usize> = (0..orbit.len()).map(|i| (i + 1) % orbit.len()).collect();
        let cycles3 = action.iter().all(|p| {
            let p2 = group::compose(p, p);
            let p3 = group::compose(p, &p2);
            p3 == id
        });
        println!(
            "orbit {} action order {} exponent 3: {cycles3} (naive cycle {})",
            orbit.len(),
            action.len(),
            naive.len()
        );
        // kernel size = |Sylow3| / |action|
        println!(
            "  kernel {} stabiliser size {}",
            sylow3.len() / action.len(),
            sylow3.len() / orbit.len()
        );
    }
    // how do the p3 orbits intersect the p2 orbits?
    let sylow2 = group::sylow_p_subgroup(&gens, n, 2);
    let orbits2 = group::orbits_of_group(&sylow2, n);
    let mut table = vec![vec![0usize; orbits.len()]; orbits2.len()];
    for (i, o2) in orbits2.iter().enumerate() {
        let s2: std::collections::HashSet<usize> = o2.iter().copied().collect();
        for (j, o3) in orbits.iter().enumerate() {
            table[i][j] = o3.iter().filter(|x| s2.contains(x)).count();
        }
    }
    println!("p2-orbits x p3-orbits intersection table: {table:?}");
}

#[test]
#[ignore = "reads /tmp/gens96.txt"]
fn the_96_row_stabiliser_has_xor_orbit_coordinates() {
    use maph::search::group;
    let raw = std::fs::read_to_string("/tmp/gens96.txt").expect("gens96 dump");
    let mut lines = raw.lines();
    let n: usize = lines.next().unwrap().parse().unwrap();
    let gens: Vec<Vec<usize>> = lines
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    let group_elems = group::closure(&gens, n);
    println!("K order {}", group_elems.len());
    let sylow = group::sylow_p_subgroup(&gens, n, 2);
    println!("Sylow 2 order {}", sylow.len());
    let orbits = group::orbits_of_group(&sylow, n);
    println!(
        "Sylow 2 orbits {:?}",
        orbits.iter().map(|o| o.len()).collect::<Vec<_>>()
    );
    for orbit in &orbits {
        let rank = (orbit.len() as f64).log2().round() as usize;
        let (action, index) = group::action_on_orbit(&sylow, orbit);
        println!(
            "orbit {} action order {} (rank {rank})",
            orbit.len(),
            action.len()
        );
        let identity_action: Vec<usize> = (0..orbit.len()).collect();
        let all_involutions = action
            .iter()
            .all(|p| group::compose(p, p) == identity_action);
        println!("  action exponent 2: {all_involutions}");
        let Some((_basis, labels)) =
            group::regular_xor_coordinates(&action, &(0..orbit.len()).collect::<Vec<_>>(), rank)
        else {
            println!(
                "orbit {} (rank {rank}): no regular XOR coordinates",
                orbit.len()
            );
            continue;
        };
        println!(
            "orbit {} (rank {rank}): XOR coordinates found, {} labels",
            orbit.len(),
            labels.len()
        );
        let mut out = String::new();
        for row in 0..n {
            if let Some(&i) = index.get(&row) {
                if let Some(label) = labels.get(&i) {
                    out += &format!("{row} {label}\n");
                }
            }
        }
        std::fs::write(format!("/tmp/xor_labels_{}.txt", orbit.len()), out).unwrap();
    }
}

#[test]
#[ignore = "writes /tmp/gens96.txt"]
fn dump_96_generators() {
    let text = std::fs::read_to_string("/tmp/ckpt2424").expect("checkpoint");
    let masks_ck: Vec<Vec<u64>> = text
        .lines()
        .filter(|l| l.split_whitespace().count() == 4)
        .map(|l| {
            l.split_whitespace()
                .map(|w| u64::from_str_radix(w, 16).unwrap())
                .collect()
        })
        .collect();
    let mask = masks_ck
        .iter()
        .find(|m| m.iter().map(|w| w.count_ones()).sum::<u32>() == 240)
        .expect("the 240-tight class")
        .clone();
    let tight: Vec<usize> = (0..256)
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let orbits = maph::search::pivot::tight_row_orbits(2, 4, 2, 4, &mask);
    let orbit96: std::collections::HashSet<usize> = orbits
        .iter()
        .find(|o| o.len() == 96)
        .expect("a 96-row orbit")
        .iter()
        .copied()
        .collect();
    let subset_positions: Vec<usize> = (0..tight.len())
        .filter(|p| orbit96.contains(&tight[*p]))
        .collect();
    let gens_full = maph::search::pivot::stabiliser_generators_of(2, 4, 2, 4, &mask)
        .expect("stabiliser generators");
    let mut pos = std::collections::HashMap::new();
    for (i, &p) in subset_positions.iter().enumerate() {
        pos.insert(tight[p], i);
    }
    let mut out = String::new();
    out += &format!("{}\n", subset_positions.len());
    for g in &gens_full {
        let perm: Vec<usize> = subset_positions
            .iter()
            .map(|p| pos[&g[tight[*p]]])
            .collect();
        out += &(perm
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(" ")
            + "\n");
    }
    std::fs::write("/tmp/gens96.txt", out).unwrap();
}
