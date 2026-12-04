//! The plane, its line, and the mirror.

use proofcarry::claims::Claim;
use proofcarry::complex::{Complex, OnCriticalLine, Reflected};
use std::cmp::Ordering;

type OnLine = Complex<1, 2, 3, 4>; // 1/2 + 3/4 i
type OffLine = Complex<1, 3, 3, 4>; // 1/3 + 3/4 i

#[test]
fn a_point_is_two_fractions() {
    let point: OnLine = Complex::new();
    assert_eq!(point.re().numerator(), 1);
    assert_eq!(point.re().denominator(), 2);
    assert_eq!(point.im().numerator(), 3);
    assert_eq!(point.im().denominator(), 4);

    // the plane is ordered by real part, which is what the strip is about
    assert_eq!(point.re().compare::<1, 3>(), Ordering::Greater);
}

#[test]
fn the_critical_line_is_a_claim() {
    let _witness = OnCriticalLine::<1, 2, 3, 4>::witness();
    let _also = OnCriticalLine::<2, 4, 7, 9>::witness(); // 2/4 is still a half
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<OnCriticalLine<1, 2, 3, 4>>();
}

#[test]
fn the_mirror_swaps_the_real_parts_and_keeps_the_height() {
    // 1/3 and 2/3 are reflections through 1/2, at the same height
    let _mirror = Reflected::<1, 3, 2, 3, 3, 4>::witness();

    // and a point on the line is its own reflection
    let _fixed = Reflected::<1, 2, 1, 2, 3, 4>::witness();
}

#[test]
fn a_point_off_the_line_has_no_line_proof() {
    // this compiles because we never ask for the claim
    let off: OffLine = Complex::new();
    assert_eq!(off.re().numerator(), 1);
    assert_eq!(off.re().denominator(), 3);
}

#[test]
fn the_horn_widens_with_height() {
    use proofcarry::complex::{AtLeastFromOne, OutsideHorn};

    // a fixed margin: 1/3 is 2/3 clear of one
    let _strip = AtLeastFromOne::<1, 2, 1, 3>::witness();

    // the horn: (1 - x) * y >= 1/K
    // 1/3 + 3/4 i  ->  (2/3)(3/4) = 1/2   clears K = 2
    let _low = OutsideHorn::<2, 1, 3, 3, 4>::witness();
    // the same x higher up clears a much sharper horn: 1/2 * 30 = 15
    let _high = OutsideHorn::<320, 1, 3, 30, 1>::witness();

    // a point hugging one is inside even a gentle horn -- that refusal is the
    // compile_fail case on OutsideHorn, where the same point cannot be built
}
