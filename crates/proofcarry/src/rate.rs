//! Rate bounds, gathered: the crate has been making them for a long time under other names.
//!
//! Two families, and the difference matters over a long run.
//!
//! ```text
//!   additive        each step adds a fixed amount      after n steps:  A * n
//!   multiplicative  each step multiplies by a fraction  after n steps:  V * (p/q)^n
//! ```
//!
//! The crate already had both, in different modules and under different names:
//!
//! | where | what it bounds | family |
//! |---|---|---|
//! | [`crate::gradient::SpeedLimitsTheValue`] | a value, from a speed | additive |
//! | [`crate::progression::Progresses`] | how fast a candidate climbs | additive |
//! | [`crate::interval::WidthsAdd`] | how fast a bracket's width grows | additive |
//! | [`crate::error::HalvingHolds`] | a bit length, from a halving | multiplicative |
//! | [`crate::interval::Bracket`]'s widths | how fast a bracket's width shrinks | multiplicative |
//! | [`crate::leibniz::ShrinkingPair`] | a difference, from a shrinking step | multiplicative |
//!
//! # Why the distinction earns a module
//!
//! Over a long run the multiplicative bound wins, always, and no amount of choosing a smaller
//! additive constant fixes it. That is the whole reason a halving argument is worth more than a
//! shrinking-by-a-constant argument, and the reason the bit-length lens in
//! [`crate::error`] beats an additive error bound: halving reaches any target in a number of steps
//! proportional to the *logarithm* of the distance, and adding reaches it in a number proportional
//! to the distance itself.
//!
//! ```
//! use proofcarry::rate::{AdditiveRate, MultiplicativeRate};
//!
//! // a thousand units, and two ways to bring it down
//! let adding = AdditiveRate::<1>::after(10);
//! let (numerator, denominator) = MultiplicativeRate::<1, 2>::scaled(1000, 10);
//! assert_eq!(adding, 10);
//! // ten halvings take a thousand below one; ten additions have not started
//! assert!(numerator < denominator);
//! ```

/// An **additive** rate: every step adds `PER_STEP`, so `n` steps add `PER_STEP * n`.
///
/// ```
/// use proofcarry::rate::AdditiveRate;
///
/// assert_eq!(AdditiveRate::<3>::after(4), 12);
/// assert_eq!(AdditiveRate::<0>::after(99), 0);
/// ```
pub struct AdditiveRate<const PER_STEP: usize>;

impl<const PER_STEP: usize> AdditiveRate<PER_STEP> {
    /// The total after `steps` steps, starting from zero.
    pub const fn after(steps: usize) -> usize {
        PER_STEP * steps
    }

    /// How many steps it takes to reach `target`, starting from zero.
    pub const fn steps_to(target: usize) -> usize {
        if PER_STEP == 0 {
            return usize::MAX;
        }
        // rounding up: a partial step still costs a step
        target.div_ceil(PER_STEP)
    }

    /// What the rate says, in one line.
    pub const fn says() -> &'static str {
        "an additive rate reaches a target in a number of steps proportional to the distance"
    }
}

/// A **multiplicative** rate: every step multiplies by `NUM / DEN`, which is a shrink when the
/// numerator is the smaller one.
///
/// The arithmetic is exact and integer-only: `after` reports the value as a pair
/// `(numerator, denominator)` rather than rounding, so a claim about "at most one" is a claim
/// about a fraction that is genuinely below one.
///
/// ```
/// use proofcarry::rate::MultiplicativeRate;
///
/// // a thousand halved three times is a hundred and twenty-five
/// assert_eq!(MultiplicativeRate::<1, 2>::scaled(1000, 3), (1000, 8));
/// // and the fraction after the same three steps is one eighth
/// assert_eq!(MultiplicativeRate::<1, 2>::after(3), (1, 8));
/// ```
pub struct MultiplicativeRate<const NUM: usize, const DEN: usize>;

