//! The witness probe 2: the facts that decide the three rewrites.
//! (1) The 4-nbr vs 8-nbr agreement census over all 1122 pairs: how
//! many delta cells have NO agreeing 4-neighbor, and how many have NO
//! agreeing 8-neighbor? (2) The delta's maximal horizontal run
//! lengths across all pairs. (3) The monotone funnel numbers per
//! checkpoint: toward the natural attractor, how many states ride
//! non-goal downhill steps vs direct jumps?
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

fn main() {
    let path = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(path).expect("the checkpoint");
    let n = masks.len();
    let at = |m: &[u64], fa: usize, fb: usize| -> bool {
        let v = fa * 16 + fb;
        m.get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false)
    };
    println!("== 1. the agreement-neighborhood census, all ordered pairs ==");
    let mut no4 = 0usize;
    let mut no8 = 0usize;
    let mut cells_total = 0usize;
    let mut no4_pairs: Vec<(usize, usize)> = Vec::new();
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            for fa in 0..16usize {
                for fb in 0..16usize {
                    if at(&masks[i], fa, fb) == at(&masks[j], fa, fb) {
                        continue;
                    }
                    cells_total += 1;
                    let mut a4 = 0usize;
                    let mut a8 = 0usize;
                    for da in -1i64..=1 {
                        for db in -1i64..=1 {
                            if da == 0 && db == 0 {
                                continue;
                            }
                            let (a2, b2) = (fa as i64 + da, fb as i64 + db);
                            if a2 < 0 || b2 < 0 || a2 > 15 || b2 > 15 {
                                continue;
                            }
                            let agrees = at(&masks[i], a2 as usize, b2 as usize)
                                == at(&masks[j], a2 as usize, b2 as usize);
                            if agrees {
                                a8 += 1;
                                if da == 0 || db == 0 {
                                    a4 += 1;
                                }
                            }
                        }
                    }
                    if a4 == 0 {
                        no4 += 1;
                        if no4_pairs.len() < 8 {
                            no4_pairs.push((i, j));
                        }
                    }
                    if a8 == 0 {
                        no8 += 1;
                    }
                }
            }
        }
    }
    println!(
        "  the delta cells total: {}; no agreeing 4-nbr: {}; no agreeing 8-nbr: {}",
        cells_total, no4, no8
    );
    println!(
        "  the pairs with 4-nbr-blind cells (first 8): {:?}",
        no4_pairs
    );

    println!();
    println!("== 2. the horizontal run lengths, all pairs ==");
    let mut hist: std::collections::BTreeMap<usize, usize> = Default::default();
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            for fa in 0..16usize {
                let mut run = 0usize;
                for fb in 0..16usize {
                    if at(&masks[i], fa, fb) != at(&masks[j], fa, fb) {
                        run += 1;
                    } else if run > 0 {
                        *hist.entry(run).or_insert(0) += 1;
                        run = 0;
                    }
                }
                if run > 0 {
                    *hist.entry(run).or_insert(0) += 1;
                }
            }
        }
    }
    for (l, c) in &hist {
        println!("  the length-{} runs: {}", l, c);
    }

    println!();
    println!("== 3. the monotone funnel per checkpoint ==");
    let certs = [
        "bell_2222_classes.masks",
        "bell_2223_classes.masks",
        "bell_2227_classes.masks",
        "bell_2228_classes.masks",
        "bell_2244_34classes.masks",
    ];
    for file in certs {
        let p = Path::new("/Users/packy/haskell-playground/cert").join(file);
        let (scen, _r, m) = parse_checkpoint_file(&p).expect("the checkpoint");
        let nn = m.len();
        let ham = |a: usize, b: usize| -> usize {
            m[a].iter()
                .zip(m[b].iter())
                .map(|(x, y)| (x ^ y).count_ones() as usize)
                .sum()
        };
        // the natural attractor: the class the most others name as
        // their unique nearest (the certified choice for 2244 = c15)
        let mut arrivals = vec![0usize; nn];
        for i in 0..nn {
            let mut best = i;
            let mut best_d = usize::MAX;
            for j in 0..nn {
                if j == i {
                    continue;
                }
                let d = ham(i, j);
                if d < best_d {
                    best_d = d;
                    best = j;
                }
            }
            arrivals[best] += 1;
        }
        let goal = (0..nn).max_by_key(|&i| arrivals[i]).unwrap();
        // the monotone walk with the non-goal preference
        let mut funnel = 0usize;
        let mut direct = 0usize;
        for s in 0..nn {
            if s == goal {
                continue;
            }
            let mut cur = s;
            let mut rode = false;
            while cur != goal {
                let d_cur = ham(cur, goal);
                // the non-goal strictly-closer neighbor?
                let mut nxt = None;
                for j in 0..nn {
                    if j != cur && j != goal && ham(j, goal) < d_cur {
                        nxt = Some(j);
                        break;
                    }
                }
                match nxt {
                    Some(j) => {
                        rode = true;
                        cur = j;
                    }
                    None => {
                        cur = goal;
                    }
                }
            }
            if rode {
                funnel += 1;
            } else {
                direct += 1;
            }
        }
        println!(
            "  {} ({:?}, {} classes): the attractor c{}, the funnel {} vs the direct jumps {}",
            file, scen, nn, goal, funnel, direct
        );
    }
}
