//! The gift-wrapping enumerator, checked against the double description on the rungs where the latter finishes.

use maph::Frac;
use maph::search::facets::{
    affine_coordinates, behaviours, canonical_grid_const, enumerate, extreme_rays, rank,
    vertex_generators,
};
use maph::search::pivot::{
    canonical_mask_by_grid, canonical_mask_by_orbit, class_walk_from_sampled_neighbour,
    class_walk_orbit_sizes, gift_wrap, gift_wrap_classes, ray_action, seed_positivity_ridge_dims,
    seed_ridge_analysis, seed_ridge_neighbours, seed_ridge_probe, seed_ridge_refine_probe,
    seed_ridge_retry, seed_ridge_sample, seed_ridge_sizes, seed_stabiliser_orbits,
};

fn rows_of(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> (Vec<Vec<Frac>>, Vec<Vec<i128>>) {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, _) = affine_coordinates(&vertices);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    (rows, vertices)
}

fn tight_masks(rays: &[Vec<i128>], rows: &[Vec<Frac>]) -> Vec<Vec<u64>> {
    let words = rows.len().div_ceil(64);
    rays.iter()
        .map(|ray| {
            let y: Vec<Frac> = ray.iter().map(|x| Frac::new(*x, 1)).collect();
            let mut mask = vec![0u64; words];
            for (i, row) in rows.iter().enumerate() {
                let mut total = Frac::zero();
                for (a, b) in row.iter().zip(y.iter()) {
                    total = total.add(&a.mul(b));
                }
                assert!(
                    total.numerator() >= 0,
                    "a facet ray went negative on a vertex"
                );
                if total.is_zero() {
                    mask[i / 64] |= 1u64 << (i % 64);
                }
            }
            mask
        })
        .collect()
}

#[test]
fn the_two_enumerators_agree_on_the_small_rungs() {
    // the two cheapest rungs, so the suite stays fast; the ladder is the ignored test below
    for scenario in [(2usize, 2, 2, 2), (2, 2, 3, 2)] {
        let (rows, _vertices) = rows_of(scenario.0, scenario.1, scenario.2, scenario.3);
        let dd = enumerate(scenario.0, scenario.1, scenario.2, scenario.3);
        let gw = gift_wrap(scenario.0, scenario.1, scenario.2, scenario.3);
        let mut a = tight_masks(&dd.facets, &rows);
        let mut b = tight_masks(&gw, &rows);
        a.sort();
        b.sort();
        assert_eq!(
            a.len(),
            b.len(),
            "gift wrapping gave {} facets against the double description's {} for {scenario:?}",
            b.len(),
            a.len()
        );
        assert_eq!(
            a, b,
            "the two enumerators disagree on the facets of {scenario:?}"
        );
    }
}
#[test]
#[ignore]
fn swing_timing() {
    for scenario in [
        (2usize, 2, 2, 2),
        (2, 2, 3, 2),
        (2, 3, 2, 2),
        (2, 4, 2, 2),
        (2, 2, 3, 3),
        (2, 3, 2, 3),
        (2, 2, 4, 3),
    ] {
        let start = std::time::Instant::now();
        let gw = gift_wrap(scenario.0, scenario.1, scenario.2, scenario.3);
        println!(
            "{scenario:?}: {} facets by gift wrapping in {:.2}s",
            gw.len(),
            start.elapsed().as_secs_f64()
        );
    }
}
#[test]
fn the_class_walk_agrees_with_the_double_description_classes() {
    use maph::search::facets::facet_orbits;
    for scenario in [(2usize, 2, 2, 2), (2, 2, 3, 2), (2, 3, 2, 2), (2, 4, 2, 2)] {
        let classes = gift_wrap_classes(scenario.0, scenario.1, scenario.2, scenario.3);
        let sizes = facet_orbits(scenario.0, scenario.1, scenario.2, scenario.3);
        assert_eq!(
            classes.len(),
            sizes.len(),
            "the class walk found {} classes, the double description {sizes:?} for {scenario:?}",
            classes.len()
        );
    }
}

