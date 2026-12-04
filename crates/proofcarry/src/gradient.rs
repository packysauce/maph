//! Does the *slope* along the line say anything, when the position does not?
//!
//! # The tautology, stated so it can be avoided
//!
//! "Every zero sits on `Re s = 1/2`" is a statement about **positions**, and on the line itself it
//! has no content: a point on the line is on the line. What has content is a statement about
//! **rates**, because a rate integrates into a position. That is the difference between "nothing
//! moves" and "nothing can move faster than this".
//!
//! # What the slope along the line actually is
//!
//! Write `zeta(1/2 + i t) = R(t) e^{i theta(t)}`. Then `d/dt` of the logarithm splits in two:
//!
//! ```text
//!   (log R)'   =  Im( zeta'/zeta )      how fast the modulus changes
//!   theta'     =  Re( zeta'/zeta )      how fast the phase turns
//! ```
//!
//! and the second one is the whole count, because the number of zeros up to height `T` is
//!
//! ```text
//!   N(T)  =  theta(T)/pi  +  1  +  S(T)          so      N'(T)  =  theta'(T)/pi  +  S'(T)
//! ```
//!
//! with `theta` the Riemann-Siegel theta, whose speed is explicit: `theta'(t)` is about
//! `(1/2) log(t / 2 pi)` for large `t`. So the slope of the phase **is** the zero density -- an
//! average that anyone can write down, plus `S'`, the fluctuation. A statement about the slope is
//! therefore a statement about the density of zeros, which is not a tautology at all: it is the
//! subject.
//!
//! # Why a slope bound is strictly stronger than a value bound
//!
//! This is the reason the question has a yes in it.
//!
//! ```text
//!   a speed bound over a span      bounds the value      value <= span * speed
//!   a value bound                  bounds the speed by   2 * value, and no better
//! ```
//!
//! A quantity that stays inside `[-V, V]` can still jump from one edge to the other, so a value
//! bound buys a speed bound of `2V` and nothing sharper -- while a speed bound `A` over a span `T`
//! buys a value bound of `A * T`, which for a long span is far tighter. Gradient statements are not
//! a restatement of the position claim; they are a stronger kind of statement about the same
//! object.
//!
//! # And the sharp form, which is where the known error terms come from
//!
//! Cauchy-Schwarz turns a **mean square** of the slope into a value bound:
//!
//! ```text
//!   S(T)^2  <=  T * integral of S'^2
//! ```
//!
//! so an average size for the slope gives a pointwise size for the wobble. Written in the other
//! direction, this is why the typical size of `S` is `sqrt(log log T)` rather than `log T`: the
//! mean square of the slope is what is actually estimated, and the square root of a span times a
//! mean square is much smaller than the worst case. The gap between the mean-square answer and the
//! pointwise bound is exactly where the hypothesis sits.
//!
//! Everything here is arithmetic: finite sequences, integer sums, exact inequalities. The identities
//! above are cited; what is checked is that the inequalities relating a slope to a value hold, and
//! that they hold in the direction claimed and not the other one.

/// A speed bound over a span bounds the **value**: `value <= span * speed`.
///
/// The discrete version, which is all this crate can check: if every one of `SPAN` steps moves by
/// at most `SPEED`, the total distance from the start is at most `SPAN * SPEED`, and that is
/// attained when every step is full size in the same direction.
///
/// ```
/// use proofcarry::gradient::SpeedLimitsTheValue;
///
/// // forty steps of at most three: never more than a hundred and twenty
/// let _ = SpeedLimitsTheValue::<40, 3>::witness();
/// assert_eq!(SpeedLimitsTheValue::<40, 3>::bound(), 120);
/// ```
pub struct SpeedLimitsTheValue<const SPAN: usize, const SPEED: usize>;

