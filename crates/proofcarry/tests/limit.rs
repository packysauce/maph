//! Limits as nested brackets: no real number appears.

use proofcarry::lemniscate::Frac;
use proofcarry::limit::{ANestedFamilyIntersects, Nest, TheLimitIsUnique, le};

const NESTED: ANestedFamilyIntersects = ANestedFamilyIntersects::witness();
const UNIQUE: TheLimitIsUnique = TheLimitIsUnique::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (NESTED, UNIQUE);
}

#[test]
fn a_nested_family_intersects_and_contains_its_limit() {
    let nest = Nest::<8>::around_one();
    assert!(nest.is_nested());
    assert!(nest.intersects());
    // one is in every bracket, which is what "the limit is one" means without a real
    assert!(nest.contains(Frac::one()));
    // and the intersection is the tightest bracket
    let (low, high) = nest.intersection();
    assert_eq!((low.numerator(), low.denominator()), (15, 16));
    assert_eq!((high.numerator(), high.denominator()), (17, 16));
}

#[test]
fn the_widths_are_exactly_one_over_k() {
    let nest = Nest::<8>::around_one();
    for step in 0..8usize {
        let width = nest.width(step);
        assert_eq!(width.numerator(), 1, "step {step}");
        assert_eq!(width.denominator(), (step + 1) as i128, "step {step}");
    }
    // and they shrink, so the tail beats every 1/k there is a step for
    for step in 1..8usize {
        assert!(le(nest.width(step), nest.width(step - 1)));
    }
    assert!(le(nest.width(7), Frac::new(1, 8)));
}

#[test]
fn a_point_outside_the_nest_is_excluded() {
    let nest = Nest::<8>::around_one();
    assert!(!nest.contains(Frac::new(3, 2)));
    assert!(!nest.contains(Frac::new(1, 2)));
    // and one is inside, so this is not a check that rejects everything
    assert!(nest.contains(Frac::one()));
}

#[test]
fn a_nest_that_is_not_nested_is_refused() {
    // the second bracket escapes the first
    let lows = [Frac::new(0, 1), Frac::new(-1, 1)];
    let highs = [Frac::new(2, 1), Frac::new(3, 1)];
    assert!(!Nest::<2>::new(lows, highs).is_nested());
    // a properly nested one is accepted
    let lows = [Frac::new(0, 1), Frac::new(1, 2)];
    let highs = [Frac::new(2, 1), Frac::new(3, 2)];
    assert!(Nest::<2>::new(lows, highs).is_nested());
}

use proofcarry::limit::TheEndsHaveToBeInIt;

const ENDS: TheEndsHaveToBeInIt = TheEndsHaveToBeInIt::witness();

#[test]
fn the_open_case_evaluates_at_compile_time() {
    let _ = ENDS;
}

#[test]
fn the_arithmetic_answers_the_closed_question_only() {
    let open = TheEndsHaveToBeInIt::open_family();
    // the closed arithmetic finds a common bracket, and says zero is in it
    assert!(open.intersects());
    assert!(open.contains(Frac::zero()));
    // but zero is the low END of every bracket, so an open family does not contain it
    assert!(!open.contains_open(Frac::zero()));
    // and a family that straddles zero includes it under both readings
    let mut lows = [Frac::zero(); 8];
    let mut highs = [Frac::zero(); 8];
    for index in 0..8usize {
        lows[index] = Frac::new(-1, (index + 1) as i128);
        highs[index] = Frac::new(1, (index + 1) as i128);
    }
    let closed = Nest::<8>::new(lows, highs);
    assert!(closed.contains(Frac::zero()));
    assert!(closed.contains_open(Frac::zero()));
}

#[test]
fn the_signed_order_agrees_with_the_integers() {
    use core::cmp::Ordering;
    use proofcarry::signed::compare;
    for a in -4i64..=4 {
        for b in -4i64..=4 {
            let left = (a < 0, a.unsigned_abs() as usize, 1);
            let right = (b < 0, b.unsigned_abs() as usize, 1);
            let order = compare(left, right);
            assert_eq!(
                order == Ordering::Less,
                a < b,
                "the signed order disagreed at {a} against {b}"
            );
        }
    }
}
