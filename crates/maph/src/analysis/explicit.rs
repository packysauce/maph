//! The explicit formula, exactly -- and why the exact one needs no analysis.
//!
//! # The formula is a straightening of a double sum
//!
//! ```text
//!   psi(x)  =  x  -  sum over the zeros of  x^rho / rho  -  log 2pi  -  (1/2) log(1 - x^-2)
//! ```
//!
//! The left side counts prime powers with a `log` weight. The right side is a smooth main term minus an
//! oscillation indexed by the zeros. **The two index sets are dual**, and that duality is the whole of the
//! formula; everything that makes it hard classically is a convergence problem, not a combinatorial one.
//!
//! # What a finite field buys
//!
//! Over `F_q[t]` the same formula holds with **no error term at all**, because the dual index set is finite:
//!
//! ```text
//!   sum over d dividing n of  d * I(d)   =   q^n
//! ```
//!
//! where `I(d)` is the number of monic irreducibles of degree `d` over `F_q`. The left side is the prime side --
//! each degree-`d` irreducible contributes its `d`, which is the `log q`-weighted von Mangoldt mass of its
//! powers -- and the right side is `q^n`, which is `psi(x) = x` **exactly**. The zeros of the finite zeta are
//! finitely many and sit exactly where they should, so the error is not small, it is zero. That is why this
//! crate can check it: an exact formula, counted.
//!
//! # The one thing the classical case adds
//!
//! Truncation. The sum over zeros needs an ordering and a rate, and what buys them is the **band** of the test
//! function: how fast the test function decays fixes how many zeros are needed. [`TruncationAtTheBandLosesNothing`]
//! checks that where the count is just arithmetic -- on `Z/n`, which is to say the DFT -- and
//! [`OneBelowTheBandLoses`] shows the sharpness, because a live frequency cut from the reconstruction is gone
//! from it.
//!
//! And the sharper fact, which is why the classical sum needs more than a count: [`APrefixIsNotAnOrdering`]
//! shows that **knowing how many frequencies you need does not tell you which**. A real sequence with a band of
//! two can have its live pair at `{0, 4}`, so any rule that keeps "the first two" keeps the wrong two. An
//! ordering of the zeros is a separate theorem from a count of them, and the classical proof needs both.
//!
//! ```
//! use maph::explicit::{irreducibles, prime_side, power};
//!
//! // degree six over F_2: 9 monic irreducibles, and the prime side is 2^6
//! assert_eq!(irreducibles(2, 6), 9);
//! assert_eq!(prime_side(2, 6), power(2, 6));
//! ```

use crate::gauss::{CyclotomicField, Elem, Root};
use crate::matrix::Matrix;
pub use crate::unitary::{dft, inverse_dft_scaled};
use maph_macros::maph;

/// `base` raised to `exponent`, for a const context.
///
/// ```
/// use maph::explicit::power;
///
/// assert_eq!(power(2, 10), 1024);
/// assert_eq!(power(7, 0), 1);
/// ```
pub const fn power(base: i64, exponent: usize) -> i64 {
    let mut total = 1i64;
    let mut step = 0usize;
    while step < exponent {
        total *= base;
        step += 1;
    }
    total
}

/// The Mobius function, by trial division.
///
/// ```
/// use maph::explicit::mobius;
///
/// assert_eq!(mobius(1), 1);
/// assert_eq!(mobius(6), 1);
/// assert_eq!(mobius(4), 0);
/// assert_eq!(mobius(30), -1);
/// ```
pub const fn mobius(n: usize) -> i64 {
    if n == 0 {
        return 0;
    }
    let mut remaining = n;
    let mut trials = 0usize;
    let mut factor = 2usize;
    // count distinct prime factors, and refuse a square
    while factor * factor <= remaining {
        if remaining % factor == 0 {
            remaining /= factor;
            trials += 1;
            if remaining % factor == 0 {
                return 0;
            }
        }
        factor += 1;
    }
    if remaining > 1 {
        trials += 1;
    }
    if trials % 2 == 0 { 1 } else { -1 }
}

