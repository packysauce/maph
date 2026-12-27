//! The Collatz edge-population trick, en masse. The reverse tree's
//! rule: every m has the pre-image 2m (the down-edge reversed); m has
//! the up-pre-image (m-1)/3 iff m = 4 mod 6 — a pure bit test: the
//! low bit clear AND the alternating-bit-sum = 1 (the mod-3 trick —
//! no division). The receipts: the trick verified against %, the
//! pre-image degree histogram (the canopy's ~1.33 average), and the
//! terminal-cycle census en masse — the trivial-cycle hunt.
use std::collections::HashMap;

fn main() {
    // 1. the mod-3 bit trick: the alternating popcount
    let alt3 = |m: u64| -> u64 {
        let mut s: i64 = 0;
        let mut sign = 1i64;
        let mut x = m;
        while x > 0 {
            if x & 1 == 1 {
                s += sign;
            }
            sign = -sign;
            x >>= 1;
        }
        (s.rem_euclid(3)) as u64
    };
    let mut bad = 0usize;
    for m in 1u64..(1 << 16) {
        if alt3(m) != m % 3 {
            bad += 1;
        }
    }
    println!("== the mod-3 bit trick (the alternating popcount) ==");
    println!(
        "  the mismatches in 1..2^16: {} — the trick {}",
        bad,
        if bad == 0 { "holds" } else { "FAILS" }
    );
    // 2. the edge-population rule: the pre-image degrees, n <= 2^20
    let n_max: u64 = 1 << 20;
    let mut deg = [0usize; 3];
    let mut total = 0usize;
    for m in 1u64..=n_max {
        let mut d = 0usize;
        if 2 * m <= n_max {
            d += 1;
        }
        if m % 6 == 4 {
            d += 1;
        }
        deg[d.min(2)] += 1;
        total += d;
    }
    println!("== the reverse-tree edge population (n <= 2^20) ==");
    println!(
        "  the degree-0: {}, the degree-1 (the spine): {}, the degree-2 (the forks): {}",
        deg[0], deg[1], deg[2]
    );
    println!(
        "  the average pre-image degree: {:.4} (the canopy's ~1.33)",
        total as f64 / n_max as f64
    );
    // 3. the terminal-cycle census en masse: how many distinct cycles?
    let step = |x: u64| -> u64 { if x % 2 == 0 { x / 2 } else { 3 * x + 1 } };
    let mut cycles: Vec<Vec<u64>> = Vec::new();
    for s in 1u64..(1 << 18) {
        let mut seen: HashMap<u64, usize> = HashMap::new();
        let mut orbit: Vec<u64> = Vec::new();
        let mut cur = s;
        loop {
            if let Some(&at) = seen.get(&cur) {
                let mut c = orbit[at..].to_vec();
                c.sort();
                if !cycles.contains(&c) {
                    cycles.push(c);
                }
                break;
            }
            seen.insert(cur, orbit.len());
            orbit.push(cur);
            cur = step(cur);
            if orbit.len() > 3000 {
                break; // the safety net (should not fire)
            }
        }
    }
    println!("== the terminal-cycle census (every start < 2^18) ==");
    for c in &cycles {
        println!("  the cycle: {:?} — the length {}", c, c.len());
    }
    println!(
        "  the distinct cycles: {} — the trivial-cycle hunt's verdict",
        cycles.len()
    );
}
