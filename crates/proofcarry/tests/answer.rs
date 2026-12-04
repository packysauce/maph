//! The lift: the rung is a type, and the sentinel is what a lifted answer casts down.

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
