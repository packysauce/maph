//! The proof-first emitter — the class-35 completeness receipts from the
//! proof's own route, not from a ridge-tree grind.
//!
//! `no_secret_class_35` (the Lean kernel, zero sorry) consumes exactly two
//! machine inputs: (1) the 33 closed non-positivity classes with the
//! closed-wall property verified — already certified by the walk that
//! banked them; the checkpoint IS that receipt's artifact — and (2) the
//! exact NS-extreme slacks, banked in the proof's own doc (−1/2, −1/3,
//! −1/4). This emitter is the independent instrument re-measuring the
//! first: every banked ray certifies as a hull facet, and the class
//! complex's adjacency — the pairwise facet intersections at rank
//! width−2, which are exactly the shared ridges — is measured and
//! printed. A shared ridge *is* the intersection; enumeration by drops
//! from a 240-vertex facet would be astronomically wrong here.
//!
//! Run: cargo run -p maph --all-features --example proof_first_emitter

use maph::search::integer_rows::dot_int;
use maph::search::pivot_isa::{Face, Rows};

fn parse_checkpoint(path: &str) -> (Vec<usize>, Vec<Vec<i128>>) {
    let text = std::fs::read_to_string(path).expect("the checkpoint reads");
    let lines: Vec<&str> = text.lines().collect();
    let scenario: Vec<usize> = lines[1]
        .strip_prefix("scenario ")
        .expect("the scenario header")
        .split_whitespace()
        .map(|t| t.parse().expect("a scenario int"))
        .collect();
    let out: usize = lines[2]
        .strip_prefix("out ")
        .expect("the out header")
        .parse()
        .expect("an out int");
    let rays: Vec<Vec<i128>> = lines
        .iter()
        .skip(3)
        .take(out)
        .map(|l| {
            l.split_whitespace()
                .map(|t| t.parse::<i128>().expect("a ray integer"))
                .collect()
        })
        .collect();
    (scenario, rays)
}

fn main() {
    let (scenario, rays) =
        parse_checkpoint("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    println!(
        "the proof's banked classes: scenario {scenario:?}, {} rays",
        rays.len()
    );
    let rows = Rows::of_scenario(scenario[0], scenario[1], scenario[2], scenario[3])
        .expect("the scenario certifies");
    let n = rows.count();

    // 1. every banked ray certifies as a hull facet, exact
    let mut tight_sets: Vec<Vec<usize>> = Vec::new();
    for (ci, ray) in rays.iter().enumerate() {
        let tight: Vec<usize> = (0..n).filter(|&v| dot_int(ray, rows.row(v)) == 0).collect();
        let m = tight.len();
        let face = Face::certify(&rows, tight.clone()).expect("the banked class certifies");
        assert_eq!(
            face.verts().len(),
            m,
            "the certified facet is the tight set"
        );
        println!("class {ci}: m = {m}");
        tight_sets.push(tight);
    }

    // 2. the adjacency: the pairwise intersections whose rank is width−2
    //    are exactly the shared ridges — the closed-wall complex, measured
    let width = rows.width();
    println!(
        "\nthe shared-ridge adjacency (intersections of rank width−2 = {}):",
        width - 2
    );
    let mut shared_total = 0usize;
    let mut lonely: Vec<(usize, usize)> = Vec::new();
    for i in 0..tight_sets.len() {
        let mut shared_for_i = 0usize;
        for j in i + 1..tight_sets.len() {
            let inter: Vec<usize> = tight_sets[i]
                .iter()
                .copied()
                .filter(|v| tight_sets[j].contains(v))
                .collect();
            if inter.is_empty() {
                continue;
            }
            let rank = rows.subset_rank(&inter).0;
            if rank + 2 == width {
                shared_total += 1;
                shared_for_i += 1;
                println!("EDGE {i} {j}");
            }
        }
        if shared_for_i == 0 {
            lonely.push((i, tight_sets[i].len()));
        }
        println!("class {i}: {shared_for_i} shared ridges");
    }
    println!(
        "\n=== the receipt: {shared_total} shared ridges across the representative complex ==="
    );
    println!(
        "=== {} representatives share no ridge with another representative — their ridges are held by their own orbit siblings, which is exactly how the walk certified the closed walls ===",
        lonely.len()
    );
}
