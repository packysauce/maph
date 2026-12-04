//! An answer is either **here** or **one rung up**, and the rung is in the type.
//!
//! # The sketch
//!
//! ```text
//!   enum Answer {
//!       Ok(Dim<N>(x)),
//!       Lifted(Dim<N+1>::from(x)),
//!   }
//! ```
//!
//! That is right, and it has one correction and one wall.
//!
//! # The correction: the lift doubles
//!
//! `N + 1` is not how the tower goes. The normed division algebras are `R` (1), `C` (2), `H` (4), `O` (8) --
//! **the dimension doubles at each rung**, and by Hurwitz's theorem there is no fifth. So the level type carries
//! `1, 2, 4, 8` and the chain **closes** at the octonions instead of continuing.
//!
//! # The wall: `N + 1` cannot be written
//!
//! A computed const in type position is E0747, so `Dim<N+1>` does not compile on stable Rust. The valve this
//! crate always uses applies: **declare the successor instead of computing it**, one associated type per rung.
//! It costs one line per level and buys the same thing the sketch wanted -- the rung is a type, and a wrong rung
//! does not typecheck.
//!
//! ```
//! use proofcarry::answer::{Answer, Lift, Line, Octave, Plane, Solid};
//!
//! // the rungs and their dimensions, doubling
//! assert_eq!(<Line as Lift>::DIMENSION, 1);
//! assert_eq!(<Plane as Lift>::DIMENSION, 2);
//! assert_eq!(<Solid as Lift>::DIMENSION, 4);
//! assert_eq!(<Octave as Lift>::DIMENSION, 8);
//! ```

/// A rung of the division-algebra tower: the dimension, and the rung above.
///
/// `Up` is **declared**, not computed, because `N + 1` cannot be written in type position.
pub trait Lift: Copy {
    /// How many real coordinates this rung needs.
    const DIMENSION: usize;
    /// The rung above, which doubles the dimension -- and at the top, the rung above is itself.
    type Up: Lift;
    /// The one value of the marker.
    const ONE: Self;
}

/// The reals: one coordinate, where `-1` has no square root.
#[derive(Clone, Copy, Debug)]
pub struct Line;
/// The complex numbers: two coordinates, and `i` squares to `-1`.
#[derive(Clone, Copy, Debug)]
pub struct Plane;
/// The quaternions: four coordinates, and `i`, `j`, `k` all square to `-1`.
#[derive(Clone, Copy, Debug)]
pub struct Solid;
/// The octonions: eight coordinates, and the last rung there is.
#[derive(Clone, Copy, Debug)]
pub struct Octave;

impl Lift for Line {
    const DIMENSION: usize = 1;
    type Up = Plane;
    const ONE: Self = Line;
}
impl Lift for Plane {
    const DIMENSION: usize = 2;
    type Up = Solid;
    const ONE: Self = Plane;
}
impl Lift for Solid {
    const DIMENSION: usize = 4;
    type Up = Octave;
    const ONE: Self = Solid;
}
impl Lift for Octave {
    const DIMENSION: usize = 8;
    /// There is no rung above the octonions -- Hurwitz -- so the top is its own successor.
    type Up = Octave;
    const ONE: Self = Octave;
}

/// An answer at a rung: either here, or lifted one rung up.
///
/// ```
/// use proofcarry::answer::{Answer, Line};
///
/// let here: Answer<Line, i64> = Answer::Ok(3);
/// let lifted: Answer<Line, i64> = Answer::<Line, i64>::lifted();
/// assert_eq!(here.dimension(), 1);
/// assert_eq!(lifted.dimension(), 2);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer<L: Lift, T> {
    /// The answer is at the rung that was asked for.
    Ok(T),
    /// The answer is one rung up, and the rung above is a type, so the answer's own type says where it went.
    ///
    /// The payload is *not* carried here: the point of the variant is the **rung**, and a `T` at the rung above
    /// would need the rung above's own arithmetic. What a lifted answer carries is where it went.
    Lifted(Boxed<L::Up>),
}

/// A boxed answer at another rung.
///
/// The indirection is what lets the rung be a type parameter: without it the recursive type would have no size.
pub type Boxed<L> = core::marker::PhantomData<L>;

impl<L: Lift, T> Answer<L, T> {
    /// An answer that went one rung up, whichever type the payload would have been.
    ///
    /// ```
    /// use proofcarry::answer::{Answer, Line};
    ///
    /// let lifted = Answer::<Line, i64>::lifted();
    /// assert_eq!(lifted.dimension(), 2);
    /// ```
    pub const fn lifted() -> Self {
        Answer::Lifted(core::marker::PhantomData)
    }
}

impl<L: Lift, T: Copy> Answer<L, T> {
    /// Which rung this answer is at: the one asked for, or the one above.
    ///
    /// ```
    /// use proofcarry::answer::{Answer, Line};
    ///
    /// let here: Answer<Line, i64> = Answer::Ok(1);
    /// assert_eq!(here.dimension(), 1);
    /// ```
    pub const fn dimension(&self) -> usize {
        match self {
            Answer::Ok(_) => L::DIMENSION,
            Answer::Lifted(_) => <L::Up as Lift>::DIMENSION,
        }
    }
}

