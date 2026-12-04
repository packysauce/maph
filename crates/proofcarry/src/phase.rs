//! The phase is a circle, and the error term is exactly what the circle throws away.
//!
//! # The phase
//!
//! `zeta(s) = |zeta(s)| * e^(i arg zeta(s))`, so the plane goes to an **angle** and a **height**:
//!
//! ```text
//!   arg zeta(s)
//!   -----------  =  S(T)          on the critical line, in **half turns**
//!       pi
//! ```
//!
//! `S(T)` is the wobble in the zero count, `N(T) = theta(T)/pi + 1 + S(T)`, and it is the error term
//! of the counting function. So the error term is a **phase measured in half turns**, which is the
//! same unit [`crate::cone::half_turns`] puts a cone's holonomy in.
//!
//! # And the bound is invisible to the circle
//!
//! An angle lives on a circle, so `S` and `S + 2` are the **same phase**. They are not the same error:
//! they differ by two half turns. Which means:
//!
//! ```text
//!   for any bound B, one of S and S + 2 is inside it and the other is not
//! ```
//!
//! So **no bound on the error is a property of the phase.** A bound is a property of the **lift** --
//! of the path taken to get there -- and the lift is precisely the data the circle discards.
//! [`NoBoundOnTheErrorIsAPropertyOfThePhase`] is that argument, in integers.
//!
//! That is the honest reason every compactification in this crate has ended the same way: the sphere,
//! the circle, the closed surface can all hold the *argument* or the *phase*, and the error term is
//! defined as the part that neither can see.
//!
//! # So the surface is a cylinder, and a torus is what the books refuse
//!
//! ```text
//!   arg zeta        periodic          a circle
//!   log |zeta|      not periodic      a line, because -infinity at every zero and +infinity at 1
//!   ------------------------------------------------------------------------------------------
//!   the image:      S^1 x R           a cylinder
//! ```
//!
//! A torus is `S^1 x S^1`, which needs the height periodic too -- bounded -- which needs **finitely
//! many zeros**, since every zero is a trip down to `-infinity`. So the torus is not a better surface
//! than the cylinder; it is the surface the arithmetic forbids, and for the same reason as
//! [`crate::cone::TheBooksDoNotBalance`].
//!
//! # The curve is a helix, and winding on a cylinder is free
//!
//! The circle is in the **value**, not in the **parameter**. `arg zeta` is multivalued mod a whole
//! turn, so the value's factor wraps; but `t` never returns, so the parameter is a line and nothing
//! is identified there. A curve that wraps its angle and never returns is a **helix**, and the whole
//! of what that buys is that winding is *unconstrained*: the cylinder has unbounded height, so two
//! laps can never collide, and the number of laps costs nothing at all.
//!
//! [`AWindingOnACylinderNeverCloses`] is that, in integers. And [`ATorusForcesAClosureCount`] is the
//! contrast that makes it mean something: close the height as well and the winding is *forced* to
//! return, at a lap count that is computed rather than chosen. `zeta` has no period, so that count
//! never applies -- which is the same reason the cylinder never had to answer for its laps.
//!
//! And the size of the circle is a **unit and not a threshold**: a full turn is `2` in half turns,
//! `4` in quarters and `2 pi` in radians, and all three are the same circle. What makes a cylinder is
//! the identification of the ends, not the distance between them.
//!
//! # And it is not an attractor
//!
//! An attractor is the omega-limit set of an orbit of an autonomous flow. The curve
//! `t -> zeta(1/2 + it)` is a **graph over `t`**, and `t` strictly increases, so its omega-limit set
//! sits at `t = infinity` -- outside the space. There is no attractor here, only a limit at infinity;
//! which is the same sentence as "the error term is the hole", one vocabulary over.
//!
//! ```
//! use proofcarry::phase::{NoBoundOnTheErrorIsAPropertyOfThePhase, phase_of};
//!
//! let _ = NoBoundOnTheErrorIsAPropertyOfThePhase::<3>::witness();
//! // 7 half turns of error is 1 half turn of phase
//! assert_eq!(phase_of(7), 1);
//! assert_eq!(phase_of(9), 1);
//! ```

