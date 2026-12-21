//! Bench: two adjacency tests over the same pairs — the witness scan over the shortest posting list, and the
//! transposed-bitset AND over rows (rows as coordinates, live rays as bits). Verdicts must agree; timings and
//! work counts are printed for comparison. Scenario from `ADJ_BENCH_SCENARIO` (default `2,2,3,2`), pairs capped
//! at ~20000 by striding.

use maph::number::frac::Frac;
use maph::search::facets::{WORDS, affine_coordinates, behaviours, integer_ray, sweep_state};

fn dot(a: &[i128], r: &[i128]) -> i128 {
    a.iter().zip(r.iter()).map(|(x, y)| x * y).sum()
}

fn contains_words(a: &[u64; WORDS], inter: &[u64; WORDS], words: usize) -> bool {
    (0..words).all(|w| (a[w] & inter[w]) == inter[w])
}

#[test]
fn scan_and_bitset_adjacency_agree() {
    let scenario = std::env::var("ADJ_BENCH_SCENARIO").unwrap_or_else(|_| "2,2,3,2".to_string());
    let parts: Vec<usize> = scenario.split(',').map(|s| s.parse().unwrap()).collect();
    let (sa, oa, sb, ob) = (parts[0], parts[1], parts[2], parts[3]);
    let vertices = behaviours(sa, oa, sb, ob);
    let (coordinates, dim) = affine_coordinates(&vertices);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let d = dim + 1;
    let pending = rows.len() - d;
    let m = d + pending * 3 / 4;
    let (rays, masks, done, _) = sweep_state(&rows, m, 1_000_000);
    let live = rays.len();
    let next_row = (0..rows.len())
        .find(|i| !done.contains(i))
        .expect("a row is pending");
    let words = {
        let top = rows.len() - 1;
        top / 64 + 1
    };
    eprintln!(
        "rung ({sa},{oa},{sb},{ob}): dim {dim}, rows {}, live rays {live}, words {words}, next row {next_row}",
        rows.len()
    );

    // posting lists over the rows, in the sweep's order (popdesc)
    let mut posting: Vec<Vec<usize>> = vec![Vec::new(); words * 64];
    for (t, mask) in masks.iter().enumerate().take(live) {
        for w in 0..words {
            let mut bits = mask[w];
            while bits != 0 {
                posting[w * 64 + bits.trailing_zeros() as usize].push(t);
                bits &= bits - 1;
            }
        }
    }
    let pop: Vec<u32> = masks
        .iter()
        .take(live)
        .map(|m| (0..words).map(|w| m[w].count_ones()).sum())
        .collect();
    for list in &mut posting {
        list.sort_by(|a, b| pop[*b].cmp(&pop[*a]).then(b.cmp(a)));
    }
    // transposed bitsets: trans[b] = rays tight on row b
    let ray_words = live.div_ceil(64);
    let mut trans: Vec<Vec<u64>> = vec![vec![0u64; ray_words]; words * 64];
    for (t, mask) in masks.iter().enumerate().take(live) {
        for w in 0..words {
            let mut bits = mask[w];
            while bits != 0 {
                let b = w * 64 + bits.trailing_zeros() as usize;
                trans[b][t / 64] |= 1 << (t % 64);
                bits &= bits - 1;
            }
        }
    }

    let a = integer_ray(&rows[next_row]);
    let dots: Vec<i128> = rays.iter().map(|r| dot(&a, r)).collect();
    let positive: Vec<usize> = (0..live).filter(|t| dots[*t] > 0).collect();
    let negative: Vec<usize> = (0..live).filter(|t| dots[*t] < 0).collect();
    let mut all: Vec<(usize, usize)> = Vec::new();
    for tp in &positive {
        for tn in &negative {
            all.push((*tp, *tn));
        }
    }
    let step = (all.len() / 20_000).max(1);
    let sample: Vec<(usize, usize)> = all.iter().copied().step_by(step).collect();
    eprintln!(
        "positive {} negative {} all pairs {}, sampled {}",
        positive.len(),
        negative.len(),
        all.len(),
        sample.len()
    );

    let mut passes = 0usize;
    let mut scan_steps = 0usize;
    let mut bit_words = 0usize;
    let mut adjacent_count = 0usize;
    let mut t_scan = std::time::Duration::ZERO;
    let mut t_bits = std::time::Duration::ZERO;
    let mut disagree = 0usize;
    for (tp, tn) in sample {
        let mut inter = [0u64; WORDS];
        let mut shared = 0u32;
        for w in 0..words {
            inter[w] = masks[tp][w] & masks[tn][w];
            shared += inter[w].count_ones();
        }
        if (shared as usize) < dim - 2 {
            continue;
        }
        passes += 1;
        let clock = std::time::Instant::now();
        let mut adjacent = true;
        let mut shortest: Option<usize> = None;
        for w in 0..words {
            let mut bits = inter[w];
            while bits != 0 {
                let b = w * 64 + bits.trailing_zeros() as usize;
                if shortest.is_none_or(|s| posting[b].len() < posting[s].len()) {
                    shortest = Some(b);
                }
                bits &= bits - 1;
            }
        }
        let b = shortest.expect("shared >= dim-2 > 0");
        for &other in &posting[b] {
            scan_steps += 1;
            if other != tp && other != tn && contains_words(&masks[other], &inter, words) {
                adjacent = false;
                break;
            }
        }
        t_scan += clock.elapsed();
        let clock = std::time::Instant::now();
        let mut cand = vec![u64::MAX; ray_words];
        for w in 0..words {
            let mut bits = inter[w];
            while bits != 0 {
                let b = w * 64 + bits.trailing_zeros() as usize;
                for k in 0..ray_words {
                    cand[k] &= trans[b][k];
                    bit_words += 1;
                }
                bits &= bits - 1;
            }
        }
        cand[tn / 64] &= !(1u64 << (tn % 64));
        cand[tp / 64] &= !(1u64 << (tp % 64));
        let bits_adjacent = cand.iter().all(|w| *w == 0);
        t_bits += clock.elapsed();
        if adjacent != bits_adjacent {
            disagree += 1;
        }
        if adjacent {
            adjacent_count += 1;
        }
    }
    assert_eq!(
        disagree, 0,
        "the two adjacency tests must agree on every pair"
    );
    eprintln!(
        "pass popcount {passes}, adjacent {adjacent_count}; scan: {scan_steps} steps in {:.2} ms ({:.1} ns/pass); bitset: {bit_words} word-ops in {:.2} ms ({:.1} ns/pass)",
        t_scan.as_secs_f64() * 1e3,
        t_scan.as_secs_f64() * 1e9 / passes.max(1) as f64,
        t_bits.as_secs_f64() * 1e3,
        t_bits.as_secs_f64() * 1e9 / passes.max(1) as f64
    );
}
