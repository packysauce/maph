//! A real number as a ladder: the infinite, characterised.

use maph::ladder::{
    ALadderHasOneWidthAtEveryDepth, ComparisonRefusesRatherThanAssertingEquality, HALF, ONE,
    ROOT_HALF, ROOT_TWO, TAG_COUNT, THREE_HALVES, TWO, TheLadderAroundTheRootSquaresToTwo, ZERO,
    compare, contains, is_above, is_exact, low, name, same_verdict, sum_width_units, width_units,
};
use maph::real::AnsweredBy;

// the three claims, evaluated in the compiler
const WIDTH: ALadderHasOneWidthAtEveryDepth = ALadderHasOneWidthAtEveryDepth::witness();
const ROOT: TheLadderAroundTheRootSquaresToTwo = TheLadderAroundTheRootSquaresToTwo::witness();
const COMPARE: ComparisonRefusesRatherThanAssertingEquality =
    ComparisonRefusesRatherThanAssertingEquality::witness();

#[test]
fn every_ladder_claim_is_evaluated() {
    let _ = (WIDTH, ROOT, COMPARE);
}

/// The readings, on the numbers: the root's ladder is `floor(sqrt 2 * 2^d)`, and it is pinned by squaring.
#[test]
fn the_ladder_is_its_readings() {
    // floor(sqrt 2 * 2^d) for d = 1..=4 is 2, 5, 11, 22 -- no root is ever computed
    assert_eq!(
        (
            low(ROOT_TWO, 1),
            low(ROOT_TWO, 2),
            low(ROOT_TWO, 3),
            low(ROOT_TWO, 4)
        ),
        (2, 5, 11, 22)
    );
    // and the square of the bracket encloses two at every depth, which is what the tag means
    for depth in 1..=10u32 {
        let left = low(ROOT_TWO, depth);
        let scaled = 2i64 << (2 * depth);
        assert!(
            left * left <= scaled && scaled < (left + 1) * (left + 1),
            "depth {depth}"
        );
    }
    // the rational tags are points: width zero, so no depth leaves anything open
    for tag in [ZERO, ONE, HALF, THREE_HALVES, TWO] {
        assert!(is_exact(tag), "{} should be a point", name(tag));
        assert_eq!(width_units(tag), 0);
    }
    assert!(!is_exact(ROOT_TWO) && !is_exact(ROOT_HALF));
    assert_eq!(TAG_COUNT, 7);
}

/// Comparison: an order or a refusal, never equality -- and the refusal is local, not a wall.
#[test]
fn comparison_orders_or_refuses() {
    // two names are never decided to be one number
    assert!(compare(HALF, HALF, 8).is_none());
    assert!(compare(ROOT_TWO, ROOT_TWO, 8).is_none());
    // the root is above zero at any depth
    assert_eq!(compare(ZERO, ROOT_TWO, 1), Some(-1));
    // three halves looks like the root for three depths, then resolves
    for depth in 1..=3u32 {
        assert!(
            compare(THREE_HALVES, ROOT_TWO, depth).is_none(),
            "depth {depth}"
        );
    }
    assert!(is_above(compare(THREE_HALVES, ROOT_TWO, 4)));
    assert!(same_verdict(compare(ZERO, ONE, 2), Some(-1)));
    // the root over two sits between a half and one, and no depth confuses it with either
    assert!(is_above(compare(ROOT_HALF, HALF, 4)));
    assert_eq!(compare(ROOT_HALF, ONE, 4), Some(-1));
    // a bracket contains the rationals it should: at depth 8 the root's bracket is [362, 363] / 256
    assert!(contains(ROOT_TWO, 8, 362, 256));
    assert!(contains(ROOT_TWO, 8, 99, 70));
    assert!(!contains(ROOT_TWO, 8, 1, 1));
    // adding two narrow ladders costs a bit each
    assert_eq!(sum_width_units(ROOT_TWO, ROOT_HALF), 2);
    assert_eq!(sum_width_units(ONE, ROOT_TWO), 1);
}

/// The table grows with the crate: the limit rows are now built rather than cited.
#[test]
fn the_rows_are_built() {
    let _ = AnsweredBy::<2, 3>::witness();
}
