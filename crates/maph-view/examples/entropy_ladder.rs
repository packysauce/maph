//! The entropy ladder: the classes ordered by mask fragmentation.
//! Patrick's read of the geography: "16 look comet-hit, c27 the
//! middle, c15 the least entropic" (corrected from c16). The census:
//! (1) the run-count gradient with the ids — is the comet set exactly
//! 16, and where do c15/c16/c27 rank? (2) the distance-to-c15 layers
//! (the certified descent tree's own similarity ordering) — how do
//! the two orderings compare? (3) do the class NUMBERS carry the
//! gradient, or is the id order a different axis?
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

fn main() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let n = masks.len();
    let popcount = |m: &[u64]| -> usize { m.iter().map(|w| w.count_ones() as usize).sum() };
    let runs_of = |m: &[u64]| -> usize {
        let mut runs = 0usize;
        let mut prev = false;
        for v in 0..256usize {
            let lit = m
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false);
            if lit && !prev {
                runs += 1;
            }
            prev = lit;
        }
        runs
    };
    let ham = |i: usize, j: usize| -> usize {
        masks[i]
            .iter()
            .zip(masks[j].iter())
            .map(|(a, b)| (a ^ b).count_ones() as usize)
            .sum()
    };

    // (1) the run-count gradient
    let mut by_runs: Vec<(usize, usize, usize)> = (0..n)
        .map(|c| (runs_of(&masks[c]), c, popcount(&masks[c])))
        .collect();
    by_runs.sort();
    println!("== 1. the entropy ladder (the run-count gradient) ==");
    for (rank, &(runs, c, pc)) in by_runs.iter().enumerate() {
        println!(
            "  {:>2}. c{:>2}  runs {:>2}  lit {:>3}",
            rank + 1,
            c,
            runs,
            pc
        );
    }
    let comet: Vec<usize> = by_runs
        .iter()
        .filter(|&&(runs, _, _)| runs >= 43)
        .map(|&(_, c, _)| c)
        .collect();
    println!(
        "  the comet set (runs >= 43): {} classes {:?}",
        comet.len(),
        comet
    );
    let rank_of = |c: usize| by_runs.iter().position(|&(_, x, _)| x == c).unwrap() + 1;
    println!(
        "  the ranks: c15 = {} (the pole), c16 = {}, c27 = {} (the middle?)",
        rank_of(15),
        rank_of(16),
        rank_of(27)
    );

    // (2) the distance-to-c15 layers (the descent tree's ordering)
    let mut by_dist: Vec<(usize, usize)> = (0..n).map(|c| (ham(c, 15), c)).collect();
    by_dist.sort();
    println!();
    println!("== 2. the similarity ordering: the Hamming layers to c15 ==");
    for (d, c) in &by_dist {
        print!("  d{:>3} c{}", d, c);
    }
    println!();

    // (3) the id order vs the entropy order: the Spearman-ish check
    let mut num = 0.0f64;
    let mut den = 0.0f64;
    let mean_c = (n - 1) as f64 / 2.0;
    for c in 0..n {
        let a = c as f64 - mean_c;
        let b = rank_of(c) as f64 - mean_c;
        num += a * b;
        den += a * a;
    }
    println!();
    println!("== 3. does the id order carry the entropy gradient? ==");
    println!(
        "  the Spearman rho between the class id and the run rank: {:.3}",
        num / den
    );
    // the runs' profile along the id order: the coarse geography
    let thirds = [
        ("the ids 0-10", 0usize, 11),
        ("the ids 11-22", 11, 23),
        ("the ids 23-33", 23, 34),
    ];
    for (name, lo, hi) in thirds {
        let rs: Vec<usize> = (lo..hi).map(|c| runs_of(&masks[c])).collect();
        let mean = rs.iter().sum::<usize>() as f64 / rs.len() as f64;
        println!("  {}: the mean runs {:.1}", name, mean);
    }
}
