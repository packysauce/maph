use maph::search::gale_dd::parse_checkpoint_file;
fn main() {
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
    // the full parent map (the greedy descent)
    let mut parent = vec![usize::MAX; n];
    let goal = 15usize;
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
    // the fork: c16 = the gateway (the top inbound from the physarum).
    // its children in the tree = the pre-images that descend INTO it.
    let fork = 16usize;
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
    for i in 0..n {
        if parent[i] != usize::MAX && parent[i] == fork && i != fork {
            kids[fork].push(i);
        }
    }
    println!("the fork c16's pre-images: {:?}", kids[fork]);
    // the in-tree rooted at the fork: the counts per depth (the
    // subtree hanging under the fork, the reverse run)
    let mut depth = vec![0usize; n];
    fn fill(at: usize, kids: &[Vec<usize>], depth: &mut [usize], d: usize) {
        for &c in &kids[at] {
            depth[c] = d + 1;
            fill(c, kids, depth, d + 1);
        }
    }
    fill(fork, &kids, &mut depth, 0);
    let max_d = depth.iter().cloned().max().unwrap_or(0);
    let mut levels = vec![0usize; max_d + 1];
    for &d in &depth {
        if d > 0 {
            levels[d] += 1;
        }
    }
    println!(
        "the in-tree under the fork (the counts per depth): {:?}",
        &levels[..=max_d]
    );
    // the 4-field addresses of the fork's pre-images
    for &k in &kids[fork] {
        println!(
            "  fork pre-image: (2,4,2,4).r4.c{} <- c{} (the delta {})",
            fork,
            k,
            ham(k, fork)
        );
    }
}
