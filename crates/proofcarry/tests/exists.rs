//! A witness has to be handed over, and it has to have a number.

use proofcarry::claims::{Claim, Exists, SameNumber, True};

#[test]
fn an_existence_names_its_witness() {
    // There is a number, and it is seven.
    let there_is = Exists::<7, SameNumber<7, 7>>::witness(SameNumber::refl());
    assert_eq!(there_is.witness_value(), 7);
    let _: Exists<7, SameNumber<7, 7>> = there_is;
}

#[test]
fn an_existence_needs_a_proof_to_be_handed_over() {
    // `SameNumber<7, 8>` has no makers, so there is no argument to pass and
    // the existence cannot be built. The `compile_fail` doctest in `claims`
    // is the same statement to the compiler.
    let real = Exists::<0, True>::witness(True);
    assert_eq!(real.witness_value(), 0);
    let _: True = real.proof();
}

#[test]
fn an_existence_is_a_claim() {
    fn needs_a_claim<C: Claim>() {}
    needs_a_claim::<Exists<3, True>>();
    needs_a_claim::<Exists<9, SameNumber<9, 9>>>();
}

#[test]
fn witnessed_does_not_tie_its_witness_to_its_property() {
    use proofcarry::claims::{True, Witnessed};

    // 🧨 This is the hole in `Witnessed`, written down so it cannot be discovered by
    // whoever trusted it: the number is a value, the property is a type, and `True` does
    // not know which number it is supposed to be about. The type checks anyway.
    let vacuous = Witnessed::<True>::found(999_999, True);
    assert_eq!(vacuous.witness(), 999_999, "any number at all");

    // `Exists` is the version without the hole: the witness is in the type, so a
    // property can depend on it and the compiler can disagree.
    let sound = proofcarry::claims::Exists::<7, True>::witness(True);
    assert_eq!(sound.witness_value(), 7, "the number comes from the type");
}
