//! The vanishing sums of roots of unity — the Conway–Jones lane, as the
//! answer-spitter's family enumerator.
//!
//! Patrick's program, verified tonight against the banked checkpoints: the
//! certified facet functionals are SMALL-INTEGER combinations of roots of
//! unity (the alphabet {−3..3}, 45% zeros), and at every tight vertex the
//! sum VANISHES — the tight sets are vanishing sums of roots of unity. The
//! classical lane: Conway–Jones (the rotated minimal sums), Lam–Leung (the
//! p-adic length bounds), Krausz–Parry.
//!
//! This module carries the lane's two load-bearing pieces:
//!
//! 1. THE CLASSICAL FAMILIES: the minimal vanishing sums of ζ_q-powers,
//!    enumerated from the classical blocks and VERIFIED with the standing
//!    gauss lane's exact `Elem` arithmetic (`Root<Q>`, the algebraic
//!    integers — not the tabled `cyclotomic_integers` probe, which stays
//!    as tonight's validated scratch). For q = 8 the minimal blocks are
//!    the [2]-pairs {ζᵏ, ζᵏ⁺⁴}, the [4]-squares {ζᵏ, ζᵏ⁺², ζᵏ⁺⁴, ζᵏ⁺⁶},
//!    and the [8]-full wheel; Lam–Leung: every vanishing sum's length
//!    lies in the semigroup ⟨2, 4⟩, and every length-≤8 sum decomposes
//!    into rotations of these blocks.
//!
//! 2. THE BINARY-ROW TEMPLATE LAW: the closed-form family table — the
//!    staggered staircase, now derived for general even q (the named
//!    sequel, delivered: the q8 instance reproduces the walked table
//!    byte-exact, the count law cross-checks the nesting accumulator at
//!    every walked rung, and the q12 exam is its first new-rung run).
//!    For the binary row (2,2,2,q) the certified non-positivity facets
//!    are the wheel-arc templates: family p (p = 1 the base, then the
//!    odd primes p ≤ q−1) carries (p+1)/2 members; the member's B-wheel
//!    exclusion E_p peels the first (q−1−p)/2 values of the
//!    binary-tower-first order (the powers of two, then the rest
//!    ascending) off the wheel; the member's J-staircase peels the
//!    first (q−1−p)/2 + m values of the family's staircase order — the
//!    odds-led order [1, 3, 2, 5, 7, 6, …] for the wide families p ≥ 5,
//!    the ascending arc for the narrow families p ∈ {1, 3} (the walked
//!    p=3 middle rung's {1,2} against p ≥ 5's {1,3}). The class an
//!    (E_p, D)-template names is the complement-pair (|C_T|, |C_S|) =
//!    ((q−1−p)/2 + 1, (q−1−p)/2 + m + 1): the census is the pairs
//!    (a, b), a ≤ b ≤ q/2, over the rows a whose p = q+1−2a is an odd
//!    prime or the base — the composite rows are the silence, the
//!    prime rows the pulses — and the count is the banked nesting
//!    accumulator `classes(q) = 2 + Σ (p+1)/2`
//!    ([`crate::search::periodic::families`], walked q = 2..8:
//!    2, 2, 4, 4, 7, 7, 11; the q12 pulse: 17).
//!
//! The honest scope, stated plainly: the classical families and their
//! Elem-verified identities are mathematics; the template law's
//! spelling (which same-class (T, S) the table emits) is pinned by the
//! q8 oracle on the first three rungs of each order and continues by
//! the order's stated pattern — orbit-invariant (same complement-pair
//! ⇒ same class, verified against the banked q8 masks), so the class
//! census does not ride the continuation. The odd rungs (q = 3, 5, 7)
//! have fractional staggers and stay outside this law's domain.

use crate::gauss::{Elem, Root};
#[cfg(not(feature = "std"))]
use alloc::vec;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;
#[cfg(feature = "std")]
use std::vec::Vec;

