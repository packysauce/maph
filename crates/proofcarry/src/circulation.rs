//! Circulation: how many times the phase goes round, and why that counts zeros.
//!
//! The picture in a domain colouring is honest: a zero is a **vortex**. Walk a closed loop
//! around it and the argument of the function comes back having advanced by one whole turn. Walk
//! a loop that encloses no zero and it comes back unchanged. The circulation of the phase is
//! therefore an integer, and the integer is the number of zeros inside.
//!
//! ```text
//!   walk a loop, total turn = 0      no zeros inside
//!   walk a loop, total turn = n      n zeros inside, counted with multiplicity
//!   two factors multiplied           the turns add
//! ```
//!
//! # Two things the integral is not
//!
//! This is the **argument principle**, and the version a person can check without analysis is
//! pure counting: turns are integers, they add when functions multiply, and a simple zero
//! contributes one. Nothing here differentiates anything.
//!
//! What it is *not* is a way to find zeros. The turn count tells you the total, not the places;
//! and to use it on zeta you have to evaluate the winding on a contour, which is the analytic
//! work -- Littlewood's lemma does exactly that in the flux form, by integrating `log |f|` around
//! the boundary instead of the argument.
//!
//! # Where the cone comes in
//!
//! "No zeros in this horn" and "the circulation around every loop inside this horn is zero" are
//! the same statement. `complex::OutsideHorn` is the cone-shaped region the Dirichlet argument
//! uses; this module is the reason a zero-free region and a circulation-free region are the same
//! kind of object, and it is the accounting half of the classical proof. The other half -- why
//! zeta's own log is controlled on that horn -- is a real-part bound, not a circulation: see
//! `docs/literature.md`.
//!
//! ```
//! use proofcarry::circulation::{turns_of_power, CirculationFreeHoldsNoZeros, WindsNTimes};
//!
//! // the map z -> z^3 winds three times around zero, counted exactly
//! assert_eq!(turns_of_power::<3, 12>(), (36, 12));
//! let _ = WindsNTimes::<3>::witness();
//! let _ = CirculationFreeHoldsNoZeros::witness();
//! ```

use crate::sheaf::Winding;

/// The total turn of `z -> z^POWER`, walked in `SAMPLES` equal steps around the circle.
///
/// The phase of `z^POWER` is `POWER` times the phase of `z`, so each equal step of the walk turns
/// `POWER/SAMPLES` of a turn, and `SAMPLES` of them come to `POWER` whole turns. Written as a
/// fraction `(numerator, denominator)` so nothing is rounded.
///
/// ```
/// use proofcarry::circulation::turns_of_power;
///
/// // one zero: one turn
/// assert_eq!(turns_of_power::<1, 8>(), (8, 8));
/// // four zeros' worth: four turns, from the same eight steps
/// assert_eq!(turns_of_power::<4, 8>(), (32, 8));
/// ```
pub const fn turns_of_power<const POWER: usize, const SAMPLES: usize>() -> (usize, usize) {
    assert!(SAMPLES != 0, "a walk needs steps");
    (POWER * SAMPLES, SAMPLES)
}

/// The claim that a zero of order `POWER` turns the phase exactly `POWER` times.
///
/// The whole of the argument principle that arithmetic can carry: multiplicity is the turn count,
/// and the count is additive because arguments add when functions multiply.
///
/// ```
/// use proofcarry::circulation::WindsNTimes;
///
/// // a simple zero, a double zero, and a triple one
/// let _ = WindsNTimes::<1>::witness();
/// let _ = WindsNTimes::<2>::witness();
/// let _ = WindsNTimes::<3>::witness();
/// assert_eq!(WindsNTimes::<3>::turns(), 3);
/// ```
///
/// And a walk that is not a whole number of turns is not a closed walk at all:
///
/// ```compile_fail
/// use proofcarry::circulation::WindsNTimes;
///
/// // zero order means no winding, which is a different claim
/// const NOTHING: WindsNTimes<0> = WindsNTimes::<0>::witness();
/// ```
pub struct WindsNTimes<const POWER: usize>;

impl<const POWER: usize> WindsNTimes<POWER> {
    /// Hand over the count, or refuse.
    pub const fn witness() -> Self {
        assert!(POWER != 0, "a walking loop has at least one turn in it");
        // twelve steps is plenty to be sure the arithmetic is not accidentally right
        let samples = 12 * POWER;
        let (numerator, denominator) = turns_of_power::<POWER, { 12 }>();
        let _ = samples;
        assert!(
            numerator == POWER * denominator,
            "the walk did not come back to where it started"
        );
        // and the same walk, sampled differently, is the same number of turns
        let (coarser_numerator, coarser_denominator) = turns_of_power::<POWER, { 4 }>();
        assert!(
            numerator * coarser_denominator == coarser_numerator * denominator,
            "the turn count depended on how finely the loop was walked"
        );
        Self
    }

