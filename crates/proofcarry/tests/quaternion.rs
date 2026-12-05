//! Two minuses, one line, one hyperplane — and the spheres a zero comes in.

use proofcarry::quaternion::{
    APlaneTurnIsANegationOnTheLine, Component, ConjugationKeepsTheTwo, Flip, Magnitude,
    OnlyRealTargetsForgetTheDirection, Quaternion, RealCoefficientsIgnoreTheDirection,
    ReflectionFixesTheHyperplane, TheTwoMinusesAreDifferent, ZerosArriveInSpheres,
};

// Every claim in the module is a `const fn`, so these are evaluated by the **compiler**, not by
// the test runner. If one of them stopped holding, the crate would stop building.
const MINUSES: TheTwoMinusesAreDifferent = TheTwoMinusesAreDifferent::witness();
const LICENCE: APlaneTurnIsANegationOnTheLine = APlaneTurnIsANegationOnTheLine::witness();
const HYPERPLANE: ReflectionFixesTheHyperplane = ReflectionFixesTheHyperplane::witness();
const SPHERES: ZerosArriveInSpheres<4> = ZerosArriveInSpheres::<4>::witness();
const DIRECTIONS_CLAIM: RealCoefficientsIgnoreTheDirection<5> =
    RealCoefficientsIgnoreTheDirection::<5>::witness();
const CONJUGATION: ConjugationKeepsTheTwo = ConjugationKeepsTheTwo::witness();
// Evaluated for its effect: `witness()` panics if the claim stops holding, and a const is evaluated at compile time.
#[allow(dead_code)]
const PINNED: OnlyRealTargetsForgetTheDirection = OnlyRealTargetsForgetTheDirection::witness();

// and so is the arithmetic itself
const SQUARED: Quaternion = Quaternion::i().mul(&Quaternion::i());
const BACK_ON_THE_LINE: Quaternion = SQUARED.mul(&SQUARED);
const ROTOR: Quaternion = ConjugationKeepsTheTwo::cyclic_rotor();
const TURNED_I: Quaternion = ConjugationKeepsTheTwo::rotate(&Quaternion::i(), &ROTOR);

fn half(value: u64) -> Component {
    Component::new(Magnitude::new(value, 2), Flip::Plain)
}

#[test]
fn squaring_a_planes_unit_is_a_plane_minus_not_the_value() {
    let i = Quaternion::i();
    let squared = i.mul(&i);

    // the square is a half turn: a minus that means "the answer is on another plane"
    assert_eq!(squared.re().flip(), Flip::Plane);
    assert!(squared.re().flip().is_from_a_plane());
    assert!(squared.re().flip().is_negative());

    // and it is *not* the real number -1, even though the magnitudes agree
    assert_eq!(squared.re().magnitude(), Magnitude::one());
    assert_ne!(squared.re(), Component::minus_one_on_the_line());
    assert!(squared.re().same_value(&Component::minus_one_on_the_line()));

    let _ = TheTwoMinusesAreDifferent::witness();
}

#[test]
fn the_licence_is_the_only_bridge() {
    let i = Quaternion::i();
    let squared = i.mul(&i);

    // without the licence, a value minus and a plane minus refuse to add
    assert!(
        Component::minus_one_on_the_line()
            .checked_add(&squared.re())
            .is_none()
    );

    // with it, the plane minus is spent as a value and the arithmetic goes through
    let licence = APlaneTurnIsANegationOnTheLine::witness();
    let spent = licence.as_a_real_minus(&squared.re());
    assert_eq!(spent.flip(), Flip::Line);
    assert_eq!(
        spent.checked_add(&Component::one()),
        Some(Component::zero())
    );
}

#[test]
fn two_half_turns_come_back_to_the_line() {
    let i = Quaternion::i();
    let squared = i.mul(&i);
    // (i*i) * (i*i) = (-1)(-1) = 1, with no minus left anywhere
    let again = squared.mul(&squared);
    assert_eq!(again.re().flip(), Flip::Plain);
    assert!(!again.re().flip().is_negative());
    assert_eq!(again.re().magnitude(), Magnitude::one());
}

#[test]
fn the_table_is_the_quaternion_table() {
    let (i, j, k) = (Quaternion::i(), Quaternion::j(), Quaternion::k());

    assert_eq!(i.mul(&j), k);
    assert_eq!(j.mul(&k), i);
    assert_eq!(k.mul(&i), j);

    // and in the other order every one of them picks up a plane's minus
    for (left, right, unit) in [(&j, &i, &k), (&k, &j, &i), (&i, &k, &j)] {
        let mirrored = left.mul(right);
        // the surviving component is the third axis, negatively
        let parts = mirrored.imaginary();
        let surviving = parts
            .iter()
            .find(|part| !part.is_zero())
            .expect("the product lost the axis");
        assert_eq!(surviving.flip(), Flip::Plane);
        assert!(surviving.flip().is_negative());
        assert_eq!(surviving.magnitude(), Magnitude::one());
        let _ = unit;
    }
}

