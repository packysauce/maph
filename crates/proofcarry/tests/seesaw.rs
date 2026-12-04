//! The seesaw as a quantifier order: one constant for every lift, not one per lift.

use proofcarry::seesaw::{
    TheConstantCancels, TheOrderOfQuantifiersIsTheTheorem, TheSeesawIsAConstantRatio,
    has_a_constant_at, has_a_single_constant,
};

const SEESAW: TheSeesawIsAConstantRatio = TheSeesawIsAConstantRatio::witness();
const QUANTIFIERS: TheOrderOfQuantifiersIsTheTheorem = TheOrderOfQuantifiersIsTheTheorem::witness();
const CANCELS: TheConstantCancels = TheConstantCancels::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (SEESAW, QUANTIFIERS, CANCELS);
}

#[test]
fn a_proportional_chain_produces_its_constant() {
    let c = has_a_single_constant([6, 12, 18], [2, 4, 6]).expect("three times");
    assert_eq!((c.numerator(), c.denominator()), (3, 1));
    // and the same constant at every lift, which is what "fixed" means
    for step in 0..3usize {
        let here = has_a_constant_at([6, 12, 18], [2, 4, 6], step).expect("a step");
        assert_eq!((here.numerator(), here.denominator()), (3, 1));
    }
}

#[test]
fn the_weak_form_holds_where_the_strong_form_fails() {
    // proportional at two steps and not at the third
    let indefinite = [2, 4, 6];
    let definite = [1, 2, 4];
    // for every m there is a c ...
    for step in 0..3usize {
        assert!(has_a_constant_at(indefinite, definite, step).is_some());
    }
    // ... but there is no c for every m
    assert!(has_a_single_constant(indefinite, definite).is_none());
}

#[test]
fn a_vanishing_definite_side_is_refused_rather_than_divided_by() {
    assert!(has_a_single_constant([1, 2], [1, 0]).is_none());
    assert!(has_a_single_constant([1, 2], [0, 1]).is_none());
    assert!(has_a_constant_at([1, 2], [1, 0], 1).is_none());
}

#[test]
fn the_constant_cancels_and_does_not_drift() {
    use proofcarry::bound::{Bound, Unknown};
    use proofcarry::lemniscate::Frac;
    let omega = Unknown::named("omega");
    // both sides are period multiples, and the ratio is a plain three at every lift
    let mut ratios = Vec::new();
    for step in 1..=6i128 {
        let definite = Bound::times(Frac::new(step, 1), omega);
        let indefinite = Bound::times(Frac::new(3 * step, 1), omega);
        ratios.push(
            indefinite
                .ratio_cancelling(&definite)
                .map(|r| (r.numerator(), r.denominator())),
        );
    }
    assert!(
        ratios.iter().all(|ratio| *ratio == Some((3, 1))),
        "the ratio drifted"
    );
}
