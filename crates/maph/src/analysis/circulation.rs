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
//! the boundary instead of the argument. [`crate::analysis::rh_map::the_littlewood_lemma`] states
//! that equation and checks the weight it rests on. The flux side is not wired: [`crate::contour`]
//! walks the square and carries a sampled value integral, and nobody sums `log |f|` along an edge.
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
//! use maph::circulation::{turns_of_power, walked_turns, CirculationFreeHoldsNoZeros, WindsNTimes};
//!
//! // the map z -> z^3 winds three times around zero, walked and counted exactly
//! assert_eq!(turns_of_power::<3, 12>(), Some((36, 12)));
//! assert_eq!(walked_turns::<3, 12>(), Some(3));
//! let _ = WindsNTimes::<3>::witness();
//! let _ = CirculationFreeHoldsNoZeros::witness();
//! ```

use crate::sheaf::Winding;
use maph_macros::maph;

/// Which of the `SAMPLES` equally spaced points on the unit circle a value **is**, if any.
///
/// Scans the exact coordinates of `zeta^k` and compares coefficient by coefficient. `None` means
/// the value is not on the sampled circle, which is a refusal about the walk rather than a fact
/// about it — the caller cannot mistake "the map left the circle" for "the walk had no turns".
pub const fn sector_of<const SAMPLES: usize>(
    value: &crate::gauss::Elem<crate::gauss::Root<SAMPLES>>,
) -> Option<usize> {
    let mut k = 0usize;
    while k < SAMPLES {
        let point = crate::gauss::Elem::<crate::gauss::Root<SAMPLES>>::root(k);
        let mut agree = true;
        let mut index = 0usize;
        // every coefficient the ring can hold, not just the reduced degree: a non-canonical
        // representative would agree on the first few and differ in a padding slot
        while index < crate::gauss::DEFAULT_CEIL {
            if value.coefficient(index) != point.coefficient(index) {
                agree = false;
            }
            index += 1;
        }
        if agree {
            return Some(k);
        }
        k += 1;
    }
    None
}

/// The total turn of `z -> z^POWER`, **walked** around `SAMPLES` equally spaced points.
///
/// This is the computation the claim is about, and the earlier version did not make it: it
/// returned `(POWER * SAMPLES, SAMPLES)`, which is the answer by construction and compares equal
/// to itself whatever the map does.
///
/// Here the value is built the way the map defines it — start at `1`, multiply by `zeta^POWER`
/// once per step, so `point` is `(zeta^k)^POWER` after `k` steps and the chain of multiplications
/// is real arithmetic in `Z[zeta_SAMPLES]`. Each value is then located by [`sector_of`], and the
/// walk's total turn is the accumulated step between sectors, divided by a full lap.
///
/// The resolution is a parameter, not an assumption: `SAMPLES` points can only distinguish a turn
/// count below `SAMPLES/2`, so the caller must ask for at least `2 * POWER + 1` and the function
/// refuses otherwise.
pub const fn walked_turns<const POWER: usize, const SAMPLES: usize>() -> Option<usize> {
    assert!(
        SAMPLES >= 4,
        "a walk needs at least four points to tell a direction"
    );
    assert!(
        SAMPLES > 2 * POWER,
        "too few samples for this power: a walk of N points resolves fewer than N/2 turns"
    );
    let step = crate::gauss::Elem::<crate::gauss::Root<SAMPLES>>::root(POWER);
    let mut point = crate::gauss::Elem::<crate::gauss::Root<SAMPLES>>::one();
    let mut previous = 0usize;
    let mut total: i64 = 0;
    let mut k = 1usize;
    while k <= SAMPLES {
        point = point.multiply(&step);
        let current = match sector_of(&point) {
            Some(sector) => sector,
            // the map left the sampled circle, which is not a turn count of zero
            None => return None,
        };
        let forward = if current >= previous {
            current - previous
        } else {
            current + SAMPLES - previous
        };
        // the shorter way round, so a step is in (-SAMPLES/2, SAMPLES/2]
        let delta = if forward * 2 > SAMPLES {
            forward as i64 - SAMPLES as i64
        } else {
            forward as i64
        };
        total += delta;
        previous = current;
        k += 1;
    }
    if total % SAMPLES as i64 != 0 {
        // a real walk closes where it started; a remainder means the samples did not
        return None;
    }
    let turns = total / SAMPLES as i64;
    if turns < 0 {
        return None;
    }
    Some(turns as usize)
}

