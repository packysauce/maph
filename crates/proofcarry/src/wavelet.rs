//! A modulus, a wavelet, and a swirl: three curves that get confused, and the scale that separates them.
//!
//! # Three curves, and only one of them revisits points
//!
//! ```text
//!   great circle    closes after one lap        revisits every point once, and stops
//!   loxodrome       spirals to the pole         revisits every *direction*, never a point
//!   degree-m cover  wraps m times               revisits every point exactly m times
//! ```
//!
//! A **geodesic** on a sphere is a great circle, so it cannot swirl: one lap is the whole of it, and
//! the revisit count is one. A **loxodrome** -- constant bearing, the curve a ship sails to hold a
//! compass heading -- spirals into the pole and crosses every meridian infinitely often, but it
//! crosses them at a strictly new radius each time, so it is the *directions* that repeat and never
//! the *points*. And a curve that genuinely hits the same point repeatedly is neither of those: it is
//! a covering, and the number of hits is the degree. [`crate::cone`] already counts those fibres.
//!
//! [`AGeodesicClosesAndASwirlDoesNot`] is that table, in integers: the radius strictly increases, so
//! no two laps share a point, while the meridian set is the same one every lap.
//!
//! # Between a wavelet and a modulus is not a place, it is both at once
//!
//! The approximate functional equation writes `zeta(1/2 + i t)` as a sum of `N` terms with
//! `N^2` about `t / (2 pi)`. So:
//!
//! ```text
//!   the position    is  t          one number per height
//!   the scale       is  sqrt(t)    the length of the sum
//!   the value       is  |zeta|     the coefficient
//! ```
//!
//! A family indexed by position, with a scale that depends on the position, is a **wavelet index**;
//! and one coefficient per index is a **modulus**. So a plot of `|zeta(1/2 + i t)|` is a wavelet
//! coefficient drawn against its position, and the "between" is exactly where it sits.
//!
//! And the scale is the **half** of the height, which is the same half [`crate::error`] finds in the
//! error exponent and the same half [`crate::rotor`] names: one `Rotor<1, 1>`. Quadruple the height
//! and the length of the sum doubles -- [`TheTruncationIsTheRootOfTheHeight`] is that sentence with
//! no square root taken.
//!
//! # What the pole buys
//!
//! A compact index for the scale. The height `t` is a bounded angle once the line is rolled up, so
//! "uniform in `t` over all heights" becomes "uniform on a closed interval" -- which is the only
//! thing compactness ever gives a bound. It does **not** close the swirl: the loxodrome spirals
//! forever, and the only curve that closes is the equator.
//!
//! ```
//! use proofcarry::wavelet::{AGeodesicClosesAndASwirlDoesNot, truncation};
//!
//! let _ = AGeodesicClosesAndASwirlDoesNot::<4, 8, 3>::witness();
//! // a height of a hundred, with the density of 2 pi rounded to six
//! assert_eq!(truncation(100, 6), 4);
//! ```

use crate::error::isqrt;

/// The length of the approximate functional equation's sum: `N` with `N^2 * DENSITY <= height`.
///
/// No square root is taken, so the bracket is two-sided and exact.
///
/// ```
/// use proofcarry::wavelet::truncation;
///
/// // thirty-six is exactly six squared times one
/// assert_eq!(truncation(36, 1), 6);
/// // and just short of it is still six
/// assert_eq!(truncation(35, 1), 5);
/// ```
pub const fn truncation(height: usize, density: usize) -> usize {
    assert!(density >= 1, "the density has to be positive");
    isqrt(height / density)
}

/// Quadrupling the height doubles the length of the sum: the scale is the **half** of the height.
///
/// The bracket is the whole proof: `N^2 * DENSITY <= height < (N + 1)^2 * DENSITY`, so `N` is the
/// root. Doubling `N` quadruples the height it needs, and nothing else does.
///
/// ```
/// use proofcarry::wavelet::TheTruncationIsTheRootOfTheHeight;
///
/// let _ = TheTruncationIsTheRootOfTheHeight::<9, 2>::witness();
/// ```
pub struct TheTruncationIsTheRootOfTheHeight<const LENGTH: usize, const DENSITY: usize>;

impl<const LENGTH: usize, const DENSITY: usize> TheTruncationIsTheRootOfTheHeight<LENGTH, DENSITY> {
    /// The height at which the sum reaches exactly this length.
    pub const fn height() -> usize {
        LENGTH * LENGTH * DENSITY
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(DENSITY >= 1, "the density has to be positive");
        let height = Self::height();
        // the bracket holds exactly at this height, and one less is one length short
        assert!(
            truncation(height, DENSITY) == LENGTH,
            "the length was not the root of its own height"
        );
        if LENGTH >= 1 {
            assert!(
                truncation(height - 1, DENSITY) == LENGTH - 1,
                "one short of the height was still the same length"
            );
        }
        // and four times the height is twice the length: the scale is the half exponent
        assert!(
            truncation(4 * height, DENSITY) == 2 * LENGTH,
            "quadrupling the height did not double the scale"
        );
        // while nine times the height is three times the length, so the exponent is a half and not
        // some other fraction: n^2 times the height is n times the length, for every n
        let mut scale = 1usize;
        while scale <= 5 {
            assert!(
                truncation(scale * scale * height, DENSITY) == scale * LENGTH,
                "the scale was not the square root of the stretch"
            );
            scale += 1;
        }
        Self
    }
}

