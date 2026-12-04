//! Gauss sums, checked in the cyclotomic integers with no floats anywhere.

use proofcarry::gauss::{
    Elem, Gauss, Gmod3, Gmod4, Gmod5, Gmod8, SquareIsTheParityTimesTheModulus,
    SquaredModulusIsTheModulus, Zeta3, Zeta4, Zeta5, Zeta8,
};

const MOD3: SquaredModulusIsTheModulus<Gmod3> = SquaredModulusIsTheModulus::<Gmod3>::witness();
const MOD4: SquaredModulusIsTheModulus<Gmod4> = SquaredModulusIsTheModulus::<Gmod4>::witness();
const MOD5: SquaredModulusIsTheModulus<Gmod5> = SquaredModulusIsTheModulus::<Gmod5>::witness();
const MOD8: SquaredModulusIsTheModulus<Gmod8> = SquaredModulusIsTheModulus::<Gmod8>::witness();
const SQUARE3: SquareIsTheParityTimesTheModulus<Gmod3> =
    SquareIsTheParityTimesTheModulus::<Gmod3>::witness();
const SQUARE8: SquareIsTheParityTimesTheModulus<Gmod8> =
    SquareIsTheParityTimesTheModulus::<Gmod8>::witness();

#[test]
fn the_squared_modulus_is_the_modulus_for_every_character() {
    let _ = (MOD3, MOD4, MOD5, MOD8, SQUARE3, SQUARE8);
    assert_eq!(Gauss::<Gmod3>::show().squared_modulus(), 3);
    assert_eq!(Gauss::<Gmod4>::show().squared_modulus(), 4);
    assert_eq!(Gauss::<Gmod5>::show().squared_modulus(), 5);
    assert_eq!(Gauss::<Gmod8>::show().squared_modulus(), 8);
    assert!(SquaredModulusIsTheModulus::<Gmod5>::says().contains("modulus"));
}

#[test]
fn the_sharper_square_has_the_parity_in_it() {
    // odd characters: tau^2 is minus the modulus; even ones: plus
    assert_eq!(Gauss::<Gmod3>::show().squared(), -3);
    assert_eq!(Gauss::<Gmod4>::show().squared(), -4);
    assert_eq!(Gauss::<Gmod5>::show().squared(), 5);
    assert_eq!(Gauss::<Gmod8>::show().squared(), 8);
}

#[test]
fn the_cyclotomic_arithmetic_is_arithmetic() {
    // zeta_3 satisfies zeta^2 + zeta + 1 = 0, so zeta^2 = -1 - zeta
    let zeta = Elem::<Zeta3>::root(1);
    let squared = zeta.multiply(&zeta);
    assert_eq!(squared.coefficient(0), -1);
    assert_eq!(squared.coefficient(1), -1);
    // and zeta^3 is one
    let cubed = squared.multiply(&zeta);
    assert_eq!(cubed.as_rational(), Some(1));

    // zeta_4 squared is minus one, exactly
    let i = Elem::<Zeta4>::root(1);
    assert_eq!(i.multiply(&i).as_rational(), Some(-1));
    assert_eq!(
        i.multiply(&i).multiply(&i).multiply(&i).as_rational(),
        Some(1)
    );

    // zeta_5 to the fifth is one, through the cyclotomic polynomial
    let fifth = Elem::<Zeta5>::root(1);
    let mut power = Elem::<Zeta5>::root(1);
    for _ in 0..4 {
        power = power.multiply(&fifth);
    }
    assert_eq!(power.as_rational(), Some(1));

    // zeta_8 to the fourth is minus one
    let eighth = Elem::<Zeta8>::root(1);
    let mut power = Elem::<Zeta8>::root(1);
    for _ in 0..3 {
        power = power.multiply(&eighth);
    }
    assert_eq!(power.as_rational(), Some(-1));
}

#[test]
fn conjugation_is_the_inverse_and_fixes_the_whole_numbers() {
    for _ in 0..1 {
        let zeta = Elem::<Zeta5>::root(3);
        let product = zeta.multiply(&zeta.conjugate());
        assert_eq!(product.as_rational(), Some(1));
        let three = Elem::<Zeta5>::one().add(&Elem::<Zeta5>::one());
        assert_eq!(three.conjugate().as_rational(), Some(2));
    }
}

#[test]
fn the_gauss_sum_mod_four_is_two_i() {
    // tau = i - (-1)(-i) = 2i: no real part, coefficient of i equal to two
    let tau = Gauss::<Gmod4>::tau();
    assert_eq!(tau.coefficient(0), 0);
    assert_eq!(tau.coefficient(1), 2);
}