#[test]
#[ignore]
fn class_walk_timing() {
    for scenario in [
        (2usize, 2, 2, 2),
        (2, 2, 3, 2),
        (2, 3, 2, 2),
        (2, 4, 2, 2),
        (2, 2, 3, 3),
        (2, 3, 2, 3),
        (2, 2, 4, 3),
        (2, 3, 2, 4),
    ] {
        let start = std::time::Instant::now();
        let classes = gift_wrap_classes(scenario.0, scenario.1, scenario.2, scenario.3);
        println!(
            "{scenario:?}: {} classes by the class walk in {:.2}s",
            classes.len(),
            start.elapsed().as_secs_f64()
        );
    }
}
#[test]
fn the_ridge_orbits_do_not_change_the_classes() {
    use maph::search::facets::facet_orbits;
    for scenario in [(2usize, 2, 2, 2), (2, 2, 3, 2), (2, 3, 2, 2), (2, 4, 2, 2)] {
        let found = class_walk_orbit_sizes(scenario.0, scenario.1, scenario.2, scenario.3);
        let expected = facet_orbits(scenario.0, scenario.1, scenario.2, scenario.3);
        assert_eq!(found, expected, "class orbit sizes differ for {scenario:?}");
    }
}
#[test]
#[ignore]
fn cross_check_2324() {
    use maph::search::facets::facet_orbits;
    let start = std::time::Instant::now();
    let walk = class_walk_orbit_sizes(2, 3, 2, 4);
    println!(
        "walk: {} classes {walk:?} in {:.1}s",
        walk.len(),
        start.elapsed().as_secs_f64()
    );
    let start = std::time::Instant::now();
    let dd = facet_orbits(2, 3, 2, 4);
    println!(
        "dd:   {} classes {dd:?} in {:.1}s",
        dd.len(),
        start.elapsed().as_secs_f64()
    );
    assert_eq!(walk, dd);
}

#[test]
#[ignore]
fn class_walk_target() {
    let start = std::time::Instant::now();
    let classes = gift_wrap_classes(2, 4, 2, 4);
    println!(
        "target: {} classes in {:.1}s",
        classes.len(),
        start.elapsed().as_secs_f64()
    );
}
#[test]
#[ignore]
fn profile_2323() {
    let classes = class_walk_orbit_sizes(2, 3, 2, 3);
    println!("orbit sizes {classes:?}");
}
#[test]
#[ignore]
fn ridge_probe() {
    for scenario in [(2usize, 2, 4, 3), (2, 3, 2, 4)] {
        for seed in [0u64, 1, 2] {
            let (count, secs) =
                seed_ridge_probe(scenario.0, scenario.1, scenario.2, scenario.3, seed);
            println!("{scenario:?} shuffle {seed}: {count} ridges in {secs:.2}s");
        }
    }
}
#[test]
#[ignore]
fn target_ridge_trace() {
    let order: u64 = std::env::var("RIDGE_ORDER")
        .unwrap_or_else(|_| "0".to_string())
        .parse()
        .unwrap();
    let (count, secs) = seed_ridge_probe(2, 4, 2, 4, order);
    println!("target seed ridges (order {order}): {count} in {secs:.1}s");
}
#[test]
#[ignore]
fn seed_ridges_that_are_positivity() {
    for scenario in [(2usize, 2, 2, 2), (2, 2, 4, 3)] {
        let (ridges, positivity) =
            seed_ridge_analysis(scenario.0, scenario.1, scenario.2, scenario.3);
        println!("{scenario:?}: {ridges} ridges, {positivity} are positivity facets");
    }
}
#[test]
#[ignore]
fn seed_stabiliser_orbits_sizes() {
    for scenario in [(2usize, 2, 2, 2), (2, 2, 4, 3), (2, 4, 2, 4)] {
        let sizes = seed_stabiliser_orbits(scenario.0, scenario.1, scenario.2, scenario.3);
        println!(
            "{scenario:?}: {} orbits on the tight vertices: {sizes:?}",
            sizes.len()
        );
    }
}
#[test]
#[ignore]
fn positivity_seed_ridges() {
    for scenario in [(2usize, 2, 2, 2), (2, 2, 4, 3), (2, 4, 2, 4)] {
        let (dim, dims) =
            seed_positivity_ridge_dims(scenario.0, scenario.1, scenario.2, scenario.3);
        let ridges = dims.iter().filter(|d| **d + 1 == dim).count();
        let mut hist = std::collections::BTreeMap::new();
        for d in &dims {
            *hist.entry(*d).or_insert(0usize) += 1;
        }
        println!("{scenario:?}: dim Q {dim}, {ridges} positivity ridges; dim histogram {hist:?}");
    }
}
#[test]
#[ignore]
fn ridge_sizes() {
    for scenario in [(2usize, 2, 4, 3), (2, 3, 2, 4)] {
        let sizes = seed_ridge_sizes(scenario.0, scenario.1, scenario.2, scenario.3);
        println!(
            "{scenario:?}: {} ridges, size min {} median {} max {}",
            sizes.len(),
            sizes[0],
            sizes[sizes.len() / 2],
            sizes[sizes.len() - 1]
        );
    }
}
#[test]
#[ignore]
fn ridge_refine_cost() {
    for scenario in [(2usize, 2, 4, 3), (2, 3, 2, 4)] {
        let (sub, secs) = seed_ridge_refine_probe(scenario.0, scenario.1, scenario.2, scenario.3);
        println!("{scenario:?}: one ridge's facets: {sub} sub-ridges in {secs:.3}s");
    }
}

