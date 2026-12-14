//! Dense univariate polynomials over [`Frac`], and the exact sign certificate a bound needs.
//!
//! This is the coefficient form, not the bit form. [`crate::monomial`] stores a polynomial in base two,
//! where the coefficients are bits and the exponents are positions; that is why a mask needs no
//! evaluation. A certificate is the other case: the coefficients are rationals, the degree is small,
//! and the question is a sign on an interval. The two forms do not share a representation, and this
//! module does not pretend they do.
//!
//! # The question this answers
//!
//! A certified bound is often handed over as a rational function `P/Q`, with `Q` already cleared to a
//! positive denominator. The remaining obligation is:
//!
//! ```text
//!   does P have a root in (0, 1), or in (1, ∞)?
//! ```
//!
//! A sampled answer is not an answer. Sturm's theorem counts the roots exactly: the Euclidean
//! remainder sequence of `P` and `P'`, evaluated at the two ends, and the difference of sign
//! variations. Nothing here differentiates numerically and nothing rounds. The polynomial is first
//! made square-free, so a repeated root is counted once and the sequence cannot stall on it.
//!
//! # What it refuses
//!
//! - a zero polynomial has no sign, and [`positive_on_open`] says `false`;
//! - a denominator that is not strictly positive is not cleared, and
//!   [`rational_positive_on_open`] refuses it rather than guessing a sign case;
//! - coefficients are [`Frac`], which is an `i128` fraction. A certificate whose coefficients
//!   outgrow that is outside this module, not approximated inside it.
//!
//! ```
//! use maph::Frac;
//! use maph::poly::{positive_on_open, roots_in_open_interval};
//!
//! // x^2 - 2 has one positive root, and it is in (1, 2)
//! let p = [Frac::new(-2, 1), Frac::zero(), Frac::one()];
//! assert_eq!(roots_in_open_interval(&p, Frac::one(), Frac::new(2, 1)), 1);
//! assert!(positive_on_open(&p, Frac::new(2, 1), Frac::new(3, 1)));
//! assert!(!positive_on_open(&p, Frac::zero(), Frac::one()));
//! ```
//!
//! The interval ends are open. A root at an end is divided out before the count, so `(x - 1)^2` is
//! positive on both `(0, 1)` and `(1, ∞)` -- the common root the contract allows at `r = 1` costs
//! nothing.

use crate::frac::Frac;

/// Remove the zero terms above the degree. A zero polynomial is one zero coefficient.
pub fn trimmed(mut coefficients: Vec<Frac>) -> Vec<Frac> {
    while coefficients.len() > 1 && coefficients.last().is_some_and(|c| c.is_zero()) {
        coefficients.pop();
    }
    if coefficients.is_empty() {
        vec![Frac::zero()]
    } else {
        coefficients
    }
}

/// Is every coefficient zero?
pub fn is_zero(coefficients: &[Frac]) -> bool {
    coefficients.iter().all(|c| c.is_zero())
}

/// The degree, with the zero polynomial refusing instead of returning a made-up `0`.
pub fn degree(coefficients: &[Frac]) -> Option<usize> {
    if is_zero(coefficients) {
        None
    } else {
        Some(trimmed(coefficients.to_vec()).len() - 1)
    }
}

/// Evaluate by Horner's rule: `((c_n x + c_{n-1}) x + ...) x + c_0`.
pub fn evaluate(coefficients: &[Frac], at: Frac) -> Frac {
    let mut out = Frac::zero();
    for coefficient in coefficients.iter().rev() {
        out = out.mul(&at).add(coefficient);
    }
    out
}

/// Sum.
pub fn add(left: &[Frac], right: &[Frac]) -> Vec<Frac> {
    let length = left.len().max(right.len());
    let mut out = vec![Frac::zero(); length];
    for (index, slot) in out.iter_mut().enumerate() {
        let a = left.get(index).copied().unwrap_or_else(Frac::zero);
        let b = right.get(index).copied().unwrap_or_else(Frac::zero);
        *slot = a.add(&b);
    }
    trimmed(out)
}

