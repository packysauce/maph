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

/// A general element from its four coordinates over the zeta_8 basis `1, z, z^2, z^3`.
fn zeta8_element(a: [i64; 4]) -> Elem<Root<8>> {
    let mut element = Elem::<Root<8>>::one().scale(a[0]);
    for (k, coordinate) in a.iter().enumerate().skip(1) {
        element = element.add(&Elem::<Root<8>>::root(k).scale(*coordinate));
    }
    element
}

/// The phase moves are coordinate shifts: multiplying by zeta_8 is `(-a3, a0, a1, a2)`, by
/// zeta_8^2 it is `(-a2, -a3, a0, a1)`, by zeta_8^3 `(-a1, -a2, -a3, a0)`, and zeta_8^4 is
/// plain negation. No coordinate is ever multiplied, so magnitudes never grow, and eight
/// phase moves return the exact input -- the closure and boundedness receipts for stepping
/// a phase lattice in fixed-width integers, which is why the phase move is the honest
/// first step off f32. Exhaustive over every element of `[-2, 2]^4`.
#[test]
fn the_phase_moves_are_coordinate_shifts() {
    let zeta = Elem::<Root<8>>::root(1);
    for a0 in -2i64..=2 {
        for a1 in -2i64..=2 {
            for a2 in -2i64..=2 {
                for a3 in -2i64..=2 {
                    let x = zeta8_element([a0, a1, a2, a3]);
                    let label = format!("a = [{a0}, {a1}, {a2}, {a3}]");

                    let moved = x.multiply(&zeta);
                    assert_eq!(
                        [
                            moved.coefficient(0),
                            moved.coefficient(1),
                            moved.coefficient(2),
                            moved.coefficient(3)
                        ],
                        [-a3, a0, a1, a2],
                        "x * zeta, {label}"
                    );

                    let squared = moved.multiply(&zeta);
                    assert_eq!(
                        [
                            squared.coefficient(0),
                            squared.coefficient(1),
                            squared.coefficient(2),
                            squared.coefficient(3)
                        ],
                        [-a2, -a3, a0, a1],
                        "x * zeta^2, {label}"
                    );

                    let cubed = squared.multiply(&zeta);
                    assert_eq!(
                        [
                            cubed.coefficient(0),
                            cubed.coefficient(1),
                            cubed.coefficient(2),
                            cubed.coefficient(3)
                        ],
                        [-a1, -a2, -a3, a0],
                        "x * zeta^3, {label}"
                    );

                    let fourth = cubed.multiply(&zeta);
                    assert_eq!(
                        [
                            fourth.coefficient(0),
                            fourth.coefficient(1),
                            fourth.coefficient(2),
                            fourth.coefficient(3)
                        ],
                        [-a0, -a1, -a2, -a3],
                        "x * zeta^4, {label}"
                    );

                    // eight phase moves close: the orbit of any element is exactly
                    // eight steps, with no growth anywhere along it
                    let mut orbit = x;
                    for _ in 0..8 {
                        orbit = orbit.multiply(&zeta);
                    }
                    assert!(orbit.same(&x), "T^8, {label}");
                }
            }
        }
    }
}

/// The Galois group of Q(zeta_8) is the Klein four, and every automorphism is a coordinate
/// shift of the same shape as the phase move -- permute and negate, never multiply, so the
/// magnitudes never grow and f32 stays exact. `sigma_7` is complex conjugation, and the
/// composition law is `sigma_a . sigma_b = sigma_{ab mod 8}`. The forward receipt:
/// `x * conjugate(x)` always lands in Q(sqrt 2), the subfield sigma_7 fixes -- coordinate
/// shape `(c0, c1, 0, -c1)` -- which is where a future modulus op lives. Exhaustive over
/// every element of `[-2, 2]^4`.
#[test]
fn the_galois_group_is_coordinate_shifts() {
    for a0 in -2i64..=2 {
        for a1 in -2i64..=2 {
            for a2 in -2i64..=2 {
                for a3 in -2i64..=2 {
                    let x = zeta8_element([a0, a1, a2, a3]);
                    let label = format!("a = [{a0}, {a1}, {a2}, {a3}]");

                    // sigma_3: (a0, a3, -a2, a1); sigma_5: (a0, -a1, a2, -a3);
                    // sigma_7, the complex conjugate: (a0, -a3, -a2, -a1)
                    let s3 = x.galois(3);
                    assert_eq!(
                        [
                            s3.coefficient(0),
                            s3.coefficient(1),
                            s3.coefficient(2),
                            s3.coefficient(3)
                        ],
                        [a0, a3, -a2, a1],
                        "sigma_3, {label}"
                    );
                    let s5 = x.galois(5);
                    assert_eq!(
                        [
                            s5.coefficient(0),
                            s5.coefficient(1),
                            s5.coefficient(2),
                            s5.coefficient(3)
                        ],
                        [a0, -a1, a2, -a3],
                        "sigma_5, {label}"
                    );
                    let s7 = x.galois(7);
                    assert_eq!(
                        [
                            s7.coefficient(0),
                            s7.coefficient(1),
                            s7.coefficient(2),
                            s7.coefficient(3)
                        ],
                        [a0, -a3, -a2, -a1],
                        "sigma_7, {label}"
                    );

                    // the group law and the involutions: sigma_3 . sigma_5 = sigma_7
                    assert!(
                        x.galois(3).galois(5).same(&s7),
                        "sigma_3 . sigma_5, {label}"
                    );
                    assert!(x.galois(3).galois(3).same(&x), "sigma_3 squared, {label}");
                    assert!(x.galois(5).galois(5).same(&x), "sigma_5 squared, {label}");
                    assert!(x.galois(7).galois(7).same(&x), "sigma_7 squared, {label}");

                    // the forward receipt: x * conjugate(x) lands in Q(sqrt 2),
                    // shape (c0, c1, 0, -c1) -- the home of a future modulus op
                    let norm = x.multiply(&s7);
                    assert_eq!(norm.coefficient(2), 0, "norm shape, {label}");
                    assert_eq!(
                        norm.coefficient(3),
                        -norm.coefficient(1),
                        "norm shape, {label}"
                    );
                }
            }
        }
    }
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
