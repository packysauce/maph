//! A proposal, the check that judges it, and the receipt it produces.
//!
//! This is the small algebra the existing witness shapes share:
//!
//! | shape | proposal | certificate |
//! |---|---|---|
//! | `X::witness()` | `()` | `X` |
//! | `proof::check` | a `Step` tree + givens | [`crate::proof::Checked`] |
//! | `search::Verdict::Found` | the found object | whatever re-checks it |
//! | `#[maph] fn ... -> bool` | the arguments | `()` |
//!
//! The point is not a new spec language. It is the one property every one of them already has: a
//! runtime solver may build a [`Proposal`], and only [`Check::check`] may build a [`Receipt`]. The
//! receipt is the type-level answer to "the search that found it is evidence for nothing".
//!
//! ```
//! use maph::check::{Check, Proposal, Receipt, Refusal};
//!
//! struct Positive;
//!
//! impl Check<i64> for Positive {
//!     type Certificate = ();
//!
//!     fn check(&self, proposal: Proposal<i64>) -> Result<Receipt<i64, ()>, Refusal> {
//!         let value = proposal.into_inner();
//!         if value > 0 {
//!             Ok(Receipt::new(value, ()))
//!         } else {
//!             Err(Refusal::new("Positive", "the value is not positive"))
//!         }
//!     }
//! }
//!
//! assert!(Positive.check(Proposal::new(3)).is_ok());
//! assert!(Positive.check(Proposal::new(-3)).is_err());
//! ```

/// An untrusted candidate: what a solver hands over before anything has checked it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Proposal<T>(T);

impl<T> Proposal<T> {
    /// Wrap a candidate.
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    /// The candidate, moved out.
    pub fn into_inner(self) -> T {
        self.0
    }

    /// The candidate, by reference.
    pub const fn value(&self) -> &T {
        &self.0
    }
}

/// A checked candidate: the value, plus the certificate that checked it.
///
/// The fields are private. [`Check::check`] is the only constructor, so a value of this type is a
/// claim that something re-ran the check rather than a solver saying it did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt<T, C> {
    value: T,
    certificate: C,
}

impl<T, C> Receipt<T, C> {
    /// The one constructor, for the checker's own return.
    pub const fn new(value: T, certificate: C) -> Self {
        Self { value, certificate }
    }

    /// What was checked.
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// The evidence that it was checked.
    pub const fn certificate(&self) -> &C {
        &self.certificate
    }

    /// The value and the certificate, moved out.
    pub fn into_parts(self) -> (T, C) {
        (self.value, self.certificate)
    }
}

/// A check that turns a [`Proposal`] into a [`Receipt`], or refuses with a named reason.
///
/// The trait is deliberately one method. A checker that needs configuration carries it on `self`; a
/// checker that needs none is a unit value. The macro generates an implementation for every
/// `#[maph] fn ... -> bool` that is not `plain`.
pub trait Check<T> {
    /// What the check produces as evidence, beyond the value itself.
    ///
    /// `()` is honest for a predicate: the bool is the whole evidence. A checker that has a
    /// computation to hand over -- a bracket, a checked derivation, a Sturm count -- names that type.
    type Certificate;

    /// Judge the proposal.
    fn check(&self, proposal: Proposal<T>) -> Result<Receipt<T, Self::Certificate>, Refusal>;
}

/// A named refusal: what was asked, and why it did not hold.
///
/// The strings are `&'static str` so a generated check can refuse in a `core`-only build. A task
/// that needs a computed reason can put the number in its own type and keep this as the category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    what: &'static str,
    why: &'static str,
}

impl Refusal {
    /// A refusal of `what`, for `why`.
    pub const fn new(what: &'static str, why: &'static str) -> Self {
        Self { what, why }
    }

    /// What was asked.
    pub const fn what(&self) -> &'static str {
        self.what
    }

    /// Why it refused.
    pub const fn why(&self) -> &'static str {
        self.why
    }
}

impl core::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.what, self.why)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Positive;

    impl Check<i64> for Positive {
        type Certificate = ();

        fn check(&self, proposal: Proposal<i64>) -> Result<Receipt<i64, ()>, Refusal> {
            let value = proposal.into_inner();
            if value > 0 {
                Ok(Receipt::new(value, ()))
            } else {
                Err(Refusal::new("Positive", "not positive"))
            }
        }
    }

    #[test]
    fn a_receipt_keeps_the_value_and_the_evidence() {
        let receipt = Positive.check(Proposal::new(3)).expect("three is positive");
        assert_eq!(receipt.value(), &3);
        assert_eq!(receipt.certificate(), &());
        assert_eq!(receipt.into_parts(), (3, ()));
    }

    #[test]
    fn a_refusal_names_the_check_and_the_reason() {
        let refusal = Positive
            .check(Proposal::new(-3))
            .expect_err("minus three is not positive");
        assert_eq!(refusal.what(), "Positive");
        assert_eq!(refusal.why(), "not positive");
        assert_eq!(refusal.to_string(), "Positive: not positive");
    }
}
