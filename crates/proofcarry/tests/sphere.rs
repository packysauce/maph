//! Rolling the plane up into a sphere: the line becomes a great circle, the function does not.

use proofcarry::lemniscate::Frac;
use proofcarry::sphere::{
    ASeparationCapsTheCount, OnSphere, TheDoubleCoverHidesTheSign, TheEquatorIsOneRotationAway,
    TheHemisphereIsTheHalfPlane, TheLiftLandsOnTheSphere, TheLineIsAGreatCircle,
    ThePoleIsTheOnlyPointAtInfinity, TheTurnIsAHalfTurn, TheTurnIsConjugationByK,
    TheZerosOutgrowAnyArc, coordinates, half_turn, lift, north_pole, project, south_pole,
    to_the_equator,
};

const LIFT: TheLiftLandsOnTheSphere = TheLiftLandsOnTheSphere::witness();
const POLE: ThePoleIsTheOnlyPointAtInfinity = ThePoleIsTheOnlyPointAtInfinity::witness();
const GREAT: TheLineIsAGreatCircle = TheLineIsAGreatCircle::witness();
const HALF_PLANE: TheHemisphereIsTheHalfPlane = TheHemisphereIsTheHalfPlane::witness();
const TURN: TheTurnIsAHalfTurn = TheTurnIsAHalfTurn::witness();
const QUATERNION_TURN: TheTurnIsConjugationByK = TheTurnIsConjugationByK::witness();
const DOUBLE_COVER: TheDoubleCoverHidesTheSign = TheDoubleCoverHidesTheSign::witness();
const EQUATOR: TheEquatorIsOneRotationAway = TheEquatorIsOneRotationAway::witness();
const SEPARATION: ASeparationCapsTheCount<1000, 1> = ASeparationCapsTheCount::<1000, 1>::witness();
const REFUSAL: TheZerosOutgrowAnyArc<1, 1000> = TheZerosOutgrowAnyArc::<1, 1000>::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (
        LIFT,
        POLE,
        GREAT,
        HALF_PLANE,
        TURN,
        QUATERNION_TURN,
        DOUBLE_COVER,
        EQUATOR,
        SEPARATION,
        REFUSAL,
    );
}

#[test]
fn the_lift_is_exact_and_lands_where_it_says() {
    // s = 1/2 is the plane's origin, and the plane's origin is the south pole
    assert_eq!(coordinates(&south_pole()), [(0, 1), (0, 1), (-1, 1)]);
    assert_eq!(
        coordinates(&lift(Frac::zero(), Frac::zero())),
        [(0, 1), (0, 1), (-1, 1)]
    );

    // the two imaginary unit directions land on the two other axes
    assert_eq!(
        coordinates(&lift(Frac::one(), Frac::zero())),
        [(1, 1), (0, 1), (0, 1)]
    );
    assert_eq!(
        coordinates(&lift(Frac::zero(), Frac::one())),
        [(0, 1), (1, 1), (0, 1)]
    );

    // and it is a bijection away from the pole
    for (a, b) in [(-3, 7), (0, 1), (5, -2), (11, 13)] {
        let point = lift(Frac::new(a, 1), Frac::new(b, 1));
        let (back_a, back_b) = project(&point);
        assert_eq!(
            (back_a.unwrap().numerator(), back_a.unwrap().denominator()),
            (a, 1)
        );
        assert_eq!(
            (back_b.unwrap().numerator(), back_b.unwrap().denominator()),
            (b, 1)
        );
    }
}

#[test]
fn the_pole_is_the_one_point_the_plane_does_not_have() {
    let (a, b) = project(&north_pole());
    assert!(a.is_none() && b.is_none());
    // and no finite point of the plane lands there
    for (a, b) in [(-100, 100), (1000, 0), (0, -1000)] {
        let point = lift(Frac::new(a, 1), Frac::new(b, 1));
        assert_ne!(point.z().numerator(), 1);
    }
}

#[test]
fn the_critical_line_is_the_great_circle_and_an_equator() {
    let on_the_line = lift(Frac::zero(), Frac::new(1, 2));
    // (0, 4/5, -3/5): a unit point, in the plane x = 0
    assert_eq!(coordinates(&on_the_line), [(0, 1), (4, 5), (-3, 5)]);
    assert!(on_the_line.in_the_equator_plane());

    // off the line, off the great circle
    let beside = lift(Frac::new(1, 2), Frac::new(1, 2));
    assert!(!beside.in_the_equator_plane());

    // one quarter turn, and the great circle is the equator: z = 0
    let turned = to_the_equator(&on_the_line);
    assert_eq!(coordinates(&turned), [(3, 5), (4, 5), (0, 1)]);

    // the hemisphere split is the half-plane split, sign for sign
    assert!(beside.x().numerator() > 0);
    assert_eq!(coordinates(&half_turn(&beside))[2], coordinates(&beside)[2]);
}

