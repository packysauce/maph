//! The de Bruijn page: the 2/2 arity machine — the 2-bit windows
//! shifted one bit per step. Two receipts: (1) the crate's own claim
//! (number/collatz.rs: the two-bit de Bruijn automaton takes every one
//! of its eight edges) verified from the certified data; (2) the
//! certified deltas' parity sequences read as the de Bruijn paths —
//! the transitions' coding, the Morton's time-side complement.
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    // (1) the automaton's edges: the state (p0, p1) = n mod 4's bits;
    // the step (p0, p1) -> (p1, p2) with p2 = the parity of T^2(n)
    let step2 = |n: u64| -> u64 {
        let t = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        if t % 2 == 0 { t / 2 } else { 3 * t + 1 }
    };
    let mut taken = [[false; 4]; 4];
    // the crate's own accelerated step: n even -> n/2, n odd -> (3n+1)/2
    let step = |n: u64| -> u64 { if n % 2 == 0 { n / 2 } else { (3 * n + 1) / 2 } };
    for n in 1u64..100000 {
        let t1 = step(n);
        let t2 = step(t1);
        // the state = (n mod 2, T(n) mod 2) = n mod 4's two bits, ALL n
        let from = (n % 2) as usize * 2 + (t1 % 2) as usize;
        let to = (t1 % 2) as usize * 2 + (t2 % 2) as usize;
        taken[from][to] = true;
    }
    let edges: usize = taken.iter().map(|r| r.iter().filter(|&&x| x).count()).sum();
    println!("== the 2/2 de Bruijn automaton (the crate's claim checked) ==");
    for (a, r) in taken.iter().enumerate() {
        println!(
            "  {}{} -> {:?}",
            a / 2,
            a % 2,
            r.iter()
                .enumerate()
                .filter(|&(_, &x)| x)
                .map(|(b, _)| format!("{}{}", b / 2, b % 2))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    println!("  the edges taken: {} of 8", edges);
    println!(
        "  {}",
        if edges == 8 {
            "every edge taken — the claim holds (no forbidden transition)"
        } else {
            "THE CLAIM FAILS — a forbidden transition exists"
        }
    );
    // (2) the certified deltas' parity sequences: the de Bruijn paths
    let (_s, _r, masks) = parse_checkpoint_file(std::path::Path::new(
        "/Users/packy/haskell-playground/cert/bell_2244_34classes.masks",
    ))
    .expect("the checkpoint");
    println!("== the certified deltas as the de Bruijn paths ==");
    for (i, j) in [(16usize, 15usize), (2usize, 16usize), (0usize, 9usize)] {
        let mut cells: Vec<usize> = Vec::new();
        for v in 0..256usize {
            let a = masks[i]
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false);
            let b = masks[j]
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false);
            if a != b {
                cells.push(v);
            }
        }
        let windows: Vec<[usize; 2]> = cells.windows(2).map(|w| [w[0] % 4, w[1] % 4]).collect();
        let mut edge_counts = [[0usize; 2]; 4];
        for w in &windows {
            edge_counts[w[0]][w[1]] += 1;
        }
        let used: usize = edge_counts
            .iter()
            .map(|r| r.iter().filter(|&&x| x > 0).count())
            .sum();
        let mut e: Vec<String> = Vec::new();
        for (a, r) in edge_counts.iter().enumerate() {
            for (b, &c) in r.iter().enumerate() {
                if c > 0 {
                    e.push(format!("{}{}x{}", a, b, c));
                }
            }
        }
        println!(
            "  c{} -> c{} (the delta {} cells): {} de Bruijn edges used of 8: {}",
            i,
            j,
            cells.len(),
            used,
            e.join(" ")
        );
    }
}