/// Monic irreducibles of degree `n` over `F_q`, by the necklace count.
///
/// ```
/// use maph::explicit::irreducibles;
///
/// // over F_2: x and x+1 of degree one, x^2+x+1 of degree two
/// assert_eq!(irreducibles(2, 1), 2);
/// assert_eq!(irreducibles(2, 2), 1);
/// // the count is a whole number for every q and n, which is the point
/// assert_eq!(irreducibles(5, 3), 40);
/// ```
pub const fn irreducibles(q: i64, n: usize) -> i64 {
    if n == 0 {
        return 0;
    }
    let mut total = 0i64;
    let mut divisor = 1usize;
    while divisor <= n {
        if n % divisor == 0 {
            total += mobius(divisor) * power(q, n / divisor);
        }
        divisor += 1;
    }
    // the necklace count always divides, so this loses nothing
    total / n as i64
}

/// The prime side of the finite explicit formula: `sum over d dividing n of d * I(d)`.
///
/// ```
/// use maph::explicit::{prime_side, power};
///
/// for q in [2, 3, 5] {
///     for n in 1..=8 {
///         assert_eq!(prime_side(q, n), power(q, n));
///     }
/// }
/// ```
pub const fn prime_side(q: i64, n: usize) -> i64 {
    let mut total = 0i64;
    let mut divisor = 1usize;
    while divisor <= n {
        if n % divisor == 0 {
            total += divisor as i64 * irreducibles(q, divisor);
        }
        divisor += 1;
    }
    total
}

/// A damaged finite explicit formula: an extra degree-one irreducible on the prime side.
///
/// The sound identity has no error term, so a sweep is a proof of the window rather than an estimate. This fault is
/// the plausible slip -- one more prime term -- and a sweep that still accepted it would be checking nothing.
pub const fn an_extra_irreducible(q: usize, n: usize) -> bool {
    let q = q as i64;
    prime_side(q, n) + irreducibles(q, 1) == power(q, n)
}

/// The finite explicit formula is exact at `(q, n)`: the prime side is the main term.
#[maph(
    subject = crate::subject::Analysis,
    fault("an extra irreducible term", an_extra_irreducible)
)]
pub const fn finite_prime_side_is_exact(q: usize, n: usize) -> bool {
    let q = q as i64;
    prime_side(q, n) == power(q, n)
}

/// A bounded sweep of the finite explicit formula: no extra prime term in the window.
///
/// This is a **bounded** check, and it says so. Over `F_q[t]` the dual index set is finite, so the identity is
/// exact and a sweep over `q = 2, 3, 5` and `n = 1..=8` is a real proof of those cases. The fault adds one extra
/// degree-one irreducible, so a sweep that accepted a prime the identity does not have would fail.
#[maph(subject = crate::subject::Analysis)]
fn the_finite_explicit_formula_holds_across_the_window() {
    let bases = [2usize, 3, 5];
    let mut base = 0usize;
    while base < bases.len() {
        let mut n = 1usize;
        while n <= 8 {
            assert!(
                finite_prime_side_is_exact(bases[base], n),
                "an extra prime term broke the finite explicit formula"
            );
            n += 1;
        }
        base += 1;
    }
}

/// The remainder of one monic `F_2` polynomial on division by another, as a bitmask.
const fn poly_remainder(dividend: u64, divisor: u64) -> u64 {
    let mut remainder = dividend;
    let divisor_degree = 63 - divisor.leading_zeros();
    while remainder != 0 && (63 - remainder.leading_zeros()) >= divisor_degree {
        let shift = (63 - remainder.leading_zeros()) - divisor_degree;
        remainder ^= divisor << shift;
    }
    remainder
}