/// Difference.
pub fn sub(left: &[Frac], right: &[Frac]) -> Vec<Frac> {
    let length = left.len().max(right.len());
    let mut out = vec![Frac::zero(); length];
    for (index, slot) in out.iter_mut().enumerate() {
        let a = left.get(index).copied().unwrap_or_else(Frac::zero);
        let b = right.get(index).copied().unwrap_or_else(Frac::zero);
        *slot = a.sub(&b);
    }
    trimmed(out)
}

/// Product, by the convolution of the coefficient lists.
pub fn mul(left: &[Frac], right: &[Frac]) -> Vec<Frac> {
    if is_zero(left) || is_zero(right) {
        return vec![Frac::zero()];
    }
    let mut out = vec![Frac::zero(); left.len() + right.len() - 1];
    for (i, a) in left.iter().enumerate() {
        for (j, b) in right.iter().enumerate() {
            out[i + j] = out[i + j].add(&a.mul(b));
        }
    }
    trimmed(out)
}

/// Multiply every coefficient by `scalar`.
pub fn scale(coefficients: &[Frac], scalar: Frac) -> Vec<Frac> {
    if scalar.is_zero() {
        return vec![Frac::zero()];
    }
    trimmed(coefficients.iter().map(|c| c.mul(&scalar)).collect())
}

/// The derivative: `c_k x^k` becomes `k c_k x^{k-1}`.
pub fn derivative(coefficients: &[Frac]) -> Vec<Frac> {
    if coefficients.len() <= 1 {
        return vec![Frac::zero()];
    }
    let mut out = vec![Frac::zero(); coefficients.len() - 1];
    for (index, coefficient) in coefficients.iter().enumerate().skip(1) {
        let whole = Frac::new(index as i128, 1);
        out[index - 1] = coefficient.mul(&whole);
    }
    trimmed(out)
}

/// Polynomial long division: `(quotient, remainder)`, or `None` for a zero divisor.
pub fn div_rem(dividend: &[Frac], divisor: &[Frac]) -> Option<(Vec<Frac>, Vec<Frac>)> {
    let divisor = trimmed(divisor.to_vec());
    if is_zero(&divisor) {
        return None;
    }
    let mut remainder = trimmed(dividend.to_vec());
    if is_zero(&remainder) {
        return Some((vec![Frac::zero()], vec![Frac::zero()]));
    }
    let divisor_degree = divisor.len() - 1;
    let lead = divisor[divisor_degree];
    let mut quotient = vec![Frac::zero(); remainder.len().saturating_sub(divisor_degree)];
    while remainder.len() > divisor_degree && !is_zero(&remainder) {
        let shift = remainder.len() - 1 - divisor_degree;
        let coefficient = remainder[remainder.len() - 1].div(&lead);
        quotient[shift] = coefficient;
        for (index, term) in divisor.iter().enumerate() {
            remainder[shift + index] = remainder[shift + index].sub(&coefficient.mul(term));
        }
        remainder = trimmed(remainder);
    }
    Some((trimmed(quotient), remainder))
}

/// The quotient, provided the division is exact.
pub fn div_exact(dividend: &[Frac], divisor: &[Frac]) -> Option<Vec<Frac>> {
    let (quotient, remainder) = div_rem(dividend, divisor)?;
    if is_zero(&remainder) {
        Some(quotient)
    } else {
        None
    }
}

/// The monic greatest common divisor. Two zero polynomials have a zero gcd.
pub fn gcd(left: &[Frac], right: &[Frac]) -> Vec<Frac> {
    let mut a = trimmed(left.to_vec());
    let mut b = trimmed(right.to_vec());
    while !is_zero(&b) {
        let (_, remainder) = div_rem(&a, &b).expect("a nonzero divisor");
        a = b;
        b = remainder;
    }
    if is_zero(&a) {
        return vec![Frac::zero()];
    }
    let lead = a[a.len() - 1];
    scale(&a, Frac::one().div(&lead))
}

/// `p / gcd(p, p')`: the same roots, each once.
pub fn square_free(coefficients: &[Frac]) -> Vec<Frac> {
    let p = trimmed(coefficients.to_vec());
    if is_zero(&p) || p.len() <= 1 {
        return p;
    }
    let common = gcd(&p, &derivative(&p));
    if common.len() <= 1 {
        return p;
    }
    div_exact(&p, &common).expect("gcd(p, p') divides p")
}

