//! The de Bruijn tape: the (2,4,2,4) behaviour space read as B(4,4) — the
//! 256-word answer tape, the shift register that scoots the 4-letter
//! window one letter at a time, and the read operator A whose N-th
//! iterate is the total.
//!
//! The de Bruijn time order: a cyclic tape of 256 letters over Z/4 that
//! contains every 4-letter word exactly once (an Eulerian circuit of
//! B(4,3)); reading each class mask along it gives the tapeworm's crawl
//! order, to set beside the natural base-4 counter order.
use maph::de_bruijn::{
    MAX_VERTICES, TheDeBruijnReadForgetsTheWindow, power, read_iterated, read_step, successor,
    suffix,
};
use maph::pow2_mask::Pow2Mask;
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

const K: usize = 4;
const N: usize = 4;
const V: usize = 256;
const NV: usize = 64; // K^(N-1): the 3-letter states of the Eulerian circuit

/// A de Bruijn sequence of order N over K letters (Hierholzer on B(K, N-1)).
/// Returns the cyclic letter tape of length K^N and the window word at each step.
fn de_bruijn_tape() -> (Vec<usize>, Vec<usize>) {
    let mut next = vec![0usize; NV];
    let mut stack = vec![0usize];
    let mut path: Vec<usize> = Vec::new();
    while let Some(&v) = stack.last() {
        if next[v] < K {
            let c = next[v];
            next[v] += 1;
            // the (N-1)-letter successor: drop the oldest of the 3 digits, append c
            let keep = power(K, N - 2);
            stack.push((v % keep) * K + c);
        } else {
            path.push(stack.pop().unwrap());
        }
    }
    path.reverse();
    assert_eq!(
        path.len(),
        K * NV + 1,
        "the Euler circuit has K^(N-1)*K = K^N edges"
    );
    // edge i goes path[i] -> path[i+1]; its letter is the newest = last digit of the target
    let letters: Vec<usize> = (0..path.len() - 1).map(|i| path[i + 1] % K).collect();
    assert_eq!(letters.len(), V);
    // the window at step t is N consecutive letters, oldest first (the state word)
    let mut windows = Vec::with_capacity(V);
    for t in 0..V {
        let mut w = 0usize;
        for j in 0..N {
            w = w * K + letters[(t + j) % V];
        }
        windows.push(w);
    }
    // verify: all K^N words once, and the successor chain closes
    let mut seen = vec![false; V];
    for (t, &w) in windows.iter().enumerate() {
        assert!(!seen[w], "a window repeated");
        seen[w] = true;
        assert_eq!(
            successor::<K, N>(w, letters[(t + N) % V]),
            windows[(t + 1) % V]
        );
    }
    assert!(seen.iter().all(|&s| s));
    (letters, windows)
}

/// Best's count of cyclic de Bruijn sequences of order N over K letters:
/// (K!)^(K^(N-1)) / K^N, printed as prime factors.
fn best_count(k: usize, n: usize) -> Vec<(usize, i64)> {
    let mut exp: std::collections::BTreeMap<usize, i64> = std::collections::BTreeMap::new();
    let fact: usize = (2..=k).product();
    let e = power(k, n - 1) as i64;
    let mut x = fact;
    let mut p = 2usize;
    while p * p <= x {
        while x % p == 0 {
            *exp.entry(p).or_insert(0) += e;
            x /= p;
        }
        p += 1;
    }
    if x > 1 {
        *exp.entry(x).or_insert(0) += e;
    }
    // divide by K^N: subtract N times the exponent of p in K
    let mut x = k;
    let mut p = 2usize;
    while p * p <= x {
        while x % p == 0 {
            *exp.entry(p).or_insert(0) -= n as i64;
            x /= p;
        }
        p += 1;
    }
    if x > 1 {
        *exp.entry(x).or_insert(0) -= n as i64;
    }
    exp.into_iter().filter(|&(_, e)| e != 0).collect()
}

fn cyclic_runs(seq: &[bool]) -> usize {
    // number of 1-runs in the cyclic sequence = number of 0 -> 1 transitions
    let n = seq.len();
    (0..n).filter(|&i| seq[i] && !seq[(i + n - 1) % n]).count()
}

