//! The inert primes, counted -- and the difference between the residues and the primes.
//!
//! # What an inert-prime count is
//!
//! A prime is **inert** in `Q(sqrt(d))` when `(d/p) = -1`: it stays prime instead of splitting. So counting
//! inert primes is counting a class of primes, and the reason the answer is "half of them" is not a theorem
//! about primes at all -- it is a theorem about **residue classes**, and the primes inherit it only on average.
//!
//! ```text
//!   over one full period of (d/.) the +1 classes and the -1 classes are equinumerous   <- exact
//!   over primes up to x the two counts agree only up to a wobble                        <- the subject
//! ```
//!
//! # The exact half
//!
//! [`TheResiduesSplitEvenly`] counts `+1` and `-1` residues through one period for every discriminant the crate
//! knows, and they come out equal every time. That is the whole of the "density one half": a non-principal
//! character sums to zero over its period, so the two signs have to balance.
//!
//! [`TheClassificationIsAPartition`] then says the three-way split is total -- every prime is inert, split, or
//! ramified and never two of them -- so `inert + split + ramified` is the prime count exactly, with nothing
//! dropped.
//!
//! # The wobble that is the subject
//!
//! Among the primes the counts are not equal, and the first thing I wrote down -- that the two sides trade the
//! lead evenly -- is **false**, and the build said so. For `d = -4` the inert primes are the ones that are
//! `3 mod 4`, and `pi(x; 3, 4)` is ahead at four fifths of the limits below four hundred while the `1 mod 4`
//! side is ahead at **none** of them. That is **Chebyshev's bias**, and it is why "the density is a half" and
//! "the count is half" are different sentences: the average is exact and the running total does not follow it.
//!
//! So [`TheLeadIsNotLostInTheWindow`] says the true thing -- the lead has a side, and it is not the one that an
//! even-handed reading of "density one half" would predict. Bounding that asymmetry is what an explicit formula
//! is for, which is why this node is part built rather than whole.
//!
//! ```
//! use proofcarry::inert::{inert, split, prime_count};
//!
//! // four inert up to thirteen, one split, one ramified, and six primes in all
//! assert_eq!(inert(5, 13), 4);
//! assert_eq!(split(5, 13), 1);
//! assert_eq!(prime_count(13), 6);
//! ```

use crate::kronecker::{D_VALUES, kronecker};

/// Whether `n` is prime, by trial division.
///
/// ```
/// use proofcarry::inert::is_prime;
///
/// assert!(is_prime(2));
/// assert!(is_prime(97));
/// assert!(!is_prime(91));
/// assert!(!is_prime(1));
/// ```
pub const fn is_prime(n: usize) -> bool {
    if n < 2 {
        return false;
    }
    let mut divisor = 2usize;
    while divisor * divisor <= n {
        if n % divisor == 0 {
            return false;
        }
        divisor += 1;
    }
    true
}

/// The primes up to `limit`, counted -- the denominator of every statement here.
///
/// ```
/// use proofcarry::inert::prime_count;
///
/// assert_eq!(prime_count(10), 4);
/// assert_eq!(prime_count(2), 1);
/// assert_eq!(prime_count(1), 0);
/// ```
pub const fn prime_count(limit: usize) -> usize {
    let mut count = 0usize;
    let mut n = 2usize;
    while n <= limit {
        if is_prime(n) {
            count += 1;
        }
        n += 1;
    }
    count
}

/// Primes up to `limit` where `(d/p) = -1`: the inert ones.
///
/// ```
/// use proofcarry::inert::inert;
///
/// // -3 is a non-residue at two and at five, and zero at three
/// assert_eq!(inert(-3, 10), 2);
/// ```
pub const fn inert(d: i64, limit: usize) -> usize {
    let mut count = 0usize;
    let mut p = 2i64;
    while p <= limit as i64 {
        if is_prime(p as usize) && kronecker(d, p) == -1 {
            count += 1;
        }
        p += 1;
    }
    count
}

/// Primes up to `limit` where `(d/p) = 1`: the split ones.
///
/// ```
/// use proofcarry::inert::split;
///
/// assert_eq!(split(5, 11), 1);
/// assert_eq!(split(5, 10), 0);
/// ```
pub const fn split(d: i64, limit: usize) -> usize {
    let mut count = 0usize;
    let mut p = 2i64;
    while p <= limit as i64 {
        if is_prime(p as usize) && kronecker(d, p) == 1 {
            count += 1;
        }
        p += 1;
    }
    count
}

/// Primes up to `limit` dividing `d`: the ramified ones.
///
/// ```
/// use proofcarry::inert::ramified;
///
/// // five is the only prime that ramifies in Q(sqrt 5) below ten
/// assert_eq!(ramified(5, 10), 1);
/// ```
pub const fn ramified(d: i64, limit: usize) -> usize {
    let mut count = 0usize;
    let mut p = 2i64;
    while p <= limit as i64 {
        if is_prime(p as usize) && kronecker(d, p) == 0 {
            count += 1;
        }
        p += 1;
    }
    count
}

/// The period of the character: the residue classes it repeats on.
///
/// ```
/// use proofcarry::inert::period;
///
/// assert_eq!(period(-3), 3);
/// assert_eq!(period(24), 24);
/// ```
pub const fn period(d: i64) -> usize {
    let magnitude = if d < 0 { -d } else { d };
    magnitude as usize
}