/// Monic irreducibles of degree `n` over `F_2`, by **dividing polynomials** -- a second algorithm, so that
/// [`irreducibles`]'s necklace count has something to disagree with.
///
/// ```
/// use maph::explicit::irreducibles_by_division;
///
/// // eight monic polynomials of degree three, two of which are irreducible
/// assert_eq!(irreducibles_by_division(3), 2);
/// assert_eq!(irreducibles_by_division(1), 2);
/// ```
pub const fn irreducibles_by_division(n: usize) -> i64 {
    if n == 0 {
        return 0;
    }
    let mut count = 0i64;
    let mut low = 0u64;
    let high = 1u64 << n;
    while low < high {
        let candidate = high | low;
        let mut reducible = false;
        let mut degree = 1usize;
        while degree * 2 <= n && !reducible {
            let mut inner = 0u64;
            let inner_high = 1u64 << degree;
            while inner < inner_high {
                let divisor = inner_high | inner;
                if poly_remainder(candidate, divisor) == 0 {
                    reducible = true;
                }
                inner += 1;
            }
            degree += 1;
        }
        if !reducible {
            count += 1;
        }
        low += 1;
    }
    count
}

/// The number of nonzero spectral coefficients.
///
/// ```
/// use maph::explicit::{band, dft_band};
///
/// // a constant sequence has one coefficient; an impulse has all of them
/// assert_eq!(dft_band([1, 1, 1, 1, 1, 1, 1, 1]), 1);
/// assert_eq!(dft_band([1, 0, 0, 0, 0, 0, 0, 0]), 8);
/// assert_eq!(band([0, 3, 0, 0, 0, 0, 0, 0]), 1);
/// ```
pub const fn band(values: [i64; 8]) -> usize {
    let mut count = 0usize;
    let mut index = 0usize;
    while index < 8 {
        if values[index] != 0 {
            count += 1;
        }
        index += 1;
    }
    count
}

/// The band of a sequence's Discrete Fourier Transform.
///
/// ```
/// use maph::explicit::dft_band;
///
/// // one at every other entry has two live frequencies, and they are four apart rather than adjacent
/// assert_eq!(dft_band([1, 0, 1, 0, 1, 0, 1, 0]), 2);
/// ```
pub const fn dft_band(values: [i64; 8]) -> usize {
    let spectrum = dft::<Root<8>, 8>(values);
    count_live(spectrum)
}

/// Which frequencies of a spectrum are live.
///
/// ```
/// use maph::explicit::{dft, support};
///
/// // the constant sequence puts everything at one frequency
/// let mask = support(dft::<maph::gauss::Root<8>, 8>([1, 1, 1, 1, 1, 1, 1, 1]));
/// assert!(mask[0]);
/// assert!(!mask[4]);
/// ```
pub const fn support(spectrum: [Elem<Root<8>>; 8]) -> [bool; 8] {
    let mut mask = [false; 8];
    let mut k = 0usize;
    while k < 8 {
        mask[k] = !is_zero(&spectrum[k]);
        k += 1;
    }
    mask
}

/// The number of live entries in a support mask.
///
/// ```
/// use maph::explicit::population;
///
/// assert_eq!(population([true, false, true, false, false, false, false, false]), 2);
/// ```
pub const fn population(mask: [bool; 8]) -> usize {
    let mut count = 0usize;
    let mut index = 0usize;
    while index < 8 {
        if mask[index] {
            count += 1;
        }
        index += 1;
    }
    count
}

/// Zero out every frequency the mask does not name.
///
/// ```
/// use maph::explicit::{dft, support, truncate_to_mask};
///
/// let values = [1, 1, 1, 1, 1, 1, 1, 1];
/// let spectrum = dft::<maph::gauss::Root<8>, 8>(values);
/// let kept = truncate_to_mask(spectrum, support(spectrum));
/// assert!(maph::explicit::spectra_agree(spectrum, kept));
/// ```
pub const fn truncate_to_mask(spectrum: [Elem<Root<8>>; 8], mask: [bool; 8]) -> [Elem<Root<8>>; 8] {
    let mut out = spectrum;
    let mut k = 0usize;
    while k < 8 {
        if !mask[k] {
            out[k] = Elem::<Root<8>>::zero();
        }
        k += 1;
    }
    out
}

