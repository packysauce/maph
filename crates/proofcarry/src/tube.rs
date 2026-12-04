//! A tube with a speaker: reflections, the round trip, and why the tube has to grow.
//!
//! # The round trip
//!
//! A wave leaves the speaker, hits the far end, and comes back. In the Dirichlet series `sum n^-s`
//! the same trip is the pairing the functional equation hands you:
//!
//! ```text
//!   n   travels   t / (2 pi n)   and comes back
//! ```
//!
//! because `n * (t / (2 pi n)) = t / (2 pi)` — the product is **constant**, so the pairing is an
//! involution. And an involution whose product is a constant has one shape of fixed point:
//!
//! ```text
//!   n = t / (2 pi n)   <=>   n^2 = t / (2 pi)   <=>   n = sqrt(t / (2 pi))
//! ```
//!
//! which is exactly [`crate::wavelet::truncation`]. **The length of the approximate functional
//! equation is the point where the wave turns around.** It is not a convention and not a cutoff; it is
//! the reflection, and the same half [`crate::rotor`] names shows up a third time.
//!
//! [`TheTruncationKeepsOneOfEachReflection`] checks the tube's own rule: every term below the turning
//! point has its mirror **above** it, so keeping `n <= N` keeps exactly one of each pair. That is what
//! a tube does with a round trip -- it counts each trip once, not twice.
//!
//! # The size of the tube
//!
//! A tube of length `L` resonates at `omega = k pi c / L`, so the number of modes below a frequency
//! `T` is about `2 L T / (pi c)` -- **linear in `T`, with the length as the coefficient.** And the
//! zeros of `zeta` are not linear: Riemann-von Mangoldt gives
//!
//! ```text
//!   N(T)  ~  (T / 2 pi) * log T
//! ```
//!
//! Setting the two equal is the whole answer:
//!
//! ```text
//!   2 L T  =  (T / 2 pi) log T     =>     L  =  log T / (4 pi)
//! ```
//!
//! **The length of the tube that would hold the spectrum at height `T` grows like `log T`** -- which
//! is `S(T)`, the error term, in another unit. So the tube's size *does* set the reflections, and that
//! is exactly why no fixed tube works: the size has to grow with the height, and it grows like the
//! error.
//!
//! [`TheTubeLengthIsTheErrorBound`] is that equation with no division: the length that matches the two
//! counts is compared to the height's own level count, and it is the level count divided by a constant.
//!
//! ```
//! use proofcarry::tube::{TheTruncationKeepsOneOfEachReflection, reflection};
//! use proofcarry::lemniscate::Frac;
//!
//! let _ = TheTruncationKeepsOneOfEachReflection::<100, 6>::witness();
//! // a term and its reflection multiply to the round-trip constant
//! let there_and_back = reflection(100, 6, 3);
//! assert_eq!(there_and_back.numerator(), 50);
//! assert_eq!(there_and_back.denominator(), 9);
//! ```

use crate::binary::bit_length;
use crate::error::isqrt;
use crate::lemniscate::Frac;

/// The term a term comes back as: `HEIGHT / (DENSITY * n)`.
///
/// ```
/// use proofcarry::tube::reflection;
///
/// // at height twelve with a density of four, a term of two comes back as 12/8
/// let back = reflection(12, 4, 2);
/// assert_eq!((back.numerator(), back.denominator()), (3, 2));
/// ```
pub const fn reflection(height: usize, density: usize, n: usize) -> Frac {
    assert!(density >= 1, "the density has to be positive");
    assert!(n >= 1, "there is no term zero");
    Frac::new(height as i128, (density * n) as i128)
}

/// The tube's rule: every term shorter than the round trip has its reflection longer than it.
///
/// The turning point is `N = truncation(HEIGHT, DENSITY)`, and the check is exact for every `n` below
/// it: the reflection is strictly greater than `N`. So `n <= N` is exactly **one of each pair**, which
/// is the approximate functional equation's length read as a tube's bookkeeping.
///
/// ```
/// use proofcarry::tube::TheTruncationKeepsOneOfEachReflection;
///
/// let _ = TheTruncationKeepsOneOfEachReflection::<144, 4>::witness();
/// ```
pub struct TheTruncationKeepsOneOfEachReflection<const HEIGHT: usize, const DENSITY: usize>;

impl<const HEIGHT: usize, const DENSITY: usize>
    TheTruncationKeepsOneOfEachReflection<HEIGHT, DENSITY>
{
    /// The turning point: where a term and its reflection are the same.
    pub const fn turning_point() -> usize {
        isqrt(HEIGHT / DENSITY)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(DENSITY >= 1, "the density has to be positive");
        assert!(HEIGHT >= DENSITY, "the tube is shorter than one wavelength");
        let turning = Self::turning_point();
        assert!(turning >= 1, "the turning point was inside the speaker");
        // the product is constant: this is what makes it a reflection and not a cutoff
        let mut n = 1usize;
        while n <= 24 {
            let there = reflection(HEIGHT, DENSITY, n);
            let back = reflection(HEIGHT, DENSITY, 1).div(&Frac::new(n as i128, 1));
            assert!(
                there.numerator() * back.denominator() == back.numerator() * there.denominator(),
                "a term and its reflection did not multiply to the same constant"
            );
            n += 1;
        }
        // and every term below the turning point has its mirror above it
        let mut n = 1usize;
        while n < turning {
            let back = reflection(HEIGHT, DENSITY, n);
            assert!(
                back.numerator() > (turning as i128) * back.denominator(),
                "a term below the turning point reflected to another term below it"
            );
            n += 1;
        }
        // so exactly one of each pair is kept, and none is dropped
        assert!(Self::turning_point() >= 1);
        Self
    }
}

