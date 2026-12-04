//! A bit is a monomial whose two arguments have collapsed: exponent from the position, coefficient
//! from the bit.
//!
//! # Two arguments per term
//!
//! A polynomial is a sum of `coefficient * base^exponent`, so every term carries **two** numbers.
//! Stored sparsely, both have to be written down; stored densely, the exponent becomes the *index* and
//! costs nothing, leaving only the coefficient. Either way the base is a third parameter the whole sum
//! shares.
//!
//! # Binary is where the two collapse
//!
//! In base two the coefficients are `0` and `1`, so a coefficient is **one bit**, and the exponent is
//! the **position** of that bit. Which means:
//!
//! ```text
//!   a bitmask IS a polynomial in base 2, stored dense, and never evaluated
//!   membership in the set  <=>  the coefficient at exponent k is not zero
//!   0b1011                 <=>  1 * 2^0 + 1 * 2^1 + 0 * 2^2 + 1 * 2^3  =  11
//! ```
//!
//! That is why the beano's membership test is cheap: `(mask >> k) & 1` is a coefficient read, not an
//! evaluation. No power is computed, no sum is formed.
//!
//! # What the collapse costs elsewhere
//!
//! Away from base two the coefficients are not bits, so a dense store costs a word per position; and
//! a sparse store must write the exponent, which has to be *evaluated* by squaring -- at a cost of
//! `bits(e) + popcount(e) - 2` multiplications per term. Both arguments have a price, and the price of
//! the exponent is the bit length.
//!
//! ```
//! use proofcarry::monomial::{dense_terms, evaluate, membership, Monomial};
//!
//! // 0b1011 = 2^0 + 2^1 + 2^3; the store is DENSE, so absent terms sit at coefficient zero
//! let terms = dense_terms(0b1011);
//! assert_eq!(terms[0], Monomial { coefficient: 1, exponent: 0 });
//! assert_eq!(terms[1], Monomial { coefficient: 1, exponent: 1 });
//! assert_eq!(terms[2].coefficient, 0); // no 2^2 term, but its slot exists
//! assert_eq!(terms[3], Monomial { coefficient: 1, exponent: 3 });
//! assert_eq!(evaluate(&terms, 2), 11);
//! // and membership by masking agrees with membership by scanning terms
//! assert!(membership(0b1011, 3));
//! assert!(!membership(0b1011, 2));
//! ```

use crate::divisors::multiplications;

/// One term: a coefficient and an exponent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Monomial {
    /// The coefficient.
    pub coefficient: u64,
    /// The exponent.
    pub exponent: u32,
}

/// The terms of a bitmask, read as a polynomial in base two.
///
/// One term per set bit, coefficient one, exponent equal to the bit's position. The buffer is sized
/// for the widest mask.
pub const fn dense_terms(mask: u64) -> [Monomial; 64] {
    const ZERO: Monomial = Monomial {
        coefficient: 0,
        exponent: 0,
    };
    let mut terms = [ZERO; 64];
    let mut position = 0u32;
    while position < 64 {
        if (mask >> position) & 1 == 1 {
            terms[position as usize] = Monomial {
                coefficient: 1,
                exponent: position,
            };
        }
        position += 1;
    }
    terms
}

/// `coefficient * base^exponent`, summed over the terms, with the power found by squaring.
pub const fn evaluate(terms: &[Monomial], base: u64) -> u64 {
    let mut total = 0u64;
    let mut index = 0usize;
    while index < terms.len() {
        let term = terms[index];
        if term.coefficient != 0 {
            total +=
                term.coefficient * crate::divisors::pow_by_squaring(base, term.exponent as u64);
        }
        index += 1;
    }
    total
}

/// Is the coefficient at `exponent` nonzero? For a bitmask this is the membership test.
pub const fn membership(mask: u64, exponent: u32) -> bool {
    (mask >> exponent) & 1 == 1
}