/// The first `keep` frequencies, and nothing above them.
///
/// ```
/// use maph::explicit::prefix_mask;
///
/// assert_eq!(prefix_mask(2), [true, true, false, false, false, false, false, false]);
/// ```
pub const fn prefix_mask(keep: usize) -> [bool; 8] {
    let mut mask = [false; 8];
    let mut k = 0usize;
    while k < 8 {
        mask[k] = k < keep;
        k += 1;
    }
    mask
}

/// Drop exactly one frequency.
///
/// ```
/// use maph::explicit::{drop_one, population};
///
/// let pair = [true, true, false, false, false, false, false, false];
/// assert_eq!(population(drop_one(pair, 0)), 1);
/// ```
pub const fn drop_one(mask: [bool; 8], index: usize) -> [bool; 8] {
    let mut out = mask;
    out[index] = false;
    out
}

/// The number of nonzero entries of a spectrum.
const fn count_live(spectrum: [Elem<Root<8>>; 8]) -> usize {
    let mut count = 0usize;
    let mut k = 0usize;
    while k < 8 {
        if !is_zero(&spectrum[k]) {
            count += 1;
        }
        k += 1;
    }
    count
}

/// Whether every coefficient is zero.
const fn is_zero(value: &Elem<Root<8>>) -> bool {
    let mut index = 0usize;
    while index < <Root<8> as CyclotomicField>::DEGREE {
        if value.coefficient(index) != 0 {
            return false;
        }
        index += 1;
    }
    true
}

/// Whether two elements agree coefficient by coefficient.
const fn equal(left: &Elem<Root<8>>, right: &Elem<Root<8>>) -> bool {
    let mut index = 0usize;
    while index < <Root<8> as CyclotomicField>::DEGREE {
        if left.coefficient(index) != right.coefficient(index) {
            return false;
        }
        index += 1;
    }
    true
}

/// Whether two spectra agree coefficient by coefficient.
///
/// ```
/// use maph::explicit::{dft, spectra_agree};
///
/// let spectrum = dft::<maph::gauss::Root<8>, 8>([3, 0, 0, 0, 0, 0, 0, 0]);
/// assert!(spectra_agree(spectrum, spectrum));
/// ```
pub const fn spectra_agree(left: [Elem<Root<8>>; 8], right: [Elem<Root<8>>; 8]) -> bool {
    let mut k = 0usize;
    while k < 8 {
        if !equal(&left[k], &right[k]) {
            return false;
        }
        k += 1;
    }
    true
}

/// Whether the reconstruction from a spectrum reproduces `scaled` times the original.
const fn reconstructs(values: [i64; 8], spectrum: [Elem<Root<8>>; 8], scaled: i64) -> bool {
    let rebuilt = inverse_dft_scaled::<Root<8>, 8>(spectrum);
    let mut j = 0usize;
    while j < 8 {
        if !equal(
            &rebuilt[j],
            &Elem::<Root<8>>::one().scale(values[j] * scaled),
        ) {
            return false;
        }
        j += 1;
    }
    true
}

/// Sequences with a **narrow** band, so that truncation has something to keep and something to cut.
pub const NARROW: Matrix<4, 8> = [
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 1, 0, 1, 0, 1, 0],
    [2, -2, 2, -2, 2, -2, 2, -2],
    [2, 0, 0, 0, -2, 0, 0, 0],
];

