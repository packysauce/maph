//! The witness probe: the facts behind the three failing claims,
//! printed before anything is rewritten. (1) The goal-closer walk vs
//! the nearest-step walk on every certified checkpoint: does every
//! state have a strictly-goal-closer NON-GOAL neighbor (the monotone
//! descent), and where does the nearest-step walk cycle? (2) The
//! c0-vs-c2 delta's shape at the counterexample cell (5,13): what is
//! the delta set's actual neighborhood structure?
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

fn main() {
    let certs = [
        "bell_2222_classes.masks",
        "bell_2223_classes.masks",
        "bell_2227_classes.masks",
        "bell_2228_classes.masks",
        "bell_2244_34classes.masks",
    ];
    println!("== 1. the two walks per checkpoint ==");
    for file in certs {
        let path = Path::new("/Users/packy/haskell-playground/cert").join(file);
        let (scen, _r, masks) = parse_checkpoint_file(&path).expect("the checkpoint");
        let n = masks.len();
        if n > 64 {
            continue; // the probe is per-machine small
        }
        let ham = |i: usize, j: usize| -> usize {
            masks[i]
                .iter()
                .zip(masks[j].iter())
                .map(|(a, b)| (a ^ b).count_ones() as usize)
                .sum()
        };
        // the monotone question, for EVERY candidate goal: does every
        // non-goal state have a strictly-g-closer NON-GOAL neighbor?
        let mut full_gradient_goals: Vec<usize> = Vec::new();
        for g in 0..n {
            let mut ok = true;
            for s in 0..n {
                if s == g {
                    continue;
                }
                let ds = ham(s, g);
                let has = (0..n).any(|j| j != s && j != g && ham(j, g) < ds);
                if !has {
                    ok = false;
                    break;
                }
            }
            if ok {
                full_gradient_goals.push(g);
            }
        }
        // the nearest-step walk's fate per start (the witness's walk)
        let mut cycling = Vec::new();
        for s in 0..n {
            let mut cur = s;
            let mut steps = 0usize;
            let mut cycled = false;
            while steps <= n {
                if cur == s && steps > 0 {
                    cycled = true;
                    break;
                }
                // back at the start: the cycle closed
                let d_cur = ham(cur, s);
                let mut best = cur;
                let mut best_d = d_cur;
                for j in 0..n {
                    if j == cur {
                        continue;
                    }
                    let d = ham(cur, j);
                    if d < best_d {
                        best_d = d;
                        best = j;
                    }
                }
                if best == cur {
                    break; // the local min: the walk stops
                }
                cur = best;
                steps += 1;
            }
            if cycled {
                cycling.push(s);
            }
        }
        println!("  {} ({:?}, {} classes):", file, scen, n);
        println!(
            "    the full-gradient goals (every state has a non-goal step closer): {:?}",
            full_gradient_goals
        );
        println!("    the nearest-step walk cycles from: {:?}", cycling);
    }

    println!();
    println!("== 2. the c0-vs-c2 delta's shape ==");
    let path = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(path).expect("the checkpoint");
    let at = |m: &[u64], fa: usize, fb: usize| -> bool {
        let v = fa * 16 + fb;
        m.get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false)
    };
    for (i, j) in [(0usize, 2usize)] {
        let mut delta = Vec::new();
        for fa in 0..16usize {
            for fb in 0..16usize {
                if at(&masks[i], fa, fb) != at(&masks[j], fa, fb) {
                    delta.push((fa, fb));
                }
            }
        }
        println!("  the c{}-vs-c{} delta: {} cells", i, j, delta.len());
        // per delta cell: the delta-neighbor count and the
        // agreement-neighbor count
        let mut isolated = Vec::new();
        for &(fa, fb) in &delta {
            let d_nbrs = [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter(|&&(da, db)| {
                    let (a2, b2) = (fa as i64 + da, fb as i64 + db);
                    a2 >= 0
                        && b2 >= 0
                        && a2 <= 15
                        && b2 <= 15
                        && delta.contains(&(a2 as usize, b2 as usize))
                })
                .count();
            let a_nbrs = [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter(|&&(da, db)| {
                    let (a2, b2) = (fa as i64 + da, fb as i64 + db);
                    a2 >= 0
                        && b2 >= 0
                        && a2 <= 15
                        && b2 <= 15
                        && at(&masks[i], a2 as usize, b2 as usize)
                            == at(&masks[j], a2 as usize, b2 as usize)
                })
                .count();
            if d_nbrs == 0 {
                isolated.push((fa, fb, a_nbrs));
            }
        }
        println!(
            "  the delta-isolated cells (no delta neighbor): {:?}",
            isolated
        );
        // the run structure of the delta: the maximal runs along rows
        let mut row_runs: Vec<String> = Vec::new();
        for fa in 0..16usize {
            let cells: Vec<usize> = delta
                .iter()
                .filter(|(a, _)| *a == fa)
                .map(|(_, b)| *b)
                .collect();
            if cells.is_empty() {
                continue;
            }
            // the runs within the row
            let mut runs = Vec::new();
            let mut start = cells[0];
            let mut prev = cells[0];
            for &b in cells.iter().skip(1) {
                if b == prev + 1 {
                    prev = b;
                } else {
                    runs.push((start, prev - start + 1));
                    start = b;
                    prev = b;
                }
            }
            runs.push((start, prev - start + 1));
            row_runs.push(format!(
                "row {}: {:?}",
                fa,
                runs.iter()
                    .map(|(s, l)| format!("{}+{}", s, l))
                    .collect::<Vec<_>>()
            ));
        }
        for r in row_runs {
            println!("    {}", r);
        }
    }
}
