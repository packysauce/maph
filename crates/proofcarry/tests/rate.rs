//! Additive and multiplicative rate bounds, and which one wins.

use proofcarry::rate::{
    AdditiveRate, CompressionFloor, MultiplicativeRate, QuadraticCostMeetsBudget,
    ShrinkingBeatsAdding,
};

const HALVING_WINS: ShrinkingBeatsAdding<1> = ShrinkingBeatsAdding::<1>::witness();
const TRADE: QuadraticCostMeetsBudget<100> = QuadraticCostMeetsBudget::<100>::witness();
const FLOOR: CompressionFloor<40_000, 20> = CompressionFloor::<40_000, 20>::witness();

#[test]
fn an_additive_rate_costs_a_step_per_unit() {
    assert_eq!(AdditiveRate::<1>::after(1000), 1000);
    assert_eq!(AdditiveRate::<3>::after(4), 12);
    assert_eq!(AdditiveRate::<1>::steps_to(1000), 1000);
    assert_eq!(AdditiveRate::<10>::steps_to(25), 3);
    assert!(AdditiveRate::<1>::says().contains("proportional to the distance"));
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
    assert!(ShrinkingBeatsAdding::<1>::says().contains("logarithmic"));
}

#[test]
fn a_quadratic_cost_against_a_linear_budget_leaves_a_square_root() {
    assert!(QuadraticCostMeetsBudget::<100>::says().contains("square root"));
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

    // the allowance tracks the square root across a range of budgets
    for budget in [4usize, 9, 16, 25, 10_000, 65_536] {
        let steps = match budget {
            4 => QuadraticCostMeetsBudget::<4>::steps(),
            9 => QuadraticCostMeetsBudget::<9>::steps(),
            16 => QuadraticCostMeetsBudget::<16>::steps(),
            25 => QuadraticCostMeetsBudget::<25>::steps(),
            10_000 => QuadraticCostMeetsBudget::<10_000>::steps(),
            _ => QuadraticCostMeetsBudget::<65_536>::steps(),
        };
        assert!(steps * steps <= budget);
    }
}

#[test]
fn a_compression_stops_at_its_floor() {
    assert!(CompressionFloor::<40_000, 20>::says().contains("floor"));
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
    assert_eq!(
        CompressionFloor::<17_374_215, 76_000>::steps_to_the_floor() <= 8,
        true
    );
}
