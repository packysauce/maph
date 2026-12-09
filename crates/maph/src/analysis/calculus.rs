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
//! use maph::calculus::antiderivative;
//! use maph::monomial::Monomial;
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
use maph_macros::maph;

/// A term list evaluated at a signed point, so differences can go below zero.
pub const fn signed(terms: &[Monomial], at: i64) -> i64 {
    let mut total = 0i64;
    let mut index = 0usize;
    while index < terms.len() {
        let term = terms[index];
        if term.coefficient != 0 {
            let mut power = 1i64;
            let mut step = 0u32;
            while step < term.exponent {
                power *= at;
                step += 1;
            }
            total += term.coefficient as i64 * power;
        }
        index += 1;
    }
    total
}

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
/// use maph::calculus::PowerRulePeelsOne;
///
/// let _ = PowerRulePeelsOne::witness();
/// assert!(PowerRulePeelsOne::holds());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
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
}

/// The claim that **the product rule holds exactly**: `(fg)' = f'g + fg'` at every integer tested.
///
/// ```
/// use maph::calculus::TheProductRule;
///
/// let _ = TheProductRule::witness();
/// assert!(TheProductRule::holds());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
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
}

/// The claim that **the chain rule holds exactly**: `(f o g)' = (f' o g) * g'`.
///
/// ```
/// use maph::calculus::TheChainRule;
///
/// let _ = TheChainRule::witness();
/// assert!(TheChainRule::holds());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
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
}

/// The claim that **integration loses the constant**, so it is a relation and not a function.
///
/// ```
/// use maph::calculus::IntegrationLosesTheConstant;
///
/// let _ = IntegrationLosesTheConstant::witness();
/// // two different antiderivatives, one derivative
/// assert!(IntegrationLosesTheConstant::the_loss_is_real());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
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
}

/// **Integration by parts**, on polynomials: `f' g = (f g)' - f g'`.
///
/// This is the identity the user's observation names. Knowing one factor's *growth* (its derivative)
/// tells you about the product's *integral*, and the price is the other factor's growth -- which is why
/// the identity transfers a derivative from one factor to the other rather than removing one.
///
/// Stated so that it is exact despite the lost constant: the **difference** between the two sides is a
/// constant polynomial, so its derivative is zero. `IntegrationByParts` checks that derivative, term by
/// term, at every integer in a sweep.
///
/// ```
/// use maph::calculus::IntegrationByParts;
///
/// let _ = IntegrationByParts::witness();
/// assert!(IntegrationByParts::the_split_agrees());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
pub struct IntegrationByParts;

impl IntegrationByParts {
    /// The left factor: `f = 3x^2 + 5x + 7`.
    pub const fn f() -> [Monomial; 3] {
        TheProductRule::f()
    }

    /// The right factor: `g = 2x + 1`.
    pub const fn g() -> [Monomial; 2] {
        TheProductRule::g()
    }

    /// `f' g` equals `(f g)' - f g'` at every integer tested -- which, integrated, is the identity,
    /// and stated this way no polynomial ever has to be subtracted.
    pub const fn the_split_agrees() -> bool {
        // an antiderivative of f' * g, and its derivative is f' * g back again
        let left_inside = product(&derivative(&Self::f()), &Self::g());
        let left = match antiderivative(&left_inside) {
            Some(terms) => terms,
            None => return false,
        };
        // the right side, before integrating: (f g)' - f g' = f' g
        let whole = product(&Self::f(), &Self::g());
        let right_inside = product(&Self::f(), &derivative(&Self::g()));
        let mut x = 0i64;
        while x < 10 {
            let left_slope = signed(&derivative(&left), x);
            let right_slope = signed(&derivative(&whole), x) - signed(&right_inside, x);
            if left_slope != right_slope {
                return false;
            }
            x += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::the_split_agrees(),
            "the two sides of integration by parts did not differ by a constant"
        );
        Self
    }
}

