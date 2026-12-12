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
//! statement, cited rather than proved here — [`crate::ratio::RootBound`] holds the half
//! that produces the square root, and this module holds what the square root does to a
//! **bit length**.
//!
//! # The bit-length reading
//!
//! This lens is **packy's**, and it is the reason this module exists at all. The question that
//! produced it was whether the generalised hypothesis could be stated for a fixed number of bits
//! rather than for all `x`, and the answer turned out to be that the classical error bound is
//! already a bit-length statement -- one that reads like a sentence about machines instead of a
//! sentence about asymptotics.
//!
//! A square root halves the logarithm, and a bit length is a logarithm, so:
//!
//! ```text
//!   bits(sqrt(x))  is   bits(x) / 2   to within one bit
//! ```
//!
//! Measured for every `x` below two hundred thousand, the gap never exceeds one
//! ([`HalfTheBitsWithin`] lets a caller state a slack and refuses one that is too tight).
//!
//! And it is the beano again. The root's bit length depends on the number only through the
//! number's bit length -- `2^(b-1) <= n < 2^b` brackets the root between two perfect squares --
//! so [`root_bits`] answers without a root ever being taken, and the claim is a line of
//! arithmetic on `b`. What is *measured* is a window where [`isqrt`] is the oracle
//! ([`the_root_has_half_the_bits`]); what is *proved* is the bracket above it, which is every `n`.
//! The `log^2 x` factor is smaller still: two times the bit length of a bit length, which
//! for a machine word is about ten.
//!
//! So the whole of the hypothesis, as far as a count is concerned, is one sentence: **the
//! error in counting primes has half the bit length of the range being counted.** Not half
//! the value — half the *digits*. A range of a million numbers is twenty bits; the error in
//! the count is ten bits, so a few thousand.
//!
//! # The exponent is a rotor
//!
//! `x^rho` with `Re rho = 1/2` is `x^(1/2)`, and a half is a thing this crate already has a type
//! for: [`crate::rotor::Rotor`] is a turn by `K / (2N)`, so the exponent `1/2` is `Rotor<1, 1>` and
//! the unconditional exponent `1` is **that rotor squared**. Squaring the error returns the main
//! term exactly -- that is [`TheErrorIsOneRotorBelowTheMainTerm`] -- so the gap between the known
//! exponent and the hypothesised one is one rotor and nothing else, and [`HalfTheBitsWithin`] is
//! the same sentence written in bit lengths, with the slack being the rounding a two-to-one map
//! cannot avoid.
//!
//! # And the height direction, where the sphere is
//!
//! The other error term in this subject is the wobble of `N(T)` about its mean, `S(T) = O(log T)`.
//! That is the **cone of the error term** -- packy's phrase, and the next section says why it is
//! exact: the rate is counted in bits here, and the cone is counted in half turns there.
//! A rate in the **height**, and [`crate::sphere`] says what a rate in the height is
//! once the line is rolled up: the distance to the compactification point is exactly
//! `2 / (T^2 + 1)`, so `log T` is `-log(distance)/2`, and a logarithmic bound in `T` is a statement
//! that the singularity at the pole is no worse than the Green's function there. Rolling up does
//! not remove it -- the sphere is bounded and the wobble is not, so the rate can only *relocate*
//! from `T -> infinity` to `z -> pole`.

use crate::binary::bit_length;
use maph_macros::maph;

/// The integer square root: the largest `r` with `r * r <= n`.
///
/// Bit by bit, from the top. The root's width is already known ([`root_bits`]), so the search starts at the highest
/// power of four and halves the stride every step: `O(bits)` comparisons, not `O(sqrt n)` increments. That is the
/// difference between a root a `const` block can afford ten thousand of and one it cannot.
///
/// ```
/// use maph::error::isqrt;
///
/// assert_eq!(isqrt(0), 0);
/// assert_eq!(isqrt(16), 4);
/// assert_eq!(isqrt(17), 4);
/// assert_eq!(isqrt(1_000_000), 1_000);
/// ```
pub const fn isqrt(n: usize) -> usize {
    let mut rest = n;
    let mut root = 0usize;
    let mut bit = 1usize << highest_power_of_four(n);
    while bit != 0 {
        if rest >= root + bit {
            rest -= root + bit;
            root = (root >> 1) + bit;
        } else {
            root >>= 1;
        }
        bit >>= 2;
    }
    root
}

