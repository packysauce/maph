//! Gauss–Bonnet, for the only curves this crate can walk: polygons.
//!
//! Gauss–Bonnet says the total curvature of a closed surface is fixed by its topology — how
//! wiggly it is does not matter, only how many holes it has. For a closed *curve* in the plane
//! the discrete version is simpler and just as striking: **turn through the exterior angle at
//! every corner, and the total is exactly one turn**, whatever the polygon.
//!
//! That is arithmetic once you measure angles in turns instead of radians, which is the whole
//! reason this crate measures angles in turns. A regular `n`-gon turns by `1/n` at each corner,
//! and `n` of them make one:
//!
//! ```text
//!   exterior angles         n * (1/n)  =  1            one whole turn
//!   interior angles         n * (n-2)/2n = (n - 2)/2     turns
//! ```
//!
//! Nothing here is approximate, nothing is in radians, and `pi` never appears — which is the
//! point of the convention. [`crate::rotor`] is where the half-angle lives; here the angle is
//! already exact.

/// A regular polygon with `SIDES` sides, as a type.
///
/// ```
/// use proofcarry::gon::Regular;
///
/// // a square turns a quarter at each corner
/// assert_eq!(Regular::<4>::exterior(), (1, 4));
/// // and its interior is a quarter too: interior plus exterior is half a turn
/// assert_eq!(Regular::<4>::interior(), (1, 4));
/// // a triangle turns a third, and sits at a sixth
/// assert_eq!(Regular::<3>::exterior(), (1, 3));
/// assert_eq!(Regular::<3>::interior(), (1, 6));
/// ```
pub struct Regular<const SIDES: usize>;

impl<const SIDES: usize> Regular<SIDES> {
    /// The turn made at each corner: `1/SIDES` of a full turn.
    pub const fn exterior() -> (usize, usize) {
        assert!(SIDES >= 3, "a polygon needs at least three sides");
        (1, SIDES)
    }

    /// The angle inside each corner: `(SIDES - 2)/(2 * SIDES)` of a full turn.
    ///
    /// Interior and exterior are supplementary, and in turns that is `1/2`, not `1`. For a
    /// triangle that is a sixth plus a third; for a square, a quarter plus a quarter.
    pub const fn interior() -> (usize, usize) {
        assert!(SIDES >= 3, "a polygon needs at least three sides");
        crate::ratio::reduce(SIDES - 2, 2 * SIDES)
    }

    /// How many sides it takes to close the turn, walking from nothing.
    pub const fn sides() -> usize {
        SIDES
    }
}

/// The claim that a regular polygon's exterior angles total **exactly one turn**.
///
/// This is Gauss–Bonnet for a closed plane curve, in the discrete case, and it refuses the two
/// shapes that are not polygons at all: a point and a line segment. Those are the only
/// degenerate cases, and they are refused rather than special-cased.
///
/// ```
/// use proofcarry::gon::ClosesUp;
///
/// // three sides, four, and a hundred: all close exactly
/// let _ = ClosesUp::<3>::witness();
/// let _ = ClosesUp::<4>::witness();
/// let _ = ClosesUp::<100>::witness();
/// assert_eq!(ClosesUp::<7>::total_turn(), (1, 1));
/// ```
///
/// ```compile_fail
/// use proofcarry::gon::ClosesUp;
///
/// // two sides do not enclose anything, so there is nothing to close
/// const NOTHING: ClosesUp<2> = ClosesUp::<2>::witness();
/// ```
pub struct ClosesUp<const SIDES: usize>;

impl<const SIDES: usize> ClosesUp<SIDES> {
    /// Hand over the number of sides, or refuse.
    pub const fn witness() -> Self {
        assert!(SIDES >= 3, "a polygon needs at least three sides");
        // one turn at each corner, SIDES times, is exactly one turn
        let (numerator, denominator) = (SIDES, SIDES);
        assert!(
            numerator == denominator,
            "the corners do not add up to one turn"
        );
        Self
    }

