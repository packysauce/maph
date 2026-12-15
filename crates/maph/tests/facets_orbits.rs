//! The symmetry group on the vertices, its orbits, and the facet classes they give.

use maph::search::facets::{facet_orbits, vertex_generators};
use std::collections::HashSet;

/// The orbits of the group on the vertices, as lists of vertex indices.
fn orbit_classes(n: usize, gens: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut rep: Vec<usize> = (0..n).collect();
    let mut changed = true;
    while changed {
        changed = false;
        for g in gens {
            for i in 0..n {
                let other = g[i];
                if rep[other] < rep[i] {
                    rep[i] = rep[other];
                    changed = true;
                }
                if rep[i] < rep[other] {
                    rep[other] = rep[i];
                    changed = true;
                }
            }
        }
    }
    let mut classes: Vec<Vec<usize>> = Vec::new();
    for i in 0..n {
        if rep[i] == i {
            classes.push((0..n).filter(|j| rep[*j] == i).collect());
        }
    }
    classes
}

/// The order of the group the generators close to (small scenarios only: this enumerates every element).
fn group_order(n: usize, gens: &[Vec<usize>]) -> usize {
    let compose = |a: &[usize], b: &[usize]| -> Vec<usize> { (0..n).map(|i| a[b[i]]).collect() };
    let mut identity: Vec<usize> = (0..n).collect();
    let mut seen: HashSet<Vec<usize>> = HashSet::new();
    let mut stack: Vec<Vec<usize>> = vec![identity.clone()];
    seen.insert(identity.clone());
    while let Some(current) = stack.pop() {
        for g in gens {
            let product = compose(g, &current);
            if seen.insert(product.clone()) {
                stack.push(product);
            }
        }
    }
    identity.clear();
    seen.len()
}

#[test]
fn the_vertex_orbits_are_the_known_ones() {
    // The site's group: per-setting outcome relabels, setting relabels, party exchange.
    // Per-setting outcome relabels reach every answer function, so the action is transitive on the vertices.
    let cases: [((usize, usize, usize, usize), Vec<usize>); 2] =
        [((2, 2, 2, 2), vec![16]), ((2, 4, 2, 4), vec![256])];
    for (scenario, expected) in cases {
        let gens = vertex_generators(scenario.0, scenario.1, scenario.2, scenario.3);
        let vertices = scenario.1.pow(scenario.0 as u32) * scenario.3.pow(scenario.2 as u32);
        let classes = orbit_classes(vertices, &gens);
        let mut sizes: Vec<usize> = classes.iter().map(|c| c.len()).collect();
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        assert_eq!(sizes, expected, "vertex orbits of {scenario:?}");
    }
}

#[test]
fn the_small_group_has_order_128() {
    // |G| = sa! sb! (oa!)^sa (ob!)^sb 2 = 2 * 2 * 2^2 * 2^2 * 2 = 128.
    let gens = vertex_generators(2, 2, 2, 2);
    assert_eq!(group_order(16, &gens), 128);
}

#[test]
fn the_small_polytope_has_two_facet_classes() {
    // The rule-generated facets split 16 positivity + 8 correlation; the enumeration must give the same split.
    let sizes = facet_orbits(2, 2, 2, 2);
    assert_eq!(sizes.iter().sum::<usize>(), 24, "24 facets");
    assert_eq!(sizes, vec![16, 8], "two facet classes, of 16 and 8");
}

#[test]
#[ignore]
fn facet_class_ladder() {
    for scenario in [
        (2usize, 2, 2, 2),
        (2, 2, 3, 2),
        (2, 3, 2, 2),
        (2, 4, 2, 2),
        (2, 2, 3, 3),
        (2, 3, 2, 3),
        (2, 2, 4, 3),
    ] {
        let sizes = facet_orbits(scenario.0, scenario.1, scenario.2, scenario.3);
        println!(
            "{scenario:?}: {} facets in {} classes, sizes {sizes:?}",
            sizes.iter().sum::<usize>(),
            sizes.len()
        );
    }
}