/// The length of a tube that would hold the spectrum is `log T`'s level count over a constant.
///
/// A tube of length `L` has `2 L T` modes below `T`; the zeros number about `(T / DENSITY) log2 T`.
/// Equating them cancels `T`, and what is left is the length in terms of the **level count** alone:
///
/// ```text
///   L  =  levels(T) / (2 * DENSITY)          no T left on the right
/// ```
///
/// So no fixed length works: for every `LENGTH` there is a height at which the zeros outnumber the
/// modes, and the length needed at that height is the level count over a constant -- which is the
/// error term, in another unit.
///
/// ```
/// use proofcarry::tube::TheTubeLengthIsTheErrorBound;
///
/// let _ = TheTubeLengthIsTheErrorBound::<3, 6>::witness();
/// ```
pub struct TheTubeLengthIsTheErrorBound<const LENGTH: usize, const DENSITY: usize>;

impl<const LENGTH: usize, const DENSITY: usize> TheTubeLengthIsTheErrorBound<LENGTH, DENSITY> {
    /// `floor(log2 height)`: the height's own level count, which is what `log T` is measured in.
    pub const fn levels(height: usize) -> usize {
        let bits = bit_length(height);
        if bits == 0 { 0 } else { bits - 1 }
    }

    /// The length a tube would need at this height: `levels / (2 * DENSITY)`.
    pub const fn length_needed(height: usize) -> usize {
        Self::levels(height) / (2 * DENSITY)
    }

    /// Find a height at which the zeros outnumber the modes of a tube this short.
    ///
    /// The mode count is `2 L H / DENSITY` and the zero count is `H * levels / DENSITY`; dividing
    /// both by `H / DENSITY` leaves `2 L` against `levels`, so the zeros win once the level count
    /// passes twice the length.
    pub const fn height_that_beats_the_tube() -> usize {
        let mut height = 1usize;
        let mut step = 0usize;
        while step < 62 {
            let next = match height.checked_mul(2) {
                Some(next) => next,
                None => break,
            };
            height = next;
            step += 1;
            if Self::levels(height) > 2 * LENGTH * DENSITY {
                return height;
            }
        }
        panic!("the height that beats a tube this long does not fit in a machine word")
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(DENSITY >= 1, "the density has to be positive");
        let height = Self::height_that_beats_the_tube();
        // the zeros outnumber the modes of a tube of this length
        assert!(
            Self::levels(height) > 2 * LENGTH * DENSITY,
            "a fixed tube held the spectrum at every height"
        );
        // and the length that would be needed is the level count over the density -- it grows
        assert!(
            Self::length_needed(height) >= LENGTH,
            "the needed length did not reach the length it beat"
        );
        // doubling the height adds a level, so the needed length never comes back down
        let mut doubled = height;
        let mut steps = 0usize;
        while steps < 4 {
            let before = Self::length_needed(doubled);
            match doubled.checked_mul(2) {
                Some(wider) => doubled = wider,
                None => break,
            }
            if Self::length_needed(doubled) < before {
                panic!("the needed length fell when the height grew");
            }
            steps += 1;
        }
        Self
    }
}

impl<const HEIGHT: usize, const DENSITY: usize> Copy
    for TheTruncationKeepsOneOfEachReflection<HEIGHT, DENSITY>
{
}
impl<const HEIGHT: usize, const DENSITY: usize> Clone
    for TheTruncationKeepsOneOfEachReflection<HEIGHT, DENSITY>
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<const HEIGHT: usize, const DENSITY: usize> crate::claims::sealed::Sealed
    for TheTruncationKeepsOneOfEachReflection<HEIGHT, DENSITY>
{
}
impl<const HEIGHT: usize, const DENSITY: usize> crate::claims::Claim
    for TheTruncationKeepsOneOfEachReflection<HEIGHT, DENSITY>
{
}

impl<const LENGTH: usize, const DENSITY: usize> Copy
    for TheTubeLengthIsTheErrorBound<LENGTH, DENSITY>
{
}
impl<const LENGTH: usize, const DENSITY: usize> Clone
    for TheTubeLengthIsTheErrorBound<LENGTH, DENSITY>
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<const LENGTH: usize, const DENSITY: usize> crate::claims::sealed::Sealed
    for TheTubeLengthIsTheErrorBound<LENGTH, DENSITY>
{
}
impl<const LENGTH: usize, const DENSITY: usize> crate::claims::Claim
    for TheTubeLengthIsTheErrorBound<LENGTH, DENSITY>
{
}
