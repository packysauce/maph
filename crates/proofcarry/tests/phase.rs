//! The error is the part of the phase the circle cannot see; the surface is a cylinder.

use proofcarry::phase::{
    ATorusForcesAClosureCount, AWindingOnACylinderNeverCloses,
    NoBoundOnTheErrorIsAPropertyOfThePhase, TheAngleIsAUnitNotAThreshold,
    TheImageIsACylinderNotATorus, height_below_a_zero, phase_of,
};

const TIGHT: NoBoundOnTheErrorIsAPropertyOfThePhase<3> =
    NoBoundOnTheErrorIsAPropertyOfThePhase::<3>::witness();
const LOOSE: NoBoundOnTheErrorIsAPropertyOfThePhase<1_000> =
    NoBoundOnTheErrorIsAPropertyOfThePhase::<1_000>::witness();
const NO_BOUND: NoBoundOnTheErrorIsAPropertyOfThePhase<0> =
    NoBoundOnTheErrorIsAPropertyOfThePhase::<0>::witness();
const CYLINDER: TheImageIsACylinderNotATorus<1, 4> =
    TheImageIsACylinderNotATorus::<1, 4>::witness();
const MANY: TheImageIsACylinderNotATorus<1_000, 1> =
    TheImageIsACylinderNotATorus::<1_000, 1>::witness();
const UNIT: TheAngleIsAUnitNotAThreshold = TheAngleIsAUnitNotAThreshold::witness();
const HELIX: AWindingOnACylinderNeverCloses<5, 12> =
    AWindingOnACylinderNeverCloses::<5, 12>::witness();
const TIGHT_HELIX: AWindingOnACylinderNeverCloses<1, 40> =
    AWindingOnACylinderNeverCloses::<1, 40>::witness();
const TORUS: ATorusForcesAClosureCount<12, 5> = ATorusForcesAClosureCount::<12, 5>::witness();
const WIDE: ATorusForcesAClosureCount<12, 4> = ATorusForcesAClosureCount::<12, 4>::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (
        TIGHT,
        LOOSE,
        NO_BOUND,
        CYLINDER,
        MANY,
        UNIT,
        HELIX,
        TIGHT_HELIX,
        TORUS,
        WIDE,
    );
}

#[test]
fn the_phase_is_the_error_reduced_to_a_circle() {
    // a whole turn of error is no phase at all
    assert_eq!(phase_of(0), 0);
    assert_eq!(phase_of(2), 0);
    assert_eq!(phase_of(4), 0);
    // and a half turn is the other side of the circle
    assert_eq!(phase_of(1), 1);
    assert_eq!(phase_of(7), 1);
    // so S and S + 2 are one phase with two different errors
    for error in 0..8usize {
        assert_eq!(phase_of(error), phase_of(error + 2));
        assert_ne!(error, error + 2);
    }
}

#[test]
fn no_bound_on_the_error_is_a_property_of_the_phase() {
    // however wide the bound, a second lift of the same phase sits outside it
    for bound in [0usize, 1, 3, 10, 1_000] {
        let escape = (bound / 2 + 1) * 2;
        assert!(escape > bound);
        assert_eq!(phase_of(escape), phase_of(0));
    }
}

#[test]
fn the_height_falls_once_per_zero_so_the_surface_is_a_cylinder() {
    // the fall is the order times the depth
    assert_eq!(height_below_a_zero(1, 1), 1);
    assert_eq!(height_below_a_zero(2, 10), 20);
    assert_eq!(height_below_a_zero(7, 3), 21);
    // and it does not stop, which is why the second factor is a line and not a circle
    let mut fall = 0usize;
    for _ in 0..10 {
        let deeper = height_below_a_zero(1, fall + 1);
        assert!(deeper > fall);
        fall = deeper;
    }
    assert_eq!(fall, 10);
}

#[test]
fn the_size_of_the_circle_is_a_unit() {
    // half turns, quarters and sixths all name the same points
    for error in 0..12usize {
        let halves = TheAngleIsAUnitNotAThreshold::in_units(error, 2);
        assert_eq!(TheAngleIsAUnitNotAThreshold::in_units(error, 4) / 2, halves);
        assert_eq!(TheAngleIsAUnitNotAThreshold::in_units(error, 6) / 3, halves);
        assert_eq!(halves, phase_of(error));
    }
    // and a whole turn stays a whole turn in each unit
    assert_eq!(TheAngleIsAUnitNotAThreshold::in_units(4, 2), 0);
    assert_eq!(TheAngleIsAUnitNotAThreshold::in_units(8, 4), 0);
    assert_eq!(TheAngleIsAUnitNotAThreshold::in_units(12, 6), 0);
}

#[test]
fn a_helix_winds_without_closing_and_a_torus_forces_the_count() {
    // the cylinder: twelve laps, twelve distinct heights, phase repeating every two
    assert_eq!(AWindingOnACylinderNeverCloses::<5, 12>::height(0), 0);
    assert_eq!(AWindingOnACylinderNeverCloses::<5, 12>::height(11), 55);
    for lap in 0..12usize {
        assert_eq!(phase_of(lap), phase_of(lap + 2));
        assert!(
            AWindingOnACylinderNeverCloses::<5, 12>::height(lap + 1)
                > AWindingOnACylinderNeverCloses::<5, 12>::height(lap)
        );
    }
    // the torus: the same climb, but the loop has to come back, and it says when
    assert_eq!(ATorusForcesAClosureCount::<12, 5>::closure_laps(), 12);
    assert_eq!(ATorusForcesAClosureCount::<12, 4>::closure_laps(), 6);
    // the cylinder would accept any of these, which is the whole difference
    assert_eq!(
        ATorusForcesAClosureCount::<12, 5>::closure_laps() * 5 % 12,
        0
    );
}