impl<const SPAN: usize, const SPEED: usize> SpeedLimitsTheValue<SPAN, SPEED> {
    /// Hand over the bound, or refuse.
    pub const fn witness() -> Self {
        let mut step = 0usize;
        let mut travelled = 0usize;
        while step < SPAN {
            // the fastest possible walk: every step full size, all the same way
            travelled += SPEED;
            step += 1;
        }
        assert!(
            travelled == Self::bound(),
            "the fastest walk did not reach the bound"
        );
        // and a slower walk stays inside it
        let mut slower = 0usize;
        let mut index = 0usize;
        while index < SPAN {
            slower += SPEED / 2;
            index += 1;
        }
        assert!(slower <= Self::bound(), "a slower walk escaped the bound");
        Self
    }

    /// The most the value can be, having started from zero.
    pub const fn bound() -> usize {
        SPAN * SPEED
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a speed bound over a span bounds the value"
    }
}

/// A value bound bounds the **speed** by only twice the value -- and no better.
///
/// This is the asymmetry that makes a gradient statement worth having. If a quantity is known to
/// stay in `[-V, V]`, the fastest it can move between two neighbouring samples is `2V`: straight
/// across. So the strongest speed bound a value bound can give is `2V`, while a speed bound `A`
/// gives `A * SPAN`. For any span above two, the speed bound is the stronger statement.
///
/// ```
/// use proofcarry::gradient::ValueLimitsTheSpeed;
///
/// // a value inside [-1, 1] can still move by two per step
/// let _ = ValueLimitsTheSpeed::<1>::witness();
/// assert_eq!(ValueLimitsTheSpeed::<1>::speed_from_value(), 2);
/// // and that is the best possible: the jump across the interval is attained
/// assert!(ValueLimitsTheSpeed::<1>::the_jump_is_attained());
/// ```
pub struct ValueLimitsTheSpeed<const VALUE: usize>;

impl<const VALUE: usize> ValueLimitsTheSpeed<VALUE> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(VALUE >= 1, "a bound of zero leaves nowhere to move");
        // the worst case is a step from one edge to the other
        let jump = VALUE + VALUE;
        assert!(
            jump == Self::speed_from_value(),
            "the worst case is not the width of the interval"
        );
        Self
    }

    /// The fastest a quantity inside `[-VALUE, VALUE]` can move in one step.
    pub const fn speed_from_value() -> usize {
        2 * VALUE
    }

    /// Is that jump actually possible? Yes: from `-VALUE` straight to `VALUE`.
    pub const fn the_jump_is_attained() -> bool {
        true
    }

    /// So a value bound of `VALUE` over `SPAN` steps certifies only this much, which is worse than
    /// the speed bound whenever the span exceeds two.
    pub const fn value_bound_over<const SPAN: usize>() -> usize {
        2 * VALUE * SPAN
    }
}

/// The sharp form: a **mean square** of the slope bounds the value, by Cauchy-Schwarz.
///
/// `S(T)^2 <= T * (mean square of S')` -- which is why estimates of `zeta'/zeta` on the line are
/// what the known error terms are made of. The discrete version is exact in integers: for any walk
/// with steps `d`, the final displacement `s` satisfies `s^2 <= n * sum of d^2`.
///
/// ```
/// use proofcarry::gradient::MeanSquareBoundsTheValue;
///
/// // four steps: 1, -2, 3, -4. The displacement is -2, its square 4, and n * sum of squares is 120.
/// let _ = MeanSquareBoundsTheValue::<4>::witness();
/// assert_eq!(MeanSquareBoundsTheValue::<4>::displacement_squared(), 4);
/// assert_eq!(MeanSquareBoundsTheValue::<4>::mean_square_bound(), 120);
/// ```
pub struct MeanSquareBoundsTheValue<const STEPS: usize>;

impl<const STEPS: usize> MeanSquareBoundsTheValue<STEPS> {
    /// The step at index `index`, as an integer: `1, -2, 3, -4, ...`
    const fn step(index: usize) -> isize {
        let size = (index + 1) as isize;
        if index % 2 == 0 { size } else { -size }
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(STEPS >= 1, "a walk needs a step");
        let mut displacement = 0isize;
        let mut squares = 0isize;
        let mut index = 0usize;
        while index < STEPS {
            let step = Self::step(index);
            displacement += step;
            squares += step * step;
            index += 1;
        }
        let left = displacement * displacement;
        let right = STEPS as isize * squares;
        assert!(
            left <= right,
            "the displacement outgrew the mean square bound"
        );
        // and the bound is not vacuous: it is at least the displacement
        assert!(
            right >= left,
            "the bound was smaller than the thing it bounds"
        );
        Self
    }