#[test]
fn the_critical_line_arrives_as_a_hyperplane() {
    let _ = ReflectionFixesTheHyperplane::witness();
    assert_eq!(ReflectionFixesTheHyperplane::fixed_dimension(), 3);

    // every point with real part a half is fixed, whatever the imaginary vector does
    for (a, b, c) in [(-3i64, 5i64, 6i64), (1, 0, 0), (12, 3, 4), (0, 3, 4)] {
        let direction = Quaternion::new(
            Component::zero(),
            Component::new(
                Magnitude::new(a.unsigned_abs(), 13),
                if a < 0 { Flip::Line } else { Flip::Plain },
            ),
            Component::new(
                Magnitude::new(b.unsigned_abs(), 13),
                if b < 0 { Flip::Line } else { Flip::Plain },
            ),
            Component::new(
                Magnitude::new(c.unsigned_abs(), 13),
                if c < 0 { Flip::Line } else { Flip::Plain },
            ),
        );
        let on = Quaternion::new(
            half(1),
            direction.i_part(),
            direction.j_part(),
            direction.k_part(),
        );
        assert!(ReflectionFixesTheHyperplane::is_fixed(&on));
    }

    // and a point off the hyperplane moves, in the real part only
    let off = Quaternion::new(
        half(1).neg(),
        Component::one(),
        Component::zero(),
        Component::zero(),
    );
    assert!(!ReflectionFixesTheHyperplane::is_fixed(&off));
    let image = ReflectionFixesTheHyperplane::reflect(&off);
    assert_eq!(image.imaginary(), off.imaginary());
}

#[test]
fn a_zero_on_one_slice_is_a_whole_sphere() {
    let _ = ZerosArriveInSpheres::<4>::witness();

    // (q - 1)^2 + 1 vanishes at q = 1 + u for every rational unit direction u
    let directions = [(1i64, 0i64, 0i64), (0, 3, 4), (1, 2, 2), (12, 3, 4)];
    let scale = [1u64, 5, 3, 13];
    for (index, (a, b, c)) in directions.iter().enumerate() {
        let denominator = scale[index];
        let unit = Quaternion::new(
            Component::zero(),
            Component::new(
                Magnitude::new(a.unsigned_abs(), denominator),
                if *a < 0 { Flip::Line } else { Flip::Plain },
            ),
            Component::new(
                Magnitude::new(b.unsigned_abs(), denominator),
                if *b < 0 { Flip::Line } else { Flip::Plain },
            ),
            Component::new(
                Magnitude::new(c.unsigned_abs(), denominator),
                if *c < 0 { Flip::Line } else { Flip::Plain },
            ),
        );
        let on_the_sphere = Quaternion::new(
            Component::one(),
            unit.i_part(),
            unit.j_part(),
            unit.k_part(),
        );
        assert!(
            ZerosArriveInSpheres::<4>::polynomial(&on_the_sphere).is_zero(),
            "direction {index} is not a zero"
        );
    }
}

#[test]
fn real_coefficients_cannot_see_the_direction() {
    let _ = RealCoefficientsIgnoreTheDirection::<5>::witness();
    assert!(RealCoefficientsIgnoreTheDirection::<5>::says().contains("depending only on a and b"));
}

#[test]
fn conjugation_cycles_the_axes_and_keeps_the_two_numbers() {
    let _ = ConjugationKeepsTheTwo::witness();
    let rotor = ConjugationKeepsTheTwo::cyclic_rotor();
    assert_eq!(
        ConjugationKeepsTheTwo::rotate(&Quaternion::i(), &rotor),
        Quaternion::j()
    );
    assert_eq!(
        ConjugationKeepsTheTwo::rotate(&Quaternion::j(), &rotor),
        Quaternion::k()
    );
    assert_eq!(
        ConjugationKeepsTheTwo::rotate(&Quaternion::k(), &rotor),
        Quaternion::i()
    );

    // the distance from the real axis survives everything
    let point = Quaternion::new(
        Component::new(Magnitude::new(2, 3), Flip::Plain),
        Component::new(Magnitude::new(3, 5), Flip::Plain),
        Component::zero(),
        Component::new(Magnitude::new(4, 5), Flip::Line),
    );
    let turned = ConjugationKeepsTheTwo::rotate(&point, &rotor);
    assert_eq!(
        turned.imaginary_norm_squared(),
        point.imaginary_norm_squared()
    );
}

#[test]
fn the_compiler_checked_every_claim() {
    // nothing to assert about the witnesses: naming them in a `const` was the check
    let _ = (
        MINUSES,
        LICENCE,
        HYPERPLANE,
        SPHERES,
        DIRECTIONS_CLAIM,
        CONJUGATION,
    );

    // the arithmetic that matters, also at compile time
    assert!(SQUARED.re().flip().same_as(&Flip::Plane));
    assert!(BACK_ON_THE_LINE.re().flip().same_as(&Flip::Plain));
    assert!(TURNED_I.same_as(&Quaternion::j()));
}

#[test]
fn only_a_real_target_forgets_the_direction() {
    // real target: every unit direction is a root, which is the sphere
    let mut roots = 0;
    for direction in [(1u64, 0u64, 0u64), (0, 3, 4), (1, 2, 2), (12, 3, 4)] {
        let scale = [1u64, 5, 3, 13];
        let index = roots;
        let denominator = scale[index];
        let unit = Quaternion::new(
            Component::zero(),
            Component::new(Magnitude::new(direction.0, denominator), Flip::Plain),
            Component::new(Magnitude::new(direction.1, denominator), Flip::Plain),
            Component::new(Magnitude::new(direction.2, denominator), Flip::Plain),
        );
        let squared = unit.mul(&unit);
        assert!(squared.is_real());
        assert_eq!(squared.re().flip(), Flip::Plane);
        roots += 1;
    }
    assert_eq!(roots, 4);

    // non-real target: 2j, reached by 1 + j and by nothing off the j axis
    let target = OnlyRealTargetsForgetTheDirection::target();
    let root = Quaternion::one()
        .checked_add(&Quaternion::j())
        .expect("1 + j is a point");
    assert!(root.mul(&root).same_value(&target));

    let sideways = Quaternion::new(
        Component::one(),
        Component::zero(),
        Component::new(Magnitude::new(3, 5), Flip::Plain),
        Component::new(Magnitude::new(4, 5), Flip::Plain),
    );
    assert!(!sideways.mul(&sideways).same_value(&target));
}
