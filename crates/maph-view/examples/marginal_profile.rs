//! The marginal profile of each class mask: the distinct-value counts of
//! the de Bruijn read chain A f, A^2 f, A^3 f (A^4 f is the popcount),
//! set against the 16x16 row-vocabulary tier census.
//!
//! The chain's buckets are the answer-digit marginals: the newest digit
//! is b0 (setting 0 of Bob), so
//!   A^3 f = the 4 buckets of b0,
//!   A^2 f = the 16 buckets of Bob's strategy fb = (b0, b1),
//!   A^1 f = the 64 buckets of (a0, fb) (counting over Alice's a1).
use maph::de_bruijn::{MAX_VERTICES, read_iterated};
use maph::pow2_mask::Pow2Mask;
use maph::search::gale_dd::parse_checkpoint_file;
use std::collections::BTreeMap;
use std::path::Path;

const K: usize = 4;
const N: usize = 4;
const V: usize = 256;

fn row_tier(m: &Pow2Mask<4>) -> usize {
    let mut rows: Vec<u16> = Vec::with_capacity(16);
    for fa in 0..16usize {
        let mut w = 0u16;
        for fb in 0..16usize {
            if m.test(fa * 16 + fb) {
                w |= 1 << fb;
            }
        }
        rows.push(w);
    }
    rows.sort_unstable();
    rows.dedup();
    rows.len()
}

fn vals_distinct(v: &[u32]) -> Vec<u32> {
    let mut s = v.to_vec();
    s.sort_unstable();
    s.dedup();
    s
}