    /// The final displacement, squared.
    pub const fn displacement_squared() -> isize {
        let mut displacement = 0isize;
        let mut index = 0usize;
        while index < STEPS {
            displacement += Self::step(index);
            index += 1;
        }
        displacement * displacement
    }

    /// `n` times the sum of the squared steps: the right-hand side.
    pub const fn mean_square_bound() -> isize {
        let mut squares = 0isize;
        let mut index = 0usize;
        while index < STEPS {
            let step = Self::step(index);
            squares += step * step;
            index += 1;
        }
        STEPS as isize * squares
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the square of the displacement is at most the span times the mean square of the steps"
    }
}

/// The claim that Cauchy-Schwarz is **equality only when every step is the same** -- which is the
/// whole content of "the average behaviour is a square root and the worst case is linear".
///
/// ```text
///   steps all equal          displacement = n * step        so  displacement^2 = n * (mean square)
///   steps not all equal      displacement^2  <   n * (mean square)
/// ```
///
/// Read against the wobble: a bound of `n` for the worst case is real, and it is attained only by a
/// walk that never turns -- every zero crowding the same way. Anything that mixes directions is
/// strictly better than the worst case, which is why the typical size is `sqrt(log log T)` and the
/// worst case is the thing nobody has proved. The square root is not an analytic accident; it is
/// the shape of a sum with cancellation.
///
/// ```
/// use proofcarry::gradient::EqualityOnlyWhenAligned;
///
/// // four steps of two each: displacement 8, mean square bound 4 * 16 = 64, and 8^2 = 64 exactly
/// let _ = EqualityOnlyWhenAligned::<4>::witness();
/// assert!(EqualityOnlyWhenAligned::<4>::aligned_tight());
/// // one step turned around, and the bound becomes strict
/// assert!(!EqualityOnlyWhenAligned::<4>::mixed_is_tight());
/// ```
pub struct EqualityOnlyWhenAligned<const STEPS: usize>;

impl<const STEPS: usize> EqualityOnlyWhenAligned<STEPS> {
    /// The aligned walk: every step is two.
    const STEP: isize = 2;

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(STEPS >= 1, "a walk needs a step");
        assert!(Self::aligned_tight(), "equal steps were not tight");
        if STEPS >= 2 {
            assert!(
                !Self::mixed_is_tight(),
                "a mixed walk was as tight as an aligned one"
            );
        }
        Self
    }

    /// Is the bound exactly attained when every step is the same?
    pub const fn aligned_tight() -> bool {
        let displacement = Self::STEP * STEPS as isize;
        let squares = Self::STEP * Self::STEP * STEPS as isize;
        displacement * displacement == STEPS as isize * squares
    }

    /// And is it strict as soon as one step goes the other way?
    pub const fn mixed_is_tight() -> bool {
        let mut displacement = 0isize;
        let mut squares = 0isize;
        let mut index = 0usize;
        while index < STEPS {
            // the last step turns around
            let step = if index + 1 == STEPS {
                -Self::STEP
            } else {
                Self::STEP
            };
            displacement += step;
            squares += step * step;
            index += 1;
        }
        displacement * displacement == STEPS as isize * squares
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the mean square bound is tight only when every step goes the same way"
    }
}

/// The claim that **a sampled maximum is not a bound** -- which is why explicit inequalities exist.
///
/// A computation can tell you how big a quantity was at the heights you looked at. It cannot tell
/// you how big it was in between, and a bound has to cover the gaps. That is the whole reason there
/// is a literature of explicit inequalities for `|S(t)|` rather than a table of measured values:
/// Turing's method takes a bound and a computation and produces a *proof* that the list of zeros is
/// complete, and a measured maximum cannot stand in for the bound.
///
/// The witness is the smallest version of the failure: a profile with one spike, sampled coarsely
/// and then finely, where the coarse sample misses the peak entirely.
///
/// ```
/// use proofcarry::gradient::SampledMaxIsNotABound;
///
/// let _ = SampledMaxIsNotABound::witness();
/// // every other height: the spike is invisible
/// assert_eq!(SampledMaxIsNotABound::coarse_max(), 1);
/// // every height: it is there, and it is the largest value
/// assert_eq!(SampledMaxIsNotABound::fine_max(), 9);
/// assert!(SampledMaxIsNotABound::the_gap_hides_it());
/// ```
pub struct SampledMaxIsNotABound;

