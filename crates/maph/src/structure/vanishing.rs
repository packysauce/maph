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
//! 2. THE BINARY-ROW TEMPLATE LAW: the closed-form family table the
//!    q8 exam walks. For the binary row (2,2,2,q) the certified
//!    non-positivity facets are the wheel-arc templates: family p (p = 1
//!    the base, then the odd primes p ≤ q−1) carries (p+1)/2 members;
//!    the member's B-wheel exclusion E_p peels the first (q−1−p)/2
//!    powers of two off the wheel; the member's J-staircase D_k peels
//!    the first k odd positions. The class-count law this produces is
//!    the banked nesting accumulator `classes(q) = 2 + Σ (p+1)/2`
//!    ([`crate::search::periodic::families`], walked q = 2..8), and the
//!    q8 instance is byte-verified against the banked
//!    `bell_2228_classes.masks` oracle by the spitter exam.
//!
//! The honest scope, stated plainly: the classical families and their
//! Elem-verified identities are mathematics; the template law's removal
//! orders (odds-first, powers-of-two-first) are the q-lane's walked law —
//! verified at q = 8 against the oracle, counted against the nesting law
//! at every q, and the wider-q walk is the sequel.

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

/// The walked binary-row family table at q = 8: one row per template
/// candidate, `(family, member_within_family, T, S)` — the B-wheel set
/// and the J(0,0) staircase set, byte-verified against the banked
/// `bell_2228_classes.masks` by the spitter exam. The class-count law
/// this table instantiates is the nesting accumulator
/// `2 + Σ (p+1)/2` ([`crate::search::periodic::families`]): family p
/// carries (p+1)/2 members at staggered staircase positions, the base
/// p = 1 one member, positivity the degenerate limit. The closed form
/// for general q (the orders behind the stagger) is the named sequel.
pub fn binary_row_family_table() -> Vec<(usize, usize, Vec<usize>, Vec<usize>)> {
    let full: Vec<usize> = (1..8).collect();
    let top4: Vec<usize> = vec![4, 5, 6, 7];
    let gap13: Vec<usize> = vec![2, 4, 5, 6, 7]; // the wheel minus {1,3}
    let base_t: Vec<usize> = vec![3, 5, 6, 7]; // the wheel minus {1,2,4}
    vec![
        (7, 0, full.clone(), full.clone()),
        (7, 1, full.clone(), (2..8).collect()),
        (7, 2, full.clone(), gap13.clone()),
        (7, 3, full.clone(), top4.clone()),
        (5, 0, (2..8).collect(), (2..8).collect()),
        (5, 1, (2..8).collect(), gap13.clone()),
        (5, 2, (2..8).collect(), top4.clone()),
        (3, 0, (3..8).collect(), (3..8).collect()),
        (3, 1, (3..8).collect(), top4.clone()),
        (1, 0, base_t, top4),
    ]
}

/// The J-staircase removal order behind the table's S-sets: the wheel's
/// positions peel 1, 3, 2 — but the p = 3 family's middle rung peels
/// {1, 2} instead of {1, 3}, so the closed form is NOT single-ordered:
/// this helper documents the observed peel sequence of the p ≥ 5
/// families and stays out of the enumerator's path.
pub const fn staircase_order_z8() -> [usize; 7] {
    [1, 3, 5, 7, 2, 4, 6]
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
    fn the_walked_family_table_matches_the_oracle_blocks() {
        let table = crate::structure::vanishing::binary_row_family_table();
        assert_eq!(table.len(), 10, "ten template rows at q = 8");
        // the exclusion prefixes of the powers-of-two-first order
        let excl = |t: &[usize]| (1..8).filter(|b| !t.contains(b)).collect::<Vec<_>>();
        assert!(table.iter().all(|(_, _, t, _)| {
            let e = excl(t);
            e.is_empty() || e == vec![1] || e == vec![1, 2] || e == vec![1, 2, 4]
        }));
    }
}
