//! The lemniscate sine, and the two foci whose distances multiply.

use maph::lemniscate::{
    Frac, InertPrimesDivideTheDerivatives, TheProductOfDistancesIsAHalf,
    TheSquaredDistanceProductIsAQuarter, TheTwoTorsionIsASquare, coefficient, derivative_at_zero,
    distance_product_squared, is_nontrivial_two_torsion, on_the_curve, point_at,
    rational_two_torsion_points, the_squared_distance_product_is_a_quarter,
};

const HURWITZ: InertPrimesDivideTheDerivatives<21> =
    InertPrimesDivideTheDerivatives::<21>::witness();
const CASSINI: TheProductOfDistancesIsAHalf<4> = TheProductOfDistancesIsAHalf::<4>::witness();
// the two-torsion over Z[i]: four points, three not the identity, one visible to the rationals
const SQUARE: TheTwoTorsionIsASquare = TheTwoTorsionIsASquare::witness();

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
    let _ = maph::lemniscate::TheBranchAccountingForSLBalances::witness();
}

/// The Cassini law is a predicate over the rational parameter, so it runs over the parametrisation and not just at
/// four points -- and the wrong-axis slip dies inside the same window.
#[test]
fn the_cassini_predicate_holds_over_the_parameter_window_and_its_fault_dies() {
    let (_, sound) = TheSquaredDistanceProductIsAQuarter::VARIANTS[0];
    let (label, fault) = TheSquaredDistanceProductIsAQuarter::VARIANTS[1];
    let mut killed = 0usize;
    let mut points = 0usize;
    for numerator in 0usize..=32 {
        for denominator in 0usize..=32 {
            assert!(
                sound(numerator, denominator),
                "the squared distances did not multiply to a quarter at {numerator}/{denominator}"
            );
            // the parametrisation really left the curve, and there the product is exact
            let parameter = Frac::new(numerator as i128, (denominator % 256) as i128 + 1);
            let (x, y) = point_at(parameter);
            assert!(on_the_curve(x, y), "v = {numerator}/{denominator}");
            assert_eq!(
                distance_product_squared(x, y),
                Frac::new(1, 4),
                "v = {numerator}/{denominator}"
            );
            points += 1;
            if sound(numerator, denominator) && !fault(numerator, denominator) {
                killed += 1;
            }
        }
    }
    assert!(
        points > 4,
        "the window is no bigger than the four points it replaced"
    );
    assert!(killed > 0, "the fault `{label}` survived the window");
    // and the predicate is the statement, not a wrapper around a doctest value
    assert!(the_squared_distance_product_is_a_quarter(1, 2));
}

/// The accounting's count is forced: three double points leave the torus short and five overshoot, and the power map
/// on the sphere gives a different Euler characteristic rather than an identity.
#[test]
fn the_branch_accounting_is_forced_and_the_power_map_differs() {
    use maph::cone::{defect, ramification_of_power_map};
    use maph::lemniscate::TheBranchAccountingForSLBalances;

    // degree two, sphere to torus: the defect has to be `2 * 2 - 0`
    let required = 4usize;
    assert_eq!(
        defect(&TheBranchAccountingForSLBalances::BRANCH_INDICES),
        required
    );
    assert_ne!(defect(&[2usize, 2, 2]), required);
    assert_ne!(defect(&[2usize, 2, 2, 2, 2]), required);

    let over_power_map = defect(&ramification_of_power_map(2));
    assert_ne!(2 * 2 - over_power_map as isize, 0);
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

#[test]
fn a_fraction_that_does_not_fit_is_refused_rather_than_wrapped() {
    use maph::Frac;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn refuses(body: impl FnOnce() -> Frac) -> bool {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let answer = catch_unwind(AssertUnwindSafe(body)).is_err();
        std::panic::set_hook(previous);
        answer
    }

    // a wrapped fraction is a plausible number, so each of these used to be a wrong answer that still reduced
    let largest = Frac::new(i128::MAX, 1);
    let smallest = Frac::new(i128::MIN, 1);
    assert!(
        refuses(|| largest.mul(&largest)),
        "a product that left i128 was kept"
    );
    assert!(
        refuses(|| largest.add(&largest)),
        "a sum that left i128 was kept"
    );
    assert!(
        refuses(|| smallest.neg()),
        "a negation that left i128 was kept"
    );
    let huge = Frac::new(1, i128::MAX);
    assert!(
        refuses(|| huge.over(i128::MAX)),
        "a denominator that left i128 was kept"
    );
    assert!(
        refuses(|| Frac::new(i128::MIN, -1)),
        "a fraction whose sign left i128 was kept"
    );

    // the same window, one step inside it, still answers
    assert_eq!(largest.sub(&largest), Frac::zero());
    assert_eq!(huge.over(1), huge);
    assert_eq!(Frac::new(i128::MIN, -2), Frac::new(1 << 126, 1));
}

#[test]
fn the_two_torsion_is_a_square() {
    let _ = SQUARE;
    // four points killed by doubling: the norm of the Gaussian integer two
    assert_eq!(TheTwoTorsionIsASquare::count(), 4);
    assert_eq!(TheTwoTorsionIsASquare::non_identity(), 3);
    // a cyclic group never has more than one
    assert_eq!(TheTwoTorsionIsASquare::cyclic_non_identity(), 1);
    // (0, -1) is the one the rationals reach
    let zero = Frac::zero();
    let one = Frac::one();
    assert!(is_nontrivial_two_torsion(zero, one.neg()));
    // and (1, 0), (-1, 0) are of order four, not two
    assert!(!is_nontrivial_two_torsion(one, zero));
    assert!(!is_nontrivial_two_torsion(one.neg(), zero));
    // the identity itself is not counted
    assert!(!is_nontrivial_two_torsion(zero, one));
    assert_eq!(rational_two_torsion_points(), 1);
}
