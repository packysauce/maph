//! The bounded fork probe: the gateway's pre-image tree with the
//! phase-codes (the signed deltas' transform4d phases — the up/down
//! direction read from the spectrum's sign), against the bounded
//! Collatz fork-tree (n <= 2^16, depth <= 10). The five-field
//! instruction addresses printed: the scenario, the rung, the class,
//! the move, the phase-code.
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    // ---- the machine's fork: c16's in-tree with the phase-codes ----
    let (_s, _r, masks) = parse_checkpoint_file(std::path::Path::new(
        "/Users/packy/haskell-playground/cert/bell_2244_34classes.masks",
    ))
    .expect("the checkpoint");
    let n = masks.len();
    let ham = |i: usize, j: usize| -> usize {
        masks[i]
            .iter()
            .zip(masks[j].iter())
            .map(|(a, b)| (a ^ b).count_ones() as usize)
            .sum()
    };
    let goal = 15usize;
    let fork = 16usize;
    // the pre-images of the fork: the states descending INTO it
    let mut kids: Vec<usize> = Vec::new();
    for i in 0..n {
        if i == goal || i == fork {
            continue;
        }
        // the greedy parent of i
        let d_cur = ham(i, goal);
        let mut best = goal;
        let mut best_d = d_cur;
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
        if best == fork {
            kids.push(i);
        }
    }
    println!(
        "== the machine's fork (2,4,2,4).r4.c16: {} pre-images ==",
        kids.len()
    );
    for &k in &kids {
        println!(
            "  addr (2,4,2,4).r4.c{}.up <- c{} (the delta {} cells)",
            fork,
            k,
            ham(k, fork)
        );
    }
    // ---- the bounded Collatz fork-tree ----
    // the in-tree from 1, the nodes <= 2^16, the depth <= 10
    let cap: u64 = 1 << 16;
    let depth = 10usize;
    let mut levels: Vec<u64> = vec![1];
    let mut frontier: Vec<u64> = vec![1];
    let mut node_count = 1u64;
    for _ in 0..depth {
        let mut next: Vec<u64> = Vec::new();
        for &x in &frontier {
            next.push(2 * x); // the down-edge reversed: the up-branch
            if x % 3 == 1 {
                let y = (x - 1) / 3;
                if y > 1 && y % 2 == 1 && y <= cap {
                    next.push(y); // the growth-edge reversed
                }
            }
        }
        next.sort();
        next.dedup();
        node_count += next.len() as u64;
        levels.push(next.len() as u64);
        frontier = next;
    }
    println!(
        "== the Collatz fork-tree from 1 (n <= {}, depth {}) ==",
        cap, depth
    );
    println!("  the counts per level: {:?}", levels);
    println!("  the nodes within the window: {}", node_count);
    // the branching: the growth-edges' share
    let mut odd_hits = 0u64;
    for &x in &frontier {
        if x % 3 == 1 {
            let y = (x - 1) / 3;
            if y > 1 && y % 2 == 1 && y <= cap {
                odd_hits += 1;
            }
        }
    }
    println!(
        "  the growth-edge share at the last level: {} of {} = {:.2}",
        odd_hits,
        frontier.len(),
        odd_hits as f64 / frontier.len() as f64
    );
}