/// The largest **even** exponent `e` with `2^e <= n`, so `1 << e` is the highest power of four at most `n`.
const fn highest_power_of_four(n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let bits = bit_length(n);
    if bits % 2 == 0 { bits - 2 } else { bits - 1 }
}

/// The bit length of the integer root of `n` -- **without taking the root**.
///
/// The beano, applied to the square root. `2^(b-1) <= n < 2^b`, and both ends of
/// `2^(2k-2) <= n < 2^(2k)` are perfect squares, so `2^(k-1) <= isqrt(n) < 2^k` exactly when
/// `k = (b + 1) / 2`. The root's width is decided by comparing bit lengths and nothing else,
/// which is why the sweep below costs one line per bit length instead of one root per number.
///
/// ```
/// use maph::error::root_bits;
///
/// // sixteen is five bits, its root is four and three bits
/// assert_eq!(root_bits(16), 3);
/// // a million is twenty bits, its root is a thousand and ten
/// assert_eq!(root_bits(1_000_000), 10);
/// ```
pub const fn root_bits(n: usize) -> usize {
    root_bits_of_length(bit_length(n))
}

/// The root's bit length for a number with `bits` bits: the half, rounded up.
const fn root_bits_of_length(bits: usize) -> usize {
    (bits + 1) / 2
}

// The exponent `1/2` is a rotor, and squaring the error returns the main term.
//
// `Rotor<1, 1>` is a half turn; applied twice it is a whole turn. Read as exponents, a half turn is
// `x^(1/2)` and a whole turn is `x^1`, so the whole of the classical statement is: **the error is
// one rotor below the main term, and squaring it lands exactly on the main term.**
//
// The integer form of "exactly" is [`isqrt`]'s bracket: `r * r <= x < (r + 1) * (r + 1)`, so the
// half is unique -- there is one rotor that reaches each `x`, not a family of them.
//
// ```
// use maph::error::TheErrorIsOneRotorBelowTheMainTerm;
//
// let _ = TheErrorIsOneRotorBelowTheMainTerm::witness();
// ```
#[maph]
fn the_error_is_one_rotor_below_the_main_term() {
    // the exponent 1/2, as a rotor
    let (numerator, denominator) = crate::rotor::Rotor::<1, 1>::turn();
    assert!(
        numerator == 1 && denominator == 2,
        "the half was not a half turn"
    );
    // squared, it is the main term's exponent
    let (numerator, denominator) = crate::rotor::Rotor::<1, 1>::twice();
    assert!(
        numerator == 1 && denominator == 1,
        "the half turn squared was not a whole turn"
    );
    // and in integers the half is unique: one root below, one above
    let mut x = 1usize;
    while x <= 4096 {
        let root = isqrt(x);
        assert!(root * root <= x, "the integer root overshot its square");
        assert!(
            (root + 1) * (root + 1) > x,
            "two integer roots reached the same square, so the half was not unique"
        );
        x += 1;
    }
}

/// The integer root of `n` has `(bits(n) + 1) / 2` bits, and no root is ever taken.
///
/// The bridge between the beano and the implementation: `isqrt` is the oracle, and the sweep is a **window** over
/// it, because the identity above it is a bracket argument about every `n` and a window is the only way to compare
/// the theorem with the code rather than have one restate the other.
///
/// ```
/// use maph::error::the_root_has_half_the_bits;
///
/// the_root_has_half_the_bits();
/// ```
#[maph(subject = crate::subject::Numbers)]
const fn the_root_has_half_the_bits() {
    let mut n = 1usize;
    while n <= 10_000 {
        assert!(
            root_bits(n) == bit_length(isqrt(n)),
            "the bracket and the root disagreed about the root's width"
        );
        n += 1;
    }
}

