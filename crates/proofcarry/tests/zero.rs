//! A zero is a value; a pole is not.

use proofcarry::claims::{False, SameNumber};
use proofcarry::region::ZeroFree;
use proofcarry::zero::{At, AtPoint, LimitIsNotASample, NoZerosAllowsPoles};

const AT: AtPoint = AtPoint::witness();
const REGION: NoZerosAllowsPoles = NoZerosAllowsPoles::witness();
const APPROACH: LimitIsNotASample<64> = LimitIsNotASample::<64>::witness();

#[test]
fn three_outcomes_and_only_one_of_them_is_a_zero() {
    let _ = (AT, REGION, APPROACH);
    assert!(At::Zero.is_zero());
    assert!(At::Zero.has_a_value());
    assert!(!At::Zero.is_absent());

    assert!(At::NoValue.is_absent());
    assert!(!At::NoValue.has_a_value());
    assert!(!At::NoValue.is_zero());

    assert!(!At::Some(3).is_zero());
    assert!(!At::Some(3).is_absent());
    // the three are distinguishable, which is the only thing "kind" is for
    assert_ne!(At::Zero.kind(), At::NoValue.kind());
    assert_ne!(At::Zero.kind(), At::Some(3).kind());
}

#[test]
fn the_reciprocal_swaps_zero_and_pole() {
    assert_eq!(At::Zero.reciprocal(), At::NoValue);
    assert_eq!(At::NoValue.reciprocal(), At::Zero);
    assert_eq!(At::Some(2).reciprocal(), At::Some(-2));
    // twice is back where it started, in kind
    for outcome in [At::Zero, At::NoValue, At::Some(5)] {
        assert_eq!(outcome.reciprocal().reciprocal().kind(), outcome.kind());
    }
    assert_eq!(AtPoint::what_the_reciprocal_does_to_a_zero(), At::NoValue);
}

#[test]
fn a_zero_free_region_still_has_a_pole_in_it() {
    // the classical region excludes zeros and contains s = 1
    // margin 1/10 at height 2: 5 * 1 * bit_length(2) = 10, which the denominator allows
    let _ = ZeroFree::<1, 10, 2>::witness();
    assert!(NoZerosAllowsPoles::a_zero_free_region_may_contain(
        At::Some(1)
    ));
    assert!(NoZerosAllowsPoles::a_zero_free_region_may_contain(
        At::NoValue
    ));
    assert!(!NoZerosAllowsPoles::a_zero_free_region_may_contain(
        At::Zero
    ));
}

#[test]
fn zero_is_inhabited_and_false_is_not() {
    // a zero claim has a witness, like any equality
    let _ = SameNumber::<0, 0>::refl();
    // and "false" is an empty type: no value to hold, and no room taken
    assert_eq!(core::mem::size_of::<False>(), 0);
    assert!(core::mem::size_of::<Option<False>>() <= 1);
}

#[test]
fn sliding_a_plane_at_the_line_learns_nothing() {
    // every sample on the right of the line is nonzero, and the limit is zero
    assert!(LimitIsNotASample::<64>::every_sample_is_nonzero());
    assert!(LimitIsNotASample::<64>::eventually_below_one_over::<1>());
    assert!(LimitIsNotASample::<64>::eventually_below_one_over::<8>());
    assert!(LimitIsNotASample::<64>::eventually_below_one_over::<63>());
    // but not below everything, because a finite sequence stops
    assert!(!LimitIsNotASample::<64>::eventually_below_one_over::<64>());
    assert!(!LimitIsNotASample::<8>::eventually_below_one_over::<8>());
    assert!(LimitIsNotASample::<8>::says().contains("approach cannot see the line"));
}