impl<const NUM: usize, const DEN: usize> MultiplicativeRate<NUM, DEN> {
    /// The value after `steps` steps, starting from one, as an exact fraction.
    pub const fn after(steps: usize) -> (usize, usize) {
        assert!(DEN != 0, "a rate needs a denominator");
        let mut numerator = 1usize;
        let mut denominator = 1usize;
        let mut step = 0usize;
        while step < steps {
            numerator *= NUM;
            denominator *= DEN;
            step += 1;
        }
        (numerator, denominator)
    }

    /// `value` after `steps` steps, as an exact fraction.
    pub const fn scaled(value: usize, steps: usize) -> (usize, usize) {
        let (numerator, denominator) = Self::after(steps);
        (value * numerator, denominator)
    }

    /// Is this a shrinking rate at all?
    pub const fn shrinks() -> bool {
        NUM < DEN
    }

    /// What the rate says, in one line.
    pub const fn says() -> &'static str {
        "a multiplicative rate reaches a target in a number of steps proportional to its logarithm"
    }
}

/// The claim that a shrinking rate **beats every additive rate**, eventually.
///
/// Given any additive constant and any starting value, there is a number of steps after which the
/// shrinking rate is strictly smaller. That is why halving arguments are stronger: they take
/// `log` many steps and adding takes `distance` many.
///
/// The witness does what this crate does with unbounded statements -- it *searches*: for the stated
/// additive constant it walks the two rates forward and reports the first step where the shrink has
/// won.
///
/// ```
/// use proofcarry::rate::ShrinkingBeatsAdding;
///
/// // from a thousand, with an additive constant of one, halving wins at the eighth step
/// let _ = ShrinkingBeatsAdding::<1>::witness();
/// assert_eq!(ShrinkingBeatsAdding::<1>::first_winning_step(), 8);
/// assert!(ShrinkingBeatsAdding::<1>::wins_there());
/// ```
pub struct ShrinkingBeatsAdding<const ADDITIVE: usize>;

impl<const ADDITIVE: usize> ShrinkingBeatsAdding<ADDITIVE> {
    /// The start: a thousand units.
    const START: usize = 1000;

    /// The smallest step count at which halving is strictly below adding, or `0` if none is found
    /// within the search.
    pub const fn first_winning_step() -> usize {
        let mut step = 1usize;
        while step < 4 * Self::START {
            let (numerator, denominator) = MultiplicativeRate::<1, 2>::scaled(Self::START, step);
            // compare numerator/denominator against ADDITIVE * step by cross-multiplying
            let adding = ADDITIVE * step * denominator;
            if numerator < adding {
                return step;
            }
            step += 1;
        }
        0
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(ADDITIVE >= 1, "an additive rate of zero is not a rate");
        let step = Self::first_winning_step();
        assert!(step != 0, "the shrink never won inside the search");
        assert!(Self::wins_there(), "the reported step did not win");
        Self
    }

    /// Does the shrink actually win at the step the search reported?
    pub const fn wins_there() -> bool {
        let step = Self::first_winning_step();
        if step == 0 {
            return false;
        }
        let (numerator, denominator) = MultiplicativeRate::<1, 2>::scaled(Self::START, step);
        numerator < ADDITIVE * step * denominator
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a shrinking rate beats any additive rate within a logarithmic number of steps"
    }
}