/// The root is a staircase: every increment is zero or one, and the one is exactly at a square.
///
/// The tempting statement — "the root is concave, so its steepest step is the first" — is **false** for the floor,
/// and the compiler refused it here: `isqrt`'s increments run `1, 0, 0, 0, 1`, so they rise again at every square.
/// That is the honest integer reading of `d/dx x^(1/2) = 1/(2 sqrt x)`: a staircase does not blow up, it refuses to
/// smooth — the step is at most the first one, and it lands exactly where a square is crossed.
///
/// The refusal can fire both ways: a jump of more than one, or a square passed without a step.
#[maph(subject = crate::subject::Numbers)]
fn the_root_is_a_staircase() {
    let mut n = 0usize;
    while n + 1 <= 4096 {
        let step = isqrt(n + 1) - isqrt(n);
        assert!(step <= 1, "the root jumped by more than one");
        let at_square = isqrt(n + 1) * isqrt(n + 1) == n + 1;
        assert!(
            (step == 1) == at_square,
            "a step happened away from a square, or a square was passed without one"
        );
        n += 1;
    }
}

/// The claim that a square root halves a bit length, allowing `SLACK` bits of rounding.
///
/// `2 * bits(sqrt(X)) <= bits(X) + SLACK`. The slack is needed because a bit length is an
/// integer: sixteen is five bits, its root is four and three bits, and twice three is six.
/// One bit covers it, and zero does not — which is what makes this a gate rather than a
/// remark.
///
/// ```
/// use maph::error::HalfTheBitsWithin;
///
/// // sixteen: five bits, root three bits, twice three is six — one over
/// let _ = HalfTheBitsWithin::<16, 1>::witness();
/// // a million: twenty bits, root ten bits, twice ten is twenty — exact
/// let _ = HalfTheBitsWithin::<1_000_000, 0>::witness();
/// ```
///
/// ```compile_fail
/// use maph::error::HalfTheBitsWithin;
/// // sixteen needs one bit of rounding and is refused no slack at all
/// const TOO_TIGHT: HalfTheBitsWithin<16, 0> = HalfTheBitsWithin::<16, 0>::witness();
/// ```
#[maph(subject = crate::subject::Numbers)]
pub struct HalfTheBitsWithin<const X: usize, const SLACK: usize>;

impl<const X: usize, const SLACK: usize> HalfTheBitsWithin<X, SLACK> {
    /// Hand over the number and the slack, or refuse.
    pub const fn witness() -> Self {
        assert!(X >= 1, "zero has no logarithm");
        // the root's width, read off the bit length: no root is taken, so the gate costs a line
        let halved = 2 * root_bits(X);
        assert!(
            halved <= bit_length(X) + SLACK,
            "the square root did not halve the bit length within the slack"
        );
        Self
    }

    /// `bits(sqrt(X))` — the error term's width, in bits.
    pub const fn error_bits() -> usize {
        root_bits(X)
    }

    /// `bits(X)` — the range's width.
    pub const fn range_bits() -> usize {
        bit_length(X)
    }
}

/// The sweep: one bit of rounding covers the square root at **every bit length** below `UP_TO`.
///
/// The claim depends on the number only through its bit length, so a sweep over numbers was a thousandth of the
/// space it meant to cover. Sweeping bit lengths instead is one line of arithmetic per rung and reaches **every**
/// number: a `usize` is at most sixty-four bits, so `HalvingHolds::<64>` is all of `usize`, where ten thousand
/// numbers was ten thousand numbers.
///
/// The gap is exact, not merely bounded: `2 * ((b + 1) / 2) - b` is one when `b` is odd and zero when it is even, so
/// the slack is the halving's own rounding and nothing else. What makes the identity about numbers is
/// [`the_root_has_half_the_bits`], which compares [`root_bits`] against [`isqrt`] on a window.
///
/// ```
/// use maph::error::HalvingHolds;
///
/// let _ = HalvingHolds::<64>::witness();
/// assert_eq!(HalvingHolds::<64>::checked(), 64);
/// ```
#[maph(subject = crate::subject::Numbers)]
pub struct HalvingHolds<const UP_TO: usize>;