/// The seed facet's ridges with a cap on the sweep's intermediate rays, retrying in shuffled row orders.
/// Uncapped at (2,4,2,4) the sweep passes a million rays at row 196 of 240; the question is whether
/// throwing that attempt away and presenting the same rows in another order stays under.
#[test]
#[ignore]
fn ridge_retry_target() {
    let cap: usize = std::env::var("PIVOT_CAP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2_000_000);
    let attempts: u64 = std::env::var("PIVOT_ATTEMPTS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4);
    let start = std::time::Instant::now();
    let got = seed_ridge_retry(2, 4, 2, 4, cap, attempts);
    println!(
        "ridge_retry_target: cap {cap}, {attempts} attempts -> {got:?} in {:.1}s",
        start.elapsed().as_secs_f64()
    );
}

/// A row permutation acts on the dual rays contragrediently: the map `ray_action` takes a ray `y` to the
/// ray `y'` satisfying `y' . a_{perm[j]} = y . a_j` on every row, and it is a linear map, not a
/// permutation of the ray's entries.
#[test]
#[ignore]
fn the_ray_action_of_a_row_permutation_permutes_the_dots() {
    for scenario in [(2usize, 2, 3, 2), (2, 3, 2, 3)] {
        let vertices = behaviours(scenario.0, scenario.1, scenario.2, scenario.3);
        let (coordinates, _) = affine_coordinates(&vertices);
        let rows: Vec<Vec<Frac>> = coordinates
            .iter()
            .map(|x| {
                let mut r = x.clone();
                r.push(Frac::one());
                r
            })
            .collect();
        let rays = extreme_rays(&rows);
        let dim = rows[0].len();
        let fold = |a: &[Frac], b: &[Frac]| -> Frac {
            let mut total = Frac::zero();
            for (x, y) in a.iter().zip(b.iter()) {
                total = total.add(&x.mul(y));
            }
            total
        };
        for g in vertex_generators(scenario.0, scenario.1, scenario.2, scenario.3)
            .iter()
            .take(3)
        {
            let m = ray_action(&rows, g);
            assert_eq!(m.len(), dim);
            for ray in rays.iter().take(8) {
                let y: Vec<Frac> = ray.iter().map(|x| Frac::new(*x, 1)).collect();
                let mapped: Vec<Frac> = (0..dim)
                    .map(|r| {
                        let mut total = Frac::zero();
                        for k in 0..dim {
                            total = total.add(&m[r][k].mul(&y[k]));
                        }
                        total
                    })
                    .collect();
                for j in 0..rows.len() {
                    let left = fold(&mapped, &rows[g[j]]);
                    let right = fold(&y, &rows[j]);
                    assert!(
                        left.sub(&right).is_zero(),
                        "the ray action did not permute the dots: row {j}"
                    );
                }
            }
        }
        let _ = rank(&rows);
        println!(
            "scenario {scenario:?}: ray action checked on {} generators",
            3
        );
    }
}

/// A capped sample of the seed facet's ridge double description: how many of the rays it holds are facets
/// of `conv(T)`, and how small their tight sets get — the seed the class walk wants is a facet with a small
/// tight set, because the ridge double description is over that tight set.
#[test]
#[ignore]
fn ridge_sample_target() {
    let cap: usize = std::env::var("PIVOT_CAP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(200_000);
    for scenario in [(2usize, 3, 2, 4), (2, 4, 2, 4)] {
        let start = std::time::Instant::now();
        let (rays, facets, rows, sizes) =
            seed_ridge_sample(scenario.0, scenario.1, scenario.2, scenario.3, cap);
        println!(
            "{scenario:?} cap {cap}: {rays} rays after {rows} rows, {facets} facets; tight sizes min {:?} median {:?} max {:?} in {:.1}s",
            sizes.first(),
            sizes.get(sizes.len() / 2),
            sizes.last(),
            start.elapsed().as_secs_f64()
        );
    }
}

/// The facets across the sampled ridges of the seed facet: the default family's tight-set sizes. A small
/// one is the seed the class walk wants — the seed itself is the biggest facet of the polytope.
#[test]
#[ignore]
fn ridge_neighbour_sizes() {
    let cap: usize = std::env::var("PIVOT_CAP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000);
    for scenario in [(2usize, 3, 2, 4), (2, 4, 2, 4)] {
        let start = std::time::Instant::now();
        let (rays, found) =
            seed_ridge_neighbours(scenario.0, scenario.1, scenario.2, scenario.3, cap);
        let sizes: Vec<usize> = found.iter().map(|x| x.0).collect();
        println!(
            "{scenario:?} cap {cap}: {rays} rays, {} neighbours across the sampled ridges; tight sizes min {:?} median {:?} max {:?} in {:.1}s",
            sizes.len(),
            sizes.first(),
            sizes.get(sizes.len() / 2),
            sizes.last(),
            start.elapsed().as_secs_f64()
        );
    }
}

/// The class walk from the smallest facet the sampled ridges lead to — the way round the ridge double
/// description of the positivity facet, which is the biggest facet of the polytope.
#[test]
#[ignore]
fn class_walk_from_sampled_small_facet() {
    let cap: usize = std::env::var("PIVOT_CAP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(150_000);
    for scenario in [(2usize, 3, 2, 4), (2, 4, 2, 4)] {
        let start = std::time::Instant::now();
        let classes =
            class_walk_from_sampled_neighbour(scenario.0, scenario.1, scenario.2, scenario.3, cap);
        println!(
            "{scenario:?}: {} classes from the sampled small facet in {:.1}s",
            classes.len(),
            start.elapsed().as_secs_f64()
        );
    }
}

/// What the tight masks of the class representatives look like on the Alice-by-Bob grid.
///
/// A vertex index is `fa * fibres_b + fb`: `fa` is Alice's answer function in base `outcomes_a`, `fb` Bob's
/// in base `outcomes_b`. So a tight mask is a `fibres_a` by `fibres_b` grid, and a facet is a set of
/// behaviour pairs. The question is whether those sets have a shape (rectangles, conditions on settings)
/// or are arbitrary.
#[test]
#[ignore]
fn class_mask_grids() {
    for scenario in [(2usize, 2, 2, 2), (2, 2, 3, 2), (2, 3, 2, 3), (2, 3, 2, 4)] {
        let (sa, oa, sb, ob) = scenario;
        let fa_n = (oa as usize).pow(sa as u32);
        let fb_n = (ob as usize).pow(sb as u32);
        let classes = gift_wrap_classes(sa, oa, sb, ob);
        let vertices = behaviours(sa, oa, sb, ob);
        let (coordinates, _dim) = affine_coordinates(&vertices);
        println!(
            "== scenario {scenario:?}: {} vertices = {fa_n} Alice x {fb_n} Bob, {} classes",
            vertices.len(),
            classes.len()
        );
        for (ci, ray) in classes.iter().enumerate() {
            let mut rows = vec![0u64; fa_n];
            let mut total = 0usize;
            for v in 0..vertices.len() {
                let mut s = maph::Frac::zero();
                for k in 0..ray.len() {
                    let x = if k < coordinates[v].len() {
                        coordinates[v][k].clone()
                    } else {
                        maph::Frac::one()
                    };
                    s = s.add(&x.mul(&maph::Frac::new(ray[k], 1)));
                }
                if s.is_zero() {
                    let fa = v / fb_n;
                    let fb = v % fb_n;
                    rows[fa] |= 1u64 << fb;
                    total += 1;
                }
            }
            let viol = vertices.len() - total;
            // rectangle test: are the violating rows' masks identical (one Alice condition) and column-wise separable?
            let mut viol_rows = Vec::new();
            for fa in 0..fa_n {
                let m = rows[fa];
                if m != (if fb_n == 64 {
                    u64::MAX
                } else {
                    (1u64 << fb_n) - 1
                }) {
                    viol_rows.push((fa, m));
                }
            }
            let distinct: std::collections::BTreeSet<u64> = viol_rows.iter().map(|x| x.1).collect();
            println!(
                "  class {}: tight {total}/{}, loose {viol}; loose rows {} distinct row patterns {}",
                ci + 1,
                vertices.len(),
                viol_rows.len(),
                distinct.len()
            );
            if viol_rows.len() <= 16 {
                for (fa, m) in &viol_rows {
                    println!(
                        "     row {fa:3} loose cols: {m:0width$b}",
                        width = fb_n.min(16)
                    );
                }
            }
        }
    }
}

/// Digit cylinders on one party's fibre index: `a_i = v` is the set of answer functions whose answer at
/// setting `i` is `v`.
fn cylinders(
    fibres: usize,
    base: usize,
    settings: usize,
    prefix: &str,
) -> Vec<(String, Vec<usize>)> {
    let mut out = Vec::new();
    for i in 0..settings {
        let p = base.pow(i as u32);
        for v in 0..base {
            let set: Vec<usize> = (0..fibres).filter(|f| (f / p) % base == v).collect();
            out.push((format!("{prefix}{i}={v}"), set));
        }
    }
    out.push((format!("{prefix}any"), (0..fibres).collect()));
    out
}

/// Can the loose (violated) behaviour set of each class be written as a union of digit cylinders
/// `a_i = v and b_j = w`? Greedy exact cover: take the largest cylinder inside the loose set, repeat.
#[test]
#[ignore]
fn class_mask_cylinders() {
    for scenario in [(2usize, 2, 2, 2), (2, 2, 3, 2), (2, 3, 2, 3), (2, 3, 2, 4)] {
        let (sa, oa, sb, ob) = scenario;
        let fa_n = (oa as usize).pow(sa as u32);
        let fb_n = (ob as usize).pow(sb as u32);
        let classes = gift_wrap_classes(sa, oa, sb, ob);
        let vertices = behaviours(sa, oa, sb, ob);
        let (coordinates, _dim) = affine_coordinates(&vertices);
        let ca = cylinders(fa_n, oa as usize, sa, "a");
        let cb = cylinders(fb_n, ob as usize, sb, "b");
        println!("== {scenario:?}: {} classes, {fa_n}x{fb_n}", classes.len());
        for (ci, ray) in classes.iter().enumerate() {
            let mut loose: std::collections::BTreeSet<(usize, usize)> =
                std::collections::BTreeSet::new();
            for v in 0..vertices.len() {
                let mut s = maph::Frac::zero();
                for k in 0..ray.len() {
                    let x = if k < coordinates[v].len() {
                        coordinates[v][k].clone()
                    } else {
                        maph::Frac::one()
                    };
                    s = s.add(&x.mul(&maph::Frac::new(ray[k], 1)));
                }
                if !s.is_zero() {
                    loose.insert((v / fb_n, v % fb_n));
                }
            }
            // per-row shape: is this row's loose column set empty, one digit cylinder, a complement of one,
            // or something else?
            let mut per_row = std::collections::BTreeMap::new();
            for fa in 0..fa_n {
                let cols: std::collections::BTreeSet<usize> = loose
                    .iter()
                    .filter(|(a, _)| *a == fa)
                    .map(|(_, b)| *b)
                    .collect();
                let all_b: std::collections::BTreeSet<usize> = (0..fb_n).collect();
                let kind = if cols.is_empty() {
                    "empty".to_string()
                } else if cols == all_b {
                    "all".to_string()
                } else if let Some((label, _)) = cb.iter().find(|(_, s)| {
                    s.iter()
                        .copied()
                        .collect::<std::collections::BTreeSet<usize>>()
                        == cols
                }) {
                    format!("{label}")
                } else if let Some((label, _)) = cb.iter().find(|(_, s)| {
                    all_b
                        .difference(&s.iter().copied().collect())
                        .copied()
                        .collect::<std::collections::BTreeSet<usize>>()
                        == cols
                }) {
                    format!("not {label}")
                } else {
                    "other".to_string()
                };
                *per_row.entry(kind).or_insert(0usize) += 1;
            }
            println!("  class {}: row shapes {per_row:?}", ci + 1);
            // greedy exact cover with cylinders
            let mut rest: std::collections::BTreeSet<(usize, usize)> = loose.clone();
            let mut cover: Vec<String> = Vec::new();
            while !rest.is_empty() {
                let mut best: Option<(usize, String)> = None;
                for (la, sa_set) in &ca {
                    for (lb, sb_set) in &cb {
                        // the whole cylinder must lie inside the loose set, not only its intersection
                        // with what is left to cover
                        let all: Vec<(usize, usize)> = sa_set
                            .iter()
                            .flat_map(|a| sb_set.iter().map(move |b| (*a, *b)))
                            .collect();
                        if !all.iter().all(|c| loose.contains(c)) {
                            continue;
                        }
                        let covered = all.iter().filter(|c| rest.contains(c)).count();
                        if covered == 0 {
                            continue;
                        }
                        if best.as_ref().is_none_or(|x| covered > x.0) {
                            best = Some((covered, format!("{la} & {lb}")));
                        }
                    }
                }
                match best {
                    Some((n, label)) => {
                        cover.push(format!("{label} [{n}]"));
                        // remove the covered cells
                        let parts: Vec<&str> = label.split(" & ").collect();
                        let (la, lb) = (parts[0], parts[1]);
                        let sa_set = ca
                            .iter()
                            .find(|x| x.0 == la)
                            .map(|x| x.1.clone())
                            .unwrap_or_default();
                        let sb_set = cb
                            .iter()
                            .find(|x| x.0 == lb)
                            .map(|x| x.1.clone())
                            .unwrap_or_default();
                        for a in &sa_set {
                            for b in &sb_set {
                                rest.remove(&(*a, *b));
                            }
                        }
                    }
                    None => break,
                }
            }
            println!(
                "  class {}: loose {} cells, covered {} cylinders, uncovered {}",
                ci + 1,
                loose.len(),
                cover.len(),
                rest.len()
            );
            if cover.len() <= 8 {
                for c in &cover {
                    println!("      {c}");
                }
            }
        }
    }
}

/// The walk's checkpoint round-trips: a finished walk reloads as the same classes without swinging again.
#[test]
#[ignore]
fn the_checkpoint_resumes_a_finished_walk() {
    let path = "/tmp/maph_ck_resume.txt";
    let _ = std::fs::remove_file(path);
    // SAFETY: this test is single-threaded and runs with --ignored on its own
    unsafe { std::env::set_var("PIVOT_CHECKPOINT", path) };
    unsafe { std::env::set_var("PIVOT_TRACE", "1") };
    let first = gift_wrap_classes(2, 3, 2, 3);
    assert!(
        std::fs::metadata(format!("{path}.2323")).is_ok(),
        "no checkpoint written"
    );
    let second = gift_wrap_classes(2, 3, 2, 3);
    assert_eq!(first, second);
    unsafe { std::env::remove_var("PIVOT_CHECKPOINT") };
    unsafe { std::env::remove_var("PIVOT_TRACE") };
}

/// The grid group's canonical form is the orbit walk's canonical form, and it is cheaper where orbits are big.
#[test]
#[ignore]
fn the_grid_canonical_form_agrees_with_the_orbit_walk() {
    for scenario in [(2usize, 2, 2, 2), (2, 2, 3, 2), (2, 3, 2, 2), (2, 3, 2, 4)] {
        let (sa, oa, sb, ob) = scenario;
        let n = behaviours(sa, oa, sb, ob).len();
        let words = n.div_ceil(64);
        let mut state = 0x243f6a8885a308d3u64;
        for _ in 0..5 {
            let mut mask = vec![0u64; words];
            for w in mask.iter_mut() {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                *w = state ^ (state >> 29);
            }
            if n % 64 != 0 {
                let last = words - 1;
                mask[last] &= (1u64 << (n % 64)) - 1;
            }
            let grid = canonical_mask_by_grid(sa, oa, sb, ob, &mask).expect("grid group");
            let orbit = canonical_mask_by_orbit(sa, oa, sb, ob, &mask);
            assert_eq!(grid, orbit, "{scenario:?}");
        }
    }
    // the target: the positivity tight mask (orbit 64 there), then timing over random masks
    let (sa, oa, sb, ob) = (2usize, 4usize, 2usize, 4usize);
    let n = behaviours(sa, oa, sb, ob).len();
    let words = n.div_ceil(64);
    let fa_n = oa.pow(sa as u32);
    let fb_n = ob.pow(sb as u32);
    let mut positive = vec![!0u64; words];
    for fa in 0..fa_n {
        for fb in 0..fb_n {
            if fa % oa == 0 && fb % ob == 0 {
                let v = fa * fb_n + fb;
                positive[v / 64] &= !(1u64 << (v % 64));
            }
        }
    }
    if n % 64 != 0 {
        let last = words - 1;
        positive[last] &= (1u64 << (n % 64)) - 1;
    }
    let grid = canonical_mask_by_grid(sa, oa, sb, ob, &positive).unwrap();
    let orbit = canonical_mask_by_orbit(sa, oa, sb, ob, &positive);
    assert_eq!(grid, orbit);
    let mut state = 0x13198a2e03707344u64;
    let mut worst = std::time::Duration::ZERO;
    let mut total = std::time::Duration::ZERO;
    for _ in 0..20 {
        let mut mask = vec![0u64; words];
        for w in mask.iter_mut() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *w = state ^ (state >> 31);
        }
        let t = std::time::Instant::now();
        let _ = canonical_mask_by_grid(sa, oa, sb, ob, &mask).unwrap();
        let d = t.elapsed();
        total += d;
        if d > worst {
            worst = d;
        }
    }
    println!(
        "target grid canonical over 20 random masks: mean {:?}, max {:?}",
        total / 20,
        worst
    );
}

// --- the canonicaliser at compile time -------------------------------------------------------------

/// Permutations of `0..n` by counting base-`n` strings and keeping the ones that use each value once.
const fn perm_list(n: usize) -> ([[u8; 4]; 24], usize) {
    let mut out = [[0u8; 4]; 24];
    let mut count = 0usize;
    let mut total = 1usize;
    let mut i = 0usize;
    while i < n {
        total *= n;
        i += 1;
    }
    let mut code = 0usize;
    while code < total {
        let mut p = [0u8; 4];
        let mut c = code;
        let mut used = 0u32;
        let mut ok = true;
        let mut k = 0usize;
        while k < n {
            let v = c % n;
            c /= n;
            if (used >> v) & 1 == 1 {
                ok = false;
            }
            used |= 1 << v;
            p[k] = v as u8;
            k += 1;
        }
        if ok {
            out[count] = p;
            count += 1;
        }
        code += 1;
    }
    (out, count)
}

/// A party's fibre permutations, in `const`: a setting permutation and one outcome permutation per setting.
const fn fibre_perm_list<const FIBRES: usize, const MAX: usize>(
    settings: usize,
    outcomes: usize,
    out: &mut [[u16; FIBRES]; MAX],
) -> usize {
    let (sp, sp_n) = perm_list(settings);
    let (vp, vp_n) = perm_list(outcomes);
    let mut count = 0usize;
    let mut si = 0usize;
    while si < sp_n {
        let mut choices = 1usize;
        let mut i = 0usize;
        while i < settings {
            choices *= vp_n;
            i += 1;
        }
        let mut pick = 0usize;
        while pick < choices {
            let mut code = pick;
            let mut chosen = [0usize; 4];
            let mut k = 0usize;
            while k < settings {
                chosen[k] = code % vp_n;
                code /= vp_n;
                k += 1;
            }
            let mut map = [0u16; FIBRES];
            let mut f = 0usize;
            while f < FIBRES {
                let mut image = 0usize;
                let mut place = 1usize;
                let mut i = 0usize;
                while i < settings {
                    let mut p = 1usize;
                    let mut j = 0usize;
                    while j < sp[si][i] as usize {
                        p *= outcomes;
                        j += 1;
                    }
                    let source = (f / p) % outcomes;
                    image += vp[chosen[i]][source] as usize * place;
                    place *= outcomes;
                    i += 1;
                }
                map[f] = image as u16;
                f += 1;
            }
            out[count] = map;
            count += 1;
            pick += 1;
        }
        si += 1;
    }
    count
}

/// The positivity tight mask: every behaviour except `a0 = 0 and b0 = 0`.
const fn positivity_mask<const W: usize>(
    fibres_a: usize,
    fibres_b: usize,
    outcomes_a: usize,
    outcomes_b: usize,
) -> [u64; W] {
    let mut mask = [0u64; W];
    let mut fa = 0usize;
    while fa < fibres_a {
        let mut fb = 0usize;
        while fb < fibres_b {
            if fa % outcomes_a != 0 || fb % outcomes_b != 0 {
                let v = fa * fibres_b + fb;
                mask[v / 64] |= 1u64 << (v % 64);
            }
            fb += 1;
        }
        fa += 1;
    }
    mask
}

// (2,2,2,2): 4 x 4 behaviours, one word, the parties exchangeable
const ROWS_2222: [[u16; 4]; 8] = {
    let mut out = [[0u16; 4]; 8];
    let n = fibre_perm_list::<4, 8>(2, 2, &mut out);
    assert!(n == 8, "the (2,2) fibre group has order 2! (2!)^2 = 8");
    out
};
const MASK_2222: [u64; 1] = positivity_mask::<1>(4, 4, 2, 2);
const CANON_2222: [u64; 1] =
    canonical_grid_const::<1, 4, 4>(MASK_2222, &ROWS_2222, &ROWS_2222, true);

// (2,2,3,2): 4 Alice x 8 Bob behaviours, one word, the parties differ
const ROWS_2232: [[u16; 4]; 8] = {
    let mut out = [[0u16; 4]; 8];
    let n = fibre_perm_list::<4, 8>(2, 2, &mut out);
    assert!(n == 8);
    out
};
const COLS_2232: [[u16; 8]; 48] = {
    let mut out = [[0u16; 8]; 48];
    let n = fibre_perm_list::<8, 48>(3, 2, &mut out);
    assert!(n == 48, "the (3,2) fibre group has order 3! (2!)^3 = 48");
    out
};
const MASK_2232: [u64; 1] = positivity_mask::<1>(4, 8, 2, 2);
const CANON_2232: [u64; 1] =
    canonical_grid_const::<1, 4, 8>(MASK_2232, &ROWS_2232, &COLS_2232, false);

/// The canonicaliser evaluates at compile time: the const form of the positivity mask's canonical form is a
/// `const` item, and it equals what the orbit walk and the runtime grid form say.
#[test]
fn the_canonical_form_is_a_compile_time_value() {
    let cases: [(&str, Vec<u64>, Vec<u64>, Vec<u64>); 2] = [
        (
            "(2,2,2,2)",
            CANON_2222.to_vec(),
            canonical_mask_by_orbit(2, 2, 2, 2, &MASK_2222),
            canonical_mask_by_grid(2, 2, 2, 2, &MASK_2222).unwrap(),
        ),
        (
            "(2,2,3,2)",
            CANON_2232.to_vec(),
            canonical_mask_by_orbit(2, 2, 3, 2, &MASK_2232),
            canonical_mask_by_grid(2, 2, 3, 2, &MASK_2232).unwrap(),
        ),
    ];
    for (name, at_const, orbit, grid) in cases {
        assert_eq!(
            at_const, orbit,
            "{name}: the const form disagrees with the orbit walk"
        );
        assert_eq!(
            at_const, grid,
            "{name}: the const form disagrees with the runtime grid form"
        );
    }
}