/// **Summation by parts**: the discrete form, and the one analytic number theory actually uses to get
/// from a sum over `n` to a sum over primes.
///
/// ```text
///   sum over k from a to b-1 of  (f(k+1) - f(k)) g(k)
///     =  f(b)g(b) - f(a)g(a)  -  sum over k of  f(k+1) (g(k+1) - g(k))
/// ```
///
/// The left side is a sum weighted by the **growth** of `f`; the right side trades it for the growth of
/// `g` at the **next** value. Nothing is approximated: it is a telescoping identity, checkable in
/// integers over any range, and [`SummationByParts`] sweeps several.
///
/// ```
/// use maph::calculus::SummationByParts;
///
/// let _ = SummationByParts::witness();
/// assert!(SummationByParts::holds());
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
pub struct SummationByParts;

impl SummationByParts {
    /// `f = x^2`.
    pub const fn f() -> [Monomial; 1] {
        [Monomial {
            coefficient: 1,
            exponent: 2,
        }]
    }

    /// `g = x + 3`.
    pub const fn g() -> [Monomial; 2] {
        [
            Monomial {
                coefficient: 1,
                exponent: 1,
            },
            Monomial {
                coefficient: 3,
                exponent: 0,
            },
        ]
    }

    /// The left-hand sum over `k` from `from` to `to`.
    pub const fn left_sum(from: u64, to: u64) -> u64 {
        let f = Self::f();
        let g = Self::g();
        let mut total = 0u64;
        let mut k = from;
        while k < to {
            total += (evaluate(&f, k + 1) - evaluate(&f, k)) * evaluate(&g, k);
            k += 1;
        }
        total
    }

    /// The right-hand side: the boundary terms minus the sum weighted by `g`'s growth.
    pub const fn right_side(from: u64, to: u64) -> u64 {
        let f = Self::f();
        let g = Self::g();
        let boundary =
            evaluate(&f, to) * evaluate(&g, to) - evaluate(&f, from) * evaluate(&g, from);
        let mut inner = 0u64;
        let mut k = from;
        while k < to {
            inner += evaluate(&f, k + 1) * (evaluate(&g, k + 1) - evaluate(&g, k));
            k += 1;
        }
        boundary - inner
    }

    /// Does the identity hold for every range in the sweep?
    pub const fn holds() -> bool {
        let mut from = 0u64;
        while from <= 6 {
            let mut to = from;
            while to <= 10 {
                if Self::left_sum(from, to) != Self::right_side(from, to) {
                    return false;
                }
                to += 1;
            }
            from += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::holds(), "summation by parts failed on some range");
        // and the identity is not vacuous: the sums are not zero
        assert!(
            Self::left_sum(1, 6) > 0,
            "the test sums were zero, so the identity proves nothing"
        );
        Self
    }
}

/// The identity for **any** pair of polynomials, not one pair.
///
/// [`SummationByParts`] checks a single instance, `f = x^2` and `g = x + 3`, over a sweep of ranges. A single instance
/// is a fine check of the *arithmetic* and a weak check of the *identity*: it cannot say whether the rule is about
/// telescoping or about those two particular polynomials. This sweeps four pairs, including the two degenerate ones
/// where the identity has to hold on one side alone:
///
/// ```text
///   f = x^2, g = x + 3     both sums live
///   f = x,   g = x         both sums live, smaller numbers
///   f = x^3, g = 1         `g` constant, so the inner sum is zero and the boundary term carries everything
///   f = 1,   g = x^2       `f` constant, so the left sum is zero and the boundary cancels against the inner one
/// ```
///
/// And the identity **can be written wrongly**: using `g(k)` rather than `g(k+1)` in the inner sum gives a different
/// number wherever `g` actually varies, and the claim asserts that it does — on two of the four pairs, and not on the
/// two where `g` is constant or `f` is, which is exactly what makes those two pairs a control rather than padding.
#[maph(subject = crate::subject::Analysis)]
fn the_identity_holds_for_any_pair_of_polynomials() {
    // one call per pair, with arrays of exactly the right length, because slicing a `Vec` or an array by a runtime
    // length is not const -- which is the same reason every sum here is a `while`
    let mut differed = 0usize;
    if wrong_identity_differs_for(&[monomial(1, 2)], &[monomial(1, 1), monomial(3, 0)]) {
        differed += 1;
    }
    if wrong_identity_differs_for(&[monomial(1, 1)], &[monomial(1, 1)]) {
        differed += 1;
    }
    // `g` constant: the inner sum is zero and the boundary carries everything
    if wrong_identity_differs_for(&[monomial(1, 3)], &[monomial(1, 0)]) {
        differed += 1;
    }
    // `f` constant: the left sum is zero and the boundary cancels the inner one
    if wrong_identity_differs_for(&[monomial(1, 0)], &[monomial(1, 2)]) {
        differed += 1;
    }

    assert!(
        identity_holds_for(&[monomial(1, 2)], &[monomial(1, 1), monomial(3, 0)]),
        "summation by parts failed for x^2 against x + 3"
    );
    assert!(
        identity_holds_for(&[monomial(1, 1)], &[monomial(1, 1)]),
        "summation by parts failed for x against x"
    );
    assert!(
        identity_holds_for(&[monomial(1, 3)], &[monomial(1, 0)]),
        "summation by parts failed where g is constant"
    );
    assert!(
        identity_holds_for(&[monomial(1, 0)], &[monomial(1, 2)]),
        "summation by parts failed where f is constant"
    );

    // the wrong spelling has to be wrong somewhere, and it is wrong exactly where `g` varies -- the two cases where
    // it does not differ are the controls, not padding
    assert!(
        differed == 2,
        "the wrong spelling of the identity did not differ where it should"
    );
}

