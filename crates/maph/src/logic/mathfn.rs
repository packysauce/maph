//! A claim written as a **function**, which is the form `#[maph]` absorbs from the retired `fuzzable`.
//!
//! The function is the statement written as values, and each `fault` is a sibling that should be caught where the
//! statement holds. Two experiments run over one set of cases and they are not the same experiment: the statement
//! must *hold* everywhere (completeness) and every sibling must *fail* somewhere (soundness). A sibling nothing can
//! kill is the interesting result -- it means the statement does not separate two different things.
//!
//! ```
//! use maph::mathfn::DivisibilityIsReflexive;
//!
//! // the statement, as a value
//! let sound = DivisibilityIsReflexive::SOUND;
//! assert_eq!(sound.variant(), 0);
//! // and the damaged siblings it is supposed to separate from
//! assert!(DivisibilityIsReflexive::VARIANTS.len() > 1);
//! ```

use maph_macros::maph;

/// Every whole number divides itself.
///
/// The fault is the plausible slip: forgetting the zero case, where `0` divides `0` only because the definition
/// says so and the division does not exist.
#[maph(subject = crate::subject::Numbers, fault("only for positives", only_for_positives))]
pub fn divisibility_is_reflexive(value: usize) -> bool {
    value % value.max(1) == 0
}

/// The same statement, damaged: it refuses zero.
const fn only_for_positives(value: usize) -> bool {
    value > 1 && value % value == 0
}

/// A ratio plus one is the ratio with its own denominator added to the top.
///
/// This one is **real**: it computes with `lemniscate::Frac`, so a case is two arguments and the statement is an
/// identity the crate actually relies on. The fault is the plausible slip — adding the numerator only, which is what
/// `a/b + 1 = (a+1)/b` looks like until you check it against `b = 1`.
///
/// ```
/// use maph::mathfn::RatioPlusOne;
///
/// // the statement as a value, and the damaged sibling
/// assert_eq!(RatioPlusOne::VARIANTS.len(), 2);
/// let (_, sound) = RatioPlusOne::VARIANTS[0];
/// assert!(sound(3, 4));
/// // and the fault is caught wherever the denominator is not one
/// let (_, fault) = RatioPlusOne::VARIANTS[1];
/// assert!(!fault(3, 4));
/// ```
#[maph(subject = crate::subject::Numbers, fault("add one to the top", one_to_the_top))]
pub fn ratio_plus_one(top: usize, bottom: usize) -> bool {
    use crate::lemniscate::Frac;
    let bottom = (bottom % 20 + 1) as i128;
    let top = (top % 20) as i128;
    let value = Frac::new(top, bottom);
    let one = Frac::new(1, 1);
    // a/b + 1 = (a + b)/b, which reduces
    value.add(&one) == Frac::new(top + bottom, bottom)
}

/// The statement, damaged: it adds one to the numerator and leaves the denominator alone.
fn one_to_the_top(top: usize, bottom: usize) -> bool {
    use crate::lemniscate::Frac;
    let bottom = (bottom % 20 + 1) as i128;
    let top = (top % 20) as i128;
    let value = Frac::new(top, bottom);
    let one = Frac::new(1, 1);
    value.add(&one) == Frac::new(top + 1, bottom)
}
