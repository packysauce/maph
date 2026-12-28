//! The phylogenetic census: the starfish number. The user's frame:
//! "you share 99% of your DNA with a starfish" — DNA as the vertex
//! snapshot. The census: the pairwise shared bulk across all 561
//! class pairs — the Jaccard index (the shared / the union), the
//! overlap fraction, and where the machine's "siblings" sit. The
//! theory mapping: the genome = the mask, the mutation = the delta,
//! the LUCA = c15 (the certified common ancestor), the phylogeny =
//! the descent tree, the molecular clock = the funnel layers.
use maph::search::gale_dd::parse_checkpoint_file;
use std::path::Path;

fn main() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let n = masks.len();
    let pop = |a: &[u64]| -> usize { a.iter().map(|w| w.count_ones() as usize).sum() };
    let and_pop = |a: &[u64], b: &[u64]| -> usize {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x & y).count_ones() as usize)
            .sum()
    };
    let or_pop = |a: &[u64], b: &[u64]| -> usize {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x | y).count_ones() as usize)
            .sum()
    };
    let ham = |a: &[u64], b: &[u64]| -> usize {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x ^ y).count_ones() as usize)
            .sum()
    };

    let mut jaccards: Vec<(usize, usize, usize)> = Vec::new(); // (jaccard permille, i, j)
    let mut shared_fracs: Vec<usize> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let inter = and_pop(&masks[i], &masks[j]);
            let union = or_pop(&masks[i], &masks[j]);
            let jac = if union == 0 { 0 } else { inter * 1000 / union };
            jaccards.push((jac, i, j));
            // the shared fraction relative to the smaller genome
            let smaller = pop(&masks[i]).min(pop(&masks[j]));
            if smaller > 0 {
                shared_fracs.push(inter * 100 / smaller);
            }
        }
    }
    jaccards.sort_by_key(|&(j, _, _)| std::cmp::Reverse(j));
    let mean_j: f64 =
        jaccards.iter().map(|&(j, _, _)| j as f64).sum::<f64>() / jaccards.len() as f64;
    shared_fracs.sort();
    let mean_shared = shared_fracs.iter().sum::<usize>() as f64 / shared_fracs.len() as f64;

    println!(
        "== the starfish number: the shared bulk across {} pairs ==",
        jaccards.len()
    );
    println!(
        "  the mean Jaccard: {:.3} (1.0 = identical, 0.0 = disjoint)",
        mean_j / 1000.0
    );
    println!(
        "  the shared fraction of the smaller genome: the mean {:.1}%, the quartiles {:.0}% / {:.0}% / {:.0}%",
        mean_shared,
        shared_fracs[shared_fracs.len() / 4],
        shared_fracs[shared_fracs.len() / 2],
        shared_fracs[3 * shared_fracs.len() / 4]
    );
    println!("  the top-6 siblings (the most-shared pairs):");
    for &(j, i, jj) in jaccards.iter().take(6) {
        println!(
            "    c{} x c{}: the Jaccard {:.3}, the shared {} of the smaller's {}",
            i,
            jj,
            j as f64 / 1000.0,
            and_pop(&masks[i], &masks[jj]),
            pop(&masks[i]).min(pop(&masks[jj]))
        );
    }
    println!("  the bottom-3 (the most-distinct pairs):");
    for &(j, i, jj) in jaccards.iter().rev().take(3) {
        println!("    c{} x c{}: the Jaccard {:.3}", i, jj, j as f64 / 1000.0);
    }

    // the LUCA reading: c15 vs everyone (the common ancestor's overlap)
    println!();
    println!("== the LUCA reading: the overlap with c15 ==");
    let mut c15_shared: Vec<usize> = (0..n)
        .filter(|&c| c != 15)
        .map(|c| and_pop(&masks[15], &masks[c]) * 100 / pop(&masks[15]).min(pop(&masks[c])).max(1))
        .collect();
    c15_shared.sort();
    println!(
        "  the shared fraction with c15: the mean {:.1}%, the range {:.0}%-{:.0}%",
        c15_shared.iter().sum::<usize>() as f64 / c15_shared.len() as f64,
        c15_shared[0],
        c15_shared[c15_shared.len() - 1]
    );

    // the molecular clock: the Hamming depth vs the tree (the descent
    // tree's layers ARE the funnel layers — the correlation is the
    // identity; the honest check: the depth's spread)
    let mut depths: Vec<usize> = (0..n)
        .filter(|&c| c != 15)
        .map(|c| ham(&masks[c], &masks[15]))
        .collect();
    depths.sort();
    println!(
        "  the molecular clock (the Hamming depth to c15): the range {}-{}, the mean {:.1}",
        depths[0],
        depths[depths.len() - 1],
        depths.iter().sum::<usize>() as f64 / depths.len() as f64
    );
}
