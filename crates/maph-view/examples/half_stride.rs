//! Spike 008 — the half-stride census: does the pile-up zone between
//! adjacent cells carry class-relevant structure, or is it pure carry
//! noise? The tape = the 34 classes in the funnel order; the
//! untangle = each mask as the 256-bit array (the v-order). Two
//! readings of the intermediate:
//!   1. the even/odd intermediate: the even bits from cell i, the odd
//!      bits from cell i+1 — the literal half-half interleave. Under
//!      independence its popcount = the parents' mean; the DEVIATION
//!      is the correlation signal (the pile-up's structure).
//!   2. the AND overlap: the bits where BOTH cells are lit — the
//!      reach-in zone's mass.
//! The nascent-class test: the intermediate's nearest-class Hamming
//! distance vs the parents' own nearest distances — does the
//! intermediate sit nearer a real class than its parents do?
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

fn main() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let n = masks.len();
    let goal = 15usize;
    let ham_bits = |a: &[u64], b: &[u64]| -> usize {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x ^ y).count_ones() as usize)
            .sum()
    };
    let pop = |a: &[u64]| -> usize { a.iter().map(|w| w.count_ones() as usize).sum() };
    let runs_of = |a: &[u64]| -> usize {
        let mut runs = 0usize;
        let mut prev = false;
        for v in 0..256usize {
            let lit = a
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
    let vocab_of = |a: &[u64]| -> usize {
        let mut rows: Vec<u16> = (0..16usize)
            .map(|fa| {
                let mut w = 0u16;
                for fb in 0..16usize {
                    let v = fa * 16 + fb;
                    if a.get(v / 64)
                        .map(|w| (w >> (v % 64)) & 1 == 1)
                        .unwrap_or(false)
                    {
                        w |= 1 << fb;
                    }
                }
                w
            })
            .collect();
        rows.sort();
        rows.dedup();
        rows.len()
    };
    // the funnel order
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&c| (ham_bits(&masks[c], &masks[goal]), runs_of(&masks[c]), c));
    // the nearest-class distance for ANY 256-bit word (the nascent test)
    let nearest = |a: &[u64]| -> (usize, usize) {
        let mut best = usize::MAX;
        let mut arg = 0usize;
        for (c, m) in masks.iter().enumerate() {
            let d = ham_bits(a, m);
            if d < best {
                best = d;
                arg = c;
            }
        }
        (best, arg)
    };

    println!("== spike 008: the half-stride census (the funnel-adjacent pairs) ==");
    let mut dev_sum = 0.0f64;
    let mut dev_abs = 0.0f64;
    let mut nascent_wins = 0usize;
    let mut pairs = 0usize;
    for w in 0..(n - 1) {
        let (a, b) = (order[w], order[w + 1]);
        // 1. the even/odd intermediate
        let mut inter = vec![0u64; 4];
        for v in 0..256usize {
            let bit = if v % 2 == 0 {
                masks[a]
                    .get(v / 64)
                    .map(|x| (x >> (v % 64)) & 1 == 1)
                    .unwrap_or(false)
            } else {
                masks[b]
                    .get(v / 64)
                    .map(|x| (x >> (v % 64)) & 1 == 1)
                    .unwrap_or(false)
            };
            if bit {
                inter[v / 64] |= 1 << (v % 64);
            }
        }
        let expected = (pop(&masks[a]) + pop(&masks[b])) as f64 / 2.0;
        let deviation = pop(&inter) as f64 - expected;
        dev_sum += deviation;
        dev_abs += deviation.abs();
        let (d_int, arg_int) = nearest(&inter);
        let (d_a, _) = nearest(&masks[a]);
        let (d_b, _) = nearest(&masks[b]);
        let nascent = d_int < d_a.min(d_b);
        if nascent {
            nascent_wins += 1;
        }
        pairs += 1;
        if w < 8 || nascent {
            println!(
                "  c{}-c{}: the intermediate lit {} (the parents' mean {:.1}, the deviation {:+.1}); the runs {} (the parents {} and {}); the nearest class c{} at d{} (the parents' nearest: {}, {})",
                a,
                b,
                pop(&inter),
                expected,
                deviation,
                runs_of(&inter),
                runs_of(&masks[a]),
                runs_of(&masks[b]),
                arg_int,
                d_int,
                d_a,
                d_b
            );
        }
    }
    println!(
        "  the correlation signal: the mean deviation {:+.2}, the mean |deviation| {:.2} over {} pairs (0 = the parents' bits uncorrelated across the even/odd split)",
        dev_sum / pairs as f64,
        dev_abs / pairs as f64,
        pairs
    );
    println!(
        "  the nascent-class test: {} of {} intermediates sit NEARER a real class than both parents",
        nascent_wins, pairs
    );

    // 2. the AND overlap: the reach-in zone's mass
    println!();
    println!("== the AND overlap (the reach-in zone) ==");
    let mut and_total = 0usize;
    for w in 0..(n - 1) {
        let (a, b) = (order[w], order[w + 1]);
        let mut both = vec![0u64; 4];
        for i in 0..4 {
            both[i] = masks[a][i] & masks[b][i];
        }
        and_total += pop(&both);
    }
    println!(
        "  the total AND mass across the {} funnel-adjacent pairs: {} (the mean {:.1} per pair; the pure-noise expectation would be pop_a*pop_b/256 per pair)",
        n - 1,
        and_total,
        and_total as f64 / (n - 1) as f64
    );
    // the noise expectation computed honestly
    let mut noise = 0.0f64;
    for w in 0..(n - 1) {
        let (a, b) = (order[w], order[w + 1]);
        noise += pop(&masks[a]) as f64 * pop(&masks[b]) as f64 / 256.0;
    }
    println!("  the independence expectation total: {:.1}", noise);
}
