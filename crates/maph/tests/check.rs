//! The generated `Check` impls for the two `#[maph] fn ... -> bool` verdicts.
//!
//! The macro already had the argument types, the sound function, and the damaged siblings. These
//! tests pin the one thing it now adds: a proposal goes in, a receipt or a named refusal comes out,
//! and the receipt keeps the arguments.

use maph::check::{Check, Proposal};
use maph::mathfn::{DivisibilityIsReflexive, RatioPlusOne};

#[test]
fn a_one_argument_verdict_is_a_check() {
    let receipt = DivisibilityIsReflexive::SOUND
        .check(Proposal::new(7))
        .expect("seven divides itself");
    assert_eq!(receipt.value(), &7);
    assert_eq!(receipt.certificate(), &());
}

#[test]
fn a_two_argument_verdict_keeps_its_arguments() {
    let receipt = RatioPlusOne::SOUND
        .check(Proposal::new((3, 4)))
        .expect("3/4 + 1 = 7/4");
    assert_eq!(receipt.value(), &(3, 4));
    assert_eq!(receipt.certificate(), &());
}
