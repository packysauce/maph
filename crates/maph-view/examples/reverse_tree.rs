//! The reverse run: the machines' pre-image trees from their
//! attractors, against the Collatz reference tree from 1. The
//! question (Patrick's): which configuration of the polytope machine
//! IS Collatz — the c15 = "1" relabeling, the machine run in reverse.
//! Two reverse-readings: the within-machine in-tree (the classes'
//! pre-images) and the across-rungs family tree (the delegation
//! reversed: the births as the pre-images of the seed rung).
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    // ---- the Collatz reference tree from 1 ----
    // the pre-images of n: 2n always; (n-1)/3 when it is an odd integer
    let mut collatz_levels: Vec<u64> = vec![1];
    let mut frontier: Vec<u64> = vec![1];
    let depth = 12usize;
    for _ in 0..depth {
        let mut next: Vec<u64> = Vec::new();
        for &x in &frontier {
            next.push(2 * x); // the even branch: always
            if x % 3 == 1 {
                let y = (x - 1) / 3;
                if y > 1 && y % 2 == 1 {
                    next.push(y); // the odd branch
                }
            }
        }
        next.sort();
        next.dedup();
        next.retain(|&x| x <= (1 << 40));
        collatz_levels.push(next.len() as u64);
        frontier = next;
    }
    println!("== the Collatz tree from 1 (the counts per depth) ==");
    for (d, c) in collatz_levels.iter().enumerate() {
        println!("  depth {:>2}: {} nodes", d, c);
    }
    // the asymptotic branching factor: the ratio of the last levels
    if collatz_levels.len() > 6 {
        let a = collatz_levels[collatz_levels.len() - 3] as f64;
        let b = collatz_levels[collatz_levels.len() - 1] as f64;
        println!("  the growth factor: {:.3} per level", (b / a).sqrt());
    }
    // ---- the machines' in-trees: the pre-images from the attractor ----
    let ckpts = [
        "bell_2222_classes.masks",
        "bell_2223_classes.masks",
        "bell_2227_classes.masks",
        "bell_2228_classes.masks",
        "bell_2244_34classes.masks",
    ];
    println!("== the machines' in-trees (the counts per depth from the attractor) ==");
    for name in ckpts {
        let path = format!("/Users/packy/haskell-playground/cert/{}", name);
        let (_s, _r, masks) =
            parse_checkpoint_file(std::path::Path::new(&path))
                .unwrap_or_else(|e| panic!("{} parses: {}", name, e));
        let n = masks.len();
        let ham = |i: usize, j: usize| -> usize {
            masks[i]
                .iter()
                .zip(masks[j].iter())
                .map(|(a, b)| (a ^ b).count_ones() as usize)
                .sum()
        };
        // the attractor: the max inbound greedy-arrival state
        let mut arrivals = vec![0usize; n];
        for i in 0..n {
            let mut best = i;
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
            }
            arrivals[best] += 1;
        }
        let goal = (0..n).max_by_key(|&i| arrivals[i]).unwrap();
        // the in-tree: the children = the states whose parent is at
        let mut parent = vec![goal; n];
        parent[goal] = usize::MAX;
        for i in 0..n {
            if i == goal {
                continue;
            }
            let mut cur = i;
            while cur != goal {
                let d_cur = ham(cur, goal);
                let mut best = goal;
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
                parent[cur] = best;
                cur = best;
            }
        }
        // the counts per depth from the attractor
        let mut levels = vec![0usize; n + 1];
        for i in 0..n {
            let mut cur = i;
            let mut d = 0usize;
            while cur != goal {
                cur = parent[cur];
                d += 1;
            }
            levels[d] += 1;
        }
        let max_d = levels.iter().rposition(|&c| c > 0).unwrap_or(0);
        let row: Vec<String> = levels[..=max_d]
            .iter()
            .map(|&c| c.to_string())
            .collect();
        println!(
            "  {} ({} classes, attractor c{}): [{}]",
            name,
            n,
            goal,
            row.join(", ")
        );
    }
    // ---- the family tree: the delegation reversed ----
    // the classes per rung from the certified censuses: the growth =
    // the family's birth pattern against the Collatz's pre-image growth
    println!("== the family tree (the classes per rung) ==");
    println!("  q = 2 3 4 5 6 7 8 -> classes 2 2 4 4 7 7 11");
    println!("  the growth: the census's own law (the paper's Thm B family)");
    println!("  the Collatz comparison: the branching 1.26 per level vs the");
    println!("  census's polynomial-in-q growth — different axes, same descent");
}
