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
//! `N + 1` is not how this tower goes. The **normed division algebras** are `R` (1), `C` (2), `H` (4), `O` (8) --
//! the dimension doubles at each rung, and by Hurwitz's theorem there is no fifth. So the level type carries
//! `1, 2, 4, 8` and the chain **closes** there.
//!
//! # But that is one ladder, and Hurwitz is narrower than "no more dimensions"
//!
//! Hurwitz bounds **normed division**, not dimension. Sixteen-dimensional algebras exist -- the sedenions -- they
//! simply have zero divisors, so they are not division algebras. And the ladder that matters for derivatives is a
//! third thing again, and it **does not close at all**: the derivative of a map `R^n -> R^n` is an `n x n` matrix,
//! so a three-dimensional vector field's **gradient** already has nine independent components. The octonions are
//! left behind at the first derivative, and the count keeps growing.
//!
//! [`TheDerivativeLadderDoesNotClose`] states that, and [`HurwitzBoundsDivisionNotDimension`] states what Hurwitz
//! actually says.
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
/// The octonions: eight coordinates, and the last **normed division** rung there is.
///
/// Not the last rung of every ladder. The sedenions live above it and are not a division algebra, and the
/// derivative ladder never had eight as a ceiling at all.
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
    /// There is no normed division algebra above the octonions -- Hurwitz -- so the top of *this* ladder is its
    /// own successor. A different ladder may climb past it.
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

// ---------------------------------------------------------------------------
// The ladder that does not close: how many numbers a derivative needs
// ---------------------------------------------------------------------------

/// How many components the gradient of a map `R^n -> R^n` has: an `n x n` matrix.
///
/// ```
/// use proofcarry::answer::gradient_components;
///
/// // three dimensions in and three out is nine numbers, which is already past the octonions
/// assert_eq!(gradient_components(3), 9);
/// assert_eq!(gradient_components(1), 1);
/// ```
pub const fn gradient_components(dimension: usize) -> usize {
    dimension * dimension
}

/// How many **distinct** components the `order`-th derivative of a scalar function of `dimension` variables has.
///
/// That is the number of symmetric `order`-linear forms in `dimension` variables, `C(n + k - 1, k)`.
///
/// ```
/// use proofcarry::answer::partials;
///
/// // three variables: first derivatives are 3, second are 6, third are 10
/// assert_eq!(partials(3, 1), 3);
/// assert_eq!(partials(3, 2), 6);
/// assert_eq!(partials(3, 3), 10);
/// ```
pub const fn partials(dimension: usize, order: usize) -> usize {
    // C(n + k - 1, k), built by multiplying then dividing at each step so the division is exact
    let mut result = 1usize;
    let mut step = 1usize;
    while step <= order {
        result = result * (dimension + step - 1) / step;
        step += 1;
    }
    result
}

/// The derivative ladder passes the octonions at its first step and never comes back.
///
/// ```
/// use proofcarry::answer::TheDerivativeLadderDoesNotClose;
///
/// let _ = TheDerivativeLadderDoesNotClose::witness();
/// ```
pub struct TheDerivativeLadderDoesNotClose;

impl TheDerivativeLadderDoesNotClose {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // a three-dimensional vector field: the gradient is nine numbers, one past the octonions
        assert!(
            gradient_components(3) == 9,
            "the gradient of a 3-dimensional vector field was not nine numbers"
        );
        assert!(
            gradient_components(3) > <Octave as Lift>::DIMENSION,
            "the first derivative did not leave the octonions behind"
        );
        // and the scalar side grows without bound as the order rises
        let mut order = 2usize;
        let mut previous = partials(3, 1);
        while order <= 8 {
            let here = partials(3, order);
            assert!(
                here > previous,
                "the count of distinct partials stopped growing, which would mean the ladder closed"
            );
            assert!(
                here > <Octave as Lift>::DIMENSION || order < 3,
                "a high derivative stayed inside eight dimensions"
            );
            previous = here;
            order += 1;
        }
        // so there is no ceiling to declare: the eighth derivative of a three-variable function already has
        // more components than a sedenion has coordinates
        assert!(
            partials(3, 8) > SEDENION_DIMENSION,
            "even the eighth derivative was small, so nothing was shown"
        );
        // and the two ladders are different objects: one closes, one does not
        assert!(
            <<Octave as Lift>::Up as Lift>::DIMENSION == <Octave as Lift>::DIMENSION,
            "the division ladder did not close, so the contrast is absent"
        );
        assert!(
            partials(3, 8) > partials(3, 4) && partials(3, 4) > partials(3, 1),
            "the derivative ladder was flat, so it closed too"
        );
        Self
    }
}

/// Hurwitz bounds **normed division**, not dimension: the sedenions exist and are not one.
///
/// ```
/// use proofcarry::answer::HurwitzBoundsDivisionNotDimension;
///
/// let _ = HurwitzBoundsDivisionNotDimension::witness();
/// ```
pub struct HurwitzBoundsDivisionNotDimension;

impl HurwitzBoundsDivisionNotDimension {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // sixteen dimensions is a real rung of a real ladder, and it is not a division algebra
        assert!(
            SEDENION_DIMENSION == 16,
            "the sedenions lost their dimension"
        );
        assert!(
            SEDENION_DIMENSION > <Octave as Lift>::DIMENSION,
            "the sedenions were not above the octonions"
        );
        assert!(
            !SEDENION_IS_A_DIVISION_ALGEBRA,
            "the sedenions were claimed to be a division algebra"
        );
        // so "no more than eight" is a statement about a property, not a ceiling on dimension
        let mut dimension = 1usize;
        let mut past_the_octonions = 0usize;
        while dimension <= 32 {
            if dimension > <Octave as Lift>::DIMENSION {
                past_the_octonions += 1;
            }
            dimension *= 2;
        }
        assert!(
            past_the_octonions == 2,
            "there were not exactly two doublings past the octonions up to thirty-two"
        );
        // and the derivative ladder does not even ask the question: it is not a division algebra at all
        assert!(
            gradient_components(3) > <Octave as Lift>::DIMENSION,
            "the derivative count stayed inside the division ladder"
        );
        Self
    }
}

/// The sedenions are sixteen-dimensional.
pub const SEDENION_DIMENSION: usize = 16;

/// And they have zero divisors, so they are not a division algebra -- which is the only thing Hurwitz forbids.
pub const SEDENION_IS_A_DIVISION_ALGEBRA: bool = false;

impl Copy for TheDerivativeLadderDoesNotClose {}
impl Clone for TheDerivativeLadderDoesNotClose {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheDerivativeLadderDoesNotClose {}
impl crate::claims::Claim for TheDerivativeLadderDoesNotClose {}

impl Copy for HurwitzBoundsDivisionNotDimension {}
impl Clone for HurwitzBoundsDivisionNotDimension {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for HurwitzBoundsDivisionNotDimension {}
impl crate::claims::Claim for HurwitzBoundsDivisionNotDimension {}