/// The exact wheel-sum zero test at the walked rung q = 8, the exam's lane.
///
/// `Elem::<Root<8>>::root` builds each monomial exactly, the additions
/// stay exact, and the total must be the zero element — the Conway–Jones
/// verdict in the standing gauss lane's arithmetic.
pub fn is_vanishing_z8(exponents: &[usize]) -> bool {
    type Z8 = Elem<Root<8, 16>, 16>;
    let mut acc = Z8::zero();
    for &e in exponents {
        acc = acc.add(&Z8::root(e));
    }
    acc == Z8::zero()
}

/// The classical minimal blocks of the q = 8 wheel, as exponent sets:
/// the [2]-pair, the [4]-square, the [8]-full — eachElem-verified to
/// vanish, each a rotation-orbit representative (Conway–Jones: the
/// families are the rotations).
pub const Z8_MINIMAL_BLOCKS: [&[usize]; 3] = [&[0, 4], &[0, 2, 4, 6], &[0, 1, 2, 3, 4, 5, 6, 7]];

/// Verify the three classical minimal blocks of the q = 8 wheel, exactly:
/// the [2]-pair {1, −1}, the [4]-square {1, i, −1, −i}, the [8]-full
/// wheel. This is the module'sElem receipt for the lane's ground blocks.
pub fn verify_z8_minimal_blocks() -> bool {
    Z8_MINIMAL_BLOCKS.iter().all(|b| is_vanishing_z8(b))
}

/// Lam–Leung's length bound at q = 8: a vanishing sum's length lies in
/// the semigroup ⟨2, 4⟩ = the even numbers ≥ 2 (2 and 4 generate it).
pub const fn lam_leung_length_legal(len: usize) -> bool {
    len == 0 || (len >= 2 && len % 2 == 0)
}

/// The template families of the binary row (2,2,2,q): p = 1 (the base)
/// then the odd primes p ≤ q−1, each carrying (p+1)/2 members. The count
/// is the nesting accumulator's own arithmetic — cross-checked against
/// [`crate::search::periodic::families`] by the spitter.
pub const fn family_prime_and_members(q: usize) -> [(usize, usize); 5] {
    // (p, members) rows, 0-terminated. q = 8: (1,1), (3,2), (5,3), (7,4).
    let mut out = [(0usize, 0usize); 5];
    let mut n = 0usize;
    // the base family p = 1
    out[n] = (1, 1);
    n += 1;
    let mut p = 3usize;
    while p + 1 <= q && n < 5 {
        if is_odd_prime(p) {
            out[n] = (p, (p + 1) / 2);
            n += 1;
        }
        p += 2;
    }
    out
}

/// Odd-prime test, const, small inputs (the periodic table's own shape).
pub const fn is_odd_prime(n: usize) -> bool {
    if n < 3 || n % 2 == 0 {
        return false;
    }
    let mut d = 3usize;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 2;
    }
    true
}

/// The binary-tower-first exclusion order at even rung q: the powers of
/// two below q ascending, then the rest of the wheel ascending. The
/// B-wheel exclusion E_p of family p peels this order's first
/// (q−1−p)/2 values. q = 8: [1, 2, 4, 3, 5, 6, 7] — the walked
/// `exclusion_order_z8` receipt.
pub fn exclusion_order(q: usize) -> Vec<usize> {
    let mut order = Vec::with_capacity(q - 1);
    let mut pow = 1usize;
    while pow < q {
        order.push(pow);
        pow *= 2;
    }
    for b in 1..q {
        if !b.is_power_of_two() {
            order.push(b);
        }
    }
    order
}

/// The odds-led staircase order at even rung q (the wide families
/// p ≥ 5): the ascending arc with the single transposition 2 ↔ 3 —
/// [1, 3, 2, 4, 5, 6, …]. The conjugate pair {ζ^1, ζ^3} (whose sum is
/// √2·ζ^2) is pulled ahead of its mean at the second rung; the arc
/// heals from the third rung on. The q8 oracle pins the first three
/// rungs (the S-peels {1}, {1,3}, {1,2,3}); beyond them the order is
/// the arc — the representative spelling, orbit-invariant, so the
/// class census does not ride it.
pub fn staircase_order_wide(q: usize) -> Vec<usize> {
    (1..q)
        .map(|b| {
            if b == 2 {
                3
            } else if b == 3 {
                2
            } else {
                b
            }
        })
        .collect()
}