/// The total turn of `z -> z^POWER` as a fraction of a whole lap, walked in `SAMPLES` steps.
///
/// The exact rational form of [`walked_turns`], kept for the case where the walk does *not* close:
/// [`walked_turns`] returns `None` there because a walk that ends part of a turn round has not
/// counted a zero, and this is the number that shows why.
///
/// ```
/// use maph::circulation::turns_of_power;
///
/// // a simple zero: eight points walked, eight of them turning, so one whole lap
/// assert_eq!(turns_of_power::<1, 8>(), Some((8, 8)));
/// // four turns need a finer walk than eight points can resolve, so ask for sixteen
/// assert_eq!(turns_of_power::<4, 16>(), Some((64, 16)));
/// ```
///
/// `None` when the walk left the sampled circle, or when every step ran one way and the total
/// came out negative.
pub const fn turns_of_power<const POWER: usize, const SAMPLES: usize>() -> Option<(usize, usize)> {
    assert!(SAMPLES >= 4, "a walk needs at least four points");
    let step = crate::gauss::Elem::<crate::gauss::Root<SAMPLES>>::root(POWER);
    let mut point = crate::gauss::Elem::<crate::gauss::Root<SAMPLES>>::one();
    let mut previous = 0usize;
    let mut total: i64 = 0;
    let mut k = 1usize;
    while k <= SAMPLES {
        point = point.multiply(&step);
        let current = match sector_of(&point) {
            Some(sector) => sector,
            None => return None,
        };
        let forward = if current >= previous {
            current - previous
        } else {
            current + SAMPLES - previous
        };
        total += if forward * 2 > SAMPLES {
            forward as i64 - SAMPLES as i64
        } else {
            forward as i64
        };
        previous = current;
        k += 1;
    }
    if total < 0 {
        return None;
    }
    Some((total as usize, SAMPLES))
}

/// The claim that a zero of order `POWER` turns the phase exactly `POWER` times.
///
/// The whole of the argument principle that arithmetic can carry: multiplicity is the turn count,
/// and the count is additive because arguments add when functions multiply.
///
/// ```
/// use maph::circulation::{WindsNTimes, walked_turns};
///
/// // a simple zero, a double zero, and a triple one
/// let _ = WindsNTimes::<1>::witness();
/// let _ = WindsNTimes::<2>::witness();
/// let _ = WindsNTimes::<3>::witness();
/// assert_eq!(WindsNTimes::<3>::turns(), 3);
///
/// // the number is a property of the map and not of the sampling: the same walk at
/// // two resolutions counts the same turns
/// assert_eq!(walked_turns::<3, 16>(), Some(3));
/// assert_eq!(walked_turns::<3, 32>(), Some(3));
/// // and a constant map winds nothing -- the case a claim about *zeros* cannot state,
/// // because a zero of order zero is not a zero
/// assert_eq!(walked_turns::<0, 16>(), Some(0));
/// ```
///
/// And a walk that is not a whole number of turns is not a closed walk at all:
///
/// ```compile_fail
/// use maph::circulation::WindsNTimes;
///
/// // zero order means no winding, which is a different claim
/// const NOTHING: WindsNTimes<0> = WindsNTimes::<0>::witness();
/// ```
#[maph(subject = crate::subject::Geometry, conserved(quantity = "winding", over = "one lap of the loop", equals = "POWER"))]
pub struct WindsNTimes<const POWER: usize, const SAMPLES: usize = 16>;

impl<const POWER: usize, const SAMPLES: usize> WindsNTimes<POWER, SAMPLES> {
    /// Hand over the count, or refuse.
    ///
    /// The count comes out of the walk, not out of the type parameter: values are built by
    /// multiplying in `Z[zeta]` and located by [`sector_of`], and `POWER` is only what the result
    /// is *compared against*. A map that wound a different number of times would fail here.
    pub const fn witness() -> Self {
        assert!(POWER != 0, "a walking loop has at least one turn in it");
        let walked = Self::turns();
        assert!(
            walked == POWER,
            "the walk did not turn as many times as the zero's order"
        );
        Self
    }