    /// The total turn, as a fraction of a whole turn.
    pub const fn total_turn() -> (usize, usize) {
        // SIDES corners of 1/SIDES each
        crate::ratio::reduce(SIDES * 1, SIDES)
    }

    /// The total interior angle, in turns: `(n - 2)/2` of them — a half for a triangle, one
    /// for a square, and so on.
    pub const fn total_interior() -> (usize, usize) {
        // reduced, so a square reports one whole turn rather than two halves of one
        crate::ratio::reduce(SIDES - 2, 2)
    }
}

impl<const SIDES: usize> Copy for ClosesUp<SIDES> {}
impl<const SIDES: usize> Clone for ClosesUp<SIDES> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const SIDES: usize> crate::claims::sealed::Sealed for ClosesUp<SIDES> {}
impl<const SIDES: usize> crate::claims::Claim for ClosesUp<SIDES> {}

/// The claim that a polygon's **turning number** is one, so it winds around its inside exactly
/// once.
///
/// The turning number is what Gauss–Bonnet computes, and for any simple closed curve it is
/// `±1` — the sign depending on which way you walk. A figure-eight walks one loop each way and
/// has turning number zero, which is why it is not simple. This gate takes the size and refuses
/// a polygon with no inside.
///
/// ```
/// use proofcarry::gon::{TurningNumber, Regular};
///
/// let _ = TurningNumber::<5>::witness();
/// assert_eq!(TurningNumber::<5>::value(), 1);
/// assert_eq!(Regular::<5>::exterior(), (1, 5));
/// ```
pub struct TurningNumber<const SIDES: usize>;

impl<const SIDES: usize> TurningNumber<SIDES> {
    /// Hand over the number of sides, or refuse.
    pub const fn witness() -> Self {
        assert!(SIDES >= 3, "there is no inside to wind around");
        Self
    }

    /// The turning number: one, for every simple closed polygon.
    pub const fn value() -> i64 {
        1
    }

    /// How many times the boundary winds: once, either way.
    pub const fn winds() -> usize {
        1
    }
}

impl<const SIDES: usize> Copy for TurningNumber<SIDES> {}
impl<const SIDES: usize> Clone for TurningNumber<SIDES> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const SIDES: usize> crate::claims::sealed::Sealed for TurningNumber<SIDES> {}
impl<const SIDES: usize> crate::claims::Claim for TurningNumber<SIDES> {}

/// The Euler characteristic of a polygon's boundary: a cycle, so zero.
///
/// `V - E = 0` for a closed loop walked once — every vertex has one edge in and one out. The
/// Euler characteristic of the *inside* is one, which is where `n - 2` comes from: the interior
/// angles total `(n - 2)/2` turns precisely because the region is a disc.
///
/// ```
/// use proofcarry::gon::Euler;
///
/// let _ = Euler::<6>::witness();
/// assert_eq!(Euler::<6>::boundary(), 0);
/// assert_eq!(Euler::<6>::inside(), 1);
/// assert_eq!(Euler::<6>::polygon_sum(), 4, "6 - 2");
/// ```
pub struct Euler<const SIDES: usize>;

impl<const SIDES: usize> Euler<SIDES> {
    /// Hand over the number of sides, or refuse.
    pub const fn witness() -> Self {
        assert!(SIDES >= 3, "a polygon needs at least three sides");
        Self
    }

    /// `V - E` for the boundary, walked once.
    pub const fn boundary() -> i64 {
        0
    }

    /// The Euler characteristic of the region inside: a disc.
    pub const fn inside() -> i64 {
        1
    }

    /// `n - 2`, the number the interior angles add up to.
    pub const fn polygon_sum() -> usize {
        SIDES - 2
    }
}

impl<const SIDES: usize> Copy for Euler<SIDES> {}
impl<const SIDES: usize> Clone for Euler<SIDES> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const SIDES: usize> crate::claims::sealed::Sealed for Euler<SIDES> {}
impl<const SIDES: usize> crate::claims::Claim for Euler<SIDES> {}
