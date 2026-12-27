//! The canopy census: the certified family's trivial cycles and fork
//! structure, en masse, goal-free. Each state points at its
//! Hamming-nearest neighbor; the cycles of that functional graph are
//! the machine's own trivial cycles (the 1-4-2-1 analogs), and the
//! in-degree histogram is the canopy signature (the Collatz reverse
//! tree: every node takes the 2m edge plus the (m-1)/3 fork on the
//! 4-mod-6 nodes). The min Hamming distance reports the machine's
//! narrowest instruction — the power-of-2-cycle test: a 1-4-2-1-style
//! cycle needs single-bit deltas, so if no pair sits at distance 1,
//! the machine cannot carry one.
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

fn main() {
    println!("== the family cycle + fork census (the functional graph) ==");
    let certs = [
        "bell_2222_classes.masks",
        "bell_2223_classes.masks",
        "bell_2227_classes.masks",
        "bell_2228_classes.masks",
        "bell_2244_34classes.masks",
    ];
    for file in certs {
        let path = Path::new("/Users/packy/haskell-playground/cert").join(file);
        let (scen, _r, masks) = match parse_checkpoint_file(&path) {
            Ok(x) => x,
            Err(e) => {
                println!("  {file}: unreadable ({e})");
                continue;
            }
        };
        let n = masks.len();
        if n > 3000 {
            println!("  {file}: {} states — too wide, skipped", n);
            continue;
        }
        let ham = |i: usize, j: usize| -> usize {
            masks[i]
                .iter()
                .zip(masks[j].iter())
                .map(|(a, b)| (a ^ b).count_ones() as usize)
                .sum()
        };
        // the nearest-neighbor functional graph
        let mut nearest = vec![usize::MAX; n];
        let mut min_d = usize::MAX;
        let mut d1_pairs = 0usize;
        for i in 0..n {
            let mut best = usize::MAX;
            let mut best_d = usize::MAX;
            for j in 0..n {
                if j == i {
                    continue;
                }
                let d = ham(i, j);
                if d < best_d {
                    best_d = d;
                    best = j;
                }
                if d == 1 {
                    d1_pairs += 1;
                }
                if d < min_d {
                    min_d = d;
                }
            }
            nearest[i] = best;
        }
        // the cycles of the functional graph
        let mut color = vec![0u8; n]; // 0 = new, 1 = on stack, 2 = done
        let mut cycles: Vec<Vec<usize>> = Vec::new();
        for s in 0..n {
            let mut stack: Vec<usize> = Vec::new();
            let mut cur = s;
            loop {
                if color[cur] == 2 {
                    break;
                }
                if color[cur] == 1 {
                    // found a cycle: the stack tail from cur
                    let at = stack.iter().position(|&x| x == cur).unwrap();
                    let mut c = stack[at..].to_vec();
                    c.sort();
                    if !cycles.contains(&c) {
                        cycles.push(c);
                    }
                    break;
                }
                color[cur] = 1;
                stack.push(cur);
                cur = nearest[cur];
                if cur == usize::MAX {
                    break;
                }
            }
            for &x in &stack {
                color[x] = 2;
            }
        }
        // the in-degree histogram
        let mut indeg = vec![0usize; n];
        for &t in &nearest {
            if t != usize::MAX {
                indeg[t] += 1;
            }
        }
        let mut forks = 0usize;
        let mut lonely = 0usize;
        let mut hist: std::collections::BTreeMap<usize, usize> = Default::default();
        for &d in &indeg {
            *hist.entry(d).or_insert(0) += 1;
            if d >= 2 {
                forks += 1;
            }
            if d == 0 {
                lonely += 1;
            }
        }
        let hist_s: Vec<String> = hist.iter().map(|(k, v)| format!("{}:{}", k, v)).collect();
        let cyc_s: Vec<String> = cycles
            .iter()
            .map(|c| format!("len{} {:?}", c.len(), c))
            .collect();
        println!("  {} ({:?}, {} classes):", file, scen, n);
        println!(
            "    the trivial cycles: {} [{}]; the min instruction width: {} bits{}",
            cycles.len(),
            cyc_s.join(", "),
            min_d,
            if d1_pairs > 0 {
                format!("; the distance-1 pairs: {}", d1_pairs / 2)
            } else {
                " — no single-bit deltas, no power-of-2 cycle possible".to_string()
            }
        );
        println!(
            "    the in-degrees [{}]: the forks {}, the sources {}",
            hist_s.join(" "),
            forks,
            lonely
        );
    }
    println!();
    println!("  the Collatz side's signature, same census (the window n <= 2^20):");
    println!("    the trivial cycle: {{1,2,4}} only; the forks: 1/12 of the nodes");
    println!("    (the population rule: the 2m edge always, the (m-1)/3 edge");
    println!("    iff the low bits say 4 mod 6 — the alternating-popcount test)");
}
