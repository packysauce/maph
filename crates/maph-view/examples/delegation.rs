//! The delegation check: do the rung-(q−1) class masks embed in the
//! rung-q class masks under the digit-space identity — the same answer
//! digits valid in the wider radix? Spike 005 ran this containment
//! index-linearly and it failed 0/7 (the CG blocks are width-dependent:
//! the address bits don't sit at the same positions). The digit-space
//! form is the width-independent layout: fa, b0, b1 as digit VALUES,
//! the q−1 digits a subset of the q digits. If the structure delegates,
//! every lower-rung class's digit-set sits inside some higher-rung
//! class's digit-set; if it doesn't, the refusals name what's new.
//!
//! The digit layout is const-generic: the field arithmetic is the
//! census's own, computed at compile time per Q.
use maph::search::gale_dd::{HoloPolicy, walk_classes};

/// The vertex's digit triple (fa, b0, b1) — the answer digits, const
/// arithmetic, generic over the outcome radix. The vertex index is
/// fa * q^2 + b0 + q * b1 with fa < 4 (the Alice strategies at (2,2)).
const fn vertex_digits<const Q: usize>(v: usize) -> (usize, usize, usize) {
    let fa = v / (Q * Q);
    let rest = v % (Q * Q);
    let b0 = rest % Q;
    let b1 = rest / Q;
    (fa, b0, b1)
}

/// The digit-set of a mask: the (fa, b0, b1) triples, sorted.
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

fn main() {
    // the tower rows: q-1 and q of the same family, walked once each
    let lo = walk_classes(2, 2, 2, 3, 100_000, HoloPolicy::Auto, None).expect("the q3 walk");
    let hi = walk_classes(2, 2, 2, 4, 100_000, HoloPolicy::Auto, None).expect("the q4 walk");
    // the digit-sets, the low rung's embedded (its digits are a subset
    // of the high rung's: 0,1,2 ⊂ 0..4)
    let lo_sets: Vec<Vec<(usize, usize, usize)>> = lo
        .masks
        .iter()
        .map(|m| digit_set::<3>(m, 4 * 3 * 3))
        .collect();
    let hi_sets: Vec<Vec<(usize, usize, usize)>> = hi
        .masks
        .iter()
        .map(|m| digit_set::<4>(m, 4 * 4 * 4))
        .collect();
    println!(
        "the delegation check: q3's {} classes against q4's {}",
        lo_sets.len(),
        hi_sets.len()
    );
    for (li, ls) in lo_sets.iter().enumerate() {
        let mut found = Vec::new();
        for (hi_i, hs) in hi_sets.iter().enumerate() {
            // the containment: every lo digit-triple present in hi
            let contained = ls.iter().all(|t| hs.binary_search(t).is_ok());
            if contained {
                found.push(hi.classes[hi_i].id);
            }
        }
        let verdict = if found.is_empty() {
            "REFUSED (the structure is new at q4)".to_string()
        } else {
            format!(
                "delegates into {}",
                found
                    .iter()
                    .map(|c| format!("c{}", c))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        println!(
            "  q3 c{} (m = {}): {} of {} digits — {}",
            lo.classes[li].id,
            lo.classes[li].m,
            ls.len(),
            4 * 3 * 3,
            verdict
        );
    }
}
