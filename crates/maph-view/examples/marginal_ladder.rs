//! The marginal-profile law on the balanced ladder (2,q,2,q), q = 2, 3, 4:
//! vertices q^4 = B(q,4); the read chain A^m gives d1, d2, d3; the 16x16
//! style row-vocabulary tier; the b0-block bipartition test.
use maph::de_bruijn::{MAX_VERTICES, read_iterated};
use maph::search::gale_dd::parse_checkpoint_file;
use std::collections::BTreeSet;
use std::path::Path;

const N: usize = 4;

fn bit(m: &[u64], v: usize) -> bool {
    m.get(v / 64)
        .map(|w| (w >> (v % 64)) & 1 == 1)
        .unwrap_or(false)
}

fn distinct(v: &[u32]) -> usize {
    let mut s = v.to_vec();
    s.sort_unstable();
    s.dedup();
    s.len()
}

/// The row vocabulary: rows index fa = 0..q^2-1 (Alice's strategy), columns fb = 0..q^2-1 (Bob's).
fn tier<const Q: usize>(m: &[u64]) -> usize {
    let q2 = Q * Q;
    let mut rows: Vec<Vec<bool>> = Vec::new();
    for fa in 0..q2 {
        let mut r = Vec::with_capacity(q2);
        for fb in 0..q2 {
            r.push(bit(m, fa * q2 + fb));
        }
        if !rows.contains(&r) {
            rows.push(r);
        }
    }
    rows.len()
}

fn run<const Q: usize>() {
    let vcount = Q * Q * Q * Q;
    let name = match Q {
        2 => "bell_2222_classes.masks",
        3 => "bell_2333_classes.masks",
        4 => "bell_2244_34classes.masks",
        _ => "",
    };
    let ckpt = Path::new("/Users/packy/haskell-playground/cert").join(&name);
    if !ckpt.exists() {
        println!("  (no checkpoint {name})");
        return;
    }
    let (scen, _rays, masks) = parse_checkpoint_file(&ckpt).expect("the checkpoint");
    println!(
        "\n== scenario {scen:?}, {Q}^4 = {vcount} vertices, {} classes ==",
        masks.len()
    );
    let mut law_tier = Vec::new();
    let mut law_sat = Vec::new();
    for (ci, m) in masks.iter().enumerate() {
        let f: Vec<u32> = (0..vcount).map(|w| bit(m, w) as u32).collect();
        let mut out = [0u32; MAX_VERTICES];
        let mut ds = Vec::new();
        for step in 0..N {
            read_iterated::<Q, N>(&f, step, &mut out[..vcount]);
            ds.push(distinct(&out[..vcount]));
        }
        let t = tier::<Q>(m);
        // the b0-block bipartition test on the alphabet Z/Q (blocks of size Q)
        let mut patterns: BTreeSet<u32> = BTreeSet::new();
        for ctx in 0..(vcount / Q) {
            let mut p = 0u32;
            for b0 in 0..Q {
                if bit(m, ctx * Q + b0) {
                    p |= 1 << b0;
                }
            }
            patterns.insert(p);
        }
        // does every observed pattern factor through some bipartition (a union of at most 2 cells)?
        let mut factors_part: Option<u32> = None;
        for part in 1u32..(1 << Q) {
            if part & 1 == 0 {
                continue; // fix bit 0 in cell A
            }
            let ok = patterns.iter().all(|&p| {
                let a = p & part;
                let b = p & !part & ((1 << Q) - 1);
                (a == 0 || a == part) && (b == 0 || b == (!part & ((1 << Q) - 1)))
            });
            if ok {
                factors_part = Some(part);
                break;
            }
        }
        let sat = ds[1] == Q + 1;
        law_tier.push((ci, t, sat));
        law_sat.push(sat);
        let pats: Vec<String> = patterns
            .iter()
            .map(|p| format!("{p:0width$b}", width = Q))
            .collect();
        println!(
            "  c{ci:<2} lit {:>3} tier {:>2}  d=({},{},{})  sat(d1=q+1) {}  block-partition {:?}  patterns [{}]",
            m.iter().map(|w| w.count_ones() as usize).sum::<usize>(),
            t,
            ds[1],
            ds[2],
            ds[3],
            sat,
            factors_part.map(|p| format!("{p:0width$b}", width = Q)),
            pats.join(",")
        );
    }
    println!("  tier | saturated(d1=q+1) pairs: {law_tier:?}");
    let low_tiers: Vec<usize> = law_tier.iter().filter(|x| !x.2).map(|x| x.1).collect();
    let high_tiers: Vec<usize> = law_tier.iter().filter(|x| x.2).map(|x| x.1).collect();
    println!("  unsaturated tiers: {low_tiers:?}; saturated tiers: {high_tiers:?}");
    if Q >= 4 {
        let mut ok = true;
        for (ci, m) in masks.iter().enumerate() {
            let f: Vec<u32> = (0..vcount).map(|w| bit(m, w) as u32).collect();
            let mut out = [0u32; MAX_VERTICES];
            read_iterated::<Q, N>(&f, 1, &mut out[..vcount]);
            let d1 = distinct(&out[..vcount]);
            let mut patterns: BTreeSet<u32> = BTreeSet::new();
            for ctx in 0..(vcount / Q) {
                let mut p = 0u32;
                for b0 in 0..Q {
                    if bit(m, ctx * Q + b0) {
                        p |= 1 << b0;
                    }
                }
                patterns.insert(p);
            }
            let part_any = (1u32..(1 << Q)).filter(|&part| part & 1 == 1).any(|part| {
                patterns.iter().all(|&p| {
                    let a = p & part;
                    let b = p & !part & ((1 << Q) - 1);
                    (a == 0 || a == part) && (b == 0 || b == (!part & ((1 << Q) - 1)))
                })
            });
            let _ = ci;
            if (d1 == Q + 1) != !part_any {
                ok = false;
            }
        }
        println!("  prediction (q >= 4): d1 = q+1 iff no bipartition factors: holds={ok}");
    } else {
        println!("  prediction (q >= 4): n/a at q = {Q} (the q = 3 (1,2)-split exception)");
    }
}

fn main() {
    run::<2>();
    run::<3>();
    run::<4>();
}
