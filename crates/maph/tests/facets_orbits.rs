//! The symmetry group on the vertices, its orbits, and whether an orbit-respecting row order beats the
//! natural one in the double description.

use maph::orbit::{orbit_count, orbit_size, orbits};
use std::time::Instant;

/// A scenario: (settings_a, outcomes_a, settings_b, outcomes_b).
type Scenario = (usize, usize, usize, usize);

/// Vertex order matches `search::facets::behaviours`: `f * outcomes_b^settings_b + g`.
fn vertex_index(scenario: Scenario, f: usize, g: usize) -> usize {
    f * scenario.3.pow(scenario.2 as u32) + g
}

fn fibres(scenario: Scenario) -> (usize, usize) {
    (
        scenario.1.pow(scenario.0 as u32),
        scenario.3.pow(scenario.2 as u32),
    )
}

/// The answer function `x -> outcome` read out of the mixed-radix number `f`.
fn answer(number: usize, outcomes: usize, setting: usize) -> usize {
    (number / outcomes.pow(setting as u32)) % outcomes
}

fn with_answer(number: usize, outcomes: usize, setting: usize, value: usize) -> usize {
    let place = outcomes.pow(setting as u32);
    let old = (number / place) % outcomes;
    if value >= old {
        number + (value - old) * place
    } else {
        number - (old - value) * place
    }
}

fn permute_answers(number: usize, outcomes: usize, settings: usize, image: &[usize]) -> usize {
    let mut out = number;
    for x in 0..settings {
        out = with_answer(out, outcomes, x, image[answer(number, outcomes, x)]);
    }
    out
}

fn permutations(n: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut current: Vec<usize> = (0..n).collect();
    fn rec(k: usize, current: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if k == current.len() {
            out.push(current.clone());
            return;
        }
        for i in k..current.len() {
            current.swap(k, i);
            rec(k + 1, current, out);
            current.swap(k, i);
        }
    }
    rec(0, &mut current, &mut out);
    out
}

/// Generators of G as permutations of the vertex indices: settings relabels, per-setting outcome relabels,
/// party exchange.
fn generators(scenario: Scenario) -> Vec<Vec<usize>> {
    let (sa, oa, sb, ob) = scenario;
    let (fa, fb) = fibres(scenario);
    let n = fa * fb;
    let mut gens = Vec::new();

    // outcome relabels for Alice, one setting at a time
    for x in 0..sa {
        for sigma in permutations(oa) {
            let mut g = vec![0usize; n];
            for f in 0..fa {
                for gg in 0..fb {
                    let f2 = permute_answers(f, oa, sa, &sigma);
                    g[vertex_index(scenario, f, gg)] = vertex_index(scenario, f2, gg);
                }
            }
            gens.push(g);
        }
    }
    // outcome relabels for Bob
    for y in 0..sb {
        for sigma in permutations(ob) {
            let mut g = vec![0usize; n];
            for f in 0..fa {
                for gg in 0..fb {
                    let g2 = permute_answers(gg, ob, sb, &sigma);
                    g[vertex_index(scenario, f, gg)] = vertex_index(scenario, f, g2);
                }
            }
            gens.push(g);
            break; // one setting relabel is enough for the orbit sweep: the orbit is the same for all y
        }
    }
    // setting swaps
    if sa == 2 {
        let mut g = vec![0usize; n];
        for f in 0..fa {
            for gg in 0..fb {
                // swap the two settings' answers
                let a0 = answer(f, oa, 0);
                let a1 = answer(f, oa, 1);
                let mut f2 = f;
                f2 = with_answer(f2, oa, 0, a1);
                f2 = with_answer(f2, oa, 1, a0);
                g[vertex_index(scenario, f, gg)] = vertex_index(scenario, f2, gg);
            }
        }
        gens.push(g);
    }
    if sb == 2 {
        let mut g = vec![0usize; n];
        for f in 0..fa {
            for gg in 0..fb {
                let b0 = answer(gg, ob, 0);
                let b1 = answer(gg, ob, 1);
                let mut g2 = gg;
                g2 = with_answer(g2, ob, 0, b1);
                g2 = with_answer(g2, ob, 1, b0);
                g[vertex_index(scenario, f, gg)] = vertex_index(scenario, f, g2);
            }
        }
        gens.push(g);
    }
    if scenario.1 == scenario.3 && sa == sb {
        let mut g = vec![0usize; n];
        for f in 0..fa {
            for gg in 0..fb {
                g[vertex_index(scenario, f, gg)] = vertex_index(scenario, gg, f);
            }
        }
        gens.push(g);
    }
    gens
}

/// The orbits of G on the vertices, as lists of vertex indices (runtime sizes, so a hand union sweep).
fn orbit_classes(scenario: Scenario) -> Vec<Vec<usize>> {
    let gens = generators(scenario);
    let (fa, fb) = fibres(scenario);
    let n = fa * fb;
    let mut rep: Vec<usize> = (0..n).collect();
    let mut changed = true;
    while changed {
        changed = false;
        for g in &gens {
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

fn time_order(scenario: Scenario, order: &[usize]) -> (usize, f64) {
    use maph::Frac;
    use maph::search::facets::{affine_coordinates, behaviours, extreme_rays};
    use std::time::Instant;
    let vertices = behaviours(scenario.0, scenario.1, scenario.2, scenario.3);
    let permuted: Vec<Vec<i128>> = order.iter().map(|i| vertices[*i].clone()).collect();
    let (coordinates, _dim) = affine_coordinates(&permuted);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut row = x.clone();
            row.push(Frac::one());
            row
        })
        .collect();
    let start = Instant::now();
    let rays = extreme_rays(&rows);
    (rays.len(), start.elapsed().as_secs_f64())
}

#[test]
#[ignore]
fn orbit_sizes() {
    for scenario in [(2usize, 2, 2, 2), (2, 4, 2, 4)] {
        let gens = generators(scenario);
        let classes = orbit_classes(scenario);
        let (fa, fb) = fibres(scenario);
        let n = fa * fb;
        let mut sizes: Vec<usize> = classes.iter().map(|c| c.len()).collect();
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        println!(
            "{scenario:?}: {} vertices, {} generators, {} orbits, sizes {sizes:?}",
            n,
            gens.len(),
            classes.len()
        );
    }
}

#[test]
#[ignore]
fn orbit_row_order() {
    // (2,3,2,3): 81 vertices, dim 24, 1116 facets. natural order 0.18s; random order 4-11s.
    let scenario = (2usize, 3, 2, 3);
    let n = 81usize;
    let identity: Vec<usize> = (0..n).collect();
    println!("identity    {:?}", time_order(scenario, &identity));

    let classes = orbit_classes(scenario);
    let mut sizes: Vec<usize> = classes.iter().map(|c| c.len()).collect();
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    println!("orbit sizes {sizes:?}");

    let mut desc = classes.clone();
    desc.sort_by_key(|c| std::cmp::Reverse(c.len()));
    let order_desc: Vec<usize> = desc.iter().flatten().cloned().collect();
    println!("orbits desc {:?}", time_order(scenario, &order_desc));

    let mut asc = classes.clone();
    asc.sort_by_key(|c| c.len());
    let order_asc: Vec<usize> = asc.iter().flatten().cloned().collect();
    println!("orbits asc  {:?}", time_order(scenario, &order_asc));
}
