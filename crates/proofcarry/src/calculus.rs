//! The rules of calculus, on the term representation, exactly -- and the one place it is not a
//! function.
//!
//! # The power rule is a `Pred`, not a bit shift
//!
//! Differentiating `c x^e` gives `c e x^(e-1)`: the exponent loses **one**, which in a Peano tower is
//! `Pred` -- one constructor peeled -- and not a shift of bits. The bit shift would divide the
//! exponent by two, which is what `Twice` does to a *number*, not what differentiation does to a
//! power. The coefficient part is a multiply, and that is where the rule stops being structural.
//!
//! # The product and chain rules are exactly checkable
//!
//! For polynomials there is no error term anywhere: `(fg)' = f'g + fg'` and `(f o g)' = (f' o g) g'`
//! are identities at every integer, so they can be checked by evaluation rather than argued. Both are,
//! by [`TheProductRule`] and [`TheChainRule`].
//!
//! # Integration is a relation, not a function
//!
//! An antiderivative exists only when every coefficient divides by `exponent + 1`, and even then it is
//! not unique: adding any constant to it gives another. So the honest type is `Option`, and
//! [`IntegrationLosesTheConstant`] states the loss as a fact -- two different polynomials with the
//! identical derivative.
//!
//! ```
//! use proofcarry::calculus::antiderivative;
//! use proofcarry::monomial::Monomial;
//!
//! // d/dx (2x^3) = 6x^2, so the antiderivative of 6x^2 is 2x^3 plus a constant
//! let terms = [Monomial { coefficient: 6, exponent: 2 }];
//! let up = antiderivative(&terms).unwrap();
//! assert_eq!(up[0].coefficient, 2);
//! assert_eq!(up[0].exponent, 3);
//! // and a coefficient the exponent cannot divide is a refusal
//! let stubborn = [Monomial { coefficient: 7, exponent: 2 }];
//! assert!(antiderivative(&stubborn).is_none());
//! ```

use crate::monomial::{Monomial, derivative, evaluate};

/// The zero term, for buffers.
const ZERO_TERM: Monomial = Monomial {
    coefficient: 0,
    exponent: 0,
};

/// Fold one term into a compact term list: add it to an equal exponent, or append it.
pub const fn with_term(buffer: [Monomial; 64], term: Monomial) -> [Monomial; 64] {
    let mut out = buffer;
    if term.coefficient == 0 {
        return out;
    }
    let mut index = 0usize;
    while index < 64 {
        if out[index].coefficient != 0 && out[index].exponent == term.exponent {
            out[index].coefficient += term.coefficient;
            return out;
        }
        index += 1;
    }
    let mut free = 0usize;
    while free < 64 {
        if out[free].coefficient == 0 {
            out[free] = term;
            return out;
        }
        free += 1;
    }
    out
}

/// The sum of two term lists, compact.
pub const fn sum(first: &[Monomial], second: &[Monomial]) -> [Monomial; 64] {
    let mut out = [ZERO_TERM; 64];
    let mut index = 0usize;
    while index < first.len() {
        out = with_term(out, first[index]);
        index += 1;
    }
    let mut other = 0usize;
    while other < second.len() {
        out = with_term(out, second[other]);
        other += 1;
    }
    out
}

/// The product of two term lists, multiplying out.
pub const fn product(first: &[Monomial], second: &[Monomial]) -> [Monomial; 64] {
    let mut out = [ZERO_TERM; 64];
    let mut left = 0usize;
    while left < first.len() {
        let a = first[left];
        let mut right = 0usize;
        while right < second.len() {
            let b = second[right];
            out = with_term(
                out,
                Monomial {
                    coefficient: a.coefficient * b.coefficient,
                    exponent: a.exponent + b.exponent,
                },
            );
            right += 1;
        }
        left += 1;
    }
    out
}

