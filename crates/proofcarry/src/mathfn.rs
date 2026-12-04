//! A claim written as a **function**, which is the form `#[math]` absorbs from the retired `fuzzable`.
//!
//! The function is the statement written as values, and each `fault` is a sibling that should be caught where the
//! statement holds. Two experiments run over one set of cases and they are not the same experiment: the statement
//! must *hold* everywhere (completeness) and every sibling must *fail* somewhere (soundness). A sibling nothing can
//! kill is the interesting result -- it means the statement does not separate two different things.
//!
//! ```
//! use proofcarry::mathfn::DivisibilityIsReflexive;
//!
//! // the statement, as a value
//! let sound = DivisibilityIsReflexive::SOUND;
//! assert_eq!(sound.variant(), 0);
//! // and the damaged siblings it is supposed to separate from
//! assert!(DivisibilityIsReflexive::VARIANTS.len() > 1);
//! ```

use proofcarry_macros::math;

/// Every whole number divides itself.
///
/// The fault is the plausible slip: forgetting the zero case, where `0` divides `0` only because the definition
/// says so and the division does not exist.
#[math(fault("only for positives", only_for_positives))]
pub fn divisibility_is_reflexive(value: usize) -> bool {
    value % value.max(1) == 0
}

/// The same statement, damaged: it refuses zero.
fn only_for_positives(value: usize) -> bool {
    value > 1 && value % value == 0
}
