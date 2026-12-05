//! The zeta function, as a **shape** rather than a computation.
//!
//! Nothing here evaluates `zeta`. It cannot: the function has no finite expression, and every attempt to build one is
//! an approximation with a domain attached. What this module records is the thing every claim in the crate is *about*:
//! what `zeta` takes, what it gives back, and the rules that define it -- each rule naming the claim that checks it,
//! or saying plainly that it is still prose.
//!
//! # The body is `todo!()`, on purpose
//!
//! The claim is not "this computes". A body that returned a number would be asserting an evaluation that does not
//! exist, and `todo!()` is the one body that cannot be mistaken for one. The definition lives in [`Zeta::RULES`] -- a
//! `todo!()` body beside a table of rules describes the Riemann zeta function more honestly than a truncated series
//! would, because a truncated series is a different function.
//!
//! # Nothing is written twice
//!
//! `#[function]` reads the name, the arity, the argument types and the return type out of the `syn` tree and generates
//! [`Zeta`] from them, so the node and the `fn` cannot disagree. Only the two renderings and the rules are written by
//! hand, because a parse tree does not hold LaTeX.
//!
//! The shape contract is the signature, and the macro refuses the three shapes that would claim more than they hold.
//! A function with no generic parameter is a constant wearing a signature:
//!
//! ```compile_fail
//! use proofcarry::zeta::function;
//!
//! #[function]
//! pub const fn nothing() -> u8 {
//!     0
//! }
//! ```
//!
//! A non-`const` fn cannot be asked anything at compile time, so it is a table of values rather than a definition:
//!
//! ```compile_fail
//! use proofcarry::complex::Complex;
//! use proofcarry::zeta::function;
//!
//! #[function]
//! pub fn unrun<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
//!     s: Complex<RN, RD, IN, ID>,
//! ) -> Complex<RN, RD, IN, ID> {
//!     s
//! }
//! ```
//!
//! And a return type that mentions no parameter leaves the arguments as decoration:
//!
//! ```compile_fail
//! use proofcarry::complex::Complex;
//! use proofcarry::zeta::function;
//!
//! #[function]
//! pub const fn forgetful<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
//!     s: Complex<RN, RD, IN, ID>,
//! ) -> u8 {
//!     let _ = s;
//!     0
//! }
//! ```
//!
//! # What is not claimed
//!
//! The rules are the textbook definitions and theorems, and this crate checks the arithmetic underneath three of them.
//! A rule whose claim is empty is prose: assumed, cited where it can be, and counted by `carry rules` so the
//! assumption stays visible.

pub use proofcarry_macros::function;

use crate::complex::Complex;
use crate::lemniscate::Frac;
use proofcarry_macros::math;

/// One value of `zeta`, at a point of the plane.
///
/// A marker, not a number: the type *is* the application `zeta(s)`, and the rules that apply to it are
/// [`Zeta::RULES`]. Nothing here can be added or multiplied, because a zeta value is not known -- which is why the
/// node is a type.
pub struct At<const RN: usize, const RD: usize, const IN: usize, const ID: usize>;

impl<const RN: usize, const RD: usize, const IN: usize, const ID: usize> At<RN, RD, IN, ID> {
    /// The point this value is at.
    pub const fn at() -> Complex<RN, RD, IN, ID> {
        Complex::new()
    }

    /// Is the Dirichlet series the definition in force here: `Re s > 1`?
    ///
    /// The one thing about `zeta` the crate decides exactly, and it is a comparison of whole numbers: the real part
    /// is `RN/RD`, so it exceeds one exactly when `RN > RD`. Outside that half-plane the series diverges and the
    /// functional equation is the definition instead -- the same function, a different sentence.
    pub const fn series_converges() -> bool {
        RN > RD
    }
}