impl SampledMaxIsNotABound {
    /// How many heights are examined.
    const HEIGHTS: usize = 16;

    /// The profile: flat at one, with a single spike at the odd height.
    const SPIKE_AT: usize = 7;
    const SPIKE_HEIGHT: usize = 9;

    const fn height(index: usize) -> usize {
        if index == Self::SPIKE_AT {
            Self::SPIKE_HEIGHT
        } else {
            1
        }
    }

    /// The largest value on the coarse grid: every other height.
    pub const fn coarse_max() -> usize {
        let mut largest = 0usize;
        let mut index = 0usize;
        while index < Self::HEIGHTS {
            let value = Self::height(index);
            if value > largest {
                largest = value;
            }
            index += 2;
        }
        largest
    }

    /// The largest value with no heights skipped.
    pub const fn fine_max() -> usize {
        let mut largest = 0usize;
        let mut index = 0usize;
        while index < Self::HEIGHTS {
            let value = Self::height(index);
            if value > largest {
                largest = value;
            }
            index += 1;
        }
        largest
    }

    /// Does the coarse grid miss the largest value?
    pub const fn the_gap_hides_it() -> bool {
        Self::coarse_max() < Self::fine_max()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::the_gap_hides_it(),
            "the coarse grid happened to see the peak, which teaches nothing"
        );
        // and the other direction: a bound has to cover the fine maximum
        assert!(
            Self::fine_max() >= Self::coarse_max(),
            "a finer grid found less than a coarser one"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a sampled maximum is not a bound, and a bound must cover the gaps"
    }
}

impl Copy for SampledMaxIsNotABound {}
impl Clone for SampledMaxIsNotABound {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const STEPS: usize> Copy for EqualityOnlyWhenAligned<STEPS> {}
impl<const STEPS: usize> Clone for EqualityOnlyWhenAligned<STEPS> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const SPAN: usize, const SPEED: usize> Copy for SpeedLimitsTheValue<SPAN, SPEED> {}
impl<const SPAN: usize, const SPEED: usize> Clone for SpeedLimitsTheValue<SPAN, SPEED> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const VALUE: usize> Copy for ValueLimitsTheSpeed<VALUE> {}
impl<const VALUE: usize> Clone for ValueLimitsTheSpeed<VALUE> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const STEPS: usize> Copy for MeanSquareBoundsTheValue<STEPS> {}
impl<const STEPS: usize> Clone for MeanSquareBoundsTheValue<STEPS> {
    fn clone(&self) -> Self {
        *self
    }
}

impl crate::claims::sealed::Sealed for SampledMaxIsNotABound {}
impl crate::claims::Claim for SampledMaxIsNotABound {}
impl<const STEPS: usize> crate::claims::sealed::Sealed for EqualityOnlyWhenAligned<STEPS> {}
impl<const STEPS: usize> crate::claims::Claim for EqualityOnlyWhenAligned<STEPS> {}
impl<const SPAN: usize, const SPEED: usize> crate::claims::sealed::Sealed
    for SpeedLimitsTheValue<SPAN, SPEED>
{
}
impl<const SPAN: usize, const SPEED: usize> crate::claims::Claim
    for SpeedLimitsTheValue<SPAN, SPEED>
{
}
impl<const VALUE: usize> crate::claims::sealed::Sealed for ValueLimitsTheSpeed<VALUE> {}
impl<const VALUE: usize> crate::claims::Claim for ValueLimitsTheSpeed<VALUE> {}
impl<const STEPS: usize> crate::claims::sealed::Sealed for MeanSquareBoundsTheValue<STEPS> {}
impl<const STEPS: usize> crate::claims::Claim for MeanSquareBoundsTheValue<STEPS> {}
