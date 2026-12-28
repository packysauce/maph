//! The delegation ladder: the whole tower (2,2,2,q), q = 2..8, each
//! consecutive rung pair's classes checked for digit-space containment
//! — which classes recur (the subnet's usable hosts kept), which refuse
//! (the births), which merge (two lower classes into one higher). The
//! graph is the periodic table's chemistry: delegation ancestry instead
//! of census order. The census theorem's prediction to test: the
//! refusals should track the birth law — silent at q = 3, 5, 7, births
//! at q = 4, 6, 8.
use maph::search::gale_dd::{HoloPolicy, walk_classes};

/// The vertex's digit triple (fa, b0, b1), const arithmetic.
const fn vertex_digits<const Q: usize>(v: usize) -> (usize, usize, usize) {
    let fa = v / (Q * Q);
    let rest = v % (Q * Q);
    let b0 = rest % Q;
    let b1 = rest / Q;
    (fa, b0, b1)
}

fn digit_set<const Q: usize>(mask: &[u64], total: usize) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    for v in 0..total {
        let lit = mask
            .get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false);
        if lit {
            out.push(vertex_digits::<Q>(v));
        }
    }
    out.sort();
    out.dedup();
    out
}

struct Rung<const Q: usize> {
    ids: Vec<usize>,
    ms: Vec<usize>,
    sets: Vec<Vec<(usize, usize, usize)>>,
}

fn walk_rung<const Q: usize>(cap: usize) -> Rung<Q> {
    let report = walk_classes(2, 2, 2, Q, cap, HoloPolicy::Auto, None).expect("the walk");
    let total = 4 * Q * Q;
    Rung {
        ids: report.classes.iter().map(|c| c.id).collect(),
        ms: report.classes.iter().map(|c| c.m).collect(),
        sets: report
            .masks
            .iter()
            .map(|m| digit_set::<Q>(m, total))
            .collect(),
    }
}

fn contains(hi: &[(usize, usize, usize)], lo: &[(usize, usize, usize)]) -> bool {
    lo.iter().all(|t| hi.binary_search(t).is_ok())
}

fn main() {
    // the tower walked once, each rung's digit-sets kept
    let rung2 = walk_rung::<2>(200_000);
    let rung3 = walk_rung::<3>(200_000);
    let rung4 = walk_rung::<4>(200_000);
    let rung5 = walk_rung::<5>(200_000);
    let rung6 = walk_rung::<6>(200_000);
    let rung7 = walk_rung::<7>(200_000);
    let rung8 = walk_rung::<8>(200_000);

    // the checks: every consecutive pair, every class pair
    type AnyRung = (Vec<usize>, Vec<usize>, Vec<Vec<(usize, usize, usize)>>);
    let ladder: [(usize, AnyRung); 7] = [
        (2, (rung2.ids.clone(), rung2.ms.clone(), rung2.sets.clone())),
        (3, (rung3.ids.clone(), rung3.ms.clone(), rung3.sets.clone())),
        (4, (rung4.ids.clone(), rung4.ms.clone(), rung4.sets.clone())),
        (5, (rung5.ids.clone(), rung5.ms.clone(), rung5.sets.clone())),
        (6, (rung6.ids.clone(), rung6.ms.clone(), rung6.sets.clone())),
        (7, (rung7.ids.clone(), rung7.ms.clone(), rung7.sets.clone())),
        (8, (rung8.ids.clone(), rung8.ms.clone(), rung8.sets.clone())),
    ];
    for w in 0..6 {
        let (q_lo, (ids_lo, ms_lo, sets_lo)) = &ladder[w];
        let (q_hi, (ids_hi, _ms_hi, sets_hi)) = &ladder[w + 1];
        println!(
            "== the delegation {} -> {} ({} classes -> {}) ==",
            q_lo,
            q_hi,
            ids_lo.len(),
            ids_hi.len()
        );
        let mut recurred = 0usize;
        let mut refused = 0usize;
        for (li, ls) in sets_lo.iter().enumerate() {
            let mut found = Vec::new();
            for (hi_i, hs) in sets_hi.iter().enumerate() {
                if contains(hs, ls) {
                    found.push(ids_hi[hi_i]);
                }
            }
            if found.is_empty() {
                refused += 1;
                println!(
                    "  c{} (m = {}) REFUSED — new at {}",
                    ids_lo[li], ms_lo[li], q_hi
                );
            } else {
                recurred += 1;
                let into: Vec<String> = found.iter().map(|c| format!("c{}", c)).collect();
                println!(
                    "  c{} (m = {}) -> {}",
                    ids_lo[li],
                    ms_lo[li],
                    into.join(", ")
                );
            }
        }
        println!(
            "  ({} recurred, {} refused; the census says {} classes at {})",
            recurred,
            refused,
            ids_hi.len(),
            q_hi
        );
        println!();
    }
}