/// The Riemann zeta function, recorded as its shape.
///
/// The `fn` is the definition's *signature*; [`Zeta`] is the generated type that holds it. The body is `todo!()`
/// because there is no finite expression to return.
#[function(
    subject = crate::subject::NumberTheory,
    tex = r"\zeta(s)",
    typst = "zeta(s)",
    definition = r"\zeta(s) = \sum_{n=1}^{\infty} n^{-s} \quad (\Re s > 1)",
    definition_typst = "zeta(s) = sum_(n=1)^infinity n^(-s) quad (Re s > 1)",
    needs = "TheSquaresStayUnderTwo;TheProductCollectsEachNumberOnce",
    rule(
        "zeta(s) is the sum of n^-s over the whole numbers, for Re s > 1",
        "Dirichlet (1837); the series is dominated by the squares there",
        "TheSquaresStayUnderTwo"
    ),
    rule(
        "zeta(s) is the product over primes of (1 - p^-s)^-1, for Re s > 1",
        "Euler (1737): a whole number has exactly one vector of prime exponents",
        "TheProductCollectsEachNumberOnce"
    ),
    rule(
        "each local factor telescopes, so the product over p <= P is a finite sum",
        "the geometric sum, taken term by term with no limit",
        "TheLocalFactorTelescopes"
    ),
    rule(
        "zeta has a simple pole at one, with residue one",
        "at s = 1 the series is the harmonic series, which grows without bound",
        ""
    ),
    rule(
        "zeta is symmetric under s -> 1 - s, the functional equation",
        "Riemann (1859); the completed function is invariant under the reflection",
        "TheHalfTurnIsAReflection"
    )
)]
pub const fn zeta<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
    s: Complex<RN, RD, IN, ID>,
) -> At<RN, RD, IN, ID> {
    let _ = s;
    todo!()
}

/// The partial sums of `1/n^2` stay under `2 - 1/N`, and the same bound fails at `1/n`.
///
/// The sweep stops at twelve because the accumulated denominator is a product of squares and `i128` runs out around
/// twenty. Twelve is a **window**, not a proof of convergence -- what it establishes is the exact inequality on every
/// `N` in the window, which is the arithmetic the domination argument leans on, and no more than that.
///
/// This is the arithmetic underneath the *first* rule: a series dominated by the squares converges, and one dominated
/// by the reciprocals does not. The crate cannot check convergence -- there is no limit here -- but it can check the
/// exact inequality that does the dominating, and the control at `1/n` is what makes the check about the exponent
/// rather than about arithmetic in general.
///
/// ```
/// use proofcarry::zeta::TheSquaresStayUnderTwo;
///
/// let _ = TheSquaresStayUnderTwo::witness();
/// ```
#[math(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheSquaresStayUnderTwo;

impl TheSquaresStayUnderTwo {
    /// The bound at `n`: `2 - 1/n`, exactly.
    const fn bound(n: i128) -> Frac {
        Frac::new(2 * n - 1, n)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut sum = Frac::zero();
        let mut n = 1i128;
        while n <= 12 {
            sum = sum.add(&Frac::new(1, n * n));
            assert!(
                sum.sub(&Self::bound(n)).numerator() <= 0,
                "the squares exceeded 2 - 1/n, so the domination argument is not established here"
            );
            n += 1;
        }
        // the control: the same bound fails at 1/n by n = 3, so the inequality above is about the exponent
        let harmonic = Frac::one().add(&Frac::new(1, 2)).add(&Frac::new(1, 3));
        assert!(
            harmonic.sub(&Self::bound(3)).numerator() > 0,
            "the harmonic sum did not break the bound, so this check would pass for any series"
        );
        Self
    }
}

/// Every function rule that names a claim names one that is registered.
///
/// The rules themselves are mathematics; *which claim checks each one* is a fact about this crate, and a typo there
/// would leave a rule looking checked while nothing checked it.
///
/// ```
/// use proofcarry::zeta::TheRulesNameClaims;
///
/// let _ = TheRulesNameClaims::witness();
/// ```
#[cfg(feature = "registry")]
#[math(subject = crate::subject::NumberTheory, needs = "TheSquaresStayUnderTwo")]
pub struct TheRulesNameClaims;

#[cfg(feature = "registry")]
impl TheRulesNameClaims {
    /// Every rule either names a registered claim or says it is prose, or refuse.
    pub fn witness() -> Self {
        use crate::registry::{ClaimSpec, inventory};
        let names: Vec<&str> = inventory::iter::<ClaimSpec>()
            .map(|claim: &ClaimSpec| claim.name)
            .collect();
        for rule in Zeta::RULES {
            if !rule.claim.is_empty() && !names.contains(&rule.claim) {
                panic!(
                    "the rule `{}` names claim `{}`, which is not registered",
                    rule.says, rule.claim
                );
            }
        }
        Self
    }
}
