//! The typewriter: one holds the value (the mask), the other smacks it
//! with the (derivative, selector) edit — and the question is which ray
//! candidacies survive. The walk gives the classes and their masks in
//! one basis; each pair's delta is decomposed per-row against the
//! self-derivative of the second mask (the delta row = 0: the skipped
//! registration row; = the derivative row: the applied gel; else: the
//! noise). The clean pairs' census answers how much of the catalog the
//! typewriter writes.
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    // the certified checkpoint: the masks from disk, no re-walk — the
    // census is mask arithmetic (34^2 x 256 cell ops), the DD already
    // ran once and its receipt lives in the file
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let n_classes = masks.len();
    println!(
        "the checkpoint: {} certified masks, zero re-walking",
        n_classes
    );
    let at = |m: &[u64], fa: usize, fb: usize| -> bool {
        let v = fa * 16 + fb;
        m.get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false)
    };
    // the self-derivative of m's fb-row: the row XOR its fa-shift by 1
    let shift_row_m = |m: &[u64], fb: usize| -> u64 {
        let mut row = 0u64;
        for fa in 0..16usize {
            if at(m, fa, fb) {
                row |= 1u64 << fa;
            }
        }
        let shifted = ((row >> 1) | ((row & 1) << 15)) & 0xFFFF;
        row ^ shifted
    };
    let shift_row = |m: &[u64], fb: usize| -> u64 {
        let mut row = 0u64;
        for fa in 0..16usize {
            if at(m, fa, fb) {
                row |= 1u64 << fa;
            }
        }
        let shifted = ((row << 1) | (row >> 15)) & 0xFFFF;
        row ^ shifted
    };
    println!();
    println!("== the pair census: the delta vs the self-derivative ==");
    let mut clean_pairs = 0usize;
    let mut noisy_pairs = 0usize;
    let mut examples = 0usize;
    for i in 0..n_classes {
        for j in 0..n_classes {
            if i == j {
                continue;
            }
            let mut applied_p = 0usize;
            let mut applied_m = 0usize;
            let mut skipped = 0usize;
            let mut noise = 0usize;
            for fb in 0..16usize {
                let mut d_row = 0u64;
                for fa in 0..16usize {
                    if at(&masks[i], fa, fb) != at(&masks[j], fa, fb) {
                        d_row |= 1u64 << fa;
                    }
                }
                let der_p = shift_row(&masks[j], fb);
                let der_m = shift_row_m(&masks[j], fb);
                if d_row == 0 {
                    skipped += 1;
                } else if d_row == der_p {
                    applied_p += 1;
                } else if d_row == der_m {
                    applied_m += 1;
                } else {
                    noise += 1;
                }
            }
            if noise == 0 && applied_p + applied_m > 0 {
                clean_pairs += 1;
                if examples < 12 {
                    examples += 1;
                    println!(
                        "  c{} -> c{}: the derivative edit (+ on {}, - on {}) of 16 rows, {} skipped (the registration holes)",
                        i, j, applied_p, applied_m, skipped
                    );
                }
            } else if noise > 0 {
                noisy_pairs += 1;
            }
        }
    }
    println!(
        "(the clean derivative pairs: {}; the pairs with row noise: {})",
        clean_pairs, noisy_pairs
    );
    println!();
    println!("== the edge test: c17 vs c18's delta cells ==");
    let mut edge_ok = 0usize;
    let mut edge_bad = 0usize;
    for fa in 0..16usize {
        for fb in 0..16usize {
            let d = at(&masks[17], fa, fb) != at(&masks[18], fa, fb);
            if !d {
                continue;
            }
            let agree = |a: i64, b: i64| -> bool {
                if a < 0 || b < 0 || a > 15 || b > 15 {
                    return false;
                }
                at(&masks[17], a as usize, b as usize) == at(&masks[18], a as usize, b as usize)
            };
            let n = agree(fa as i64 - 1, fb as i64)
                || agree(fa as i64 + 1, fb as i64)
                || agree(fa as i64, fb as i64 - 1)
                || agree(fa as i64, fb as i64 + 1);
            if n {
                edge_ok += 1;
            } else {
                edge_bad += 1;
            }
        }
    }
    println!(
        "the delta cells adjacent to an agreement cell: {} of 24 ({} interior-isolated)",
        edge_ok, edge_bad
    );
    let mut row_counts = [0usize; 16];
    let mut col_counts = [0usize; 16];
    for fa in 0..16usize {
        for fb in 0..16usize {
            if at(&masks[17], fa, fb) != at(&masks[18], fa, fb) {
                row_counts[fb] += 1;
                col_counts[fa] += 1;
            }
        }
    }
    println!("the delta per fb-row: {:?}", row_counts);
    println!("the delta per fa-col: {:?}", col_counts);
}
