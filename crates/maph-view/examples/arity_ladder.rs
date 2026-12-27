//! The arity ladder: the accelerated Collatz's automaton on B(2,k)
//! for k = 1..6 — does the acceleration complete the automaton at
//! every arity? The 2/2 case took 8 of 8; the question is whether the
//! k/3, 4/4, ... machines are also full. The edges of B(2,k): the
//! 2^k windows, each with 2 out-edges (the shift+append), the
//! 2^(k+1) total; the claim-shaped question: the orbit coverage.
fn step(n: u64) -> u64 {
    if n % 2 == 0 { n / 2 } else { (3 * n + 1) / 2 }
}

fn main() {
    println!("== the arity ladder: the accelerated automaton's edge coverage ==");
    println!(
        "  (B(2,k): the {} states, the {} edges — the full take = all of them)\n",
        0, 0
    );
    for k in 1..=6usize {
        let states = 1usize << k;
        let total_edges = 2 * states; // the shift+append: 2 out-edges each
        // the window states: the k-bit windows w; the transition:
        // w = (b0..b_{k-1}) -> (b1..b_{k-1}, p) where p = the next
        // parity — the orbit coverage: the n's walk, the consecutive
        // k-parity windows taken
        let mut taken = vec![false; total_edges];
        for n in 1u64..2_000_000 {
            // the k consecutive parities of the orbit
            let mut window = 0usize;
            let mut m = n;
            for _ in 0..k {
                window = (window << 1) | (m % 2) as usize;
                m = step(m);
            }
            // the edge: the window -> the shifted window + the next parity
            let next_p = (m % 2) as usize;
            let to = ((window << 1) | next_p) & (states - 1);
            let edge = window * 2 + next_p;
            let _ = to;
            if edge < total_edges {
                taken[edge] = true;
            }
        }
        let taken_count: usize = taken.iter().filter(|&&x| x).count();
        println!(
            "  k={}: {}/{} edges taken ({}%)",
            k,
            taken_count,
            total_edges,
            100 * taken_count / total_edges
        );
    }
    println!("\n  the honest question: is the accelerated automaton FULL at");
    println!("  every arity — the theorem-shaped claim — or does the");
    println!("  coverage decay with k?");
}