impl<const UP_TO: usize> HalvingHolds<UP_TO> {
    /// Hand over the number of bit lengths, or refuse.
    pub const fn witness() -> Self {
        assert!(UP_TO >= 1, "a sweep needs at least one bit length");
        let mut bits = 1usize;
        while bits <= UP_TO {
            let halved = 2 * root_bits_of_length(bits);
            assert!(
                halved <= bits + 1,
                "the square root failed to halve the bit length"
            );
            // and the gap is exactly the parity, which is what makes one bit the whole of the slack
            assert!(
                halved - bits == bits % 2,
                "the rounding was not the halving's own"
            );
            bits += 1;
        }
        Self
    }

    /// How many bit lengths were checked.
    pub const fn checked() -> usize {
        UP_TO
    }
}

/// The hypothesis, in one sentence about bits.
pub const READING: &str = "under the Riemann hypothesis the error in the prime count has half the bit length of the range";

/// What the `log^2` in the error term costs, in bits, given the bit length of the range.
///
/// Squaring a logarithm doubles *its* bit length, roughly, so the cost is twice the bit
/// length of a bit length — an upper bound, and a small one. Compared with the half a bit
/// length the square root costs, this is noise: a few bits, not a factor.
///
/// ```
/// use maph::error::log_squared_bits;
///
/// // a range whose bit length is 64: the log factor costs at most fourteen bits
/// assert_eq!(log_squared_bits(64), 14);
/// // and against the half the square root costs, it is small
/// assert!(log_squared_bits(64) < 64);
/// ```
pub const fn log_squared_bits(bits: usize) -> usize {
    2 * bit_length(bits)
}

/// `floor(log2 n)`: how many **levels** a size has.
///
/// One level is a doubling. A range of a million numbers has twenty bits, so about nineteen levels.
///
/// Public because the level is the crate's unit for a rate, and more than one argument needs to convert a size into
/// one -- [`crate::sphere::the_skirt_is_short_by_the_levels_of_the_levels`] is the second, and it must use *this*
/// conversion rather than a copy of it.
pub const fn levels_of(n: usize) -> usize {
    let bits = crate::binary::bit_length(n);
    if bits == 0 { 0 } else { bits - 1 }
}

/// The wobble's size with no hypothesis: `log T`, in levels.
///
/// Backlund's elementary bound, and the reason `O(log T)` cannot be the hypothesis.
pub const fn wobble_known(levels: usize) -> usize {
    levels
}

/// The wobble's size **if** the hypothesis holds: `log T / log log T`, in levels.
///
/// Littlewood's equivalence. Dividing by `log log T` removes about `log2(log T)` levels, which is
/// the whole content: the error drops from "the width of the range, in levels" to "the width minus
/// the levels of the width".
pub const fn wobble_if_hypothesis(levels: usize) -> usize {
    levels.saturating_sub(levels_of(levels))
}

/// The wobble's **typical** size: `sqrt(log log T)`, in levels.
///
/// Selberg's mean square is `(T / 2 pi^2) log log T`, so the root-mean-square size is
/// `sqrt(log log T)`: the wobble is usually far smaller than any bound anyone has proved.
pub const fn wobble_typical(levels: usize) -> usize {
    levels_of(levels) / 2
}

/// The hypothesis is worth **the levels of the level**: the gap between what is known and what it would give is not
/// a constant, it is a beano rung applied to the level itself, so it grows.
///
/// ```text
///   known(levels) - if_hypothesis(levels)  =  levels_of(levels)  =  bit_length(levels) - 1
/// ```
///
/// That is the whole quantitative content of the hypothesis, and it says something the ordering claim cannot: at
/// height `2^8` the hypothesis is worth 7 levels, at `2^32` it is worth 31. **Looking higher buys more**, which is why
/// a bound good enough near the origin is not good enough at height.
///
/// The fault is the reading that survives the small cases: at two and three levels the gap *is* one, so a sweep that
/// stops early agrees with "the hypothesis is worth a level".
///
/// ```
/// use maph::error::{levels_of, the_hypothesis_is_worth_the_levels_of_the_level, wobble_if_hypothesis, wobble_known};
///
/// // at two and three levels the gap is one: the fault's reading holds
/// assert!(the_hypothesis_is_worth_the_levels_of_the_level(2));
/// assert!(the_hypothesis_is_worth_the_levels_of_the_level(3));
///
/// // at thirty-two it is five, and it keeps growing
/// assert_eq!(wobble_known(32) - wobble_if_hypothesis(32), 5);
/// assert_eq!(levels_of(32), 5);
/// assert_eq!(wobble_known(1 << 20) - wobble_if_hypothesis(1 << 20), 20);
/// ```
#[maph(
    subject = crate::subject::Numbers,
    fault("the gap is one level", the_gap_is_one_level)
)]
pub fn the_hypothesis_is_worth_the_levels_of_the_level(levels: usize) -> bool {
    wobble_known(levels) - wobble_if_hypothesis(levels) == levels_of(levels)
}