/// THE STAGGERED STAIRCASE (the closed form): the binary-row family
/// table at even rung q, one row per template candidate,
/// `(family, member_within_family, T, S)` — the B-wheel set and the
/// J(0,0) staircase set.
///
/// Family p (the odd primes p ≤ q−1 in descending order, then the
/// base p = 1) staggers by s = (q−1−p)/2 and carries (p+1)/2 members
/// (the base one): the B-wheel exclusion peels the first s values of
/// [`exclusion_order`]; member m's J-staircase peels the first s+m
/// values of the family's staircase order — [`staircase_order_wide`]
/// for the wide families p ≥ 5, the ascending arc for the narrow
/// families p ∈ {1, 3}. The class each row names is the
/// complement-pair (s+1, s+m+1); the census over all rows is the
/// nesting accumulator [`crate::search::periodic::families`] minus
/// the positivity limit. The q8 instance is byte-verified against the
/// banked `bell_2228_classes.masks` oracle by the spitter exam; the
/// count law holds at every walked rung q = 2, 4, 6, 8 and predicts
/// the q12 pulse: 16 templates + positivity = 17.
pub fn binary_row_family_table_q(q: usize) -> Vec<(usize, usize, Vec<usize>, Vec<usize>)> {
    assert!(
        q >= 2 && q % 2 == 0,
        "the staggered staircase is the even-rung law (q = {q} refused)"
    );
    let excl = exclusion_order(q);
    let wide = staircase_order_wide(q);
    let asc: Vec<usize> = (1..q).collect();
    let mut out = Vec::new();
    // the stagger s runs 0..=(q-2)/2: p = q-1-2s descends the primes to the base;
    // the composite rows are the silence (q12's p = 9 never materializes)
    for s in 0..=(q - 2) / 2 {
        let p = q - 1 - 2 * s;
        if p > 1 && !is_odd_prime(p) {
            continue;
        }
        let stair: &[usize] = if p >= 5 { &wide } else { &asc };
        let t: Vec<usize> = (1..q)
            .filter(|b| !excl.iter().take(s).any(|e| e == b))
            .collect();
        let members = if p == 1 { 1 } else { (p + 1) / 2 };
        for m in 0..members {
            let j = s + m;
            let s_set: Vec<usize> = (1..q)
                .filter(|b| !stair.iter().take(j).any(|d| d == b))
                .collect();
            out.push((p, m, t.clone(), s_set));
        }
    }
    out
}

/// The walked binary-row family table at q = 8 — the closed form's
/// q8 instance ([`binary_row_family_table_q`]), byte-verified against
/// the banked `bell_2228_classes.masks` by the spitter exam. The
/// class-count law this table instantiates is the nesting accumulator
/// `2 + Σ (p+1)/2` ([`crate::search::periodic::families`]): family p
/// carries (p+1)/2 members at staggered staircase positions, the base
/// p = 1 one member, positivity the degenerate limit.
pub fn binary_row_family_table() -> Vec<(usize, usize, Vec<usize>, Vec<usize>)> {
    binary_row_family_table_q(8)
}

/// The J-staircase removal order behind the wide families' S-sets at
/// q = 8: the ascending arc with the conjugate pair (1, 3) pulled
/// ahead of its mean 2 — [1, 3, 2, 4, 5, 6, 7]. The first three rungs
/// are the walked table's peels ({1}, {1,3}, {1,2,3}); the tail is the
/// arc. (The pre-derivation guess [1, 3, 5, 7, 2, 4, 6] — pure odds
/// first — died at the third rung: the walked peel is {1,2,3}, not
/// {1,3,5}. The narrow families p ∈ {1, 3} walk the pure ascending arc
/// instead: their middle rung peels {1, 2}.)
pub const fn staircase_order_z8() -> [usize; 7] {
    [1, 3, 2, 4, 5, 6, 7]
}