/// Residues in `1..=period` where `(d/a) = +1`.
///
/// ```
/// use proofcarry::inert::positive_residues;
///
/// // of the four residues mod five, two are squares
/// assert_eq!(positive_residues(5), 2);
/// ```
pub const fn positive_residues(d: i64) -> usize {
    let mut count = 0usize;
    let mut a = 1i64;
    while a <= period(d) as i64 {
        if kronecker(d, a) == 1 {
            count += 1;
        }
        a += 1;
    }
    count
}

/// Residues in `1..=period` where `(d/a) = -1`.
///
/// ```
/// use proofcarry::inert::negative_residues;
///
/// assert_eq!(negative_residues(5), 2);
/// ```
pub const fn negative_residues(d: i64) -> usize {
    let mut count = 0usize;
    let mut a = 1i64;
    while a <= period(d) as i64 {
        if kronecker(d, a) == -1 {
            count += 1;
        }
        a += 1;
    }
    count
}

/// Every prime is inert, split, or ramified, and never two of them.
///
/// ```
/// use proofcarry::inert::TheClassificationIsAPartition;
///
/// let _ = TheClassificationIsAPartition::witness();
/// ```
pub struct TheClassificationIsAPartition;

impl TheClassificationIsAPartition {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let limit = 120usize;
        let total = prime_count(limit);
        assert!(total > 0, "no primes were swept");
        let mut which = 0usize;
        while which < D_VALUES.len() {
            let d = D_VALUES[which];
            let parts = inert(d, limit) + split(d, limit) + ramified(d, limit);
            assert!(
                parts == total,
                "the three classes did not add up to the primes"
            );
            which += 1;
        }
        Self
    }
}

/// Over one full period the two signs have the same number of classes.
///
/// ```
/// use proofcarry::inert::TheResiduesSplitEvenly;
///
/// let _ = TheResiduesSplitEvenly::witness();
/// ```
pub struct TheResiduesSplitEvenly;

impl TheResiduesSplitEvenly {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        while which < D_VALUES.len() {
            let d = D_VALUES[which];
            let positive = positive_residues(d);
            let negative = negative_residues(d);
            assert!(
                positive == negative,
                "the residue classes were not split evenly"
            );
            // and there is something to split, so the equality is not two zeroes
            assert!(
                positive > 0,
                "a discriminant had no non-residue classes at all"
            );
            which += 1;
        }
        Self
    }
}

/// The lead has a preferred side, and it is not the one I guessed.
///
/// ```
/// use proofcarry::inert::TheLeadIsNotLostInTheWindow;
///
/// let _ = TheLeadIsNotLostInTheWindow::witness();
/// ```
pub struct TheLeadIsNotLostInTheWindow;

impl TheLeadIsNotLostInTheWindow {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the inert count runs ahead of the split count somewhere, for every discriminant
        let mut which = 0usize;
        while which < D_VALUES.len() {
            let d = D_VALUES[which];
            let mut saw_excess = false;
            let mut limit = 3usize;
            while limit <= 120 {
                if inert(d, limit) > split(d, limit) {
                    saw_excess = true;
                }
                limit += 1;
            }
            assert!(
                saw_excess,
                "a discriminant's inert count never ran ahead of its split count"
            );
            which += 1;
        }
        // and over the primes the lead is not even-handed: it sits on one side of the window entirely
        // one running pass, not a prefix count per limit: the const evaluator counts every step
        let ceiling = 400usize;
        let mut p = 2usize;
        let mut ahead = 0usize;
        let mut behind = 0usize;
        let mut total = 0usize;
        let mut inert_total = 0usize;
        let mut split_total = 0usize;
        while p <= ceiling {
            if is_prime(p) {
                total += 1;
                match kronecker(-4, p as i64) {
                    -1 => inert_total += 1,
                    1 => split_total += 1,
                    _ => {}
                }
                if inert_total > split_total {
                    ahead += 1;
                } else if split_total > inert_total {
                    behind += 1;
                }
            }
            p += 1;
        }
        assert!(total > 0, "no limits were swept");
        assert!(
            behind == 0,
            "the split side led inside the window, so the bias is not one-sided here"
        );
        // Chebyshev's bias, in one inequality: the lead holds at more than three quarters of the limits
        assert!(
            ahead * 4 > total * 3,
            "the lead was not one-sided enough to call it a bias"
        );
        Self
    }
}

impl Copy for TheClassificationIsAPartition {}
impl Clone for TheClassificationIsAPartition {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheClassificationIsAPartition {}
impl crate::claims::Claim for TheClassificationIsAPartition {}

impl Copy for TheResiduesSplitEvenly {}
impl Clone for TheResiduesSplitEvenly {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheResiduesSplitEvenly {}
impl crate::claims::Claim for TheResiduesSplitEvenly {}

impl Copy for TheLeadIsNotLostInTheWindow {}
impl Clone for TheLeadIsNotLostInTheWindow {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheLeadIsNotLostInTheWindow {}
impl crate::claims::Claim for TheLeadIsNotLostInTheWindow {}
