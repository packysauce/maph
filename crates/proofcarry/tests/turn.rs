//! Sine and cosine, as projections of the exponential.
//!
//! The interesting claim is not that `sin` exists -- it is that the *only* values are the four quarter turns, and that
//! the pair there is the pair on the circle. `exact()` is the turn-to-index arithmetic, so these tests fail if the
//! reduction by whole turns or the `4n == kd` test is wrong.

use proofcarry::turn::{CosineAt, QUARTER_TURNS, SineAt};

#[test]
fn the_quarter_turns_are_the_table() {
    // the const generics are written out: a loop variable cannot be one, which is the price of exactness
    let found = [
        (CosineAt::<0, 4>::exact(), SineAt::<0, 4>::exact()),
        (CosineAt::<1, 4>::exact(), SineAt::<1, 4>::exact()),
        (CosineAt::<2, 4>::exact(), SineAt::<2, 4>::exact()),
        (CosineAt::<3, 4>::exact(), SineAt::<3, 4>::exact()),
    ];
    let mut k = 0usize;
    while k < 4 {
        assert_eq!(
            found[k],
            (Some(QUARTER_TURNS[k].0), Some(QUARTER_TURNS[k].1)),
            "the pair at {k}/4 disagrees with the table"
        );
        k += 1;
    }
}

#[test]
fn a_whole_turn_is_the_same_quarter_as_none() {
    // 1/1 is 0/1 after the reduction, and 4/4 likewise: both are the point (1, 0)
    assert_eq!(SineAt::<1, 1>::exact(), Some(0));
    assert_eq!(CosineAt::<1, 1>::exact(), Some(1));
    assert_eq!(SineAt::<5, 4>::exact(), Some(1));
    assert_eq!(CosineAt::<5, 4>::exact(), Some(0));
}

#[test]
fn everything_else_has_no_value() {
    // an eighth of a turn is a point the crate can name and cannot evaluate
    assert_eq!(SineAt::<1, 8>::exact(), None);
    assert_eq!(CosineAt::<1, 8>::exact(), None);
    // and 1/6 is not a quarter turn: rounding would have said it was
    assert_eq!(SineAt::<1, 6>::exact(), None);
}

#[test]
fn the_pair_is_on_the_circle() {
    let mut k = 0usize;
    while k < 4 {
        let (c, s) = (QUARTER_TURNS[k].0, QUARTER_TURNS[k].1);
        assert_eq!(c * c + s * s, 1, "the pair at {k}/4 left the circle");
        k += 1;
    }
}

/// The transform's row structure, evaluated over the sizes it claims to cover.
#[test]
fn the_magic_transform_claim_is_evaluated() {
    let _ = proofcarry::turn::TheMagicTransformIsMadeOfTurns::witness();
}