/// The phase a given number of half-turns of error sits at: `S` reduced into `0..2`.
///
/// ```
/// use proofcarry::phase::phase_of;
///
/// assert_eq!(phase_of(0), 0);
/// assert_eq!(phase_of(1), 1);
/// assert_eq!(phase_of(2), 0);   // a whole turn, so back where it started
/// assert_eq!(phase_of(5), 1);
/// ```
pub const fn phase_of(half_turns_of_error: usize) -> usize {
    half_turns_of_error % 2
}

/// No bound on the error is a property of the phase: some lift of the same phase is always outside it.
///
/// The argument is one line. Two lifts of one phase differ by `2 * jumps`, so however large `BOUND`
/// is, taking `jumps` big enough puts a second lift of the identical phase outside it. A quantity
/// that can be changed without changing the phase is not a function of the phase, and a bound on it
/// is not either.
///
/// ```
/// use proofcarry::phase::NoBoundOnTheErrorIsAPropertyOfThePhase;
///
/// let _ = NoBoundOnTheErrorIsAPropertyOfThePhase::<5>::witness();
/// ```
pub struct NoBoundOnTheErrorIsAPropertyOfThePhase<const BOUND: usize>;

impl<const BOUND: usize> NoBoundOnTheErrorIsAPropertyOfThePhase<BOUND> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // start at a lift that is comfortably inside the bound
        let inside = 0usize;
        assert!(
            inside <= BOUND,
            "the starting lift was already outside the bound"
        );
        // and find a second lift of the very same phase that is outside it
        let mut jumps = 0usize;
        while 2 * jumps <= BOUND {
            jumps += 1;
        }
        let outside = inside + 2 * jumps;
        assert!(outside > BOUND, "no second lift escaped the bound");
        // the same phase, on both sides of the bound
        assert!(
            phase_of(outside) == phase_of(inside),
            "the second lift was at a different phase"
        );
        assert!(
            phase_of(outside + 2) == phase_of(outside),
            "adding a whole turn changed the phase"
        );
        Self
    }
}

/// The phase is unchanged by a change of unit, so the circle's size is bookkeeping.
///
/// `phase_of` reduces modulo `2` because the unit is half turns. Reduce modulo `4` instead -- quarters
/// -- and every half turn is two quarters, so the same points come back. Nothing special happens at
/// `2`: what makes the cylinder is that the ends are glued, not how far apart they are.
///
/// ```
/// use proofcarry::phase::TheAngleIsAUnitNotAThreshold;
///
/// let _ = TheAngleIsAUnitNotAThreshold::witness();
/// ```
pub struct TheAngleIsAUnitNotAThreshold;

impl TheAngleIsAUnitNotAThreshold {
    /// The phase in `UNITS_PER_TURN` units per turn.
    pub const fn in_units(half_turns_of_error: usize, units_per_turn: usize) -> usize {
        assert!(units_per_turn >= 1, "a turn has at least one unit");
        (units_per_turn / 2) * half_turns_of_error % units_per_turn
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut error = 0usize;
        while error <= 24 {
            // half turns and quarters name the same point of the same circle
            let in_half_turns = Self::in_units(error, 2);
            let in_quarters = Self::in_units(error, 4) / 2;
            let in_sixths = Self::in_units(error, 6) / 3;
            assert!(
                in_half_turns == in_quarters && in_quarters == in_sixths,
                "the phase depended on the unit it was measured in"
            );
            // and one whole turn is still one whole turn, whatever it is called
            assert!(
                Self::in_units(error + 2, 2) == in_half_turns,
                "a whole turn in half turns was not a whole turn"
            );
            assert!(
                Self::in_units(error + 4, 4) == Self::in_units(error, 4),
                "a whole turn in quarters was not a whole turn"
            );
            error += 1;
        }
        Self
    }
}

/// A helix on a cylinder winds forever and never closes: the phase repeats, the height does not.
///
/// Lap `k` is at phase `k mod 2` and at height `k * PITCH`. The phase repeats every two laps and the
/// height strictly increases at every one, so no two laps are the same point -- for any number of
/// laps at all. **That is what a cylinder gives a winding: no constraint.**
///
/// ```
/// use proofcarry::phase::AWindingOnACylinderNeverCloses;
///
/// let _ = AWindingOnACylinderNeverCloses::<5, 12>::witness();
/// ```
pub struct AWindingOnACylinderNeverCloses<const PITCH: usize, const LAPS: usize>;