/// One term, for a literal table that reads as a polynomial.
const fn monomial(coefficient: u64, exponent: u32) -> Monomial {
    Monomial {
        coefficient,
        exponent,
    }
}

/// Does the identity hold on every range in the sweep, for these two polynomials?
const fn identity_holds_for(f: &[Monomial], g: &[Monomial]) -> bool {
    let mut from = 0u64;
    while from <= 6 {
        let mut to = from;
        while to <= 10 {
            if left_sum_of(f, g, from, to) != right_side_of(f, g, from, to) {
                return false;
            }
            to += 1;
        }
        from += 1;
    }
    true
}

/// Is there a range where the **wrong** spelling gives a different number?
const fn wrong_identity_differs_for(f: &[Monomial], g: &[Monomial]) -> bool {
    let mut from = 0u64;
    while from <= 6 {
        let mut to = from;
        while to <= 10 {
            if left_sum_of(f, g, from, to) != wrong_side_of(f, g, from, to) {
                return true;
            }
            to += 1;
        }
        from += 1;
    }
    false
}

/// `sum over k from a to b-1 of (f(k+1) - f(k)) g(k)`.
const fn left_sum_of(f: &[Monomial], g: &[Monomial], from: u64, to: u64) -> i128 {
    let mut total = 0i128;
    let mut k = from;
    while k < to {
        total += (evaluate(f, k + 1) as i128 - evaluate(f, k) as i128) * evaluate(g, k) as i128;
        k += 1;
    }
    total
}

/// The boundary terms minus the sum weighted by `g`'s growth at the **next** value.
const fn right_side_of(f: &[Monomial], g: &[Monomial], from: u64, to: u64) -> i128 {
    let boundary = evaluate(f, to) as i128 * evaluate(g, to) as i128
        - evaluate(f, from) as i128 * evaluate(g, from) as i128;
    let mut inner = 0i128;
    let mut k = from;
    while k < to {
        inner += evaluate(f, k + 1) as i128 * (evaluate(g, k + 1) as i128 - evaluate(g, k) as i128);
        k += 1;
    }
    boundary - inner
}

/// The same with `g(k)` instead of `g(k+1)`: the plausible slip, and the one the claim proves is not the identity.
const fn wrong_side_of(f: &[Monomial], g: &[Monomial], from: u64, to: u64) -> i128 {
    let boundary = evaluate(f, to) as i128 * evaluate(g, to) as i128
        - evaluate(f, from) as i128 * evaluate(g, from) as i128;
    let mut inner = 0i128;
    let mut k = from;
    while k < to {
        inner += evaluate(f, k) as i128 * (evaluate(g, k + 1) as i128 - evaluate(g, k) as i128);
        k += 1;
    }
    boundary - inner
}
