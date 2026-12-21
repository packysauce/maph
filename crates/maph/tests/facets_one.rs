//! One rung at a time, with the wall clock, so the ladder can be climbed a step per run.

use maph::search::facets::enumerate;
use std::time::Instant;

#[test]
#[ignore]
fn one() {
    let args: Vec<usize> = std::env::var("FACETS_SCENARIO")
        .unwrap_or_else(|_| "2,3,2,4".to_string())
        .split(',')
        .map(|x| x.parse().unwrap())
        .collect();
    let start = Instant::now();
    let run = enumerate(args[0], args[1], args[2], args[3]);
    println!(
        "({},{},{},{}): vertices {} dim {} facets {}  {:.2}s",
        args[0],
        args[1],
        args[2],
        args[3],
        run.vertex_count,
        run.affine_dimension,
        run.facets.len(),
        start.elapsed().as_secs_f64()
    );
}
/// The same rung with the vertex list reversed. For these scenarios that reversal is the outcome-complement
/// mirror: vertex `i` and vertex `n - 1 - i` are related by relabelling each outcome `a -> (outcomes - 1 - a)`.
#[test]
#[ignore]
fn one_reversed() {
    let args: Vec<usize> = std::env::var("FACETS_SCENARIO")
        .unwrap_or_else(|_| "2,3,2,4".to_string())
        .split(',')
        .map(|x| x.parse().unwrap())
        .collect();
    let mut vertices = maph::search::facets::behaviours(args[0], args[1], args[2], args[3]);
    vertices.reverse();
    let (coordinates, dim) = maph::search::facets::affine_coordinates(&vertices);
    let rows: Vec<Vec<maph::Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut row = x.clone();
            row.push(maph::Frac::one());
            row
        })
        .collect();
    let start = std::time::Instant::now();
    let rays = maph::search::facets::extreme_rays(&rows);
    println!(
        "reversed ({},{},{},{}): dim {} facets {}  {:.2}s",
        args[0],
        args[1],
        args[2],
        args[3],
        dim,
        rays.len(),
        start.elapsed().as_secs_f64()
    );
}