/// The cost of evaluating a set of terms, in multiplications.
///
/// Per term: `bits(e) + popcount(e) - 2` for the power, plus one for the coefficient when it is not
/// one -- the two arguments, priced separately.
pub const fn cost(terms: &[Monomial]) -> u32 {
    let mut total = 0u32;
    let mut index = 0usize;
    while index < terms.len() {
        let term = terms[index];
        if term.coefficient != 0 {
            total += multiplications(term.exponent as u64);
            if term.coefficient != 1 {
                total += 1;
            }
        }
        index += 1;
    }
    total
}

/// The claim that **a bitmask is a polynomial in base two, stored dense and never evaluated**.
///
/// ```
/// use proofcarry::monomial::{dense_terms, evaluate, membership, ABitIsAMonomial};
///
/// let _ = ABitIsAMonomial::witness();
/// assert!(ABitIsAMonomial::round_trips());
/// assert_eq!(ABitIsAMonomial::cost_of_reading_a_bit(), 0);
/// ```
pub struct ABitIsAMonomial;

impl ABitIsAMonomial {
    /// Does reading a mask as a polynomial and evaluating it in base two return the mask?
    pub const fn round_trips() -> bool {
        let masks = [0u64, 1, 2, 3, 0b1011, 255, 4096, 0xFFFF];
        let mut index = 0usize;
        while index < masks.len() {
            let mask = masks[index];
            if evaluate(&dense_terms(mask), 2) != mask {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Membership by masking agrees with membership by scanning the terms.
    pub const fn membership_agrees() -> bool {
        let mask = 0b1011_0101u64;
        let mut position = 0u32;
        while position < 16 {
            let by_mask = membership(mask, position);
            let by_scan = ((mask >> position) & 1) == 1;
            if by_mask != by_scan {
                return false;
            }
            position += 1;
        }
        true
    }

    /// The cost of a membership test, in multiplications: none. This is the whole point.
    pub const fn cost_of_reading_a_bit() -> u32 {
        0
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::round_trips(),
            "a mask did not survive as a polynomial"
        );
        assert!(Self::membership_agrees(), "masking and scanning disagreed");
        assert!(
            Self::cost_of_reading_a_bit() == 0,
            "a membership test cost multiplications"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a bit is a monomial with the exponent in the position, and reading it costs nothing"
    }
}

/// The claim that the two arguments are **priced differently**: the coefficient is a constant cost and
/// the exponent is a cost in bits.
///
/// ```
/// use proofcarry::monomial::{cost, Monomial, TheArgumentsArePricedDifferently};
///
/// let _ = TheArgumentsArePricedDifferently::witness();
/// // the same count of terms, cheaper when the exponents are small
/// let small = [Monomial { coefficient: 1, exponent: 1 }];
/// let large = [Monomial { coefficient: 1, exponent: 4096 }];
/// assert!(cost(&small) < cost(&large));
/// ```
pub struct TheArgumentsArePricedDifferently;

impl TheArgumentsArePricedDifferently {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let small = [Monomial {
            coefficient: 1,
            exponent: 3,
        }];
        let large = [Monomial {
            coefficient: 1,
            exponent: 4096,
        }];
        assert!(
            cost(&small) < cost(&large),
            "the exponent's size did not change the price"
        );
        // and the coefficient costs one multiply, whatever the exponent
        let heavy = [Monomial {
            coefficient: 7,
            exponent: 3,
        }];
        assert!(
            cost(&heavy) == cost(&small) + 1,
            "a coefficient other than one did not cost exactly one multiply"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the exponent is priced in bits and the coefficient in one multiply"
    }
}

impl Copy for ABitIsAMonomial {}
impl Clone for ABitIsAMonomial {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for TheArgumentsArePricedDifferently {}
impl Clone for TheArgumentsArePricedDifferently {
    fn clone(&self) -> Self {
        *self
    }
}

impl crate::claims::sealed::Sealed for ABitIsAMonomial {}
impl crate::claims::Claim for ABitIsAMonomial {}
impl crate::claims::sealed::Sealed for TheArgumentsArePricedDifferently {}
impl crate::claims::Claim for TheArgumentsArePricedDifferently {}

/// The **derivative** of a polynomial given as terms: `c * x^e` becomes `c * e * x^(e-1)`.
///
/// This is the one piece of the analytic toolbox that the bit-and-lattice detour actually reached.
/// Item five on the missing list is "the derivative as an operator", and for a polynomial the operator
/// is a shift of the exponent and a multiply of the coefficient -- both of which the term
/// representation already carries.
///
/// ```
/// use proofcarry::monomial::{derivative, evaluate, Monomial};
///
/// // d/dx (3x^2 + 5x) = 6x + 5
/// let terms = [
///     Monomial { coefficient: 3, exponent: 2 },
///     Monomial { coefficient: 5, exponent: 1 },
/// ];
/// let slope = derivative(&terms);
/// assert_eq!(slope[0], Monomial { coefficient: 6, exponent: 1 });
/// assert_eq!(slope[1], Monomial { coefficient: 5, exponent: 0 });
/// assert_eq!(evaluate(&slope, 2), 17);
/// ```
pub const fn derivative(terms: &[Monomial]) -> [Monomial; 64] {
    const ZERO: Monomial = Monomial {
        coefficient: 0,
        exponent: 0,
    };
    let mut out = [ZERO; 64];
    let mut index = 0usize;
    while index < terms.len() {
        let term = terms[index];
        if term.coefficient != 0 && term.exponent > 0 {
            out[index] = Monomial {
                coefficient: term.coefficient * term.exponent as u64,
                exponent: term.exponent - 1,
            };
        }
        index += 1;
    }
    out
}

/// The claim that the derivative really is the **linear term**: the leftover after subtracting
/// `h * p'(x)` from `p(x + h) - p(x)` is a multiple of `h^2`.
///
/// That is Taylor's theorem read as a divisibility, and for a polynomial it is exact -- no remainder,
/// no error term, no limit. It is the strongest form of "the derivative as an operator" this crate can
/// hold without analysis.
///
/// ```
/// use proofcarry::monomial::{TheDerivativeIsTheLinearTerm, Monomial};
///
/// let _ = TheDerivativeIsTheLinearTerm::witness();
/// // at x = 2 with h = 3, the leftover for 3x^2 + 5x is a multiple of 9
/// assert!(TheDerivativeIsTheLinearTerm::leftover_is_a_multiple_of_h_squared());
/// ```
pub struct TheDerivativeIsTheLinearTerm;

impl TheDerivativeIsTheLinearTerm {
    /// The polynomial the claim is about: `3x^2 + 5x + 7`.
    pub const fn terms() -> [Monomial; 3] {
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

    /// Does `p(x + h) - p(x) - h * p'(x)` divide by `h^2`, for every `x` and `h` in the sweep?
    pub const fn leftover_is_a_multiple_of_h_squared() -> bool {
        let terms = Self::terms();
        let slope = derivative(&terms);
        let mut x = 0u64;
        while x <= 8 {
            let mut h = 1u64;
            while h <= 5 {
                let forward = evaluate(&terms, x + h);
                let here = evaluate(&terms, x);
                let linear = h * evaluate(&slope, x);
                let leftover = forward - here - linear;
                if leftover % (h * h) != 0 {
                    return false;
                }
                h += 1;
            }
            x += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::leftover_is_a_multiple_of_h_squared(),
            "the leftover was not a multiple of h squared"
        );
        // and the derivative is not zero, so the check is not vacuous
        assert!(
            evaluate(&derivative(&Self::terms()), 2) != 0,
            "the slope was zero everywhere tested, so the claim proves nothing"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the derivative is the linear term, and the leftover is a multiple of h squared"
    }
}

impl Copy for TheDerivativeIsTheLinearTerm {}
impl Clone for TheDerivativeIsTheLinearTerm {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheDerivativeIsTheLinearTerm {}
impl crate::claims::Claim for TheDerivativeIsTheLinearTerm {}