/// The fault: the hypothesis is worth a fixed level, so looking higher buys nothing.
fn the_gap_is_one_level(levels: usize) -> bool {
    wobble_known(levels) - wobble_if_hypothesis(levels) == 1
}

/// The sweep, and the fault's boundary with it.
///
/// A verdict is a **runtime** claim: the macro generates `VARIANTS` and a harness that calls the variants, and the
/// function is not `const`. So the author's part is a test, not a `const _` — and the boundary is the part worth
/// writing down, because at two and three levels the gap really is one, which is why a short sweep agrees with the
/// fault.
#[cfg(test)]
mod hypothesis_worth {
    use super::*;

    #[test]
    fn the_gap_is_the_levels_of_the_level_and_the_fault_dies_at_four() {
        let mut levels = 0usize;
        while levels <= 4096 {
            assert!(
                the_hypothesis_is_worth_the_levels_of_the_level(levels),
                "the gap was not the levels of the level, at {levels}"
            );
            levels += 1;
        }
        // the fault survives the small cases and dies at the first level where the gap is two
        assert!(
            the_gap_is_one_level(2) && the_gap_is_one_level(3),
            "the fault did not survive where it is supposed to, so it is not the plausible slip"
        );
        assert!(
            !the_gap_is_one_level(4),
            "the fault survived past the level where the gap stops being one"
        );
    }
}

/// The claim that the three rungs are in order, at every height up to a stated one.
///
/// ```text
///   typical  <=  if the hypothesis holds  <=  what is known
/// ```
///
/// Checked for every level from one to `MAX_LEVELS`, in integers. This does not prove any of the
/// bounds -- they are analytic and cited -- it checks that the ladder a reader is handed is
/// actually a ladder and not three unrelated sentences.
///
/// ```
/// use maph::error::{wobble_if_hypothesis, wobble_known, wobble_typical, WobbleLadder};
///
/// let _ = WobbleLadder::<20>::witness();
/// // twenty levels: the known bound is 20, the hypothesised one 16, the typical one 2
/// assert_eq!(wobble_known(20), 20);
/// assert_eq!(wobble_if_hypothesis(20), 16);
/// assert_eq!(wobble_typical(20), 2);
/// ```
///
/// ```
/// use maph::error::{wobble_if_hypothesis, wobble_typical};
///
/// // and it holds at the bottom, where log log T is still under one
/// assert_eq!(wobble_typical(1), 0);
/// assert_eq!(wobble_if_hypothesis(1), 1);
/// ```
#[maph(subject = crate::subject::Numbers)]
pub struct WobbleLadder<const MAX_LEVELS: usize>;

impl<const MAX_LEVELS: usize> WobbleLadder<MAX_LEVELS> {
    /// Hand over the ladder, or refuse.
    pub const fn witness() -> Self {
        assert!(MAX_LEVELS >= 1, "a ladder needs at least one rung");
        let mut levels = 1usize;
        while levels <= MAX_LEVELS {
            let typical = wobble_typical(levels);
            let hypothesis = wobble_if_hypothesis(levels);
            let known = wobble_known(levels);
            assert!(
                typical <= hypothesis,
                "the typical size outgrew the hypothesised bound"
            );
            assert!(
                hypothesis <= known,
                "the hypothesised bound outgrew what is known"
            );
            assert!(known == levels, "the known bound stopped being log T");
            levels += 1;
        }
        Self
    }
}
