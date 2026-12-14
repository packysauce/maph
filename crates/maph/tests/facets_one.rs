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