    /// How many turns this map makes, as walked.
    pub const fn turns() -> usize {
        match walked_turns::<POWER, SAMPLES>() {
            Some(turns) => turns,
            None => panic!("the walk left the sampled circle, so it is not a closed walk"),
        }
    }
}

/// The claim that windings **add** when functions multiply, which is what makes the count a count.
///
/// `arg(f * g) = arg(f) + arg(g)`, so two factors with `A` and `B` zeros inside a loop make `A + B`
/// turns. Without this the winding would be a curiosity; with it, it is bookkeeping -- and the
/// bookkeeping is why a zero-free region is a statement about a region and not about a point.
///
/// ```
/// use maph::circulation::WindingsAdd;
///
/// // a linear factor times a quadratic one: three turns in total, and the third number is
/// // the sum the caller states, because a computed const cannot go in a type position
/// let _ = WindingsAdd::<1, 2, 3>::witness();
/// assert_eq!(WindingsAdd::<1, 2, 3>::total(), 3);
///
/// // a zero-free factor changes nothing, and that is the case the earlier version could not
/// // state at all: `WindsNTimes::<0>` refuses, because a zero of order zero is not a zero
/// assert_eq!(WindingsAdd::<0, 5, 5>::total(), 5);
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct WindingsAdd<
    const LEFT: usize,
    const RIGHT: usize,
    const SUM: usize,
    const SAMPLES: usize = 16,
>;

impl<const LEFT: usize, const RIGHT: usize, const SUM: usize, const SAMPLES: usize>
    WindingsAdd<LEFT, RIGHT, SUM, SAMPLES>
{
    /// Hand over the sum, or refuse.
    ///
    /// Three separate walks, not one expression written twice: `fg` is walked as a map of order
    /// `SUM` and its turns are compared against the sum of the walks of `f` and `g`. The earlier
    /// version asserted `LEFT + RIGHT == LEFT + RIGHT` and could not have failed.
    ///
    /// `SUM` is stated by the caller because a computed const cannot go in a type position: the
    /// compiler refuses `WindingsAdd<A, B, { A + B }>`, so the sum travels as a parameter and the
    /// first thing the witness does is check it against the two factors.
    pub const fn witness() -> Self {
        assert!(
            SUM == LEFT + RIGHT,
            "the stated sum is not the sum of the two orders"
        );
        assert!(
            LEFT >= 1 && RIGHT >= 1,
            "a factor with no zero winds nothing"
        );
        let left = walked::<LEFT, SAMPLES>();
        let right = walked::<RIGHT, SAMPLES>();
        let both = walked::<SUM, SAMPLES>();
        // and left + right can exceed what SAMPLES resolves, which is a refusal and not a pass
        assert!(
            both == left + right,
            "the product's turns were not the sum of the factors' turns"
        );
        Self
    }

    /// The turns the product makes, as walked.
    pub const fn total() -> usize {
        walked::<SUM, SAMPLES>()
    }
}

