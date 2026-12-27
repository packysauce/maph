//! The state graph's profile: the 34x34 Hamming distance matrix over
//! the certified masks — each state's sorted outbound delta sizes, the
//! gap after the sixth, and the nearest-neighbor structure. The
//! question: is the "6 outbound edges" of the debugger's display a
//! structural constant (the trit's six unit-phases showing through)
//! or the UI's cap?
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let n = masks.len();
    // the Hamming matrix
    let ham = |i: usize, j: usize| -> usize {
        masks[i]
            .iter()
            .zip(masks[j].iter())
            .map(|(a, b)| (a ^ b).count_ones() as usize)
            .sum()
    };
    println!("== the per-state sorted outbound deltas (the first 8) ==");
    let mut gap_ratios: Vec<f64> = Vec::new();
    for i in 0..n {
        let mut row: Vec<usize> = (0..n).filter(|&j| j != i).map(|j| ham(i, j)).collect();
        row.sort();
        let d6 = row[5];
        let d7 = row[6];
        let ratio = d7 as f64 / d6.max(1) as f64;
        gap_ratios.push(ratio);
        println!(
            "c{:>2}: {:>3} {:>3} {:>3} {:>3} {:>3} {:>3} | {:>3} {:>3}  (d7/d6 = {:.2})",
            i, row[0], row[1], row[2], row[3], row[4], row[5], row[6], row[7], ratio
        );
    }
    // the gap verdict: how many states have a real jump after the 6th?
    let clean = gap_ratios.iter().filter(|&&r| r >= 1.15).count();
    println!(
        "\nthe states with a >= 15% jump after the 6th neighbor: {} of {}",
        clean, n
    );
    println!("the median gap ratio: {:.3}", {
        let mut g = gap_ratios.clone();
        g.sort_by(|a, b| a.partial_cmp(b).unwrap());
        g[g.len() / 2]
    });
    // the global distance stats
    let mut all: Vec<usize> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            all.push(ham(i, j));
        }
    }
    all.sort();
    println!(
        "the 561 pairwise distances: min {} p25 {} median {} p75 {} max {}",
        all[0],
        all[all.len() / 4],
        all[all.len() / 2],
        all[3 * all.len() / 4],
        all[all.len() - 1]
    );
}
