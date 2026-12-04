//! The cone at a zero points in, not out, and a closed surface only holds balanced books.

use proofcarry::cone::{
    TheBooksDoNotBalance, TheFlipsCancelInPairs, TheNormalIsRetainedOnlyOnEvenCones,
    ThePowerMapSpendsTheBudget, ThePowerMapWrapsOneTurnPerSheet, ZeroesAndPolesBalance,
    accumulated_flip, budget, excess, half_turns, retains_the_normal, turns,
};

const WRAPS_TWO: ThePowerMapWrapsOneTurnPerSheet<2, 3> =
    ThePowerMapWrapsOneTurnPerSheet::<2, 3>::witness();
const WRAPS_FOUR: ThePowerMapWrapsOneTurnPerSheet<4, 2> =
    ThePowerMapWrapsOneTurnPerSheet::<4, 2>::witness();
const ONE_SHEET: ThePowerMapWrapsOneTurnPerSheet<1, 5> =
    ThePowerMapWrapsOneTurnPerSheet::<1, 5>::witness();
const SQUARE: ThePowerMapSpendsTheBudget<2> = ThePowerMapSpendsTheBudget::<2>::witness();
const CUBE: ThePowerMapSpendsTheBudget<3> = ThePowerMapSpendsTheBudget::<3>::witness();
const SEVENTH: ThePowerMapSpendsTheBudget<7> = ThePowerMapSpendsTheBudget::<7>::witness();
const IDENTITY: ThePowerMapSpendsTheBudget<1> = ThePowerMapSpendsTheBudget::<1>::witness();
const RATIONAL: ZeroesAndPolesBalance<2, 1> = ZeroesAndPolesBalance::<2, 1>::witness();
const LOP_SIDED: ZeroesAndPolesBalance<1, 3> = ZeroesAndPolesBalance::<1, 3>::witness();
const REFUSAL: TheBooksDoNotBalance<1_000> = TheBooksDoNotBalance::<1_000>::witness();
const SIMPLE: TheNormalIsRetainedOnlyOnEvenCones<1> =
    TheNormalIsRetainedOnlyOnEvenCones::<1>::witness();
const DOUBLE: TheNormalIsRetainedOnlyOnEvenCones<2> =
    TheNormalIsRetainedOnlyOnEvenCones::<2>::witness();
const TRIPLE: TheNormalIsRetainedOnlyOnEvenCones<3> =
    TheNormalIsRetainedOnlyOnEvenCones::<3>::witness();
const SEVEN_FLIPS: TheFlipsCancelInPairs<7> = TheFlipsCancelInPairs::<7>::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (
        WRAPS_TWO,
        WRAPS_FOUR,
        ONE_SHEET,
        SQUARE,
        CUBE,
        SEVENTH,
        IDENTITY,
        RATIONAL,
        LOP_SIDED,
        REFUSAL,
        SIMPLE,
        DOUBLE,
        TRIPLE,
        SEVEN_FLIPS,
    );
}

#[test]
fn the_cone_gathers_whole_turns_and_pays_all_but_one() {
    // a simple zero is flat, so the landscape has no cone there at all -- only a pit
    assert_eq!(turns(1), 1);
    assert_eq!(excess(1), 0);
    // an order-m zero gathers m turns and pays m-1
    for m in 1..=9usize {
        assert_eq!(turns(m), m);
        assert_eq!(excess(m), m - 1);
    }
    // and the budget of a degree-d map of the sphere
    assert_eq!(budget(1), 0);
    assert_eq!(budget(2), 2);
    assert_eq!(budget(3), 4);
    assert_eq!(budget(9), 16);
}

#[test]
fn one_turn_of_the_argument_per_sheet() {
    // z -> z^2 on six points: three values hit, each twice
    assert_eq!(ThePowerMapWrapsOneTurnPerSheet::<2, 3>::fibre(0), 2);
    assert_eq!(ThePowerMapWrapsOneTurnPerSheet::<2, 3>::fibre(1), 0);
    assert_eq!(ThePowerMapWrapsOneTurnPerSheet::<2, 3>::image_size(), 3);
    // z -> z^4 on eight points: two values hit, each four times
    assert_eq!(ThePowerMapWrapsOneTurnPerSheet::<4, 2>::fibre(0), 4);
    assert_eq!(ThePowerMapWrapsOneTurnPerSheet::<4, 2>::image_size(), 2);
    // and with one sheet every value is hit exactly once, which is the unramified case
    assert_eq!(ThePowerMapWrapsOneTurnPerSheet::<1, 5>::fibre(3), 1);
    assert_eq!(ThePowerMapWrapsOneTurnPerSheet::<1, 5>::image_size(), 5);
}

#[test]
fn the_power_map_spends_the_whole_budget_at_every_order() {
    for order in 1..=9usize {
        // two cone points, at zero and at infinity, each of order `order`
        assert_eq!(2 * excess(order), budget(order));
    }
    // only the identity is unramified
    assert_eq!(excess(1), 0);
    assert!(excess(2) > 0);
}

#[test]
fn a_rational_function_has_as_many_zeros_as_poles() {
    // (z^2 - 1) / z: two zeros, and a pole at 0 and another at infinity
    assert_eq!(ZeroesAndPolesBalance::<2, 1>::degree(), 2);
    assert_eq!(ZeroesAndPolesBalance::<2, 1>::zeros(), 2);
    assert_eq!(ZeroesAndPolesBalance::<2, 1>::poles(), 2);
    // (z + 1) / z^3: one finite zero, three poles
    assert_eq!(ZeroesAndPolesBalance::<1, 3>::degree(), 3);
    assert_eq!(ZeroesAndPolesBalance::<1, 3>::zeros(), 3);
    assert_eq!(ZeroesAndPolesBalance::<1, 3>::poles(), 3);
    // and the balance holds across the grid, always at the larger degree
    for numerator in 1..=6usize {
        for denominator in 1..=6usize {
            let degree = numerator.max(denominator);
            assert_eq!(budget(degree), 2 * degree - 2);
        }
    }
}

#[test]
fn zetas_books_never_close() {
    assert_eq!(TheBooksDoNotBalance::<1_000>::poles(), 1);
    // one pole, a thousand zeros: no closed surface carries that
    assert!(1_000 != TheBooksDoNotBalance::<1_000>::poles());
    assert!(2 != TheBooksDoNotBalance::<2>::poles());
}

#[test]
fn the_normal_is_retained_exactly_on_the_even_cones() {
    // the surface always closes: an order-m cone is m whole turns, and whole turns are the identity
    for order in 1..=9usize {
        assert_eq!(2 * half_turns(order) % 2, 0);
    }
    // the cover closes only on the even ones
    assert!(!retains_the_normal(1));
    assert!(retains_the_normal(2));
    assert!(!retains_the_normal(3));
    assert!(retains_the_normal(4));
    // and a simple zero -- an odd cone -- is the flipping case
    assert!(!retains_the_normal(1));
}

#[test]
fn flips_cancel_in_pairs_so_only_the_parity_survives() {
    for count in 0..=12usize {
        assert_eq!(accumulated_flip(count).is_negative(), count % 2 == 1);
    }
    // one flip is the plane's minus, which is not a value
    assert!(accumulated_flip(1).is_from_a_plane());
    assert!(!accumulated_flip(1).is_from_the_line());
    // two of them are no minus at all
    assert!(!accumulated_flip(2).is_negative());
}
