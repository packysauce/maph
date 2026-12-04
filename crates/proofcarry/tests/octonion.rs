//! Eight numbers, no associativity, and the end of the list.

use proofcarry::octonion::{
    NormedDivisionAlgebra, Octonion, RootsOfOneArriveAsSpheres, SevenPlaneMinuses,
    TheBracketingMatters, ZerosArriveInSixSpheres,
};
use proofcarry::quaternion::Flip;

// Every claim is a `const fn`: the compiler decides these, not the test runner.
const OCTONIONS: NormedDivisionAlgebra<8> = NormedDivisionAlgebra::<8>::witness();
const QUATERNIONS: NormedDivisionAlgebra<4> = NormedDivisionAlgebra::<4>::witness();
const PLANES: SevenPlaneMinuses = SevenPlaneMinuses::witness();
const BRACKETING: TheBracketingMatters = TheBracketingMatters::witness();
const SPHERES: ZerosArriveInSixSpheres<3> = ZerosArriveInSixSpheres::<3>::witness();
const ROOTS: RootsOfOneArriveAsSpheres<3> = RootsOfOneArriveAsSpheres::<3>::witness();

#[test]
fn the_list_stops_at_eight() {
    let _ = (OCTONIONS, QUATERNIONS, PLANES, BRACKETING, SPHERES, ROOTS);

    assert_eq!(NormedDivisionAlgebra::<1>::name(), "the reals");
    assert_eq!(NormedDivisionAlgebra::<2>::name(), "the complex numbers");
    assert_eq!(NormedDivisionAlgebra::<4>::name(), "the quaternions");
    assert_eq!(NormedDivisionAlgebra::<8>::name(), "the octonions");

    for dimension in [1usize, 2, 4, 8] {
        assert!(NormedDivisionAlgebra::<1>::has_no_zero_divisors() || dimension > 1);
    }
    assert!(NormedDivisionAlgebra::<8>::has_no_zero_divisors());
    // sixteen is where multiplication stops being reversible
    assert!(!NormedDivisionAlgebra::<16>::has_no_zero_divisors());
    assert_eq!(
        NormedDivisionAlgebra::<16>::name(),
        "nothing: the list stops at eight"
    );
}

#[test]
fn the_bracketing_is_not_a_detail() {
    let (e1, e2, e4) = (Octonion::basis(1), Octonion::basis(2), Octonion::basis(4));
    let left = e1.mul(&e2).mul(&e4);
    let right = e1.mul(&e2.mul(&e4));

    // same three factors, two bracketings, opposite answers
    assert!(left.same_as(&Octonion::basis(7)));
    assert!(right.same_value(&Octonion::basis(7).neg()));
    assert_ne!(left, right);
}

#[test]
fn seven_planes_and_one_distinction() {
    assert_eq!(SevenPlaneMinuses::count(), 7);
    for index in 1..8 {
        let unit = Octonion::basis(index);
        let squared = unit.mul(&unit);
        // a plane's minus, seven times over: never the real number -1
        assert_eq!(squared.re().flip(), Flip::Plane);
        assert!(squared.imaginary().iter().all(|part| part.is_zero()));
    }
}

#[test]
fn one_identity_and_the_table() {
    let one = Octonion::one();
    for index in 1..8 {
        let unit = Octonion::basis(index);
        assert!(unit.mul(&one).same_as(&unit));
        assert!(one.mul(&unit).same_as(&unit));
    }
    // e1 * e2 = e3 and e2 * e1 = -e3
    assert!(
        Octonion::basis(1)
            .mul(&Octonion::basis(2))
            .same_as(&Octonion::basis(3))
    );
    assert!(
        Octonion::basis(2)
            .mul(&Octonion::basis(1))
            .same_value(&Octonion::basis(3).neg())
    );
}

#[test]
fn a_zero_is_a_six_sphere() {
    assert_eq!(ZerosArriveInSixSpheres::<3>::sphere_dimension(), 6);

    // q*q + 1 vanishes at every rational unit direction in the seven imaginary dimensions
    let directions: [[(u64, u64); 3]; 2] = [[(2, 7), (3, 7), (6, 7)], [(1, 9), (4, 9), (8, 9)]];
    for triple in directions {
        let mut parts = [proofcarry::quaternion::Component::zero(); 8];
        for (axis, (numerator, denominator)) in triple.iter().enumerate() {
            parts[axis + 1] = proofcarry::quaternion::Component::new(
                proofcarry::quaternion::Magnitude::new(*numerator, *denominator),
                Flip::Plain,
            );
        }
        let point = Octonion::new(parts);
        assert!(ZerosArriveInSixSpheres::<3>::polynomial(&point).is_zero());
    }
}

#[test]
fn the_fourth_roots_of_one_are_a_sphere_and_two_points() {
    assert_eq!(RootsOfOneArriveAsSpheres::<3>::points_at_the_real_line(), 2);

    let one = Octonion::one();
    assert!(one.pow(4).same_value(&one));
    assert!(Octonion::basis(0).neg().pow(4).same_value(&one));

    // and every unit direction, which is where the roots alias
    for index in 1..8 {
        let unit = Octonion::basis(index);
        assert_eq!(unit.pow(2).re().flip(), Flip::Plane);
        assert!(unit.pow(4).same_value(&one));
    }
}
