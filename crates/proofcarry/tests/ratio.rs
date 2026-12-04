//! Fractions, and the critical line as a type.

use proofcarry::claims::Claim;
use proofcarry::ratio::{Half, IsHalf, Ratio, SameRatio, gcd, ordering, reduce};
use std::cmp::Ordering;

#[test]
fn fractions_reduce_by_euclid() {
    assert_eq!(gcd(12, 18), 6);
    assert_eq!(gcd(17, 5), 1);
    assert_eq!(reduce(2, 4), (1, 2));
    assert_eq!(reduce(6, 3), (2, 1));
    assert_eq!(reduce(0, 5), (0, 1));
}

#[test]
fn comparison_needs_no_division() {
    assert_eq!(ordering((1, 2), (1, 3)), Ordering::Greater);
    assert_eq!(ordering((1, 3), (2, 6)), Ordering::Equal);
    assert_eq!(ordering((2, 5), (1, 2)), Ordering::Less);
}

#[test]
fn the_critical_line_is_a_type() {
    let half: Half = Ratio::new();
    assert_eq!(half.numerator(), 1);
    assert_eq!(half.denominator(), 2);
    assert_eq!(half.compare::<2, 4>(), Ordering::Equal);
    assert_eq!(half.compare::<1, 3>(), Ordering::Greater);

    // 2/4 names the same quantity, and 1/2 is what the critical line asks for
    let _same = SameRatio::<1, 2, 2, 4>::witness();
    let _on_the_line = IsHalf::<2, 4>::witness();
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<SameRatio<1, 2, 2, 4>>();
}

#[test]
fn a_ratio_knows_whether_it_is_reduced() {
    assert!(Ratio::<1, 2>::new().is_reduced());
    assert!(Ratio::<3, 7>::new().is_reduced());
}
