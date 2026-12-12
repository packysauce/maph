//! Probability as counting: a finite sample space, exact rationals, and no distribution.
//!
//! The crate already took this position in [`crate::moment`]: *"no distribution, no probability space, and no
//! limit"* — Markov's inequality there is exact arithmetic over a finite family. Statistics is the same move one
//! step further: an expectation over a **finite** space is a sum, a probability is a count over a total, and an
//! estimator is unbiased exactly when the sum of its error is zero.
//!
//! Nothing here needs `erf`, a limit, or a random number.
//!
//! ```text
//! the sample space      all 2^n sequences of ±1, enumerated while the crate compiles
//! the expectation       an integer sum, spent as a Frac
//! the claim             the exact equality, checked by the compiler
//! ```
//!
//! A *sampled* check is a different animal: it belongs in `maph-tactic`'s fuzz targets, where the report labels it a
//! verdict. A count over an exhausted space is a proof, and this module is the line between the two.

use crate::analysis::lemniscate::Frac;
use maph_macros::maph;

/// How many sequences of `n` coin flips there are: the sample space's size.
pub const fn sequences(n: usize) -> usize {
    1usize << n
}

/// The sum of the values over every sequence: `Σ_x Σ_i x_i`.
///
/// Zero for every `n ≥ 1`, because each coordinate is `+1` in exactly half the sequences and `-1` in the other
/// half. That is the sample mean's numerator over the whole space, so the unbiasedness claim reads off it.
pub const fn sum_of_sums(n: usize) -> i128 {
    let mut total = 0i128;
    let mut code = 0usize;
    while code < sequences(n) {
        let mut bit = 0usize;
        while bit < n {
            total += if code & (1 << bit) == 0 { 1 } else { -1 };
            bit += 1;
        }
        code += 1;
    }
    total
}

/// `Σ_x (Σ_i x_i)²`. Every coordinate contributes `x_i² = 1`, and every cross term cancels over the space, so the
/// answer is `n · 2^n` — and this function *computes* it rather than repeating it.
pub const fn sum_of_squared_sums(n: usize) -> i128 {
    let mut total = 0i128;
    let mut code = 0usize;
    while code < sequences(n) {
        let mut sum = 0i128;
        let mut bit = 0usize;
        while bit < n {
            sum += if code & (1 << bit) == 0 { 1 } else { -1 };
            bit += 1;
        }
        total += sum * sum;
        code += 1;
    }
    total
}

/// `Σ_x Σ_i (x_i − x̄)²`, multiplied by `n` so the sum stays integral: `n² − (Σ x_i)²` per sequence.
pub const fn deviations_times_n(n: usize) -> i128 {
    let mut total = 0i128;
    let mut code = 0usize;
    while code < sequences(n) {
        let mut sum = 0i128;
        let mut bit = 0usize;
        while bit < n {
            sum += if code & (1 << bit) == 0 { 1 } else { -1 };
            bit += 1;
        }
        total += (n as i128) * (n as i128) - sum * sum;
        code += 1;
    }
    total
}

/// The expectation of the sample mean over the whole space: `(Σ S) / (n · 2^n)`.
pub const fn expected_mean(n: usize) -> Frac {
    Frac::new(sum_of_sums(n), (n as i128) * (sequences(n) as i128))
}

/// The expectation of the variance with denominator `d`: `(Σ Σ (x_i − x̄)²) / (d · 2^n)`.
///
/// The numerator is held as `deviations_times_n / n`, so the denominator carries the extra `n`.
pub const fn expected_variance(n: usize, d: usize) -> Frac {
    Frac::new(
        deviations_times_n(n),
        (n as i128) * (d as i128) * (sequences(n) as i128),
    )
}

/// The sample mean is unbiased: its expectation over the whole space is the population mean, `0`.
///
/// ```
/// use maph::statistics::TheSampleMeanIsUnbiased;
///
/// let _ = TheSampleMeanIsUnbiased::witness();
/// ```
#[maph(subject = crate::subject::Statistics, const_check = true)]
pub struct TheSampleMeanIsUnbiased;

impl TheSampleMeanIsUnbiased {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut n = 1usize;
        while n <= 8 {
            // the space is non-empty, or an average over it is a division by zero
            assert!(
                sequences(n) >= 2,
                "a sample space of one point has no average"
            );
            // and the mean of the mean is the mean, over every sequence
            assert!(
                expected_mean(n).numerator() == 0,
                "the sample mean is biased"
            );
            n += 1;
        }
        Self
    }
}

/// The plug-in variance with denominator `n` is biased, and the `n − 1` version is not.
///
/// This is the pair every statistics course states and nobody evaluates: with `n` in the denominator the
/// expectation is `(n − 1)/n`, and with `n − 1` it is exactly the population variance, `1`.
///
/// ```
/// use maph::statistics::TheNSquaredDenominatorIsBiased;
///
/// let _ = TheNSquaredDenominatorIsBiased::witness();
/// ```
#[maph(subject = crate::subject::Statistics, const_check = true)]
pub struct TheNSquaredDenominatorIsBiased;