/// The Sturm sequence: `p`, `p'`, then `-rem` down to a nonzero constant.
///
/// No term is normalised: scaling one term can flip a sign, and Sturm's count is a count of sign
/// variations. The sequence is built once and read at both ends.
pub fn sturm_sequence(coefficients: &[Frac]) -> Vec<Vec<Frac>> {
    let p = trimmed(coefficients.to_vec());
    if is_zero(&p) {
        return vec![p];
    }
    if p.len() == 1 {
        return vec![p];
    }
    let mut sequence = vec![p.clone(), derivative(&p)];
    loop {
        let current = sequence.last().expect("the sequence is not empty");
        if is_zero(current) {
            break;
        }
        let previous = &sequence[sequence.len() - 2];
        let (_, remainder) = div_rem(previous, current).expect("the previous term is nonzero");
        if is_zero(&remainder) {
            break;
        }
        sequence.push(scale(&remainder, Frac::new(-1, 1)));
    }
    sequence
}

/// The sign of a fraction, as `-1`, `0`, or `1`.
pub fn sign(value: Frac) -> i8 {
    match value.numerator() {
        n if n < 0 => -1,
        0 => 0,
        _ => 1,
    }
}

/// Sign changes in a sequence evaluated at one point, zeros ignored.
pub fn sign_variations_at(sequence: &[Vec<Frac>], at: Frac) -> usize {
    let mut changes = 0usize;
    let mut previous = 0i8;
    for term in sequence {
        let current = sign(evaluate(term, at));
        if current == 0 {
            continue;
        }
        if previous != 0 && current != previous {
            changes += 1;
        }
        previous = current;
    }
    changes
}

/// Sign changes in a sequence read at `+∞`: the signs of the leading coefficients.
pub fn sign_variations_at_infinity(sequence: &[Vec<Frac>]) -> usize {
    let mut changes = 0usize;
    let mut previous = 0i8;
    for term in sequence {
        let current = sign(*term.last().expect("a polynomial has a coefficient"));
        if current == 0 {
            continue;
        }
        if previous != 0 && current != previous {
            changes += 1;
        }
        previous = current;
    }
    changes
}

fn without_root(coefficients: &[Frac], at: Frac) -> Vec<Frac> {
    if !evaluate(coefficients, at).is_zero() {
        return coefficients.to_vec();
    }
    // x - at, low coefficient first
    let factor = [at.neg(), Frac::one()];
    div_exact(coefficients, &factor).expect("a root of a square-free polynomial divides it")
}

/// The number of distinct real roots in the open interval `(low, high)`.
///
/// A root at either end is divided out first, so the count is the open interval's, not the closed
/// one's. The polynomial is made square-free first, so a multiple root is counted once.
pub fn roots_in_open_interval(coefficients: &[Frac], low: Frac, high: Frac) -> usize {
    if is_zero(coefficients) {
        return 0;
    }
    let mut p = square_free(coefficients);
    p = without_root(&p, low);
    p = without_root(&p, high);
    if p.len() <= 1 {
        return 0;
    }
    let sequence = sturm_sequence(&p);
    sign_variations_at(&sequence, low).saturating_sub(sign_variations_at(&sequence, high))
}

/// The number of distinct real roots in `(0, ∞)`.
pub fn roots_positive(coefficients: &[Frac]) -> usize {
    if is_zero(coefficients) {
        return 0;
    }
    let mut p = square_free(coefficients);
    p = without_root(&p, Frac::zero());
    if p.len() <= 1 {
        return 0;
    }
    let sequence = sturm_sequence(&p);
    sign_variations_at(&sequence, Frac::zero())
        .saturating_sub(sign_variations_at_infinity(&sequence))
}