impl<const PITCH: usize, const LAPS: usize> AWindingOnACylinderNeverCloses<PITCH, LAPS> {
    /// The height reached on lap `lap`.
    pub const fn height(lap: usize) -> usize {
        match lap.checked_mul(PITCH) {
            Some(height) => height,
            None => panic!("the helix ran out of height"),
        }
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(PITCH >= 1, "a helix has to climb");
        assert!(LAPS >= 1, "a winding has at least one lap");
        assert!(
            Self::height(0) == 0,
            "the first lap did not start at the bottom"
        );
        // the phase comes back every two laps, and the height never does
        let mut lap = 0usize;
        while lap < LAPS {
            assert!(
                phase_of(lap + 2) == phase_of(lap),
                "the phase did not come back after a whole turn"
            );
            assert!(
                Self::height(lap + 1) > Self::height(lap),
                "the helix came back to a height it had used"
            );
            lap += 1;
        }
        Self
    }
}

/// On a torus the winding is forced to close, and the number of laps is computed rather than chosen.
///
/// With the height periodic of `PERIOD`, lap `k` and lap `k + L` are the same point exactly when
/// `L * PITCH` is a multiple of `PERIOD` and `L` is a multiple of `2` for the phase. So the closing
/// lap count is the least common multiple of that quotient and `2` -- a finite number, and the torus
/// has no winding that does not obey it.
///
/// This is the count `zeta` never has to pay, because it has no period to close against.
///
/// ```
/// use proofcarry::phase::ATorusForcesAClosureCount;
///
/// // a period of twelve with a climb of five closes after twelve laps: 12 * 5 is five periods
/// assert_eq!(ATorusForcesAClosureCount::<12, 5>::closure_laps(), 12);
/// // and a climb that already fits the period closes sooner
/// assert_eq!(ATorusForcesAClosureCount::<12, 4>::closure_laps(), 6);
/// ```
pub struct ATorusForcesAClosureCount<const PERIOD: usize, const PITCH: usize>;

impl<const PERIOD: usize, const PITCH: usize> ATorusForcesAClosureCount<PERIOD, PITCH> {
    /// The laps the height alone needs before it comes back.
    pub const fn height_laps() -> usize {
        assert!(
            PERIOD >= 1 && PITCH >= 1,
            "a torus needs a period and a climb"
        );
        PERIOD / crate::ratio::gcd(PERIOD, PITCH)
    }

    /// The laps the whole point needs: the phase's two, and the height's.
    pub const fn closure_laps() -> usize {
        let height = Self::height_laps();
        height / crate::ratio::gcd(height, 2) * 2
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            PERIOD >= 1 && PITCH >= 1,
            "a torus needs a period and a climb"
        );
        let laps = Self::closure_laps();
        // the height really does come back
        assert!(
            (laps * PITCH) % PERIOD == 0,
            "the height did not come back after the closing lap count"
        );
        // the phase really does come back
        assert!(
            laps % 2 == 0,
            "the phase did not come back after the closing lap count"
        );
        // and no earlier lap does both, which is what makes it the first closure
        let mut earlier = 1usize;
        while earlier < laps {
            assert!(
                !((earlier * PITCH) % PERIOD == 0 && earlier % 2 == 0),
                "an earlier lap closed the loop, so this was not the first closure"
            );
            earlier += 1;
        }
        Self
    }
}

/// The image is a cylinder and not a torus, because the height goes down once per zero.
///
/// `log |zeta|` is bounded on a torus, and it is not bounded here: at a zero of order `m` approached
/// to depth `k` the height is `-m * k` levels, which is unbounded below in `k`. So the second factor
/// of the product is a **line**, and a line times a circle is a cylinder.
///
/// `ZEROES` is how many zeros the compactification would have to absorb. One is already enough to
/// make the height unbounded, and the count is in the type so the refusal scales with it.
///
/// ```
/// use proofcarry::phase::{TheImageIsACylinderNotATorus, height_below_a_zero};
///
/// let _ = TheImageIsACylinderNotATorus::<1, 4>::witness();
/// // ten levels down from a double zero is twenty levels below the surface
/// assert_eq!(height_below_a_zero(2, 10), 20);
/// ```
pub struct TheImageIsACylinderNotATorus<const ZEROES: usize, const DEPTH: usize>;