/// `outer(inner(x))`: the composition, by substituting and multiplying out.
pub const fn compose(outer: &[Monomial], inner: &[Monomial]) -> [Monomial; 64] {
    let mut out = [ZERO_TERM; 64];
    let mut index = 0usize;
    while index < outer.len() {
        let term = outer[index];
        if term.coefficient != 0 {
            // inner^k, by repeated multiplication; start from the constant one
            let mut power = [ZERO_TERM; 64];
            power[0] = Monomial {
                coefficient: 1,
                exponent: 0,
            };
            let mut step = 0u32;
            while step < term.exponent {
                power = product(&power, inner);
                step += 1;
            }
            // scale EVERY term of the power, which is the part I got wrong first
            let mut slot = 0usize;
            while slot < 64 {
                if power[slot].coefficient != 0 {
                    out = with_term(
                        out,
                        Monomial {
                            coefficient: term.coefficient * power[slot].coefficient,
                            exponent: power[slot].exponent,
                        },
                    );
                }
                slot += 1;
            }
        }
        index += 1;
    }
    out
}

/// An antiderivative, or `None` when a coefficient does not divide by `exponent + 1`.
pub const fn antiderivative(terms: &[Monomial]) -> Option<[Monomial; 64]> {
    let mut out = [ZERO_TERM; 64];
    let mut index = 0usize;
    while index < terms.len() {
        let term = terms[index];
        if term.coefficient != 0 {
            let divisor = term.exponent as u64 + 1;
            if term.coefficient % divisor != 0 {
                return None;
            }
            out[index] = Monomial {
                coefficient: term.coefficient / divisor,
                exponent: term.exponent + 1,
            };
        }
        index += 1;
    }
    Some(out)
}

/// The claim that **the power rule peels one exponent**, for every power in the sweep.
///
/// ```
/// use proofcarry::calculus::PowerRulePeelsOne;
///
/// let _ = PowerRulePeelsOne::witness();
/// assert!(PowerRulePeelsOne::holds());
/// ```
pub struct PowerRulePeelsOne;

impl PowerRulePeelsOne {
    /// Does `d/dx (x^n) = n x^(n-1)` for every `n` from one to eight?
    pub const fn holds() -> bool {
        let mut exponent = 1u32;
        while exponent <= 8 {
            let terms = [Monomial {
                coefficient: 1,
                exponent,
            }];
            let slope = derivative(&terms);
            if slope[0].exponent + 1 != exponent {
                return false;
            }
            if slope[0].coefficient != exponent as u64 {
                return false;
            }
            // and at x = 3 the value is n * 3^(n-1)
            let mut expected = exponent as u64;
            let mut factor = 1u32;
            while factor < exponent {
                expected *= 3;
                factor += 1;
            }
            if evaluate(&slope, 3) != expected {
                return false;
            }
            exponent += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::holds(),
            "the power rule failed somewhere in the sweep"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "differentiating a power peels exactly one exponent and multiplies the coefficient"
    }
}

/// The claim that **the product rule holds exactly**: `(fg)' = f'g + fg'` at every integer tested.
///
/// ```
/// use proofcarry::calculus::TheProductRule;
///
/// let _ = TheProductRule::witness();
/// assert!(TheProductRule::holds());
/// ```
pub struct TheProductRule;

impl TheProductRule {
    /// `f = 3x^2 + 5x + 7`.
    pub const fn f() -> [Monomial; 3] {
        [
            Monomial {
                coefficient: 3,
                exponent: 2,
            },
            Monomial {
                coefficient: 5,
                exponent: 1,
            },
            Monomial {
                coefficient: 7,
                exponent: 0,
            },
        ]
    }

    /// `g = 2x + 1`.
    pub const fn g() -> [Monomial; 2] {
        [
            Monomial {
                coefficient: 2,
                exponent: 1,
            },
            Monomial {
                coefficient: 1,
                exponent: 0,
            },
        ]
    }