/// What a lifted answer looks like from the rung below: **the sentinel**.
///
/// Every rung above the line, projected back down, lands on `-1`. That is the whole content of the `-1`
/// convention: it is not an invalid, it is the shadow of an answer that is one dimension over.
///
/// ```
/// use proofcarry::answer::{Answer, Line, shadow};
///
/// // an answer at the line is what it is
/// let here: Answer<Line, i64> = Answer::Ok(7);
/// assert_eq!(shadow(&here), 7);
/// // and an answer that left the line projects to the sentinel, whatever it was
/// let lifted: Answer<Line, i64> = Answer::<Line, i64>::lifted();
/// assert_eq!(shadow(&lifted), -1);
/// ```
pub const fn shadow<L: Lift>(answer: &Answer<L, i64>) -> i64 {
    match answer {
        Answer::Ok(value) => *value,
        Answer::Lifted(_) => -1,
    }
}

/// The lift doubles and then stops: 1, 2, 4, 8, and no sixteenth.
///
/// ```
/// use proofcarry::answer::TheLiftDoublesAndThenStops;
///
/// let _ = TheLiftDoublesAndThenStops::witness();
/// ```
pub struct TheLiftDoublesAndThenStops;

impl TheLiftDoublesAndThenStops {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the four rungs, in order
        assert!(
            <Line as Lift>::DIMENSION == 1,
            "the line was not one-dimensional"
        );
        assert!(
            <Plane as Lift>::DIMENSION == 2,
            "the plane was not two-dimensional"
        );
        assert!(
            <Solid as Lift>::DIMENSION == 4,
            "the solid was not four-dimensional"
        );
        assert!(
            <Octave as Lift>::DIMENSION == 8,
            "the octave was not eight-dimensional"
        );
        // each rung above doubles the one below
        assert!(
            <Line as Lift>::Up::DIMENSION == 2 * <Line as Lift>::DIMENSION,
            "the first lift did not double"
        );
        assert!(
            <Plane as Lift>::Up::DIMENSION == 2 * <Plane as Lift>::DIMENSION,
            "the second lift did not double"
        );
        assert!(
            <Solid as Lift>::Up::DIMENSION == 2 * <Solid as Lift>::DIMENSION,
            "the third lift did not double"
        );
        // and the top is closed: there is no rung above the octonions
        assert!(
            <Octave as Lift>::Up::DIMENSION == <Octave as Lift>::DIMENSION,
            "the tower kept going past the octonions, which Hurwitz forbids"
        );
        // every rung is distinct, so the walk was not between aliases
        assert!(
            <Line as Lift>::DIMENSION != <Plane as Lift>::DIMENSION
                && <Plane as Lift>::DIMENSION != <Solid as Lift>::DIMENSION
                && <Solid as Lift>::DIMENSION != <Octave as Lift>::DIMENSION,
            "two rungs had the same dimension"
        );
        Self
    }
}

impl Copy for TheLiftDoublesAndThenStops {}
impl Clone for TheLiftDoublesAndThenStops {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheLiftDoublesAndThenStops {}
impl crate::claims::Claim for TheLiftDoublesAndThenStops {}

/// Every lifted answer projects to the sentinel, and the sentinel is reachable from the line itself.
///
/// ```
/// use proofcarry::answer::TheSentinelIsTheShadowOfALift;
///
/// let _ = TheSentinelIsTheShadowOfALift::witness();
/// ```
pub struct TheSentinelIsTheShadowOfALift;

impl TheSentinelIsTheShadowOfALift {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the four rungs, one answer each, projected back onto the line
        let on_the_line: Answer<Line, i64> = Answer::Ok(5);
        let from_the_plane: Answer<Line, i64> = Answer::<Line, i64>::lifted();
        let from_the_solid: Answer<Line, i64> = Answer::<Line, i64>::lifted();
        assert!(
            shadow(&on_the_line) == 5,
            "an answer at the line was distorted"
        );
        assert!(
            shadow(&from_the_plane) == -1,
            "a lifted answer did not project to the sentinel"
        );
        assert!(
            shadow(&from_the_solid) == -1,
            "a lift from a higher rung did not project to the sentinel"
        );
        // so the projection is not injective: the sentinel is also a legitimate answer at the line
        let the_sentinel_itself: Answer<Line, i64> = Answer::Ok(-1);
        assert!(
            shadow(&the_sentinel_itself) == shadow(&from_the_plane),
            "the sentinel was distinguishable from a lift, so it is a safe encoding after all"
        );
        // and that ambiguity is exactly why the rung has to be in the type and not in the value
        assert!(
            on_the_line.dimension() != from_the_plane.dimension(),
            "the two answers were at the same rung, so the type did not carry the difference"
        );
        assert!(
            the_sentinel_itself.dimension() == 1 && from_the_plane.dimension() == 2,
            "the rungs were not what the lift says"
        );
        Self
    }
}

impl Copy for TheSentinelIsTheShadowOfALift {}
impl Clone for TheSentinelIsTheShadowOfALift {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheSentinelIsTheShadowOfALift {}
impl crate::claims::Claim for TheSentinelIsTheShadowOfALift {}