/// How far `log |zeta|` has fallen, in levels, at depth `k` from a zero of order `ORDER`.
///
/// ```
/// use proofcarry::phase::height_below_a_zero;
///
/// assert_eq!(height_below_a_zero(1, 3), 3);   // a simple zero, three levels down
/// ```
pub const fn height_below_a_zero(order: usize, depth: usize) -> usize {
    assert!(order >= 1, "a zero has an order of at least one");
    order * depth
}

impl<const ZEROES: usize, const DEPTH: usize> TheImageIsACylinderNotATorus<ZEROES, DEPTH> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(ZEROES >= 1, "a torus would need no zeros at all");
        assert!(DEPTH >= 1, "there is no fall without a depth");
        // the angle is periodic, so it is a circle whatever happens
        assert!(
            phase_of(2 * ZEROES) == phase_of(0),
            "the angle stopped being periodic"
        );
        // the height is not: going one level deeper always goes further down
        let mut level = 1usize;
        while level <= DEPTH {
            assert!(
                height_below_a_zero(1, level + 1) > height_below_a_zero(1, level),
                "the height stopped falling, so the surface would close"
            );
            level += 1;
        }
        // and the fall does not stop at any depth, which is what "not periodic" means
        let mut fall = DEPTH;
        let mut steps = 0usize;
        while steps < 4 {
            let deeper = fall + DEPTH;
            assert!(deeper > fall, "the height stopped falling");
            fall = deeper;
            steps += 1;
        }
        // one circle, one line: a cylinder, and the torus is refused by the zeros
        assert!(ZEROES >= 1);
        Self
    }
}

impl<const BOUND: usize> Copy for NoBoundOnTheErrorIsAPropertyOfThePhase<BOUND> {}
impl<const BOUND: usize> Clone for NoBoundOnTheErrorIsAPropertyOfThePhase<BOUND> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const BOUND: usize> crate::claims::sealed::Sealed
    for NoBoundOnTheErrorIsAPropertyOfThePhase<BOUND>
{
}
impl<const BOUND: usize> crate::claims::Claim for NoBoundOnTheErrorIsAPropertyOfThePhase<BOUND> {}

impl Copy for TheAngleIsAUnitNotAThreshold {}
impl Clone for TheAngleIsAUnitNotAThreshold {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheAngleIsAUnitNotAThreshold {}
impl crate::claims::Claim for TheAngleIsAUnitNotAThreshold {}

impl<const PITCH: usize, const LAPS: usize> Copy for AWindingOnACylinderNeverCloses<PITCH, LAPS> {}
impl<const PITCH: usize, const LAPS: usize> Clone for AWindingOnACylinderNeverCloses<PITCH, LAPS> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const PITCH: usize, const LAPS: usize> crate::claims::sealed::Sealed
    for AWindingOnACylinderNeverCloses<PITCH, LAPS>
{
}
impl<const PITCH: usize, const LAPS: usize> crate::claims::Claim
    for AWindingOnACylinderNeverCloses<PITCH, LAPS>
{
}

impl<const PERIOD: usize, const PITCH: usize> Copy for ATorusForcesAClosureCount<PERIOD, PITCH> {}
impl<const PERIOD: usize, const PITCH: usize> Clone for ATorusForcesAClosureCount<PERIOD, PITCH> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const PERIOD: usize, const PITCH: usize> crate::claims::sealed::Sealed
    for ATorusForcesAClosureCount<PERIOD, PITCH>
{
}
impl<const PERIOD: usize, const PITCH: usize> crate::claims::Claim
    for ATorusForcesAClosureCount<PERIOD, PITCH>
{
}

impl<const ZEROES: usize, const DEPTH: usize> Copy for TheImageIsACylinderNotATorus<ZEROES, DEPTH> {}
impl<const ZEROES: usize, const DEPTH: usize> Clone
    for TheImageIsACylinderNotATorus<ZEROES, DEPTH>
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<const ZEROES: usize, const DEPTH: usize> crate::claims::sealed::Sealed
    for TheImageIsACylinderNotATorus<ZEROES, DEPTH>
{
}
impl<const ZEROES: usize, const DEPTH: usize> crate::claims::Claim
    for TheImageIsACylinderNotATorus<ZEROES, DEPTH>
{
}