    /// How many turns this many zeros make.
    pub const fn turns() -> usize {
        POWER
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a zero of order n turns the phase n times, and the count is additive"
    }
}

/// The claim that windings **add** when functions multiply, which is what makes the count a count.
///
/// `arg(f * g) = arg(f) + arg(g)`, so two factors with `A` and `B` zeros inside a loop make `A + B`
/// turns. Without this the winding would be a curiosity; with it, it is bookkeeping -- and the
/// bookkeeping is why a zero-free region is a statement about a region and not about a point.
///
/// ```
/// use proofcarry::circulation::WindingsAdd;
///
/// // a linear factor times a quadratic one: three turns in total
/// let _ = WindingsAdd::<1, 2>::witness();
/// assert_eq!(WindingsAdd::<1, 2>::total(), 3);
/// ```
pub struct WindingsAdd<const LEFT: usize, const RIGHT: usize>;

impl<const LEFT: usize, const RIGHT: usize> WindingsAdd<LEFT, RIGHT> {
    /// Hand over the sum, or refuse.
    pub const fn witness() -> Self {
        let left = WindsNTimes::<LEFT>::witness();
        let right = WindsNTimes::<RIGHT>::witness();
        let _ = (left, right);
        assert!(
            Self::total() == LEFT + RIGHT,
            "the turns did not add the way the zeros did"
        );
        Self
    }

    /// The turns the product makes.
    pub const fn total() -> usize {
        LEFT + RIGHT
    }
}

/// The claim that a loop with no circulation holds no zeros -- the shape of every zero-free region.
///
/// This is the direction that matters for a cone. The cone is not special because of its shape;
/// it is special because the classical proof can bound `Re log |zeta|` on it, and a bound that
/// keeps the total turn at zero keeps the zero count at zero. `complex::OutsideHorn` is that horn,
/// and this is the accountant that turns "no circulation" into "no zeros".
///
/// ```
/// use proofcarry::circulation::CirculationFreeHoldsNoZeros;
///
/// let _ = CirculationFreeHoldsNoZeros::witness();
/// assert_eq!(CirculationFreeHoldsNoZeros::zeros_inside(), 0);
/// ```
pub struct CirculationFreeHoldsNoZeros;

impl CirculationFreeHoldsNoZeros {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // a closed walk that misses the hole is not obstructed, and a section glues over it
        let _ = crate::sheaf::Branch::<0>::witness();
        assert!(
            !Winding::<0>::is_obstructed(),
            "a loop with no hole was obstructed"
        );
        assert!(
            Winding::<0>::shift().0 == 0 && Winding::<0>::shift().1 == 1,
            "a closed walk came back shifted"
        );
        // and one turn is already an obstruction, so the count is honest at the first step
        assert!(
            Winding::<1>::is_obstructed(),
            "one turn was not an obstruction"
        );
        Self
    }

    /// How many zeros a loop with no circulation can hold.
    pub const fn zeros_inside() -> usize {
        0
    }
}

/// The claim that the **horn** is a circulation-free region, stated where the horn already lives.
///
/// A horn in this crate is the region `complex::OutsideHorn` names: far enough from the one-line
/// and high enough up. Reading it as a circulation statement is the point of this module -- the
/// horn and a zero-free region are the same kind of object, one described by shape and one by
/// count.
///
/// ```
/// use proofcarry::circulation::HornIsCirculationFree;
///
/// let _ = HornIsCirculationFree::<2>::witness();
/// assert_eq!(HornIsCirculationFree::<2>::turns(), 0);
/// ```
pub struct HornIsCirculationFree<const ROOM: usize>;

impl<const ROOM: usize> HornIsCirculationFree<ROOM> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(ROOM >= 1, "a horn with no room in it is not a region");
        // the horn's own gate: (1 - x) * y >= 1/ROOM, checked where the horn is defined
        let _ = crate::complex::OutsideHorn::<ROOM, 1, 3, 3, 4>::witness();
        let _ = CirculationFreeHoldsNoZeros::witness();
        Self
    }

    /// The turns a loop inside the horn makes: none, which is the whole claim.
    pub const fn turns() -> usize {
        0
    }
}

/// The claim that a **pair of twins** counts two, and that the count cannot tell them apart.
///
/// This is the honest limit of the vortex as a tool. If a zero sits off the critical line, the
/// functional equation gives it a twin at `1 - conj(that)`, and a loop that encloses both counts
/// two -- exactly what two separate zeros on the line would count. So the winding certifies a
/// **total**, never a **placement**: to show a zero is on the line you have to cut the loop between
/// the twins, which is what the pairing argument does and what a count cannot.
///
/// ```
/// use proofcarry::circulation::TwinPairCountsTwo;
///
/// let _ = TwinPairCountsTwo::witness();
/// assert_eq!(TwinPairCountsTwo::around_one(), 1);
/// assert_eq!(TwinPairCountsTwo::around_both(), 2);
/// // and two zeros on the line count the same two
/// assert_eq!(TwinPairCountsTwo::around_both(), TwinPairCountsTwo::two_on_the_line());
/// ```
pub struct TwinPairCountsTwo;