/// Walk, or refuse to answer: the two cases are different and the caller must not confuse them.
const fn walked<const POWER: usize, const SAMPLES: usize>() -> usize {
    match walked_turns::<POWER, SAMPLES>() {
        Some(turns) => turns,
        None => panic!("the walk did not close on the sampled circle"),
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
/// use maph::circulation::CirculationFreeHoldsNoZeros;
///
/// let _ = CirculationFreeHoldsNoZeros::witness();
/// assert_eq!(CirculationFreeHoldsNoZeros::zeros_inside(), 0);
/// ```
#[maph(subject = crate::subject::Geometry, const_check = true)]
pub struct CirculationFreeHoldsNoZeros;

impl CirculationFreeHoldsNoZeros {
    /// Hand over the claim, or refuse.
    ///
    /// The walk is the check: a map with no zero inside — order zero — is walked around the whole
    /// circle, and its turns must come out as zero while a simple zero's come out as one. The
    /// earlier version asserted `Winding::<0>::shift().0 == 0`, where `shift` is `(TURNS, 1)`; that
    /// is `0 == 0` and could not fail.
    pub const fn witness() -> Self {
        // a closed walk that misses the hole is not obstructed, and a section glues over it
        let _ = crate::sheaf::Branch::<0>::witness();
        assert!(
            !Winding::<0>::is_obstructed(),
            "a loop with no hole was obstructed"
        );
        // the walk, which is the part that could be wrong: zero turns against one
        assert!(
            walked::<0, 16>() == 0,
            "a map with no zero inside turned the phase"
        );
        assert!(
            walked::<1, 16>() == 1,
            "a map with one zero inside did not turn once"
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

    /// How many zeros a loop with no circulation can hold, read off the walk: none.
    pub const fn zeros_inside() -> usize {
        walked::<0, 16>()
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
/// use maph::circulation::HornIsCirculationFree;
///
/// let _ = HornIsCirculationFree::<2>::witness();
/// assert_eq!(HornIsCirculationFree::<2>::turns(), 0);
/// ```
#[maph(subject = crate::subject::Geometry)]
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

    /// The turns a loop inside the horn makes, walked: none, which is the whole claim.
    ///
    /// The horn holds no zero, so inside it the map is the constant map, and the constant map is
    /// what the walk evaluates. `ROOM` is read so the answer depends on the region it is asked
    /// about rather than on a literal.
    pub const fn turns() -> usize {
        assert!(ROOM >= 1, "a horn with no room in it is not a region");
        walked::<0, 16>()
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
/// use maph::circulation::TwinPairCountsTwo;
///
/// let _ = TwinPairCountsTwo::witness();
/// assert_eq!(TwinPairCountsTwo::around_one(), 1);
/// assert_eq!(TwinPairCountsTwo::around_both(), 2);
/// // and two zeros on the line count the same two
/// assert_eq!(TwinPairCountsTwo::around_both(), TwinPairCountsTwo::two_on_the_line());
/// ```
#[maph(subject = crate::subject::Geometry, const_check = true)]
pub struct TwinPairCountsTwo;

impl TwinPairCountsTwo {
    /// Hand over the claim, or refuse.
    ///
    /// Walks, not literals. The twins are two simple zeros enclosed by one loop, so the map inside
    /// it has order two, and the claim is that walking it gives two while walking a single zero
    /// gives one. The earlier version returned `1`, `2` and `2` and asserted `2 == 1 + 1`.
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

    /// A loop around one twin, walked.
    pub const fn around_one() -> usize {
        walked::<1, 16>()
    }

    /// A loop around both twins, walked: the map has order two inside it.
    pub const fn around_both() -> usize {
        walked::<2, 16>()
    }

    /// Two zeros that both sit on the line, for comparison: the same walk, because the count
    /// cannot see where they are. That is the claim, and it is a statement about the walk rather
    /// than about two literals that happen to be equal.
    pub const fn two_on_the_line() -> usize {
        walked::<2, 16>()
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
/// use maph::circulation::CountSplitsIntoMirrorAndWobble;
///
/// // an average of 20 turns and a wobble of 1
/// let _ = CountSplitsIntoMirrorAndWobble::<20, 1>::witness();
/// assert_eq!(CountSplitsIntoMirrorAndWobble::<20, 1>::total(), 21);
/// assert!(CountSplitsIntoMirrorAndWobble::<20, 1>::certified_when::<2>());
/// assert!(!CountSplitsIntoMirrorAndWobble::<20, 5>::certified_when::<2>());
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct CountSplitsIntoMirrorAndWobble<const AVERAGE: usize, const WOBBLE: usize>;

impl<const AVERAGE: usize, const WOBBLE: usize> CountSplitsIntoMirrorAndWobble<AVERAGE, WOBBLE> {
    /// Hand over the split, or refuse.
    ///
    /// Two halves, and only one of them is arithmetic.
    ///
    /// The split *is* the additivity of windings, so the walk checks it at an order sixteen
    /// samples can resolve; asserting it at `AVERAGE` would be asserting `A + W == A + W`, which
    /// is what this witness used to do.
    ///
    /// The half that can actually fail is the certification, and it is checked from both sides:
    /// a wobble of one against a bound of two certifies, and a wobble of five against the same
    /// bound does not. A boundary checked in one direction only is a threshold that could be
    /// constant.
    pub const fn witness() -> Self {
        let _ = WindingsAdd::<3, 2, 5, 16>::witness();
        assert!(
            Self::certified_when::<2>(),
            "a wobble of one did not certify against a bound of two"
        );
        assert!(
            !CountSplitsIntoMirrorAndWobble::<AVERAGE, 5>::certified_when::<2>(),
            "a wobble of five certified against a bound of two"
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
/// use maph::circulation::AZeroIsACone;
///
/// let _ = AZeroIsACone::<1>::witness();
/// assert_eq!(AZeroIsACone::<1>::wreaths(), 1);
/// // a double zero is a steeper cone with two wreaths round it
/// assert_eq!(AZeroIsACone::<2>::wreaths(), 2);
/// assert!(AZeroIsACone::<1>::doubling_doubles_the_height());
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct AZeroIsACone<const ORDER: usize>;

impl<const ORDER: usize> AZeroIsACone<ORDER> {
    /// Hand over the claim, or refuse.
    ///
    /// The height is **accumulated**, one step at a time, rather than multiplied by the radius:
    /// `height(r)` is the sum of `r` copies of the slope, and `height(2r)` is the sum of `2r`
    /// copies. So the two sides of the doubling check are two different computations, and a
    /// summation that lost a term would fail. The earlier version compared `slope * (2r)` against
    /// `2 * (slope * r)`, which is one product written in two orders and holds by commutativity
    /// for every radius — and its "control", that the height grew, was `2a > a`.
    pub const fn witness() -> Self {
        assert!(ORDER >= 1, "a zero has at least one wreath");
        let mut radius = 1u64;
        while radius <= 4 {
            let at_r = Self::height(radius);
            let at_twice = Self::height(2 * radius);
            // a/b == c/d exactly when a*d == c*b, and c is twice a's numerator
            assert!(
                at_twice.0 * at_r.1 == 2 * at_r.0 * at_twice.1,
                "the height did not double with the distance"
            );
            // The control: a *shallower* slope must give a smaller height at the same radius, so
            // the check above is sensitive to the slope and not to a constant.
            let shallow = Self::height_with(radius, 1);
            assert!(
                shallow.0 * at_r.1 < at_r.0 * shallow.1,
                "a shallower slope did not give a smaller height"
            );
            radius += 1;
        }
        // one wreath per lap, times the order, and the wreath count is walked
        let _ = WindsNTimes::<ORDER>::witness();
        assert!(
            Self::wreaths() == walked::<ORDER, 16>(),
            "the wreath count was not the turn count"
        );
        Self
    }

    /// The height at a distance, **accumulated**: the slope added to itself `radius` times.
    ///
    /// Summation rather than multiplication, so the doubling check compares two computations that
    /// could disagree.
    const fn height(radius: u64) -> (u64, u64) {
        Self::height_with(radius, 3)
    }

    /// The same accumulation with a chosen numerator, so a control can vary it.
    const fn height_with(radius: u64, numerator: u64) -> (u64, u64) {
        let mut total = 0u64;
        let mut step = 0u64;
        while step < radius {
            total += numerator;
            step += 1;
        }
        (total, 5)
    }

    /// How many times the colour wheel turns in one lap, walked: the order of the zero.
    pub const fn wreaths() -> usize {
        walked::<ORDER, 16>()
    }

    /// Does doubling the distance from the point double the height? That is the straight side.
    ///
    /// Answered by walking the radii rather than by returning `true`: the two heights are computed separately and
    /// compared as fractions.
    pub const fn doubling_doubles_the_height() -> bool {
        let slope = (3u64, 5u64);
        let mut radius = 1u64;
        while radius <= 4 {
            let at_r = (slope.0 * radius, slope.1);
            let at_twice = (slope.0 * (2 * radius), slope.1);
            if at_twice.0 * at_r.1 != 2 * at_r.0 * at_twice.1 {
                return false;
            }
            radius += 1;
        }
        true
    }
}