    /// Is `(fg)' = f'g + fg'` at every integer from zero to nine?
    pub const fn holds() -> bool {
        let f = Self::f();
        let g = Self::g();
        let left = derivative(&product(&f, &g));
        let right = sum(&product(&derivative(&f), &g), &product(&f, &derivative(&g)));
        let mut x = 0u64;
        while x < 10 {
            if evaluate(&left, x) != evaluate(&right, x) {
                return false;
            }
            x += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::holds(), "the product rule failed");
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the derivative of a product is the sum of the two one-sided products"
    }
}

/// The claim that **the chain rule holds exactly**: `(f o g)' = (f' o g) * g'`.
///
/// ```
/// use proofcarry::calculus::TheChainRule;
///
/// let _ = TheChainRule::witness();
/// assert!(TheChainRule::holds());
/// ```
pub struct TheChainRule;

impl TheChainRule {
    /// Is the chain rule right at every integer from zero to nine?
    pub const fn holds() -> bool {
        let f = TheProductRule::f();
        let g = TheProductRule::g();
        let left = derivative(&compose(&f, &g));
        let right = product(&compose(&derivative(&f), &g), &derivative(&g));
        let mut x = 0u64;
        while x < 10 {
            if evaluate(&left, x) != evaluate(&right, x) {
                return false;
            }
            x += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::holds(), "the chain rule failed");
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the derivative of a composition is the outer slope at the inner value times the inner slope"
    }
}

/// The claim that **integration loses the constant**, so it is a relation and not a function.
///
/// ```
/// use proofcarry::calculus::IntegrationLosesTheConstant;
///
/// let _ = IntegrationLosesTheConstant::witness();
/// // two different antiderivatives, one derivative
/// assert!(IntegrationLosesTheConstant::the_loss_is_real());
/// ```
pub struct IntegrationLosesTheConstant;

impl IntegrationLosesTheConstant {
    /// `6x^2 + 4x`, which integrates exactly.
    pub const fn terms() -> [Monomial; 2] {
        [
            Monomial {
                coefficient: 6,
                exponent: 2,
            },
            Monomial {
                coefficient: 4,
                exponent: 1,
            },
        ]
    }

    /// Are there two *different* polynomials with the same derivative? If so, the map is not one-to-one.
    pub const fn the_loss_is_real() -> bool {
        let up = match antiderivative(&Self::terms()) {
            Some(up) => up,
            None => return false,
        };
        // add a constant to the first antiderivative
        let shifted = [
            up[0],
            up[1],
            Monomial {
                coefficient: 11,
                exponent: 0,
            },
        ];
        // the derivatives agree
        let left = derivative(&up);
        let right = derivative(&shifted);
        let mut x = 0u64;
        while x < 6 {
            if evaluate(&left, x) != evaluate(&right, x) {
                return false;
            }
            x += 1;
        }
        // and the polynomials are genuinely different
        evaluate(&up, 0) != evaluate(&shifted, 0)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            antiderivative(&Self::terms()).is_some(),
            "the test polynomial did not integrate"
        );
        assert!(
            Self::the_loss_is_real(),
            "the constant was not lost, which would mean integration is injective"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "an antiderivative is determined only up to a constant, so integration is a relation"
    }
}

impl Copy for PowerRulePeelsOne {}
impl Clone for PowerRulePeelsOne {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for TheProductRule {}
impl Clone for TheProductRule {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for TheChainRule {}
impl Clone for TheChainRule {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for IntegrationLosesTheConstant {}
impl Clone for IntegrationLosesTheConstant {
    fn clone(&self) -> Self {
        *self
    }
}

impl crate::claims::sealed::Sealed for PowerRulePeelsOne {}
impl crate::claims::Claim for PowerRulePeelsOne {}
impl crate::claims::sealed::Sealed for TheProductRule {}
impl crate::claims::Claim for TheProductRule {}
impl crate::claims::sealed::Sealed for TheChainRule {}
impl crate::claims::Claim for TheChainRule {}
impl crate::claims::sealed::Sealed for IntegrationLosesTheConstant {}
impl crate::claims::Claim for IntegrationLosesTheConstant {}