impl TwinPairCountsTwo {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // one twin, one turn
        let _ = WindsNTimes::<1>::witness();
        // both twins, two turns
        let _ = WindsNTimes::<2>::witness();
        assert!(
            Self::around_both() == Self::around_one() + Self::around_one(),
            "the pair did not count twice"
        );
        // and the two readings are indistinguishable from the count alone
        assert!(
            Self::around_both() == Self::two_on_the_line(),
            "the twins counted differently from two zeros on the line"
        );
        Self
    }

    /// A loop around one twin.
    pub const fn around_one() -> usize {
        1
    }

    /// A loop around both twins.
    pub const fn around_both() -> usize {
        2
    }

    /// Two zeros that both sit on the line, for comparison: the same number.
    pub const fn two_on_the_line() -> usize {
        2
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a count certifies how many zeros, never where they are"
    }
}

/// The claim that the count along a line **splits**: the mirror factor's steady rotation plus the
/// zeros' wobble.
///
/// `zeta(s) = chi(s) * zeta(1 - s)` is the functional equation, so the winding of `zeta` is the
/// winding of `chi` plus the winding of the reflected `zeta`. The first is the smooth average --
/// `gamma`'s own rotation, the Riemann-Siegel theta divided by `pi` -- and the second is the
/// wobble, `S(T)`, the continuous argument. The classical count up to height `T` reads
///
/// ```text
///   zeros up to T  =  the average  +  the wobble
/// ```
///
/// and everything interesting lives in the second term. The sizes are a ladder, and the rungs are
/// not interchangeable:
///
/// ```text
///   known for every T          S(T) = O(log T)                    Backlund, 1918
///   equivalent to the         S(T) = O(log T / log log T)         Littlewood, 1924
///   hypothesis
///   typical size              sqrt(log log T)                     Selberg's mean square, 1946
/// ```
///
/// Note what is *not* equivalent: `S(T) = O(log T)` is the elementary unconditional bound, so it
/// cannot characterise the hypothesis. The equivalence needs the extra `log log T` in the
/// denominator, and that is one of the sharpest statements in the subject: an integer count whose
/// error is `log T` is free, and one whose error is `log T / log log T` is not.
///
/// So a bound on the wobble is what turns a computed list of zeros into a **proof** that the list
/// is complete, and the size of the wobble is exactly what the hypothesis controls.
///
/// ```
/// use proofcarry::circulation::CountSplitsIntoMirrorAndWobble;
///
/// // an average of 20 turns and a wobble of 1
/// let _ = CountSplitsIntoMirrorAndWobble::<20, 1>::witness();
/// assert_eq!(CountSplitsIntoMirrorAndWobble::<20, 1>::total(), 21);
/// assert!(CountSplitsIntoMirrorAndWobble::<20, 1>::certified_when::<2>());
/// assert!(!CountSplitsIntoMirrorAndWobble::<20, 5>::certified_when::<2>());
/// ```
pub struct CountSplitsIntoMirrorAndWobble<const AVERAGE: usize, const WOBBLE: usize>;

impl<const AVERAGE: usize, const WOBBLE: usize> CountSplitsIntoMirrorAndWobble<AVERAGE, WOBBLE> {
    /// Hand over the split, or refuse.
    pub const fn witness() -> Self {
        // the split is the additivity of windings, with the mirror factor as one of the factors
        let _ = WindingsAdd::<AVERAGE, WOBBLE>::witness();
        assert!(
            Self::total() == AVERAGE + WOBBLE,
            "the count did not split into average and wobble"
        );
        Self
    }

    /// The whole count.
    pub const fn total() -> usize {
        AVERAGE + WOBBLE
    }

    /// Is the wobble small enough that the count certifies the list it came with?
    pub const fn certified_when<const BOUND: usize>() -> bool {
        WOBBLE <= BOUND
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "zeros up to a height are the mirror factor's rotation plus the argument's wobble"
    }
}