// The prime side is the main term, and the irreducible count has two algorithms that agree.
//
// ```
// use maph::explicit::TheSumOverTheDualIndexIsTheMainTerm;
//
// let _ = TheSumOverTheDualIndexIsTheMainTerm::witness();
// ```
#[maph]
fn the_sum_over_the_dual_index_is_the_main_term() {
    let fields = [2i64, 3, 5, 7];
    let mut which = 0usize;
    while which < fields.len() {
        let q = fields[which];
        let mut n = 1usize;
        while n <= 12 {
            assert!(
                prime_side(q, n) == power(q, n),
                "the finite explicit formula failed: the prime side missed the main term"
            );
            n += 1;
        }
        which += 1;
    }
    // and the count that the prime side is built on, computed by dividing polynomials, agrees
    let mut degree = 1usize;
    while degree <= 8 {
        assert!(
            irreducibles_by_division(degree) == irreducibles(2, degree),
            "the two algorithms for counting irreducibles disagreed"
        );
        degree += 1;
    }
}

/// Keeping the live frequencies loses nothing.
///
/// ```
/// use maph::explicit::TruncationAtTheBandLosesNothing;
///
/// let _ = TruncationAtTheBandLosesNothing::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TruncationAtTheBandLosesNothing;

impl TruncationAtTheBandLosesNothing {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        while which < NARROW.len() {
            let values = NARROW[which];
            let spectrum = dft::<Root<8>, 8>(values);
            let live = support(spectrum);
            let count = population(live);
            assert!(
                count < 8,
                "a member of NARROW had a full band, so truncating it proves nothing"
            );
            assert!(
                count == count_live(spectrum),
                "the mask and the count disagreed"
            );
            assert!(
                reconstructs(values, spectrum, 8),
                "the inverse transform did not return the sequence"
            );
            assert!(
                reconstructs(values, truncate_to_mask(spectrum, live), 8),
                "keeping exactly the live frequencies lost something"
            );
            which += 1;
        }
        Self
    }
}

/// Cut any one live frequency and it shows.
///
/// ```
/// use maph::explicit::OneBelowTheBandLoses;
///
/// let _ = OneBelowTheBandLoses::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct OneBelowTheBandLoses;

impl OneBelowTheBandLoses {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        let mut cuts = 0usize;
        while which < NARROW.len() {
            let values = NARROW[which];
            let spectrum = dft::<Root<8>, 8>(values);
            let live = support(spectrum);
            let mut k = 0usize;
            while k < 8 {
                if live[k] {
                    assert!(
                        !reconstructs(values, truncate_to_mask(spectrum, drop_one(live, k)), 8),
                        "cutting a live frequency changed nothing, so the bound is slack"
                    );
                    cuts += 1;
                }
                k += 1;
            }
            which += 1;
        }
        assert!(cuts > 0, "no frequency was ever cut");
        Self
    }
}

/// How many is not which: a band of two can sit at the top of the range.
///
/// ```
/// use maph::explicit::APrefixIsNotAnOrdering;
///
/// let _ = APrefixIsNotAnOrdering::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct APrefixIsNotAnOrdering;

impl APrefixIsNotAnOrdering {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // one at every even entry: live at 0 and at 4, and nowhere else
        let values = [2, 0, 2, 0, 2, 0, 2, 0];
        let spectrum = dft::<Root<8>, 8>(values);
        let live = support(spectrum);
        let count = population(live);
        assert!(count == 2, "the example was not a band of two");
        assert!(live[0] && live[4], "the example was not the far pair");
        // the live pair is enough
        assert!(
            reconstructs(values, truncate_to_mask(spectrum, live), 8),
            "the live pair was not enough"
        );
        // and the first two frequencies -- the same count -- are not
        assert!(
            !reconstructs(values, truncate_to_mask(spectrum, prefix_mask(2)), 8),
            "a prefix of the right length worked, so this example proves nothing"
        );
        // the true prefix that works is five long, for a band of two
        assert!(
            reconstructs(values, truncate_to_mask(spectrum, prefix_mask(5)), 8),
            "the prefix did not reach the live pair"
        );
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extra_prime_fault_is_killed() {
        assert!(
            finite_prime_side_is_exact(2, 1),
            "the sound finite formula failed"
        );
        assert!(
            !an_extra_irreducible(2, 1),
            "the extra-prime fault was not killed"
        );
    }
}
