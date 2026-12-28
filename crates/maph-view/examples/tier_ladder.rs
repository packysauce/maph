//! The tier ladder across every banked checkpoint: the row-vocabulary
//! count (distinct row words of the fa x fb matrix) per class, the set of
//! tiers, and the number of distinct levels — the data behind the
//! tier-height pre-registration (levels 2, 3, 5 at outcome radix 2, 3, 4).
use maph::search::gale_dd::parse_checkpoint_file;
use std::collections::BTreeSet;
use std::path::Path;

fn bit(m: &[u64], v: usize) -> bool {
    m.get(v / 64)
        .map(|w| (w >> (v % 64)) & 1 == 1)
        .unwrap_or(false)
}

fn main() {
    let dir = Path::new("/Users/packy/haskell-playground/cert");
    let files = [
        "bell_2222_classes.masks",
        "bell_2223_classes.masks",
        "bell_2227_classes.masks",
        "bell_2228_classes.masks",
        "bell_2333_classes.masks",
        "bell_2334_classes.masks",
        "bell_2244_34classes.masks",
    ];
    println!("scenario | vertices | rows | cols | classes | tiers | levels");
    let extra: Vec<String> = std::env::args().skip(1).collect();
    let mut all: Vec<(String, std::path::PathBuf)> =
        files.iter().map(|f| (f.to_string(), dir.join(f))).collect();
    for e in &extra {
        all.push((e.clone(), std::path::PathBuf::from(e)));
    }
    for (f, p) in all {
        if !p.exists() {
            println!("{f}: (missing)");
            continue;
        }
        let ((sa, oa, sb, ob), _r, masks) = parse_checkpoint_file(&p).expect("parses");
        let ra = oa.pow(sa as u32);
        let rb = ob.pow(sb as u32);
        let mut tier_set: BTreeSet<usize> = BTreeSet::new();
        for m in &masks {
            let mut rows: Vec<Vec<bool>> = Vec::new();
            for fa in 0..ra {
                let r: Vec<bool> = (0..rb).map(|fb| bit(m, fa * rb + fb)).collect();
                if !rows.contains(&r) {
                    rows.push(r);
                }
            }
            tier_set.insert(rows.len());
        }
        let tiers: Vec<usize> = tier_set.iter().copied().collect();
        println!(
            "({sa},{oa},{sb},{ob}) | {} | {ra} | {rb} | {} | {tiers:?} | {}",
            ra * rb,
            masks.len(),
            tiers.len()
        );
    }
}
