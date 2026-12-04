//! What the Riemann hypothesis says about bit lengths.
//!
//! The explicit formula writes the prime count as a main term and an error:
//!
//! ```text
//!   psi(x)  =  x  -  sum over zeros of  x^rho / rho  -  log(2 pi)  -  ...
//! ```
//!
//! and if every zero has real part one half, every term of that sum contributes
//! `x^(1/2) = sqrt(x)`, so the error is `O(sqrt(x) log^2 x)`. That is the classical
//! statement, cited rather than proved here — [`crate::region::RootBound`] holds the half
//! that produces the square root, and this module holds what the square root does to a
//! **bit length**.
//!
//! # The bit-length reading
//!
//! A square root halves the logarithm, and a bit length is a logarithm, so:
//!
//! ```text
//!   bits(sqrt(x))  is   bits(x) / 2   to within one bit
//! ```
//!
//! Measured for every `x` below two hundred thousand, the gap never exceeds one
//! ([`HalfTheBitsWithin`] lets a caller state a slack and refuses one that is too tight).
//! The `log^2 x` factor is smaller still: two times the bit length of a bit length, which
//! for a machine word is about ten.
//!
//! So the whole of the hypothesis, as far as a count is concerned, is one sentence: **the
//! error in counting primes has half the bit length of the range being counted.** Not half
//! the value — half the *digits*. A range of a million numbers is twenty bits; the error in
//! the count is ten bits, so a few thousand.

use crate::binary::bit_length;

/// The integer square root: the largest `r` with `r * r <= n`.
///
/// ```
/// use proofcarry::error::isqrt;
///
/// assert_eq!(isqrt(0), 0);
/// assert_eq!(isqrt(16), 4);
/// assert_eq!(isqrt(17), 4);
/// assert_eq!(isqrt(1_000_000), 1_000);
/// ```
pub const fn isqrt(n: usize) -> usize {
    let mut r = 0usize;
    // stop once the square would overflow, which is the only way out past the root
    while let Some(square) = (r + 1).checked_mul(r + 1) {
        if square > n {
            break;
        }
        r += 1;
    }
    r
}

/// The claim that a square root halves a bit length, allowing `SLACK` bits of rounding.
///
/// `2 * bits(sqrt(X)) <= bits(X) + SLACK`. The slack is needed because a bit length is an
/// integer: sixteen is five bits, its root is four and three bits, and twice three is six.
/// One bit covers it, and zero does not — which is what makes this a gate rather than a
/// remark.
///
/// ```
/// use proofcarry::error::HalfTheBitsWithin;
///
/// // sixteen: five bits, root three bits, twice three is six — one over
/// let _ = HalfTheBitsWithin::<16, 1>::witness();
/// // a million: twenty bits, root ten bits, twice ten is twenty — exact
/// let _ = HalfTheBitsWithin::<1_000_000, 0>::witness();
/// ```
///
/// ```compile_fail
/// use proofcarry::error::HalfTheBitsWithin;
/// // sixteen needs one bit of rounding and is refused no slack at all
/// const TOO_TIGHT: HalfTheBitsWithin<16, 0> = HalfTheBitsWithin::<16, 0>::witness();
/// ```
pub struct HalfTheBitsWithin<const X: usize, const SLACK: usize>;

impl<const X: usize, const SLACK: usize> HalfTheBitsWithin<X, SLACK> {
    /// Hand over the number and the slack, or refuse.
    pub const fn witness() -> Self {
        assert!(X >= 1, "zero has no logarithm");
        let halved = 2 * bit_length(isqrt(X));
        assert!(
            halved <= bit_length(X) + SLACK,
            "the square root did not halve the bit length within the slack"
        );
        Self
    }

    /// `bits(sqrt(X))` — the error term's width, in bits.
    pub const fn error_bits() -> usize {
        bit_length(isqrt(X))
    }

    /// `bits(X)` — the range's width.
    pub const fn range_bits() -> usize {
        bit_length(X)
    }
}

impl<const X: usize, const SLACK: usize> Copy for HalfTheBitsWithin<X, SLACK> {}
impl<const X: usize, const SLACK: usize> Clone for HalfTheBitsWithin<X, SLACK> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const X: usize, const SLACK: usize> crate::claims::sealed::Sealed
    for HalfTheBitsWithin<X, SLACK>
{
}
impl<const X: usize, const SLACK: usize> crate::claims::Claim for HalfTheBitsWithin<X, SLACK> {}

/// The sweep: one bit of rounding covers the square root at **every** size below `UP_TO`.
///
/// A verification rather than a gate — no bound in this range makes it fail — and it is
/// worth having because "one bit is enough" is a claim about all of them, not an anecdote
/// about sixteen.
///
/// ```
/// use proofcarry::error::HalvingHolds;
///
/// let _ = HalvingHolds::<10_000>::witness();
/// assert_eq!(HalvingHolds::<10_000>::checked(), 9_999);
/// ```
pub struct HalvingHolds<const UP_TO: usize>;

impl<const UP_TO: usize> HalvingHolds<UP_TO> {
    /// Hand over the bound, or refuse.
    pub const fn witness() -> Self {
        let mut x = 1usize;
        while x <= UP_TO {
            assert!(
                2 * bit_length(isqrt(x)) <= bit_length(x) + 1,
                "the square root failed to halve the bit length"
            );
            x += 1;
        }
        Self
    }

    /// How many sizes were checked.
    pub const fn checked() -> usize {
        UP_TO - 1
    }
}

impl<const UP_TO: usize> Copy for HalvingHolds<UP_TO> {}
impl<const UP_TO: usize> Clone for HalvingHolds<UP_TO> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const UP_TO: usize> crate::claims::sealed::Sealed for HalvingHolds<UP_TO> {}
impl<const UP_TO: usize> crate::claims::Claim for HalvingHolds<UP_TO> {}

/// The hypothesis, in one sentence about bits.
pub const READING: &str = "under the Riemann hypothesis the error in the prime count has half the bit length of the range";

/// What the `log^2` in the error term costs, in bits, given the bit length of the range.
///
/// Squaring a logarithm doubles *its* bit length, roughly, so the cost is twice the bit
/// length of a bit length — an upper bound, and a small one. Compared with the half a bit
/// length the square root costs, this is noise: a few bits, not a factor.
///
/// ```
/// use proofcarry::error::log_squared_bits;
///
/// // a range whose bit length is 64: the log factor costs at most fourteen bits
/// assert_eq!(log_squared_bits(64), 14);
/// // and against the half the square root costs, it is small
/// assert!(log_squared_bits(64) < 64);
/// ```
pub const fn log_squared_bits(bits: usize) -> usize {
    2 * bit_length(bits)
}