fn main() {
    let _ = TheDeBruijnReadForgetsTheWindow::witness();
    println!("the de Bruijn read claim: verified at compile time (B(2,3), B(3,2))");

    let (letters, windows) = de_bruijn_tape();
    println!(
        "the de Bruijn tape: K={K}, N={N}, {} letters, {} distinct 4-windows (first 16 letters {:?})",
        letters.len(),
        windows.len(),
        &letters[..16]
    );
    println!(
        "  the cyclic de Bruijn sequences of order 4 over 4 letters (BEST): {}",
        best_count(K, N)
            .iter()
            .map(|(p, e)| format!("{p}^{e}"))
            .collect::<Vec<_>>()
            .join(" * ")
    );
    // the 8-bit index as the word: first 8 windows with their successor chain
    println!(
        "  the window chain: w0={:08b}, successor by the next letter {}=...",
        windows[0], letters[4]
    );

    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_scen, _rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let n_classes = masks.len();
    let v: Vec<Pow2Mask<4>> = masks.iter().map(|m| Pow2Mask::from_words(m)).collect();

    // ---- A: the read operator on the 34 masks ----
    println!("\n== the read operator A on the 34 class masks ==");
    let mut distinct_at = vec![Vec::new(); N + 1];
    let mut ok_forget = 0usize;
    for (ci, m) in v.iter().enumerate() {
        let f: Vec<u32> = (0..V).map(|w| m.test(w) as u32).collect();
        let mut out = [0u32; MAX_VERTICES];
        for step in 0..=N {
            read_iterated::<K, N>(&f, step, &mut out[..V]);
            let mut vals: Vec<u32> = out[..V].to_vec();
            vals.sort_unstable();
            vals.dedup();
            if step > 0 {
                distinct_at[step].push(vals.len());
            }
            if step == N {
                let pop = m.popcount();
                if vals == vec![pop] {
                    ok_forget += 1;
                } else {
                    println!("  c{ci}: A^N f is not the constant popcount {pop}");
                }
            }
        }
    }
    println!("A^4 f == popcount(f) * 1 for {ok_forget}/{n_classes} class masks");
    for step in 1..=N {
        let mut d = distinct_at[step].clone();
        d.sort_unstable();
        println!(
            "  A^{step} f: distinct values per class min {} / median {} / max {}",
            d[0],
            d[d.len() / 2],
            d[d.len() - 1]
        );
    }
    // the suffix property on one class: A f depends only on the last 3 base-4 digits
    let f0: Vec<u32> = (0..V).map(|w| v[0].test(w) as u32).collect();
    let mut a0 = [0u32; MAX_VERTICES];
    read_step::<K, N>(&f0, &mut a0[..V]);
    let suffix_ok = (0..V).all(|w| a0[w] == a0[suffix::<K, N>(w)]);
    println!("  c0: A f(w) == A f(suffix(w)) for all {V} words: {suffix_ok}");

    // ---- B: the de Bruijn time order vs the natural order ----
    println!("\n== the two crawl orders: natural base-4 counter vs de Bruijn tape ==");
    let mut nat_runs = Vec::new();
    let mut deb_runs = Vec::new();
    let mut overlap_excess = Vec::new();
    let mut lit_overlap = 0usize;
    for (ci, m) in v.iter().enumerate() {
        let nat: Vec<bool> = (0..V).map(|w| m.test(w)).collect();
        let deb: Vec<bool> = windows.iter().map(|&w| m.test(w)).collect();
        nat_runs.push(cyclic_runs(&nat));
        deb_runs.push(cyclic_runs(&deb));
        // the tapeworm's reach-in: both consecutive overlapping windows lit.
        // Under a random placement of the lit count, E = pop^2 / V.
        let and_overlap = (0..V).filter(|&t| deb[t] && deb[(t + 1) % V]).count();
        lit_overlap += and_overlap;
        let pop = m.popcount() as f64;
        overlap_excess.push(and_overlap as f64 - pop * pop / V as f64);
        let _ = ci;
    }
    let stats = |xs: &[usize]| -> (usize, usize, usize, f64) {
        let mut s = xs.to_vec();
        s.sort_unstable();
        (
            s[0],
            s[s.len() / 2],
            s[s.len() - 1],
            s.iter().sum::<usize>() as f64 / s.len() as f64,
        )
    };
    let (n0, n1, n2, nm) = stats(&nat_runs);
    let (d0, d1, d2, dm) = stats(&deb_runs);
    println!("  natural order runs:  min {n0}, median {n1}, max {n2}, mean {nm:.1}");
    println!("  de Bruijn runs:      min {d0}, median {d1}, max {d2}, mean {dm:.1}");
    let mean_excess: f64 = overlap_excess.iter().sum::<f64>() / overlap_excess.len() as f64;
    println!(
        "  overlapping-window lit pairs: {lit_overlap} total; mean excess over random placement {mean_excess:+.2} per class"
    );
    // a concrete class: the noble gas c15 and the hub c2, both orders
    for &ci in &[15usize, 2usize, 0usize] {
        let m = &v[ci];
        let nat = cyclic_runs(&(0..V).map(|w| m.test(w)).collect::<Vec<_>>());
        let deb = cyclic_runs(&windows.iter().map(|&w| m.test(w)).collect::<Vec<_>>());
        let and_overlap = (0..V)
            .filter(|&t| m.test(windows[t]) && m.test(windows[(t + 1) % V]))
            .count();
        println!(
            "  c{ci}: popcount {} | runs natural {nat} vs de Bruijn {deb} | overlap {and_overlap}",
            m.popcount()
        );
    }

    // ---- C: the torus reading sanity: the address is the word ----
    let w_addr = 0b01_01_10_11usize; // newest-first digits (3, 2, 1, 1)
    println!(
        "\nlittle-endian check: word {w_addr} = digits newest first ({}, {}, {}, {})",
        maph::de_bruijn::digit::<K>(w_addr, 0),
        maph::de_bruijn::digit::<K>(w_addr, 1),
        maph::de_bruijn::digit::<K>(w_addr, 2),
        maph::de_bruijn::digit::<K>(w_addr, 3),
    );
}
