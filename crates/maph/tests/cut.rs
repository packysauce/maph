//! Reals as cuts: the rationals below, and the supremum computed rather than cited.

use maph::cut::{
    ACutIsDownwardClosedWithNoGreatestElement, AFiniteSupremumIsTheLargestMember, CUT_COUNT, HALF,
    NoRationalIsTheLeastUpperBound, ONE, ROOT, THREE_HALVES, TWO,
    TheCutAndTheLadderNameTheSameReal, ZERO, below, below_any, improved, larger, less, name,
    same_name,
};

const CLOSED: ACutIsDownwardClosedWithNoGreatestElement =
    ACutIsDownwardClosedWithNoGreatestElement::witness();
const NO_LUB: NoRationalIsTheLeastUpperBound = NoRationalIsTheLeastUpperBound::witness();
const SUP: AFiniteSupremumIsTheLargestMember = AFiniteSupremumIsTheLargestMember::witness();
const BRIDGE: TheCutAndTheLadderNameTheSameReal = TheCutAndTheLadderNameTheSameReal::witness();

#[test]
fn every_cut_claim_is_evaluated() {
    let _ = (CLOSED, NO_LUB, SUP, BRIDGE);
}

/// Membership is whole-number arithmetic, with the sign handled: the root's cut knows which side a negative is on.
#[test]
fn the_cut_is_membership() {
    // 7/5 = 1.4 is below the root; 3/2 = 1.5 is not
    assert!(below(ROOT, 7, 5));
    assert!(!below(ROOT, 3, 2));
    // and every negative rational is below it, which comparing squares alone would get backwards
    assert!(below(ROOT, -5, 2));
    assert!(below(ZERO, -1, 100));
    assert!(!below(ZERO, 0, 1));
    // the rational cuts are decided the same way
    assert!(below(ONE, 1, 2));
    assert!(!below(ONE, 3, 2));
    assert!(below(HALF, 1, 3));
    assert!(!below(HALF, 1, 2));
    assert_eq!(CUT_COUNT, 6);
    assert!(same_name(name(ROOT), "the square root of two"));
    assert!(!same_name(name(ROOT), name(ONE)));
}

/// The Newton step from an upper bound: smaller and still above. That is why no rational is the boundary.
#[test]
fn the_step_improves_every_upper_bound() {
    // 3/2 is an upper bound of the root; the step is 17/12, strictly smaller and still above
    let (p, q) = improved(3, 2);
    assert_eq!((p, q), (17, 12));
    assert!(less(p, q, 3, 2), "the step is not smaller");
    assert!(p * p > 2 * q * q, "the step is not above the root");
    // iterate it: 17/12 -> 577/408, each closer and each an upper bound
    let (p2, q2) = improved(17, 12);
    assert_eq!((p2, q2), (577, 408));
    assert!(p2 * p2 > 2 * q2 * q2);
    assert!(less(p2, q2, 17, 12));
    // and it never lands on the root: the difference of squares is a nonzero whole number
    for (p, q) in [(3i64, 2i64), (17, 12), (577, 408), (99, 70)] {
        assert_ne!(p * p - 2 * q * q, 0, "{p}/{q} squared to two");
    }
}

/// The harmonic step beats every point below the root, which is what "no greatest element" means.
#[test]
fn the_harmonic_step_stays_below() {
    let (p, q) = ACutIsDownwardClosedWithNoGreatestElement::beat(ROOT, 7, 5).unwrap();
    // 4pq / (p^2 + 2q^2) = 140/99, above 7/5 and still under the root
    assert_eq!((p, q), (140, 99));
    assert!(less(7, 5, p, q), "the step did not beat 7/5");
    assert!(below(ROOT, p, q), "the step left the cut");
    // for a rational cut the average with its own value is the rule
    let (p, q) = ACutIsDownwardClosedWithNoGreatestElement::beat(ONE, 1, 2).unwrap();
    assert_eq!((p, q), (3, 4));
    assert!(below(ONE, p, q) && less(1, 2, p, q));
}

/// The bridge, at exact depths: the claim says "some rung", so the test pins *which*.
#[test]
fn the_rung_that_passes_is_pinned() {
    use maph::cut::TheCutAndTheLadderNameTheSameReal as Bridge;
    // the rational 1 is passed at depth 2, and 7/5 at depth 5
    assert_eq!(Bridge::depth_passing(1, 1), Some(2));
    assert_eq!(Bridge::depth_passing(7, 5), Some(5));
    assert_eq!(Bridge::depth_passing(0, 1), Some(1));
    // a rational above the cut is never passed, at any depth inside the ceiling
    assert_eq!(Bridge::depth_passing(3, 2), None);
    assert_eq!(Bridge::depth_passing(2, 1), None);
}

/// Suprema: the union of two cuts is the larger one's cut, so a finite least upper bound is decided in integers.
#[test]
fn the_supremum_is_computed() {
    assert_eq!(larger(HALF, ONE), ONE);
    assert_eq!(larger(ONE, HALF), ONE);
    assert_eq!(larger(ONE, ROOT), ROOT);
    assert_eq!(larger(ROOT, THREE_HALVES), THREE_HALVES);
    assert_eq!(larger(TWO, TWO), TWO);
    // the union's predicate really is the top's, rational by rational
    for &(p, q) in &[(7i64, 5i64), (3, 2), (1, 3), (-5, 2), (0, 1)] {
        assert_eq!(below_any(ONE, ROOT, p, q), below(ROOT, p, q), "{p}/{q}");
    }
}
