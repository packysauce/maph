//! Row order is now a free optimisation parameter (correctness no longer depends on it).
//! Survey structured orders against the natural one.

use maph::Frac;
use maph::search::facets::{affine_coordinates, behaviours, extreme_rays};
use std::time::Instant;

fn time_order(scenario: (usize, usize, usize, usize), order: &[usize]) -> (usize, f64) {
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
fn structured_orders() {
    // (sa, oa, sb, ob) = (2, 3, 2, 3): f in 0..9 outer, g in 0..9 inner.  81 vertices, dim 24, 1116 facets.
    let scenario = (2usize, 3, 2, 3);
    let n = 81usize;
    let f_count = 9usize;

    let identity: Vec<usize> = (0..n).collect();
    let reversed: Vec<usize> = (0..n).rev().collect();
    // g-major instead of f-major
    let swapped: Vec<usize> = (0..n)
        .map(|i| (i % f_count) * f_count + (i / f_count))
        .collect();
    println!("identity  {:?}", time_order(scenario, &identity));
    println!("reversed  {:?}", time_order(scenario, &reversed));
    println!("swapped   {:?}", time_order(scenario, &swapped));
}
