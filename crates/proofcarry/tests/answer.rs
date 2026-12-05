//! The lift: the rung is a type, and the sentinel is what a lifted answer casts down.

// A constant assertion is this crate's idiom: the check happens at compile time and the test only names it.
#![allow(clippy::assertions_on_constants)]
use proofcarry::answer::{
    Answer, Lift, Line, Octave, Plane, Solid, TheLiftDoublesAndThenStops,
    TheSentinelIsTheShadowOfALift, shadow,
};

const DOUBLING: TheLiftDoublesAndThenStops = TheLiftDoublesAndThenStops::witness();
const SHADOW: TheSentinelIsTheShadowOfALift = TheSentinelIsTheShadowOfALift::witness();

#[test]
fn both_claims_evaluate_at_compile_time() {
    let _ = (DOUBLING, SHADOW);
}

#[test]
fn the_rungs_are_1_2_4_8_and_the_walk_climbs_them() {
    assert_eq!(<Line as Lift>::DIMENSION, 1);
    assert_eq!(<<Line as Lift>::Up as Lift>::DIMENSION, 2);
    assert_eq!(<<<Line as Lift>::Up as Lift>::Up as Lift>::DIMENSION, 4);
    assert_eq!(
        <<<<Line as Lift>::Up as Lift>::Up as Lift>::Up as Lift>::DIMENSION,
        8
    );
    // and the top is closed
    assert_eq!(<Octave as Lift>::Up::DIMENSION, <Octave as Lift>::DIMENSION);
}

#[test]
fn an_answer_reports_the_rung_it_is_at() {
    let here: Answer<Line, i64> = Answer::Ok(9);
    let lifted: Answer<Line, i64> = Answer::<Line, i64>::lifted();
    assert_eq!(here.dimension(), 1);
    assert_eq!(lifted.dimension(), 2);
    // and the same lift from a higher rung reports the rung above that one
    let from_plane: Answer<Plane, i64> = Answer::<Plane, i64>::lifted();
    assert_eq!(from_plane.dimension(), 4);
    let from_solid: Answer<Solid, i64> = Answer::<Solid, i64>::lifted();
    assert_eq!(from_solid.dimension(), 8);
}

#[test]
fn every_lift_projects_to_the_sentinel_and_the_line_does_not() {
    for value in [-7i64, -1, 0, 1, 9] {
        let at_line: Answer<Line, i64> = Answer::Ok(value);
        assert_eq!(shadow(&at_line), value, "a line answer was distorted");
    }
    let lifted: Answer<Line, i64> = Answer::<Line, i64>::lifted();
    let from_plane: Answer<Plane, i64> = Answer::<Plane, i64>::lifted();
    let from_solid: Answer<Solid, i64> = Answer::<Solid, i64>::lifted();
    assert_eq!(shadow(&lifted), -1);
    assert_eq!(shadow(&from_plane), -1);
    assert_eq!(shadow(&from_solid), -1);
}

#[test]
fn the_sentinel_is_ambiguous_in_the_value_and_unambiguous_in_the_type() {
    // -1 as a value on the line
    let as_a_value: Answer<Line, i64> = Answer::Ok(-1);
    // -1 as the shadow of a lift
    let as_a_shadow: Answer<Line, i64> = Answer::<Line, i64>::lifted();
    // the projections agree, which is exactly why the value cannot carry the difference
    assert_eq!(shadow(&as_a_value), shadow(&as_a_shadow));
    // and the rungs do not
    assert_ne!(as_a_value.dimension(), as_a_shadow.dimension());
}

#[test]
fn the_top_rung_cannot_lift_any_further() {
    // the successor of the octave is the octave, so a lift there does not change the dimension
    let at_top: Answer<Octave, i64> = Answer::Ok(1);
    let lifted_past_top: Answer<Octave, i64> = Answer::<Octave, i64>::lifted();
    assert_eq!(at_top.dimension(), 8);
    assert_eq!(
        lifted_past_top.dimension(),
        8,
        "the tower continued past the octonions"
    );
    // which is the honest boundary: Hurwitz says there is no ninth coordinate system to go to
}

use proofcarry::answer::{
    HurwitzBoundsDivisionNotDimension, SEDENION_DIMENSION, SEDENION_IS_A_DIVISION_ALGEBRA,
    TheDerivativeLadderDoesNotClose, gradient_components, partials,
};

const OPEN_LADDER: TheDerivativeLadderDoesNotClose = TheDerivativeLadderDoesNotClose::witness();
const NARROW: HurwitzBoundsDivisionNotDimension = HurwitzBoundsDivisionNotDimension::witness();

#[test]
fn the_open_and_narrow_claims_evaluate() {
    let _ = (OPEN_LADDER, NARROW, DOUBLING, SHADOW);
}

#[test]
fn the_gradient_of_a_three_dimensional_field_is_nine_numbers() {
    // one past the octonions at the first derivative
    assert_eq!(gradient_components(1), 1);
    assert_eq!(gradient_components(2), 4);
    assert_eq!(gradient_components(3), 9);
    assert!(gradient_components(3) > <Octave as Lift>::DIMENSION);
    // and it keeps climbing with the dimension
    assert!(gradient_components(4) > gradient_components(3));
}

#[test]
fn the_distinct_partials_grow_strictly_and_never_return_to_eight() {
    let mut previous = 0usize;
    for order in 1..=10usize {
        let here = partials(3, order);
        assert!(here > previous, "order {order} did not grow");
        previous = here;
    }
    assert_eq!(partials(3, 1), 3);
    assert_eq!(partials(3, 2), 6);
    assert_eq!(partials(3, 3), 10);
    // by the third derivative the count is already past the largest normed division algebra
    assert!(partials(3, 3) > <Octave as Lift>::DIMENSION);
}

#[test]
fn the_two_ladders_have_opposite_shapes() {
    // the division ladder closes: the successor of the top is the top
    let closes = <<Octave as Lift>::Up as Lift>::DIMENSION == <Octave as Lift>::DIMENSION;
    // the derivative ladder does not: the count keeps rising
    let grows = partials(3, 8) > partials(3, 4) && partials(3, 4) > partials(3, 1);
    assert!(closes, "the division ladder did not close");
    assert!(grows, "the derivative ladder did not grow");
}

#[test]
fn hurwitz_is_about_division_and_not_about_a_ceiling_on_dimension() {
    assert_eq!(SEDENION_DIMENSION, 16);
    assert!(SEDENION_DIMENSION > <Octave as Lift>::DIMENSION);
    assert!(
        !SEDENION_IS_A_DIVISION_ALGEBRA,
        "the sedenions are not a division algebra, which is the only thing Hurwitz rules out"
    );
    // so sixteen dimensions is a real place to be, just not a place to divide in
    assert!(SEDENION_DIMENSION == 2 * <Octave as Lift>::DIMENSION);
}
