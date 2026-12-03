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