/// The polynomial `p(shift + t)`, so an interval starting at `shift` becomes an interval at zero.
pub fn shift(coefficients: &[Frac], by: Frac) -> Vec<Frac> {
    // p(x + by) = sum c_k (x + by)^k, built by Horner in the polynomial ring.
    let mut out = vec![Frac::zero()];
    for coefficient in coefficients.iter().rev() {
        out = mul(&out, &[by, Frac::one()]);
        out = add(&out, &[*coefficient]);
    }
    trimmed(out)
}

/// The number of distinct real roots in `(low, ∞)`.
pub fn roots_above(coefficients: &[Frac], low: Frac) -> usize {
    roots_positive(&shift(coefficients, low))
}

/// Is `coefficients` strictly positive at every point of the open interval `(low, high)`?
///
/// The answer is a root count plus one exact sign. A polynomial with no root on the interval has one
/// sign there, and the midpoint decides which.
pub fn positive_on_open(coefficients: &[Frac], low: Frac, high: Frac) -> bool {
    if is_zero(coefficients) {
        return false;
    }
    if roots_in_open_interval(coefficients, low, high) != 0 {
        return false;
    }
    let midpoint = low.add(&high).div(&Frac::new(2, 1));
    sign(evaluate(coefficients, midpoint)) > 0
}

/// Is `coefficients` strictly positive at every point of `(0, ∞)`?
pub fn positive_on_positive_reals(coefficients: &[Frac]) -> bool {
    if is_zero(coefficients) {
        return false;
    }
    if roots_positive(coefficients) != 0 {
        return false;
    }
    sign(evaluate(coefficients, Frac::one())) > 0
}

/// Is `coefficients` strictly positive at every point of `(low, ∞)`?
pub fn positive_above(coefficients: &[Frac], low: Frac) -> bool {
    positive_on_positive_reals(&shift(coefficients, low))
}

