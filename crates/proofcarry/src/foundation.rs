//! The bottom of the stack, named.
//!
//! Every citation in the Dirichlet argument decomposes. "The log of the Euler product is a
//! sum over primes" is not one fact, it is the definition of `log` plus the fact that
//! multiplication is continuous plus the fact that a limit of finite products is the product
//! of the limits. Unfold those and the citation becomes arithmetic — which this crate checks
//! — and something else, which it does not.
//!
//! # What is left at the bottom
//!
//! Two principles, and they are the turtle:
//!
//! ```text
//!   a bounded monotone sequence of reals has a limit        completeness
//!   log is the integral of 1/t, so it is continuous         the logarithm's definition
//! ```
//!
//! Neither is a theorem about integers, and no amount of unfolding turns either into one.
//! So the argument does not reach zero assumptions; it reaches **two**, and it reaches them
//! honestly. What it does reach is zero appeals to *named theorems*: Euler, Dirichlet,
//! Madhava and Leibniz no longer appear as steps, because each of their results has been
//! broken into the arithmetic it was hiding and the principle it was standing on.
//!
//! # The difference that matters
//!
//! A citation is an appeal to authority: *Euler proved something like this, trust it*.
//! A principle is a statement about the objects being discussed: *the reals are complete*.
//! The first hides where the content is; the second puts it in the open, where a reader can
//! disagree with it. That is the whole gain from unfolding, and it is worth stating plainly
//! rather than claiming the stack has no bottom.

/// The two things the argument cannot get below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Principle {
    /// A bounded monotone sequence of reals converges, and a Cauchy sequence does too.
    Completeness,
    /// `log` is the integral of `1/t`: continuous, monotone, unbounded at both ends.
    LogIsAnIntegral,
}

impl Principle {
    /// The name, for printing.
    pub const fn name(self) -> &'static str {
        match self {
            Principle::Completeness => "the reals are complete",
            Principle::LogIsAnIntegral => "log is the integral of 1/t",
        }
    }

    /// What it says, in one line.
    pub const fn says(self) -> &'static str {
        match self {
            Principle::Completeness => {
                "a bounded monotone sequence of reals has a least upper bound, and a Cauchy sequence converges"
            }
            Principle::LogIsAnIntegral => {
                "log x is the integral of 1/t from one to x, hence continuous, increasing, and unbounded"
            }
        }
    }
}

/// Both principles, in the order the argument uses them.
pub const PRINCIPLES: [Principle; 2] = [Principle::Completeness, Principle::LogIsAnIntegral];

/// The claim that these two are **all** that is left.
///
/// A gate rather than a remark: you state how many principles the argument needs, and the
/// table is walked. Fewer than two is refused, because both are used; more than two is
/// refused, because the point of unfolding the citations was to stop at the bottom rather
/// than to stop at a convenient ledge.
///
/// ```
/// use proofcarry::foundation::{NeedsExactly, PRINCIPLES};
///
/// let _ = NeedsExactly::<2>::witness();
/// assert_eq!(PRINCIPLES.len(), 2);
/// ```
///
/// ```compile_fail
/// use proofcarry::foundation::NeedsExactly;
/// // there are two principles, not one: completeness does not define the logarithm
/// const ONE: NeedsExactly<1> = NeedsExactly::<1>::witness();
/// ```
pub struct NeedsExactly<const COUNT: usize>;

impl<const COUNT: usize> NeedsExactly<COUNT> {
    /// Hand over the count, or refuse.
    pub const fn witness() -> Self {
        assert!(
            COUNT == PRINCIPLES.len(),
            "the argument does not rest on that many principles"
        );
        let mut i = 0;
        while i < PRINCIPLES.len() {
            assert!(!PRINCIPLES[i].name().is_empty(), "a principle with no name");
            assert!(
                !PRINCIPLES[i].says().is_empty(),
                "a principle with no statement"
            );
            i += 1;
        }
        Self
    }
}

impl<const COUNT: usize> Copy for NeedsExactly<COUNT> {}
impl<const COUNT: usize> Clone for NeedsExactly<COUNT> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const COUNT: usize> crate::claims::sealed::Sealed for NeedsExactly<COUNT> {}
impl<const COUNT: usize> crate::claims::Claim for NeedsExactly<COUNT> {}

/// The two principles, as text.
#[cfg(feature = "std")]
pub fn report() -> String {
    let mut out = String::new();
    for principle in PRINCIPLES {
        out.push_str(&format!("{}\\n  {}\\n", principle.name(), principle.says()));
    }
    out
}
