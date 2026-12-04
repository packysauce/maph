//! Additive and multiplicative rate bounds, and which one wins.

use proofcarry::rate::{AdditiveRate, MultiplicativeRate, ShrinkingBeatsAdding};

const HALVING_WINS: ShrinkingBeatsAdding<1> = ShrinkingBeatsAdding::<1>::witness();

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
    let _ = HALVING_WINS;
    // from a thousand, with additive constant one, eight steps is enough
    assert_eq!(ShrinkingBeatsAdding::<1>::first_winning_step(), 8);
    assert!(ShrinkingBeatsAdding::<1>::wins_there());
    // a bigger additive constant needs a couple more steps, never a thousand more
    let steps = ShrinkingBeatsAdding::<100>::first_winning_step();
    assert!(steps > 0 && steps < 64, "took {steps} steps");
    assert!(ShrinkingBeatsAdding::<100>::wins_there());
    assert!(ShrinkingBeatsAdding::<1>::says().contains("logarithmic"));
}