#[test]
fn the_functional_equation_is_a_half_turn_and_a_quaternion() {
    let s_plus_one = lift(Frac::new(1, 1), Frac::new(2, 1));
    let reflected = lift(Frac::new(-1, 1), Frac::new(-2, 1));
    assert_eq!(
        coordinates(&reflected),
        coordinates(&half_turn(&s_plus_one))
    );

    // the fixed points are the poles, i.e. s = 1/2 and s = infinity
    let fixed_here = half_turn(&south_pole());
    assert_eq!(coordinates(&fixed_here), coordinates(&south_pole()));
    let fixed_there = half_turn(&north_pole());
    assert_eq!(coordinates(&fixed_there), coordinates(&north_pole()));
    // and the critical line goes to itself, point for point
    let on_the_line = lift(Frac::zero(), Frac::new(3, 4));
    assert!(half_turn(&on_the_line).in_the_equator_plane());
}

#[test]
fn the_quaternion_turn_and_the_double_cover() {
    // q = 3/5 + (4/5)k, unit because 3^2 + 4^2 = 5^2
    let q = TheDoubleCoverHidesTheSign::q();
    assert_eq!(q.norm_squared().magnitude().numerator(), 1);

    // i goes to (-7i + 24j)/25, and j to (-24i - 7j)/25: columns of a rotation matrix
    let image_of_i = TheDoubleCoverHidesTheSign::rotate(
        &q,
        &proofcarry::quaternion::Quaternion::new(
            proofcarry::quaternion::Component::zero(),
            proofcarry::quaternion::Component::one(),
            proofcarry::quaternion::Component::zero(),
            proofcarry::quaternion::Component::zero(),
        ),
    );
    assert_eq!(image_of_i.imaginary()[0].magnitude().numerator(), 7);
    assert_eq!(image_of_i.imaginary()[0].magnitude().denominator(), 25);
    assert!(image_of_i.imaginary()[0].flip().is_negative());
    assert_eq!(image_of_i.imaginary()[1].magnitude().numerator(), 24);
    assert_eq!(image_of_i.imaginary()[1].magnitude().denominator(), 25);
    assert!(!image_of_i.imaginary()[1].flip().is_negative());

    // q and -q are the same rotation: the sign is the hidden dimension
    let minus = TheDoubleCoverHidesTheSign::minus_q();
    for point in [
        OnSphere::from_parts(Frac::one(), Frac::zero(), Frac::zero()),
        OnSphere::from_parts(Frac::zero(), Frac::one(), Frac::zero()),
        lift(Frac::new(2, 3), Frac::new(-5, 7)),
    ] {
        let vector = TheTurnIsConjugationByK::conjugate(&point);
        let by_q = TheDoubleCoverHidesTheSign::rotate(
            &q,
            &proofcarry::quaternion::Quaternion::new(
                vector.re(),
                vector.imaginary()[0],
                vector.imaginary()[1],
                vector.imaginary()[2],
            ),
        );
        let by_minus = TheDoubleCoverHidesTheSign::rotate(
            &minus,
            &proofcarry::quaternion::Quaternion::new(
                vector.re(),
                vector.imaginary()[0],
                vector.imaginary()[1],
                vector.imaginary()[2],
            ),
        );
        assert!(by_q.same_value(&by_minus));
    }
}

#[test]
fn a_separation_caps_the_count_and_the_zeros_beat_every_cap() {
    assert_eq!(ASeparationCapsTheCount::<1000, 1>::most_points(), 1001);
    assert_eq!(ASeparationCapsTheCount::<1000, 500>::most_points(), 3);
    assert_eq!(ASeparationCapsTheCount::<1000, 999>::most_points(), 2);
    assert_eq!(ASeparationCapsTheCount::<1000, 1000>::most_points(), 2);

    // the required arc grows by one separation per zero, so it has no ceiling
    assert_eq!(TheZerosOutgrowAnyArc::<1, 1000>::required_arc(1002), 1001);
    assert!(TheZerosOutgrowAnyArc::<1, 1000>::overflows(1002));
    assert!(!TheZerosOutgrowAnyArc::<1, 1000>::overflows(1001));
}
