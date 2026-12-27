//! The permutation probe: Patrick reads the geography panels as
//! "just permutations/combinations — the top row of c16, c5: various
//! combinations of colors spanning 1 row, then the next, then a
//! third." The test: extract each class's 16 row-patterns (the row's
//! lit vector over the fb columns), count the DISTINCT patterns, and
//! print the repetition sequence — if the masks are combinatorial,
//! the vocabulary is small and the rows permute it. The block-level
//! view: each (a0,b1) block's four rows as 4-bit b0-patterns — the
//! digit-level alphabet the permutations draw from.
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

fn main() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let at = |m: &[u64], fa: usize, fb: usize| -> bool {
        let v = fa * 16 + fb;
        m.get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false)
    };

    for c in [16usize, 5, 0] {
        let m = &masks[c];
        // the 16 row-patterns as 16-bit words
        let mut rows: Vec<u16> = Vec::new();
        for fa in 0..16usize {
            let mut w = 0u16;
            for fb in 0..16usize {
                if at(m, fa, fb) {
                    w |= 1 << fb;
                }
            }
            rows.push(w);
        }
        // the distinct vocabulary and the repetition sequence
        let mut vocab: Vec<u16> = Vec::new();
        let mut seq: Vec<usize> = Vec::new();
        for &w in &rows {
            let k = match vocab.iter().position(|&v| v == w) {
                Some(k) => k,
                None => {
                    vocab.push(w);
                    vocab.len() - 1
                }
            };
            seq.push(k);
        }
        println!(
            "== c{}: {} distinct row-patterns across 16 rows ==",
            c,
            vocab.len()
        );
        for (fa, &k) in seq.iter().enumerate() {
            println!(
                "  row {:>2}: P{:<3} {:04x}  {:>3} lit",
                fa,
                k,
                rows[fa],
                rows[fa].count_ones()
            );
        }
        // the 4-bit b0 alphabet at the block level: for each (a0, b1)
        // block, the four a1-rows' b0 patterns; the distinct set
        let mut alpha: Vec<u8> = Vec::new();
        for a0 in 0..4usize {
            for b1 in 0..4usize {
                for a1 in 0..4usize {
                    let fa = a0 * 4 + a1;
                    let mut p = 0u8;
                    for b0 in 0..4usize {
                        if at(m, fa, b1 * 4 + b0) {
                            p |= 1 << b0;
                        }
                    }
                    if !alpha.contains(&p) {
                        alpha.push(p);
                    }
                }
            }
        }
        let mut alpha_sorted = alpha.clone();
        alpha_sorted.sort();
        let alpha_s: Vec<String> = alpha_sorted.iter().map(|p| format!("{:04b}", p)).collect();
        println!(
            "  the block-level b0 alphabet: {} distinct 4-bit patterns {:?}",
            alpha.len(),
            alpha_s
        );
        println!();
    }

    // the vocabulary census, all 34 classes: the combinatorial entropy
    println!("== the vocabulary census: distinct row-patterns per class ==");
    let mut census: Vec<(usize, usize, usize)> = (0..masks.len())
        .map(|c| {
            let mut rows: Vec<u16> = Vec::new();
            for fa in 0..16usize {
                let mut w = 0u16;
                for fb in 0..16usize {
                    if at(&masks[c], fa, fb) {
                        w |= 1 << fb;
                    }
                }
                rows.push(w);
            }
            rows.sort();
            rows.dedup();
            let runs = runs_of(&masks[c], 256).len();
            (rows.len(), c, runs)
        })
        .collect();
    census.sort();
    for (vocab, c, runs) in &census {
        println!(
            "  c{:>2}: the vocabulary {} (the run count {})",
            c, vocab, runs
        );
    }
}

fn runs_of(mask: &[u64], total: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for v in 0..total {
        let lit = mask
            .get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false);
        if lit && start.is_none() {
            start = Some(v);
        }
        if !lit && start.is_some() {
            out.push((start.unwrap(), v - start.unwrap()));
            start = None;
        }
    }
    if let Some(s) = start {
        out.push((s, total - s));
    }
    out
}
