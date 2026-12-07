//! The lemniscate sine, and the two foci whose distances multiply.

use maph::lemniscate::{
    Frac, InertPrimesDivideTheDerivatives, TheProductOfDistancesIsAHalf, coefficient,
    derivative_at_zero, distance_product_squared, on_the_curve, point_at,
};

const HURWITZ: InertPrimesDivideTheDerivatives<21> =
    InertPrimesDivideTheDerivatives::<21>::witness();
const CASSINI: TheProductOfDistancesIsAHalf<4> = TheProductOfDistancesIsAHalf::<4>::witness();

#[test]
fn the_series_of_sl_comes_out_of_the_differential_equation() {
    let _ = (HURWITZ, CASSINI);
    // sl(x) = x - x^5/10 + x^9/120 - 11 x^13/15600 + ...
    let expected = [(1, 1), (-1, 10), (1, 120), (-11, 15600)];
    for (k, (numerator, denominator)) in expected.into_iter().enumerate() {
        let value = coefficient(k);
        assert_eq!(
            (value.numerator(), value.denominator()),
            (numerator, denominator),
            "coefficient {k}"
        );
    }
}

#[test]
fn only_orders_one_mod_four_carry_a_derivative() {
    assert_eq!(derivative_at_zero(1), 1);
    for order in [2usize, 3, 4, 6, 7, 8, 10, 11, 12] {
        assert_eq!(derivative_at_zero(order), 0, "order {order}");
    }
    assert_eq!(derivative_at_zero(5), -12);
    assert_eq!(derivative_at_zero(9), 3024);
    assert_eq!(derivative_at_zero(13), -4390848);
    assert_eq!(derivative_at_zero(17), 21224560896);
}

#[test]
fn inert_primes_divide_and_split_primes_need_not() {
    assert!(InertPrimesDivideTheDerivatives::<21>::says_primes_divide());
    let _ = HURWITZ;
    // 3, 7, 11, 19 all divide every derivative old enough to be theirs
    for order in [1usize, 5, 9, 13, 17, 21] {
        assert!(
            InertPrimesDivideTheDerivatives::<21>::inert_primes_divide(order),
            "order {order}"
        );
    }
    // and the split prime 5 fails at order five
    assert!(InertPrimesDivideTheDerivatives::<21>::split_primes_may_fail(5));
}

#[test]
fn the_lemniscate_is_the_cassini_oval_through_its_own_midpoint() {
    // rational points, no square roots anywhere
    for (numerator, denominator) in [(1i128, 2i128), (1, 1), (2, 1), (3, 1)] {
        let (x, y) = point_at(Frac::new(numerator, denominator));
        assert!(on_the_curve(x, y), "v = {numerator}/{denominator}");

        let product = distance_product_squared(x, y);
        assert_eq!(
            (product.numerator(), product.denominator()),
            (1, 4),
            "the squared product of the distances at v = {numerator}/{denominator}"
        );
    }
    // the tip is on the curve and at the right distance from the midpoint
    let (x, y) = point_at(Frac::new(1, 1));
    assert_eq!((x.numerator(), x.denominator()), (1, 1));
    assert!(y.numerator() == 0);
}

/// The three double covers in the crate, told apart by their branch locus.
#[test]
fn the_lemniscate_is_the_torus_double_cover() {
    let _ = maph::lemniscate::TheLemniscateSineCoversTheSphereTwice::witness();
}

#[test]
fn the_operators_are_the_methods() {
    use maph::lemniscate::Frac;

    // the operators are the live spelling and the methods are the const one; this is the half that checks the
    // delegation, because the const half cannot call an operator at all
    let a = Frac::new(-3, 4);
    let b = Frac::new(5, 6);
    assert!((a + b).same(&a.add(&b)));
    assert!((a - b).same(&a.sub(&b)));
    assert!((a * b).same(&a.mul(&b)));
    assert!((a / b).same(&a.div(&b)));
    assert!((-a).same(&a.neg()));
    assert!((a + b).same(&(b + a)), "addition did not commute");
    assert!((a * b).same(&(b * a)), "multiplication did not commute");
}
