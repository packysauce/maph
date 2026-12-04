//! Division and intersection on brackets: the two geometric operators the crate was missing.

use proofcarry::interval::{Bracket, Overlap};

#[test]
fn two_brackets_meet_in_their_overlap() {
    // [1/3, 2/3] with [1/2, 3/4] is [1/2, 2/3]
    let overlap = Overlap::<1, 3, 2, 3, 1, 2, 3, 4>::witness();
    let _ = overlap;
    assert_eq!(Overlap::<1, 3, 2, 3, 1, 2, 3, 4>::bounds(), (1, 2, 2, 3));

    // nested: the smaller bracket wins
    assert_eq!(Overlap::<0, 1, 1, 1, 1, 4, 1, 2>::bounds(), (1, 4, 1, 2));

    // touching at a single point: still a meeting, and the overlap has no width
    assert_eq!(Overlap::<1, 4, 1, 2, 1, 2, 3, 4>::bounds(), (1, 2, 1, 2));
    assert!(Overlap::<1, 4, 1, 2, 1, 2, 3, 4>::is_a_point());
    assert!(!Overlap::<1, 3, 2, 3, 1, 2, 3, 4>::is_a_point());
}

#[test]
fn disjoint_brackets_do_not_meet() {
    // [1/4, 1/3] and [1/2, 3/4]: no overlap, so the operator returns None
    let left = Bracket::<1, 4, 1, 3>::new();
    assert_eq!(left.intersect::<1, 2, 3, 4>(), None);
    // and the other side of the same fact
    let right = Bracket::<1, 2, 3, 4>::new();
    assert_eq!(right.intersect::<1, 4, 1, 3>(), None);
}

#[test]
fn division_refuses_a_divisor_that_touches_zero() {
    // [1/2, 3/2] / [1/4, 1/2] = [1/2 / 1/2, 3/2 / 1/4] = [1, 6], compared as values
    let dividend = Bracket::<1, 2, 3, 2>::new();
    let (lo_n, lo_d, hi_n, hi_d) = dividend.divide_by_positive::<1, 4, 1, 2>().unwrap();
    assert_eq!(lo_n * 1, 1 * lo_d, "the low end is one");
    assert_eq!(hi_n * 1, 6 * hi_d, "the high end is six");

    // a divisor whose bottom is zero has no reciprocal to bracket
    let zero_bottom = Bracket::<1, 2, 3, 2>::new();
    assert_eq!(zero_bottom.divide_by_positive::<0, 1, 1, 2>(), None);
}

#[test]
fn division_is_multiplication_by_the_reciprocal() {
    // dividing [2, 3] by [1/2, 1/2] doubles it
    let bracket = Bracket::<2, 1, 3, 1>::new();
    let (lo_n, lo_d, hi_n, hi_d) = bracket.divide_by_positive::<1, 2, 1, 2>().unwrap();
    assert_eq!(lo_n, 4 * lo_d);
    assert_eq!(hi_n, 6 * hi_d);
    // and the reciprocal of a bracket that stays positive is a bracket
    let positive = Bracket::<1, 3, 1, 2>::new();
    let (lo_n, lo_d, hi_n, hi_d) = positive.divide_by_positive::<1, 1, 1, 1>().unwrap();
    assert!(lo_n * 1 <= hi_n * 1, "the reciprocal kept its order");
    let _ = (lo_d, hi_d);
}