fn main() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_scen, _rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let v: Vec<Pow2Mask<4>> = masks.iter().map(|m| Pow2Mask::from_words(m)).collect();
    let n = v.len();

    println!("== the marginal profile per class ==");
    println!("  cls  lit tier   d0 d1 d2 d3   A3 buckets (b0=0..3)           A1 value multiset");
    let mut profiles: BTreeMap<(usize, usize, usize), Vec<usize>> = BTreeMap::new();
    let mut tier_of = vec![0usize; n];
    let mut by_tier: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut d1_hist: BTreeMap<usize, usize> = BTreeMap::new();
    let mut d2_hist: BTreeMap<usize, usize> = BTreeMap::new();
    let mut d3_hist: BTreeMap<usize, usize> = BTreeMap::new();
    for (ci, m) in v.iter().enumerate() {
        let f: Vec<u32> = (0..V).map(|w| m.test(w) as u32).collect();
        let mut out = [0u32; MAX_VERTICES];
        let mut ds = Vec::new();
        let mut a1_vals = Vec::new();
        let mut a3 = Vec::new();
        for step in 0..N {
            read_iterated::<K, N>(&f, step, &mut out[..V]);
            let dv = vals_distinct(&out[..V]);
            ds.push(dv.len());
            if step == 1 {
                a1_vals = dv;
            }
            if step == 3 {
                a3 = out[..4].to_vec();
            }
        }
        let t = row_tier(m);
        tier_of[ci] = t;
        by_tier.entry(t).or_default().push(ci);
        *d1_hist.entry(ds[1]).or_insert(0) += 1;
        *d2_hist.entry(ds[2]).or_insert(0) += 1;
        *d3_hist.entry(ds[3]).or_insert(0) += 1;
        profiles.entry((ds[1], ds[2], ds[3])).or_default().push(ci);
        println!(
            "  c{ci:<2} {:>3}  {:>2}   {:>2} {:>2} {:>2} {:>2}   {:?}          {:?}",
            m.popcount(),
            t,
            ds[0],
            ds[1],
            ds[2],
            ds[3],
            a3,
            a1_vals
        );
    }
    println!("\nd1 distinct-count histogram (A^1 on 64 buckets): {d1_hist:?}");
    println!("d2 histogram (A^2 on 16 buckets): {d2_hist:?}");
    println!("d3 histogram (A^3 on 4 buckets): {d3_hist:?}");
    println!("\n== profiles (d1,d2,d3) as classes ==");
    for (p, cs) in &profiles {
        println!("  {p:?}: {} classes {:?}", cs.len(), cs);
    }
    println!("\n== tier vs profile ==");
    for (t, cs) in &by_tier {
        let mut ps = BTreeMap::new();
        for &c in cs {
            *ps.entry((
                vals_profile(&v, c)[1],
                vals_profile(&v, c)[2],
                vals_profile(&v, c)[3],
            ))
            .or_insert(0usize) += 1;
        }
        println!("  tier {t:>2} ({} classes): {ps:?}", cs.len());
    }
    let _: Vec<usize> = tier_of;

    // ---- the structural characterisation of d1 < 5 ----
    let mut xor1_classes = Vec::new();
    let mut xor2_classes = Vec::new();
    let mut prefix_classes = Vec::new();
    let mut d1_lt5 = Vec::new();
    let mut d1_eq5 = Vec::new();
    let mut tier_mismatch = Vec::new();
    for (ci, m) in v.iter().enumerate() {
        let prof = vals_profile(&v, ci);
        let inv1 = (0..V).all(|w| m.test(w) == m.test(w ^ 1));
        let inv2 = (0..V).all(|w| m.test(w) == m.test(w ^ 2));
        let const123 = (0..64usize).all(|ctx| {
            let mut p = 0u8;
            for b0 in 0..4usize {
                if m.test(ctx * 4 + b0) {
                    p |= 1 << b0;
                }
            }
            matches!(p, 0b0000 | 0b0001 | 0b1110 | 0b1111)
        });
        if inv1 {
            xor1_classes.push(ci);
        }
        if inv2 {
            xor2_classes.push(ci);
        }
        if const123 {
            prefix_classes.push(ci);
        }
        if prof[1] < 5 {
            d1_lt5.push(ci);
        } else {
            d1_eq5.push(ci);
        }
        // claim: d1 == 5 exactly when the tier is >= 9 (tiers 9, 12, 16)
        if (prof[1] == 5) != (row_tier(m) >= 9) {
            tier_mismatch.push(ci);
        }
    }
    println!("\n== the structural characterisation of the d1 < 5 classes ==");
    println!("  d1 < 5 ({}) : {:?}", d1_lt5.len(), d1_lt5);
    println!(
        "  invariant under b0 xor 1 ({}) : {:?}",
        xor1_classes.len(),
        xor1_classes
    );
    println!(
        "  invariant under b0 xor 2 ({}) : {:?}",
        xor2_classes.len(),
        xor2_classes
    );
    println!(
        "  constant on b0 in {{1,2,3}} (depends only on b0 == 0) ({}) : {:?}",
        prefix_classes.len(),
        prefix_classes
    );
    println!("  d1 == 5 iff tier >= 9: mismatches {:?}", tier_mismatch);
    let union: std::collections::BTreeSet<usize> = xor1_classes
        .iter()
        .chain(&xor2_classes)
        .chain(&prefix_classes)
        .copied()
        .collect();
    println!(
        "  the xor1, xor2 and const-123 families cover the d1 < 5 set: {}",
        union
            == d1_lt5
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>()
    );

    // every bipartition of the four b0 values (bit 0 kept in cell A), and which classes factor through one
    println!("\n== bipartitions of b0 = {{0,1,2,3}} realized by the block patterns ==");
    let bipartitions: [u8; 7] = [0b0001, 0b0011, 0b0101, 0b0111, 0b1001, 0b1011, 0b1101];
    for part in bipartitions {
        let mut cs = Vec::new();
        for (ci, m) in v.iter().enumerate() {
            let factors = (0..64usize).all(|ctx| {
                let mut p = 0u8;
                for b0 in 0..4usize {
                    if m.test(ctx * 4 + b0) {
                        p |= 1 << b0;
                    }
                }
                let a = p & part;
                let b = p & !part & 0b1111;
                (a == 0 || a == part) && (b == 0 || b == (!part & 0b1111))
            });
            if factors {
                cs.push(ci);
            }
        }
        let cells: Vec<String> = (0..4)
            .filter(|b| (part >> b) & 1 == 1)
            .map(|b| b.to_string())
            .collect();
        let oth: Vec<String> = (0..4)
            .filter(|b| (part >> b) & 1 == 0)
            .map(|b| b.to_string())
            .collect();
        println!(
            "  partition {{{}}} | {{{}}}: {} classes {:?}",
            cells.join(","),
            oth.join(","),
            cs.len(),
            cs
        );
    }

    // ---- the d1 < 5 classes: what makes their 4-blocks special? ----
    println!("\n== the d1 < 5 classes: block patterns over the newest digit b0 = v & 3 ==");
    for (ci, m) in v.iter().enumerate() {
        let prof = vals_profile(&v, ci);
        if prof[1] == 5 {
            continue;
        }
        let mut pat_counts: BTreeMap<u8, usize> = BTreeMap::new();
        for ctx in 0..64usize {
            let mut p = 0u8;
            for b0 in 0..4usize {
                if m.test(ctx * 4 + b0) {
                    p |= 1 << b0;
                }
            }
            *pat_counts.entry(p).or_insert(0) += 1;
        }
        // invariance under b0 -> b0 + 2 (v xor 2): every 4-bit pattern with bits 0^2 and 1^3 equal
        let inv2 = pat_counts
            .keys()
            .all(|&p| ((p >> 0) & 1) == ((p >> 2) & 1) && ((p >> 1) & 1) == ((p >> 3) & 1));
        // threshold: the lit set is a prefix {0..k} or a suffix {k..3} of b0 for every context
        let threshold = pat_counts.keys().all(|&p| {
            let p = p as u32;
            (p & (p + 1)) == 0 // low-bit prefix: 0,1,3,7,15
                || (p | (p + 1)) == 15 // high-bit suffix: 0,8,12,14,15
        });
        let pats: Vec<String> = pat_counts
            .iter()
            .map(|(&p, &c)| {
                let s: String = (0..4)
                    .rev()
                    .map(|k| if (p >> k) & 1 == 1 { '#' } else { '.' })
                    .collect();
                format!("{s}x{c}")
            })
            .collect();
        println!(
            "  c{ci:<2} tier {:>2} profile {:?}  patterns {}  xor2-invariant {inv2}  threshold-in-b0 {threshold}",
            row_tier(m),
            prof,
            pats.join(" ")
        );
    }
}

/// The distinct-value counts of A^0..A^3 for one class (recomputed; cheap).
fn vals_profile(v: &[Pow2Mask<4>], c: usize) -> [usize; 4] {
    let f: Vec<u32> = (0..V).map(|w| v[c].test(w) as u32).collect();
    let mut out = [0u32; MAX_VERTICES];
    let mut ds = [0usize; 4];
    for step in 0..4 {
        read_iterated::<K, N>(&f, step, &mut out[..V]);
        ds[step] = vals_distinct(&out[..V]).len();
    }
    ds
}
