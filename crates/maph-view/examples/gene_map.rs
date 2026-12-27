//! Spike 007 — the gene map. Patrick's correction: "that's literally
//! what we do with the rays" — the double description IS the knockout
//! instrument: each ray a wall, the classes what survives the cuts.
//! Spike 007 runs the knockout logic one level down, where the genes
//! live: the CG lift's 48 columns. Each vertex's row is sparse (1-2
//! nonzeros — the structure probe's finding), so each column drives a
//! specific vertex set; each class's ray expresses the columns it
//! needs. The census, per column:
//!   1. the driven set: how many vertices' rows touch it;
//!   2. the expression: how many classes' rays are nonzero there, in
//!      how many distinct values;
//!   3. the knockout: zero the column across all 34 class rays — how
//!      many classes stay distinct? The collapse = the gene's
//!      essentiality ("what does this gene do": which class pairs it
//!      separates).
use maph::search::gale_dd::parse_checkpoint_file;
use maph::search::pivot_isa::Rows;
use std::path::Path;

fn main() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (scen, rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    println!(
        "the scenario {:?}, {} rays, {} masks",
        scen,
        rays.len(),
        masks.len()
    );
    let width = rays.first().map(|r| r.len()).unwrap_or(0);
    println!("the ray width: {}", width);
    let rows = Rows::of_scenario(2, 4, 2, 4).expect("the scenario certifies");
    assert_eq!((rows.count(), rows.width()), (256, 49));

    println!();
    println!("== the knockout census (zero one gene, count the surviving classes) ==");
    let mut knockouts: Vec<(usize, usize, usize)> = Vec::new();
    for k in 0..width {
        let mut killed: Vec<Vec<i128>> = rays.clone();
        for r in killed.iter_mut() {
            r[k] = 0;
        }
        let mut distinct: Vec<Vec<i128>> = killed.clone();
        distinct.sort();
        distinct.dedup();
        let collapse = rays.len() - distinct.len();
        knockouts.push((k, distinct.len(), collapse));
    }
    knockouts.sort_by_key(|&(_, _, collapse)| std::cmp::Reverse(collapse));
    for &(k, surviving, collapse) in knockouts.iter().take(12) {
        println!(
            "  the gene {:>2}: the knockout leaves {} distinct classes (the collapse {})",
            k, surviving, collapse
        );
    }
    let zero_collapse: Vec<usize> = knockouts
        .iter()
        .filter(|&&(_, _, c)| c == 0)
        .map(|&(k, _, _)| k)
        .collect();
    println!(
        "  the zero-collapse genes: {} of {} (the genes no single class pair needs)",
        zero_collapse.len(),
        width
    );

    println!();
    println!("== the top genes' profiles ==");
    for &(k, _, collapse) in knockouts.iter().take(8) {
        let driven: Vec<usize> = (0..256usize).filter(|&v| rows.row(v)[k] != 0).collect();
        let expressed: Vec<usize> = (0..rays.len()).filter(|&c| rays[c][k] != 0).collect();
        let mut vals: Vec<i128> = rays.iter().map(|r| r[k]).collect();
        vals.sort();
        vals.dedup();
        println!(
            "  the gene {:>2}: drives {} vertices, expressed by {} classes in {} values, the knockout collapse {}",
            k,
            driven.len(),
            expressed.len(),
            vals.len(),
            collapse
        );
    }
    println!();
    println!("== the synthetic-lethality screen (the pair knockouts) ==");
    let mut lethal: Vec<(usize, usize, usize)> = Vec::new();
    for k1 in 0..width {
        for k2 in (k1 + 1)..width {
            let mut killed: Vec<Vec<i128>> = rays.clone();
            for r in killed.iter_mut() {
                r[k1] = 0;
                r[k2] = 0;
            }
            let mut distinct: Vec<Vec<i128>> = killed.clone();
            distinct.sort();
            distinct.dedup();
            let collapse = rays.len() - distinct.len();
            if collapse > 0 {
                lethal.push((k1, k2, collapse));
            }
        }
    }
    lethal.sort_by_key(|&(_, _, c)| std::cmp::Reverse(c));
    println!(
        "  the lethal pairs: {} of {} possible (the pairs whose knockout collapses classes)",
        lethal.len(),
        width * (width - 1) / 2
    );
    for &(k1, k2, collapse) in lethal.iter().take(10) {
        // which class pair does this lethal pair hold apart?
        let mut killed: Vec<Vec<i128>> = rays.clone();
        for r in killed.iter_mut() {
            r[k1] = 0;
            r[k2] = 0;
        }
        let mut twin: Option<(usize, usize)> = None;
        for i in 0..rays.len() {
            for j in (i + 1)..rays.len() {
                if killed[i] == killed[j] {
                    twin = Some((i, j));
                }
            }
        }
        println!(
            "  the genes {} x {}: the collapse {}, the held-apart pair: {:?}",
            k1, k2, collapse, twin
        );
    }
    let _ = masks;
}