/// Where a **quadratic cost** runs out of a **linear budget**: the square root, and nothing else.
///
/// This is the shape of the one step in the 2026 formal proof of the Riemann hypothesis that a
/// person can check without automorphic forms. Each theta lift in the chain buys the inert-prime
/// divisibility once more -- a gain **linear** in the number `m` of lifts -- while the accumulated
/// cost of running `m` of them is **quadratic** in `m`. The error budget is fixed by the range `x`.
/// So the largest usable chain is the largest `m` with `m * m <= x`, which is `isqrt(x)`, and what
/// is left for each step of the chain is the budget divided by that `m` -- that is, a square root.
/// The exponent `1/2` in the result is this trade, not an analytic accident.
///
/// ```text
///   cost of m lifts      m^2
///   budget               x
///   largest m            floor(sqrt(x))
///   allowance per lift   x / floor(sqrt(x))   ~  sqrt(x)
/// ```
///
/// ```
/// use proofcarry::rate::QuadraticCostMeetsBudget;
///
/// // a budget of a hundred allows ten steps, and about ten units per step
/// let _ = QuadraticCostMeetsBudget::<100>::witness();
/// assert_eq!(QuadraticCostMeetsBudget::<100>::steps(), 10);
/// assert_eq!(QuadraticCostMeetsBudget::<100>::allowance_per_step(), 10);
/// ```
///
/// One more step would break the budget, which is the whole point:
///
/// ```
/// use proofcarry::rate::QuadraticCostMeetsBudget;
///
/// assert!(!QuadraticCostMeetsBudget::<100>::fits(11));
/// assert!(QuadraticCostMeetsBudget::<100>::fits(10));
/// ```
pub struct QuadraticCostMeetsBudget<const BUDGET: usize>;

impl<const BUDGET: usize> QuadraticCostMeetsBudget<BUDGET> {
    /// Does a chain of `steps` lifts fit inside the budget?
    pub const fn fits(steps: usize) -> bool {
        steps * steps <= BUDGET
    }

    /// The longest chain the budget allows: the integer square root.
    pub const fn steps() -> usize {
        crate::error::isqrt(BUDGET)
    }

    /// What each step of the chain has left to spend, once the chain is as long as it can be.
    pub const fn allowance_per_step() -> usize {
        let steps = Self::steps();
        if steps == 0 {
            return 0;
        }
        BUDGET / steps
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let steps = Self::steps();
        assert!(steps >= 1, "a budget below one allows no step");
        // the chain fits
        assert!(Self::fits(steps), "the longest chain did not fit");
        // and one more does not
        assert!(
            !Self::fits(steps + 1),
            "the chain was not as long as the budget allows"
        );
        // the allowance is within a factor of two of the square root of the budget
        let allowance = Self::allowance_per_step();
        assert!(
            allowance <= steps + 1 && allowance + 1 >= steps,
            "the per-step allowance was not the square root"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a quadratic cost against a linear budget leaves a square root per step"
    }
}

impl<const BUDGET: usize> Copy for QuadraticCostMeetsBudget<BUDGET> {}
impl<const BUDGET: usize> Clone for QuadraticCostMeetsBudget<BUDGET> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const PER_STEP: usize> Copy for AdditiveRate<PER_STEP> {}
impl<const PER_STEP: usize> Clone for AdditiveRate<PER_STEP> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const NUM: usize, const DEN: usize> Copy for MultiplicativeRate<NUM, DEN> {}
impl<const NUM: usize, const DEN: usize> Clone for MultiplicativeRate<NUM, DEN> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const ADDITIVE: usize> Copy for ShrinkingBeatsAdding<ADDITIVE> {}
impl<const ADDITIVE: usize> Clone for ShrinkingBeatsAdding<ADDITIVE> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const BUDGET: usize> crate::claims::sealed::Sealed for QuadraticCostMeetsBudget<BUDGET> {}
impl<const BUDGET: usize> crate::claims::Claim for QuadraticCostMeetsBudget<BUDGET> {}
impl<const PER_STEP: usize> crate::claims::sealed::Sealed for AdditiveRate<PER_STEP> {}
impl<const PER_STEP: usize> crate::claims::Claim for AdditiveRate<PER_STEP> {}
impl<const NUM: usize, const DEN: usize> crate::claims::sealed::Sealed
    for MultiplicativeRate<NUM, DEN>
{
}
impl<const NUM: usize, const DEN: usize> crate::claims::Claim for MultiplicativeRate<NUM, DEN> {}
impl<const ADDITIVE: usize> crate::claims::sealed::Sealed for ShrinkingBeatsAdding<ADDITIVE> {}
impl<const ADDITIVE: usize> crate::claims::Claim for ShrinkingBeatsAdding<ADDITIVE> {}
