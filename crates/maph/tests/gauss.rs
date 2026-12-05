//! Gauss sums, checked in the cyclotomic integers with no floats anywhere.

use maph::gauss::{Elem, Gauss, Gmod, Root, squared_modulus_is_the_modulus};

// The two sentences are **generic** in the character, so the macro cannot instantiate them on its own: a `const _`
// needs a concrete `D`, and the statements in `src/gauss.rs` supply the list. Rust has no loop over types, so one
// line per (sentence, modulus) is the irreducible cost.

/// A character whose values do not multiply out, so the law **can** fail.
///
/// `VALUES` puts a single primitive cube root in the sum, so `tau = omega` and `|tau|^2 = 1`, while `PERIOD` says
/// three. Nothing in the type system can catch that -- the impl is the mathematics -- which is exactly why the
/// sentence has to be one that panics.
struct Lying;

impl maph::quadratic::Character<maph::quadratic::Quadratic> for Lying {
    const PERIOD: usize = 3;
    const VALUES: [i8; maph::quadratic::MAX_PERIOD] = [0, 1, 0, 0, 0, 0, 0, 0];
    const PARITY: i64 = -1;
    type Field = Root<3>;
}

#[test]
#[should_panic(expected = "the Gauss sum's squared modulus was not the modulus")]
fn a_character_that_does_not_multiply_out_breaks_the_law() {
    squared_modulus_is_the_modulus::<Lying>();
}

#[test]
fn the_squared_modulus_is_the_modulus_for_every_character() {
    assert_eq!(Gauss::<Gmod<3>>::show().squared_modulus(), Some(3));
    assert_eq!(Gauss::<Gmod<4>>::show().squared_modulus(), Some(4));
    assert_eq!(Gauss::<Gmod<5>>::show().squared_modulus(), Some(5));
    assert_eq!(Gauss::<Gmod<8>>::show().squared_modulus(), Some(8));
}

#[test]
fn the_sharper_square_has_the_parity_in_it() {
    // odd characters: tau^2 is minus the modulus; even ones: plus
    assert_eq!(Gauss::<Gmod<3>>::show().squared(), Some(-3));
    assert_eq!(Gauss::<Gmod<4>>::show().squared(), Some(-4));
    assert_eq!(Gauss::<Gmod<5>>::show().squared(), Some(5));
    assert_eq!(Gauss::<Gmod<8>>::show().squared(), Some(8));
}

#[test]
fn the_cyclotomic_arithmetic_is_arithmetic() {
    // zeta_3 satisfies zeta^2 + zeta + 1 = 0, so zeta^2 = -1 - zeta
    let zeta = Elem::<Root<3>>::root(1);
    let squared = zeta.multiply(&zeta);
    assert_eq!(squared.coefficient(0), -1);
    assert_eq!(squared.coefficient(1), -1);
    // and zeta^3 is one
    let cubed = squared.multiply(&zeta);
    assert_eq!(cubed.as_rational(), Some(1));

    // zeta_4 squared is minus one, exactly
    let i = Elem::<Root<4>>::root(1);
    assert_eq!(i.multiply(&i).as_rational(), Some(-1));
    assert_eq!(
        i.multiply(&i).multiply(&i).multiply(&i).as_rational(),
        Some(1)
    );

    // zeta_5 to the fifth is one, through the cyclotomic polynomial
    let fifth = Elem::<Root<5>>::root(1);
    let mut power = Elem::<Root<5>>::root(1);
    for _ in 0..4 {
        power = power.multiply(&fifth);
    }
    assert_eq!(power.as_rational(), Some(1));

    // zeta_8 to the fourth is minus one
    let eighth = Elem::<Root<8>>::root(1);
    let mut power = Elem::<Root<8>>::root(1);
    for _ in 0..3 {
        power = power.multiply(&eighth);
    }
    assert_eq!(power.as_rational(), Some(-1));
}

#[test]
fn conjugation_is_the_inverse_and_fixes_the_whole_numbers() {
    for _ in 0..1 {
        let zeta = Elem::<Root<5>>::root(3);
        let product = zeta.multiply(&zeta.conjugate());
        assert_eq!(product.as_rational(), Some(1));
        let three = Elem::<Root<5>>::one().add(&Elem::<Root<5>>::one());
        assert_eq!(three.conjugate().as_rational(), Some(2));
    }
}

#[test]
fn the_gauss_sum_mod_four_is_two_i() {
    // tau = i - (-1)(-i) = 2i: no real part, coefficient of i equal to two
    let tau = Gauss::<Gmod<4>>::tau();
    assert_eq!(tau.coefficient(0), 0);
    assert_eq!(tau.coefficient(1), 2);
}
