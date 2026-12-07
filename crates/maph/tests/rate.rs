//! Additive and multiplicative rate bounds, and which one wins.

use maph::rate::{
    AdditiveRate, CompressionFloor, MultiplicativeRate, QuadraticCostMeetsBudget,
    ShrinkingBeatsAdding,
};

const HALVING_WINS: ShrinkingBeatsAdding<1> = ShrinkingBeatsAdding::<1>::witness();
const TRADE: QuadraticCostMeetsBudget<100> = QuadraticCostMeetsBudget::<100>::witness();
// The witness **is** the claim, so a non-square budget has to build: these two are the cases the old
// `allowance <= steps + 1` panicked on, and a `const` item that panics does not compile.
const TIGHT: QuadraticCostMeetsBudget<8> = QuadraticCostMeetsBudget::<8>::witness();
const ONE_STEP: QuadraticCostMeetsBudget<3> = QuadraticCostMeetsBudget::<3>::witness();
const FLOOR: CompressionFloor<40_000, 20> = CompressionFloor::<40_000, 20>::witness();

#[test]
fn an_additive_rate_costs_a_step_per_unit() {
    assert_eq!(AdditiveRate::<1>::after(1000), 1000);
    assert_eq!(AdditiveRate::<3>::after(4), 12);
    assert_eq!(AdditiveRate::<1>::steps_to(1000), 1000);
    assert_eq!(AdditiveRate::<10>::steps_to(25), 3);
}

#[test]
fn a_multiplicative_rate_costs_a_step_per_bit() {
    // ten halvings take a thousand below one
    let (numerator, denominator) = MultiplicativeRate::<1, 2>::scaled(1000, 10);
    assert!(numerator < denominator);
    // three halvings of a thousand are an eighth of it, exactly
    assert_eq!(MultiplicativeRate::<1, 2>::scaled(1000, 3), (1000, 8));
    assert_eq!(MultiplicativeRate::<1, 2>::after(3), (1, 8));
    assert!(MultiplicativeRate::<1, 2>::shrinks());
    assert!(!MultiplicativeRate::<2, 1>::shrinks());
}

#[test]
fn the_shrink_wins_inside_a_logarithm() {
    let _ = (HALVING_WINS, TRADE, FLOOR);
    // from a thousand, with additive constant one, eight steps is enough
    assert_eq!(ShrinkingBeatsAdding::<1>::first_winning_step(), 8);
    assert!(ShrinkingBeatsAdding::<1>::wins_there());
    // a bigger additive constant needs a couple more steps, never a thousand more
    let steps = ShrinkingBeatsAdding::<100>::first_winning_step();
    assert!(steps > 0 && steps < 64, "took {steps} steps");
    assert!(ShrinkingBeatsAdding::<100>::wins_there());
}

#[test]
fn a_quadratic_cost_against_a_linear_budget_leaves_a_square_root() {
    // the longest chain and its per-step allowance
    assert_eq!(QuadraticCostMeetsBudget::<100>::steps(), 10);
    assert_eq!(QuadraticCostMeetsBudget::<100>::allowance_per_step(), 10);
    assert!(QuadraticCostMeetsBudget::<100>::fits(10));
    assert!(!QuadraticCostMeetsBudget::<100>::fits(11));

    // and at a size nobody can reach: a million is a thousand steps, a thousand per step
    assert_eq!(QuadraticCostMeetsBudget::<1_000_000>::steps(), 1000);
    assert_eq!(
        QuadraticCostMeetsBudget::<1_000_000>::allowance_per_step(),
        1000
    );
    assert!(!QuadraticCostMeetsBudget::<1_000_000>::fits(1001));

    // The bracket, at the budgets that are **not** squares — which is where `steps + 1` was false. `r` is the
    // remainder over the largest square, and the allowance is `steps + floor(r / steps)`.
    assert_eq!(QuadraticCostMeetsBudget::<3>::allowance_per_step(), 3); // 1 + 2/1
    assert_eq!(QuadraticCostMeetsBudget::<8>::allowance_per_step(), 4); // 2 + 4/2
    assert_eq!(QuadraticCostMeetsBudget::<15>::allowance_per_step(), 5); // 3 + 6/3
    assert_eq!(QuadraticCostMeetsBudget::<24>::allowance_per_step(), 6); // 4 + 8/4
    assert_eq!(QuadraticCostMeetsBudget::<35>::allowance_per_step(), 7); // 5 + 10/5
    // and the const witnesses above really were built — a budget of eight and a budget of three are the cases the
    // old bracket panicked on, and a panicking `const` item does not compile
    let _ = (TRADE, TIGHT, ONE_STEP);
}

#[test]
fn a_compression_stops_at_its_floor() {
    assert_eq!(CompressionFloor::<40_000, 20>::after(0), 40_000);
    let steps = CompressionFloor::<40_000, 20>::steps_to_the_floor();
    assert_eq!(CompressionFloor::<40_000, 20>::after(steps), 20);
    // and no number of further steps goes below it, which is the joke's arithmetic
    for more in [1usize, 10, 100, 4_000] {
        assert_eq!(
            CompressionFloor::<40_000, 20>::after(steps + more),
            20,
            "after {} more steps",
            steps + more
        );
    }
    // the original figure: 17.4 million down to 76 thousand is a factor of about 229, not a lifetime
    assert!(CompressionFloor::<17_374_215, 76_000>::steps_to_the_floor() <= 8);
}