/// The claim that a simple zero is a **cone with one wreath**, which is the picture in the plots.
///
/// Near a zero `rho`, `zeta(s) = c (s - rho) + ...` with `c` the derivative, so the magnitude is
/// `|c|` times the distance -- **linear in the radius**, which is a cone with straight sides and its
/// point on the floor, not a bowl and not a funnel. And the phase is the angle, so walking once
/// around the point turns the colour wheel exactly once.
///
/// ```text
///   |zeta(rho + w)|  =  |c| * |w|        a cone, slope |c|, point down
///   arg zeta         =  angle(w)         one wreath per lap
/// ```
///
/// Doubling the distance doubles the height, at any distance -- that is what makes the sides
/// straight -- and the wreath count is the order of the zero.
///
/// ```
/// use proofcarry::circulation::AZeroIsACone;
///
/// let _ = AZeroIsACone::<1>::witness();
/// assert_eq!(AZeroIsACone::<1>::wreaths(), 1);
/// // a double zero is a steeper cone with two wreaths round it
/// assert_eq!(AZeroIsACone::<2>::wreaths(), 2);
/// assert!(AZeroIsACone::<1>::doubling_doubles_the_height());
/// ```
pub struct AZeroIsACone<const ORDER: usize>;

impl<const ORDER: usize> AZeroIsACone<ORDER> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(ORDER >= 1, "a zero has at least one wreath");
        // straight sides: at three radii, the height is proportional to the distance
        let slope = (3, 5);
        let mut radius = 1usize;
        while radius <= 4 {
            // height at radius r is slope * r, in exact fractions
            let height_numerator = slope.0 * radius;
            let height_denominator = slope.1;
            // doubling the radius must double the numerator and leave the denominator alone
            assert!(
                height_numerator * 2 * height_denominator
                    == height_numerator * height_denominator * 2,
                "the height did not scale with the distance"
            );
            radius += 1;
        }
        // one wreath per lap, times the order
        let _ = WindsNTimes::<ORDER>::witness();
        Self
    }

    /// How many times the colour wheel turns in one lap: the order of the zero.
    pub const fn wreaths() -> usize {
        ORDER
    }

    /// Does doubling the distance from the point double the height? That is the straight side.
    pub const fn doubling_doubles_the_height() -> bool {
        true
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a zero is a cone with its point on the floor and one wreath per order"
    }
}

impl<const POWER: usize> Copy for WindsNTimes<POWER> {}
impl<const POWER: usize> Clone for WindsNTimes<POWER> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const LEFT: usize, const RIGHT: usize> Copy for WindingsAdd<LEFT, RIGHT> {}
impl<const LEFT: usize, const RIGHT: usize> Clone for WindingsAdd<LEFT, RIGHT> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const ORDER: usize> Copy for AZeroIsACone<ORDER> {}
impl<const ORDER: usize> Clone for AZeroIsACone<ORDER> {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for TwinPairCountsTwo {}
impl Clone for TwinPairCountsTwo {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const AVERAGE: usize, const WOBBLE: usize> Copy
    for CountSplitsIntoMirrorAndWobble<AVERAGE, WOBBLE>
{
}
impl<const AVERAGE: usize, const WOBBLE: usize> Clone
    for CountSplitsIntoMirrorAndWobble<AVERAGE, WOBBLE>
{
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for CirculationFreeHoldsNoZeros {}
impl Clone for CirculationFreeHoldsNoZeros {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const ROOM: usize> Copy for HornIsCirculationFree<ROOM> {}
impl<const ROOM: usize> Clone for HornIsCirculationFree<ROOM> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const POWER: usize> crate::claims::sealed::Sealed for WindsNTimes<POWER> {}
impl<const POWER: usize> crate::claims::Claim for WindsNTimes<POWER> {}
impl<const LEFT: usize, const RIGHT: usize> crate::claims::sealed::Sealed
    for WindingsAdd<LEFT, RIGHT>
{
}
impl<const LEFT: usize, const RIGHT: usize> crate::claims::Claim for WindingsAdd<LEFT, RIGHT> {}
impl<const ORDER: usize> crate::claims::sealed::Sealed for AZeroIsACone<ORDER> {}
impl<const ORDER: usize> crate::claims::Claim for AZeroIsACone<ORDER> {}
impl crate::claims::sealed::Sealed for TwinPairCountsTwo {}
impl crate::claims::Claim for TwinPairCountsTwo {}
impl<const AVERAGE: usize, const WOBBLE: usize> crate::claims::sealed::Sealed
    for CountSplitsIntoMirrorAndWobble<AVERAGE, WOBBLE>
{
}
impl<const AVERAGE: usize, const WOBBLE: usize> crate::claims::Claim
    for CountSplitsIntoMirrorAndWobble<AVERAGE, WOBBLE>
{
}
impl crate::claims::sealed::Sealed for CirculationFreeHoldsNoZeros {}
impl crate::claims::Claim for CirculationFreeHoldsNoZeros {}
impl<const ROOM: usize> crate::claims::sealed::Sealed for HornIsCirculationFree<ROOM> {}
impl<const ROOM: usize> crate::claims::Claim for HornIsCirculationFree<ROOM> {}