impl TheNSquaredDenominatorIsBiased {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut n = 2usize;
        while n <= 8 {
            // the plug-in variance divides by n and expects (n - 1)/n, exactly
            let biased = expected_variance(n, n);
            let stated = Frac::new((n - 1) as i128, n as i128);
            assert!(
                biased.numerator() * stated.denominator()
                    == stated.numerator() * biased.denominator(),
                "the plug-in variance is not (n-1)/n"
            );
            // and the n - 1 version is the population variance, 1, exactly
            let unbiased = expected_variance(n, n - 1);
            assert!(
                unbiased.numerator() == unbiased.denominator(),
                "the n-1 variance is not one"
            );
            // the two are not the same number, which is the whole point of the pair
            assert!(
                biased.numerator() * unbiased.denominator()
                    != unbiased.numerator() * biased.denominator(),
                "the two denominators agreed, so nothing was being distinguished"
            );
            n += 1;
        }
        Self
    }
}

/// The **empirical** Chebyshev bound: in any finite sample, the fraction of entries further than `k` empirical
/// standard deviations from the sample mean is at most `1/k²`.
///
/// This is the statement people reach for Monte Carlo to illustrate, and it does not need a coin: applied to the
/// uniform measure on the `n` sample values, Markov's inequality *is* the estimate, so every one of the `2^n`
/// sequences satisfies it exactly. The check is the same enumeration the other claims use, with the comparison
/// squared so no square root is needed.
///
/// ```
/// use maph::statistics::TheEmpiricalTailIsAtMostOneOverKSquared;
///
/// let _ = TheEmpiricalTailIsAtMostOneOverKSquared::witness();
/// ```
#[maph(subject = crate::subject::Statistics, const_check = true)]
pub struct TheEmpiricalTailIsAtMostOneOverKSquared;

impl TheEmpiricalTailIsAtMostOneOverKSquared {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut n = 2usize;
        while n <= 8 {
            let mut code = 0usize;
            while code < sequences(n) {
                // the sample, and its sum
                let mut sum = 0i128;
                let mut bit = 0usize;
                while bit < n {
                    sum += if code & (1 << bit) == 0 { 1 } else { -1 };
                    bit += 1;
                }
                // D = Σ (n·x_i − S)², so the empirical variance is D/n³ and the tail condition is
                // n(n·x_i − S)² ≥ k²D — every quantity an integer.
                let mut deviation = 0i128;
                let mut bit = 0usize;
                while bit < n {
                    let x = if code & (1 << bit) == 0 { 1i128 } else { -1 };
                    let scaled = (n as i128) * x - sum;
                    deviation += scaled * scaled;
                    bit += 1;
                }
                let mut k = 2usize;
                while k <= 4 {
                    let mut beyond = 0i128;
                    let mut bit = 0usize;
                    while bit < n {
                        let x = if code & (1 << bit) == 0 { 1i128 } else { -1 };
                        let scaled = (n as i128) * x - sum;
                        // the squared comparison, **strict**: (n·x_i − S)² > k²·D/n scaled by n. Non-strict would
                        // count every entry of a constant sample (D = 0), where the tail is empty by definition.
                        if (n as i128) * scaled * scaled > (k * k) as i128 * deviation {
                            beyond += 1;
                        }
                        bit += 1;
                    }
                    // beyond/n ≤ 1/k², cross-multiplied: beyond·k² ≤ n
                    assert!(
                        beyond * (k * k) as i128 <= n as i128,
                        "the empirical tail beat Chebyshev"
                    );
                    k += 1;
                }
                code += 1;
            }
            n += 1;
        }
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claims are `const`, so the build already ran them; these are the same bodies as tests, per the house rule
    /// that a claim is also a test.
    #[test]
    fn the_claims_evaluate() {
        let _ = TheSampleMeanIsUnbiased::witness();
        let _ = TheNSquaredDenominatorIsBiased::witness();
        let _ = TheEmpiricalTailIsAtMostOneOverKSquared::witness();
    }

    /// The three sums are the values the claims rest on, checked once against their closed forms.
    #[test]
    fn the_three_sums_are_what_the_closed_forms_say() {
        let mut n = 1usize;
        while n <= 8 {
            assert_eq!(sum_of_sums(n), 0, "n = {n}");
            assert_eq!(
                sum_of_squared_sums(n),
                (n as i128) * (sequences(n) as i128),
                "n = {n}"
            );
            assert_eq!(
                deviations_times_n(n),
                (n as i128) * (n as i128) * (sequences(n) as i128) - sum_of_squared_sums(n),
                "n = {n}"
            );
            n += 1;
        }
    }

    /// `Frac` normalises, so `(n − 1)/n` built two ways is the same value — what makes an exact comparison a proof
    /// rather than a coincidence of representation.
    #[test]
    fn a_rational_is_equal_to_itself_in_another_spelling() {
        assert_eq!(Frac::new(3, 4), Frac::new(6, 8));
        assert_eq!(Frac::new(-2, 4), Frac::new(-1, 2));
    }
}