/// The B-wheel exclusion order behind the table's T-sets: the binary
/// tower's powers of two first — {} (p=7), {1} (p=5), {1,2} (p=3),
/// {1,2,4} (p=1) are the walked prefixes of (1, 2, 4, 3, 5, 6, 7).
pub const fn exclusion_order_z8() -> [usize; 7] {
    [1, 2, 4, 3, 5, 6, 7]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_classical_blocks_vanish_exactly() {
        assert!(
            verify_z8_minimal_blocks(),
            "the [2], [4], [8] blocks must vanish in Z[ζ_8]"
        );
    }

    #[test]
    fn the_rotated_blocks_vanish_too() {
        // every rotation of a minimal block is again a vanishing sum
        for shift in 0..8usize {
            assert!(
                is_vanishing_z8(&[shift, shift + 4]),
                "the rotated [2]-pair at {shift}"
            );
            assert!(
                is_vanishing_z8(&[shift, shift + 2, shift + 4, shift + 6]),
                "the rotated [4]-square at {shift}"
            );
        }
        assert!(
            is_vanishing_z8(&(0..8).collect::<Vec<_>>()),
            "the full wheel"
        );
    }

    #[test]
    fn the_decompositions_vanish_and_obey_lam_leung() {
        // [2]+[2], [4]+[4], [2]+[6]: the length-≤8 decompositions
        assert!(is_vanishing_z8(&[0, 4, 1, 5]));
        assert!(is_vanishing_z8(&[0, 2, 4, 6, 1, 3, 5, 7]));
        assert!(is_vanishing_z8(&[0, 4, 1, 2, 3, 5, 6, 7]));
        for len in [1usize, 3, 5, 7] {
            assert!(!lam_leung_length_legal(len), "length {len} is not in ⟨2,4⟩");
        }
        for len in [2usize, 4, 6, 8] {
            assert!(lam_leung_length_legal(len), "length {len} is in ⟨2,4⟩");
        }
    }

    #[test]
    fn the_family_ladder_matches_the_nesting_law() {
        // q = 8: the base + p=3 (2) + p=5 (3) + p=7 (4) = 11 with positivity
        let fams = family_prime_and_members(8);
        assert_eq!(fams[0], (1, 1), "the base family");
        assert_eq!(fams[1], (3, 2), "the p=3 family");
        assert_eq!(fams[2], (5, 3), "the p=5 family");
        assert_eq!(fams[3], (7, 4), "the p=7 family");
        let templates: usize = fams.iter().take_while(|f| f.0 != 0).map(|f| f.1).sum();
        assert_eq!(templates, 10, "ten templates + positivity = the nesting 11");
        assert_eq!(
            templates + 1,
            crate::search::periodic::families(8),
            "the nesting accumulator counts positivity too"
        );
    }

    #[test]
    fn the_walked_family_table_is_the_closed_forms_q8_instance() {
        // the byte anchor: the closed form reproduces the walked q8
        // table row for row — the literals below are the decode of the
        // banked bell_2228 oracle rays the spitter exam byte-compares
        // against
        let walked: Vec<(usize, usize, Vec<usize>, Vec<usize>)> = vec![
            (7, 0, (1..8).collect(), (1..8).collect()),
            (7, 1, (1..8).collect(), (2..8).collect()),
            (7, 2, (1..8).collect(), vec![2, 4, 5, 6, 7]), // wheel minus {1,3}
            (7, 3, (1..8).collect(), vec![4, 5, 6, 7]),
            (5, 0, (2..8).collect(), (2..8).collect()),
            (5, 1, (2..8).collect(), vec![2, 4, 5, 6, 7]),
            (5, 2, (2..8).collect(), vec![4, 5, 6, 7]),
            (3, 0, (3..8).collect(), (3..8).collect()), // the middle rung: {1,2}
            (3, 1, (3..8).collect(), vec![4, 5, 6, 7]),
            (1, 0, vec![3, 5, 6, 7], vec![4, 5, 6, 7]), // wheel minus {1,2,4}
        ];
        assert_eq!(
            binary_row_family_table_q(8),
            walked,
            "the closed form must reproduce the walked q8 table byte-exact"
        );
        assert_eq!(binary_row_family_table(), walked);
        // the orders: the binary-tower-first exclusion, the transposed arc
        assert_eq!(exclusion_order(8), exclusion_order_z8());
        assert_eq!(exclusion_order(12), vec![1, 2, 4, 8, 3, 5, 6, 7, 9, 10, 11]);
        assert_eq!(
            staircase_order_wide(8),
            staircase_order_z8(),
            "the wide order's q8 receipt"
        );
        assert_eq!(staircase_order_wide(8), vec![1, 3, 2, 4, 5, 6, 7]);
    }

    #[test]
    fn the_closed_form_counts_the_nesting_law_at_every_walked_rung() {
        // the certified even rungs: templates + positivity = families(q)
        // (the walked ledger 2, 4, 7, 11 at q = 2, 4, 6, 8), the q12
        // pulse predicted, the composite rows silent
        for (q, walked) in [(2usize, 2usize), (4, 4), (6, 7), (8, 11), (12, 17)] {
            let table = binary_row_family_table_q(q);
            assert_eq!(
                table.len() + 1,
                crate::search::periodic::families(q),
                "the closed form left the nesting accumulator at q = {q}"
            );
            assert_eq!(table.len() + 1, walked, "the walked census at q = {q}");
        }
    }

    #[test]
    fn the_composite_row_is_the_silence() {
        // q = 12: the stagger s = 1 would carry p = 9 — composite, no
        // family, the a = 2 row of the pair census never materializes
        let table = binary_row_family_table_q(12);
        let pairs: Vec<(usize, usize)> = table
            .iter()
            .map(|(p, m, t, _)| {
                let st = (12 - 1 - p) / 2;
                (12 - t.len(), st + 1 + m) // the complement pair (|C_T|, |C_S|)
            })
            .collect();
        let expect: Vec<(usize, usize)> = vec![
            (1, 1),
            (1, 2),
            (1, 3),
            (1, 4),
            (1, 5),
            (1, 6), // p = 11: the pulse row
            (3, 3),
            (3, 4),
            (3, 5),
            (3, 6), // p = 7
            (4, 4),
            (4, 5),
            (4, 6), // p = 5
            (5, 5),
            (5, 6), // p = 3
            (6, 6), // the base p = 1
        ];
        assert_eq!(pairs, expect, "the q12 complement-pair census");
        assert!(
            !pairs.iter().any(|(a, _)| *a == 2),
            "the p = 9 composite row must stay silent"
        );
    }

    #[test]
    fn the_q12_pulse_rows_spell_the_staircase() {
        let table = binary_row_family_table_q(12);
        // the p = 11 family: the full wheel, the wide staircase's arc
        let p11: Vec<&(usize, usize, Vec<usize>, Vec<usize>)> =
            table.iter().filter(|r| r.0 == 11).collect();
        assert_eq!(p11.len(), 6, "f(11) = (11+1)/2 = 6 births");
        assert_eq!(p11[0].2, (1..12).collect::<Vec<_>>(), "the diagonal's T");
        assert_eq!(p11[0].3, (1..12).collect::<Vec<_>>());
        assert_eq!(p11[1].3, (2..12).collect::<Vec<_>>(), "peel 1");
        assert_eq!(p11[2].3, vec![2, 4, 5, 6, 7, 8, 9, 10, 11], "peel 1,3");
        assert_eq!(p11[3].3, (4..12).collect::<Vec<_>>(), "peel 1,2,3");
        assert_eq!(p11[4].3, (5..12).collect::<Vec<_>>(), "peel 1,2,3,4");
        assert_eq!(p11[5].3, (6..12).collect::<Vec<_>>(), "peel 1..5");
        // the base p = 1: the binary tower's full exclusion 1,2,4,8
        // then 3, and the narrow ascending arc
        let base = table.iter().find(|r| r.0 == 1).unwrap();
        assert_eq!(base.2, vec![5, 6, 7, 9, 10, 11], "wheel minus 1,2,4,8,3");
        assert_eq!(base.3, (6..12).collect::<Vec<_>>(), "the arc peel 1..5");
    }

    #[test]
    fn the_odd_rungs_stay_outside_the_laws_domain() {
        // the stagger (q-1-p)/2 is fractional at odd q: the law refuses
        let result = std::panic::catch_unwind(|| binary_row_family_table_q(7));
        assert!(result.is_err(), "the odd rung must be refused honestly");
    }
}
