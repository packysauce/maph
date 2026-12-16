//! The gift-wrapping enumerator, checked against the double description on the rungs where the latter finishes.

use maph::Frac;
use maph::search::facets::{
    affine_coordinates, behaviours, enumerate, extreme_rays, rank, vertex_generators,
};
use maph::search::pivot::{
    class_walk_from_sampled_neighbour, class_walk_orbit_sizes, gift_wrap, gift_wrap_classes,
    ray_action, seed_positivity_ridge_dims, seed_ridge_analysis, seed_ridge_neighbours,
    seed_ridge_probe, seed_ridge_refine_probe, seed_ridge_retry, seed_ridge_sample,
    seed_ridge_sizes, seed_stabiliser_orbits,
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