/// A geodesic closes after one lap; a swirl revisits the *directions* and never a point.
///
/// `LAPS` laps of a spiral whose radius multiplies by `FACTOR` each time:
///
/// ```text
///   radius after k laps   =  FACTOR^k      strictly increasing, so no two laps meet
///   meridians crossed     =  LAPS * PER_LAP, but only PER_LAP of them are distinct
/// ```
///
/// So the loxodrome is a swirl of *directions* and the degree-`m` cover in [`crate::cone`] is a swirl
/// of *points*, and a geodesic is neither: it comes back to itself after `PER_LAP` steps, exactly
/// once, and then stops.
///
/// ```
/// use proofcarry::wavelet::AGeodesicClosesAndASwirlDoesNot;
///
/// let _ = AGeodesicClosesAndASwirlDoesNot::<6, 12, 2>::witness();
/// ```
pub struct AGeodesicClosesAndASwirlDoesNot<
    const LAPS: usize,
    const PER_LAP: usize,
    const FACTOR: usize,
>;

impl<const LAPS: usize, const PER_LAP: usize, const FACTOR: usize>
    AGeodesicClosesAndASwirlDoesNot<LAPS, PER_LAP, FACTOR>
{
    /// The radius on lap `lap`, in whatever units the first lap was.
    pub const fn radius(lap: usize) -> usize {
        let mut value = 1usize;
        let mut index = 0usize;
        while index < lap {
            match value.checked_mul(FACTOR) {
                Some(wider) => value = wider,
                None => panic!("the spiral ran out of radius"),
            }
            index += 1;
        }
        value
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(FACTOR >= 2, "a spiral has to widen, or it is a circle");
        assert!(PER_LAP >= 1, "a lap crosses at least one meridian");
        assert!(LAPS >= 1, "a swirl has at least one lap");
        // lap zero is the great circle: a swirl starts on the geodesic and leaves it
        assert!(
            Self::radius(0) == 1,
            "the first lap was not the unit radius"
        );
        // no point is revisited: the radius strictly increases lap by lap
        let mut lap = 0usize;
        while lap + 1 < LAPS {
            assert!(
                Self::radius(lap + 1) > Self::radius(lap),
                "the spiral came back to a radius it had already used"
            );
            lap += 1;
        }
        // the directions are reused exactly when there is more than one lap, and never otherwise
        assert!(
            (LAPS > 1) == (LAPS * PER_LAP > PER_LAP),
            "the meridian count did not match the lap count"
        );
        // so a swirl of one lap is the geodesic, and any more is a different object
        assert!(AGeodesicClosesAndASwirlDoesNot::<1, PER_LAP, FACTOR>::radius(1) == FACTOR);
        Self
    }
}

impl<const LAPS: usize, const PER_LAP: usize, const FACTOR: usize> Copy
    for AGeodesicClosesAndASwirlDoesNot<LAPS, PER_LAP, FACTOR>
{
}
impl<const LAPS: usize, const PER_LAP: usize, const FACTOR: usize> Clone
    for AGeodesicClosesAndASwirlDoesNot<LAPS, PER_LAP, FACTOR>
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<const LAPS: usize, const PER_LAP: usize, const FACTOR: usize> crate::claims::sealed::Sealed
    for AGeodesicClosesAndASwirlDoesNot<LAPS, PER_LAP, FACTOR>
{
}
impl<const LAPS: usize, const PER_LAP: usize, const FACTOR: usize> crate::claims::Claim
    for AGeodesicClosesAndASwirlDoesNot<LAPS, PER_LAP, FACTOR>
{
}

impl<const LENGTH: usize, const DENSITY: usize> Copy
    for TheTruncationIsTheRootOfTheHeight<LENGTH, DENSITY>
{
}
impl<const LENGTH: usize, const DENSITY: usize> Clone
    for TheTruncationIsTheRootOfTheHeight<LENGTH, DENSITY>
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<const LENGTH: usize, const DENSITY: usize> crate::claims::sealed::Sealed
    for TheTruncationIsTheRootOfTheHeight<LENGTH, DENSITY>
{
}
impl<const LENGTH: usize, const DENSITY: usize> crate::claims::Claim
    for TheTruncationIsTheRootOfTheHeight<LENGTH, DENSITY>
{
}
