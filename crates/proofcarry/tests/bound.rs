//! One cancellation law behind three apparent impossibilities.

use proofcarry::bound::{
    Bound, TheUnknownCancels, ThreeImpossibilitiesOneLaw, UniformityIsAbsence, Unknown,
};
use proofcarry::lemniscate::Frac;

const CANCELS: TheUnknownCancels = TheUnknownCancels::witness();
const UNIFORM: UniformityIsAbsence = UniformityIsAbsence::witness();
const ONE_LAW: ThreeImpossibilitiesOneLaw = ThreeImpossibilitiesOneLaw::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (CANCELS, UNIFORM, ONE_LAW);
}

#[test]
fn the_main_term_cancels_without_being_evaluated() {
    let h = Unknown::named("h");
    let upper = Bound::times(Frac::new(9, 2), h);
    let lower = Bound::times(Frac::new(3, 2), h);
    let ratio = upper.ratio_cancelling(&lower).expect("the same unknown");
    // (9/2) / (3/2) = 3
    assert_eq!((ratio.numerator(), ratio.denominator()), (3, 1));
    // and the answer has no h in it, which is the whole point
    assert!(upper.has_symbol() && lower.has_symbol());
}

#[test]
fn two_different_unknowns_refuse_to_cancel() {
    let h = Bound::times(Frac::one(), Unknown::named("h"));
    let q = Bound::times(Frac::one(), Unknown::named("q"));
    assert!(h.ratio_cancelling(&q).is_none());
    assert!(h.ratio_cancelling(&h).is_some());
}

#[test]
fn uniformity_is_the_absence_of_the_conductor() {
    let q = Unknown::named("q");
    // dependent and uniform bounds differ by exactly one symbol
    assert!(Bound::times(Frac::new(3, 1), q).has_symbol());
    assert!(!Bound::plain(Frac::new(3, 1)).has_symbol());
    // and a ratio of two q-dependent bounds is uniform
    let top = Bound::times(Frac::new(7, 3), q);
    let bottom = Bound::times(Frac::new(1, 3), q);
    let ratio = top
        .ratio_cancelling(&bottom)
        .expect("the conductor cancels");
    assert_eq!((ratio.numerator(), ratio.denominator()), (7, 1));
}

#[test]
fn the_three_symbols_are_the_same_call() {
    for name in ["omega", "h", "q"] {
        let symbol = Unknown::named(name);
        let top = Bound::times(Frac::new(11, 4), symbol);
        let bottom = Bound::times(Frac::new(11, 8), symbol);
        let ratio = top.ratio_cancelling(&bottom).expect("the symbol cancels");
        assert_eq!((ratio.numerator(), ratio.denominator()), (2, 1), "{name}");
    }
}

#[test]
fn the_beano_layer_and_the_signed_layer_canonicalise_the_same_way() {
    use proofcarry::binary::{Minus, Zero, count, number};
    use proofcarry::lemniscate::Frac;
    use proofcarry::limit::as_directed;
    use proofcarry::signed::multiply;

    // the beano layer: 2 - 2 is the canonical Zero, not a doubled zero
    type TwoMinusTwo = <number!(2) as Minus<number!(2)>>::Output;
    let zero: TwoMinusTwo = Zero;
    let _ = zero;
    assert_eq!(count::<TwoMinusTwo>(), 0);

    // this layer: a zero that wanted a sign has none, and neither reading can see one
    let (negative, magnitude, denominator) = as_directed(Frac::new(0, -7));
    assert!(!negative && magnitude == 0 && denominator == 1);

    // and the double negation folds in both, by different machinery
    let folded = Frac::new(-6, -8);
    assert_eq!((folded.numerator(), folded.denominator()), (3, 4));
    let (negative, magnitude, denominator) = multiply((true, 3, 1), (true, 1, 4));
    assert!(!negative && magnitude == 3 && denominator == 4);
}