/// Is the rational function `numerator / denominator` strictly positive on `(low, high)`, with the
/// denominator already cleared to a strictly positive sign?
///
/// A denominator that changes sign is refused, because "positive after clearing" is then not the
/// statement, and a guessed sign case is worse than a refusal.
pub fn rational_positive_on_open(
    numerator: &[Frac],
    denominator: &[Frac],
    low: Frac,
    high: Frac,
) -> bool {
    !is_zero(denominator)
        && positive_on_open(denominator, low, high)
        && positive_on_open(numerator, low, high)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(numerator: i128, denominator: i128) -> Frac {
        Frac::new(numerator, denominator)
    }

    fn p(coefficients: &[(i128, i128)]) -> Vec<Frac> {
        coefficients.iter().map(|&(n, d)| q(n, d)).collect()
    }

    #[test]
    fn quadratic_with_two_positive_roots() {
        // (x - 1)(x - 2) = x^2 - 3x + 2
        let poly = p(&[(2, 1), (-3, 1), (1, 1)]);
        assert_eq!(roots_positive(&poly), 2);
        assert_eq!(roots_in_open_interval(&poly, q(0, 1), q(1, 1)), 0);
        assert_eq!(roots_in_open_interval(&poly, q(1, 1), q(3, 1)), 1);
        assert!(positive_on_open(&poly, q(0, 1), q(1, 1)));
        assert!(!positive_on_open(&poly, q(1, 1), q(3, 1)));
        assert!(positive_on_open(&poly, q(3, 1), q(4, 1)));
    }

    #[test]
    fn repeated_root_at_one_does_not_break_positivity() {
        // (x - 1)^2 is positive on both open sides, and has one distinct positive root at 1
        let poly = p(&[(1, 1), (-2, 1), (1, 1)]);
        assert_eq!(roots_positive(&poly), 1);
        assert_eq!(roots_in_open_interval(&poly, q(0, 1), q(1, 1)), 0);
        assert_eq!(roots_in_open_interval(&poly, q(1, 1), q(2, 1)), 0);
        assert!(positive_on_open(&poly, q(0, 1), q(1, 1)));
        assert!(positive_on_open(&poly, q(1, 1), q(2, 1)));
    }

    #[test]
    fn repeated_root_away_from_the_endpoint_is_counted_once() {
        // (x - 1)^2 (x - 2)^2 has roots 1 and 2, each once in the distinct count
        let poly = mul(
            &p(&[(1, 1), (-2, 1), (1, 1)]),
            &p(&[(4, 1), (-4, 1), (1, 1)]),
        );
        assert_eq!(roots_positive(&poly), 2);
        assert_eq!(roots_in_open_interval(&poly, q(1, 1), q(3, 1)), 1);
        assert!(positive_on_open(&poly, q(1, 1), q(2, 1)));
        assert!(positive_on_open(&poly, q(2, 1), q(3, 1)));
    }

    #[test]
    fn root_at_zero_is_not_in_the_open_interval() {
        let poly = p(&[(0, 1), (1, 1)]); // x
        assert_eq!(roots_positive(&poly), 0);
        assert!(positive_on_open(&poly, q(0, 1), q(1, 1)));
        assert!(positive_above(&poly, q(0, 1)));
    }

    #[test]
    fn no_real_root_positive_everywhere() {
        let poly = p(&[(1, 1), (0, 1), (1, 1)]); // x^2 + 1
        assert_eq!(roots_positive(&poly), 0);
        assert!(positive_on_positive_reals(&poly));
        assert!(positive_on_open(&poly, q(0, 1), q(1, 1)));
    }

    #[test]
    fn negative_constant_is_not_positive() {
        let poly = p(&[(-1, 1)]);
        assert!(!positive_on_positive_reals(&poly));
        assert!(!positive_on_open(&poly, q(0, 1), q(1, 1)));
    }

    #[test]
    fn division_identity_holds() {
        let dividend = p(&[(6, 1), (-5, 1), (1, 1)]); // (x - 2)(x - 3)
        let divisor = p(&[(-2, 1), (1, 1)]); // x - 2
        let (quotient, remainder) = div_rem(&dividend, &divisor).expect("a nonzero divisor");
        assert!(is_zero(&remainder));
        assert_eq!(quotient, p(&[(-3, 1), (1, 1)]));
        assert_eq!(add(&mul(&quotient, &divisor), &remainder), dividend);
    }

    #[test]
    fn gcd_of_a_square_and_its_derivative_is_the_root() {
        // (x - 1)^2 (x + 3): gcd with the derivative is x - 1
        let poly = mul(&p(&[(1, 1), (-2, 1), (1, 1)]), &p(&[(3, 1), (1, 1)]));
        let common = gcd(&poly, &derivative(&poly));
        assert_eq!(common, p(&[(-1, 1), (1, 1)]));
        let reduced = square_free(&poly);
        assert_eq!(reduced, mul(&p(&[(-1, 1), (1, 1)]), &p(&[(3, 1), (1, 1)])));
    }

    #[test]
    fn sturm_sequence_counts_x_squared_minus_two() {
        let poly = p(&[(-2, 1), (0, 1), (1, 1)]);
        let sequence = sturm_sequence(&square_free(&poly));
        assert_eq!(sequence.len(), 3);
        assert_eq!(sign_variations_at(&sequence, q(0, 1)), 1);
        assert_eq!(sign_variations_at_infinity(&sequence), 0);
        assert_eq!(roots_positive(&poly), 1);
        assert_eq!(roots_above(&poly, q(1, 1)), 1);
        assert_eq!(roots_above(&poly, q(2, 1)), 0);
    }

    #[test]
    fn rational_function_refuses_a_signed_denominator() {
        let numerator = p(&[(1, 1), (1, 1)]); // x + 1
        let denominator = p(&[(1, 1), (-1, 1)]); // 1 - x, negative on (1, 2)
        assert!(!rational_positive_on_open(
            &numerator,
            &denominator,
            q(1, 1),
            q(2, 1)
        ));
        assert!(rational_positive_on_open(
            &numerator,
            &p(&[(1, 1), (1, 1)]),
            q(0, 1),
            q(1, 1)
        ));
    }

    #[test]
    fn zero_polynomial_has_no_sign() {
        let zero = vec![q(0, 1)];
        assert!(is_zero(&zero));
        assert_eq!(degree(&zero), None);
        assert_eq!(roots_positive(&zero), 0);
        assert!(!positive_on_open(&zero, q(0, 1), q(1, 1)));
        assert!(!positive_on_positive_reals(&zero));
    }
}
