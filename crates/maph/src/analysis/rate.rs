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
//! use maph::rate::{AdditiveRate, MultiplicativeRate};
//!
//! // a thousand units, and two ways to bring it down
//! let adding = AdditiveRate::<1>::after(10);
//! let (numerator, denominator) = MultiplicativeRate::<1, 2>::scaled(1000, 10);
//! assert_eq!(adding, 10);
//! // ten halvings take a thousand below one; ten additions have not started
//! assert!(numerator < denominator);
//! ```

use maph_macros::maph;
/// An **additive** rate: every step adds `PER_STEP`, so `n` steps add `PER_STEP * n`.
///
/// ```
/// use maph::rate::AdditiveRate;
///
/// assert_eq!(AdditiveRate::<3>::after(4), 12);
/// assert_eq!(AdditiveRate::<0>::after(99), 0);
/// ```
#[maph(subject = crate::subject::Analysis, model = true)]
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
}

/// A **multiplicative** rate: every step multiplies by `NUM / DEN`, which is a shrink when the
/// numerator is the smaller one.
///
/// The arithmetic is exact and integer-only: `after` reports the value as a pair
/// `(numerator, denominator)` rather than rounding, so a claim about "at most one" is a claim
/// about a fraction that is genuinely below one.
///
/// ```
/// use maph::rate::MultiplicativeRate;
///
/// // a thousand halved three times is a hundred and twenty-five
/// assert_eq!(MultiplicativeRate::<1, 2>::scaled(1000, 3), (1000, 8));
/// // and the fraction after the same three steps is one eighth
/// assert_eq!(MultiplicativeRate::<1, 2>::after(3), (1, 8));
/// ```
#[maph(subject = crate::subject::Analysis, model = true)]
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
/// use maph::rate::ShrinkingBeatsAdding;
///
/// // from a thousand, with an additive constant of one, halving wins at the eighth step
/// let _ = ShrinkingBeatsAdding::<1>::witness();
/// assert_eq!(ShrinkingBeatsAdding::<1>::first_winning_step(), 8);
/// assert!(ShrinkingBeatsAdding::<1>::wins_there());
/// ```
#[maph(subject = crate::subject::Analysis)]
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
/// use maph::rate::QuadraticCostMeetsBudget;
///
/// // a budget of a hundred allows ten steps, and about ten units per step
/// let _ = QuadraticCostMeetsBudget::<100>::witness();
/// assert_eq!(QuadraticCostMeetsBudget::<100>::steps(), 10);
/// assert_eq!(QuadraticCostMeetsBudget::<100>::allowance_per_step(), 10);
/// ```
///
/// The allowance is **bracketed** by the chain length, and the bracket is not `steps + 1`. With
/// `budget = steps² + r` and `0 <= r <= 2·steps`, the allowance is `steps + floor(r / steps)`, so it lands in
/// `[steps, steps + 2]` — and then only from two steps on is it within a factor of two:
///
/// ```
/// use maph::rate::QuadraticCostMeetsBudget;
///
/// // eight is two squared plus four: two steps, four per step. Four is not two-plus-one.
/// let _ = QuadraticCostMeetsBudget::<8>::witness();
/// assert_eq!(QuadraticCostMeetsBudget::<8>::steps(), 2);
/// assert_eq!(QuadraticCostMeetsBudget::<8>::allowance_per_step(), 4);
///
/// // three is one squared plus two: one step, three per step, and three is more than twice one
/// let _ = QuadraticCostMeetsBudget::<3>::witness();
/// assert_eq!(QuadraticCostMeetsBudget::<3>::steps(), 1);
/// assert_eq!(QuadraticCostMeetsBudget::<3>::allowance_per_step(), 3);
/// ```
///
/// The earlier witness asserted `allowance <= steps + 1`, which is false on the whole family `budget = s² + 2s`:
/// at eight the numbers are four and three. Only perfect squares were ever instantiated, so the build never fired.
///
/// One more step would break the budget, which is the whole point:
///
/// ```
/// use maph::rate::QuadraticCostMeetsBudget;
///
/// assert!(!QuadraticCostMeetsBudget::<100>::fits(11));
/// assert!(QuadraticCostMeetsBudget::<100>::fits(10));
/// ```
#[maph(subject = crate::subject::Analysis)]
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
        // The allowance is bracketed by the chain length: `budget = steps^2 + r` with `0 <= r <= 2 steps`, so the
        // allowance is `steps + floor(r / steps)` and lands in `[steps, steps + 2]`. The old assertion stopped at
        // `steps + 1`, which is false on the family `budget = s^2 + 2s` -- at eight the chain is two long and the
        // allowance is four -- and only perfect squares were ever instantiated, so nothing fired.
        let allowance = Self::allowance_per_step();
        assert!(
            steps <= allowance && allowance <= steps + 2,
            "the per-step allowance left the square-root bracket"
        );
        // And the headline: within a factor of two. It needs two steps -- at a budget of three the chain is one step
        // and its allowance is three, which is more than twice one, and is the best that budget can do.
        if steps >= 2 {
            assert!(
                allowance <= 2 * steps,
                "the allowance was more than twice the chain"
            );
        }
        Self
    }
}

/// The claim that **a compression has a floor**, so extrapolating its rate runs through the floor
/// and out the other side.
///
/// Halving a count is a fine rate until it meets the part that cannot go away. Squeeze forty
/// thousand lines by a factor of two a week and the arithmetic will happily tell you the count is
/// one line next month; keep going and it says the count is a fraction of a line, and then that you
/// owed lines last Tuesday. Nothing about the rate changed -- the floor did the work.
///
/// ```text
///   start      40,000 lines
///   floor          20 lines      the statements, and the axioms they rest on
///   halving         12 steps     and then it stops
/// ```
///
/// ```
/// use maph::rate::CompressionFloor;
///
/// // forty thousand, halved, stops at twenty after twelve steps
/// let _ = CompressionFloor::<40_000, 20>::witness();
/// assert_eq!(CompressionFloor::<40_000, 20>::after(0), 40_000);
/// assert_eq!(CompressionFloor::<40_000, 20>::after(12), 20);
/// // and the same stepping again does not go below it
/// assert_eq!(CompressionFloor::<40_000, 20>::after(400), 20);
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct CompressionFloor<const START: usize, const FLOOR: usize>;

impl<const START: usize, const FLOOR: usize> CompressionFloor<START, FLOOR> {
    /// The count after `steps` halvings, stopping at the floor.
    pub const fn after(steps: usize) -> usize {
        assert!(
            FLOOR >= 1,
            "a floor of zero would be a compressive infinity"
        );
        assert!(START >= FLOOR, "the start is already below the floor");
        let mut value = START;
        let mut step = 0usize;
        while step < steps {
            if value <= FLOOR {
                return FLOOR;
            }
            value /= 2;
            step += 1;
        }
        if value < FLOOR { FLOOR } else { value }
    }

    /// The first step at which the count has reached the floor.
    pub const fn steps_to_the_floor() -> usize {
        let mut value = START;
        let mut steps = 0usize;
        while value > FLOOR && steps < 1024 {
            value /= 2;
            steps += 1;
        }
        steps
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(FLOOR >= 1 && START >= FLOOR, "not a well-formed floor");
        assert_eq_free(Self::after(0), START);
        assert_eq_free(Self::after(Self::steps_to_the_floor()), FLOOR);
        // and it stays there, however many more steps anybody claims
        assert_eq_free(Self::after(Self::steps_to_the_floor() * 100), FLOOR);
        Self
    }
}

/// `assert_eq!` for constants, without the formatting machinery.
pub const fn assert_eq_free(left: usize, right: usize) {
    assert!(left == right, "the two values differ");
}

// --- the shapes a rate can have, as a chain ------------------------------------------------------

/// The **shape** of a rate: how a bound grows, measured in bits of the thing it bounds.
///
/// `n` is the bit length of the height, so `Shape::bits(n)` is the bit length of the rate's value.
/// Every shape is a function of `n` alone, which is what makes them comparable at all.
///
/// ```
/// use maph::rate::Shape;
///
/// // a height of 2^64: log T is seven bits, log log T is three, and T^(1/2) is thirty-two
/// assert_eq!(Shape::Log.bits(64), 7);
/// assert_eq!(Shape::LogLog.bits(64), 3);
/// assert_eq!(Shape::Root.bits(64), 32);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// No growth.
    Constant,
    /// `sqrt(log log T)` -- the **typical** wobble, Selberg's mean square.
    RootLogLog,
    /// `log log T`.
    LogLog,
    /// `log T / log log T` -- the wobble **if** the hypothesis holds, Littlewood.
    LogOverLogLog,
    /// `log T` -- the wobble with no hypothesis, Backlund.
    Log,
    /// `T^(1/2)` -- the prime-counting error with no hypothesis, and the whole of the hypothesis.
    Root,
    /// `T` -- the main term.
    Linear,
}

impl Shape {
    /// The value of this shape, in bits, when the height has `n` bits.
    ///
    /// ```
    /// use maph::rate::Shape;
    ///
    /// assert_eq!(Shape::Constant.bits(64), 0);
    /// assert_eq!(Shape::Linear.bits(64), 64);
    /// ```
    pub const fn bits(self, n: usize) -> usize {
        let outer = crate::binary::bit_length(n);
        let inner = crate::binary::bit_length(outer);
        match self {
            Shape::Constant => 0,
            Shape::RootLogLog => inner / 2,
            Shape::LogLog => inner,
            Shape::LogOverLogLog => outer - inner,
            Shape::Log => outer,
            Shape::Root => n / 2,
            Shape::Linear => n,
        }
    }

    /// Every shape, in the order they are claimed to be increasing.
    pub const ALL: [Shape; 7] = [
        Shape::Constant,
        Shape::RootLogLog,
        Shape::LogLog,
        Shape::LogOverLogLog,
        Shape::Log,
        Shape::Root,
        Shape::Linear,
    ];
}

/// Is the whole chain strictly increasing at this height?
///
/// ```
/// use maph::rate::ordered_at;
///
/// assert!(ordered_at(64));
/// // and not at a height of 32, where log log T has caught up with log T / log log T
/// assert!(!ordered_at(32));
/// ```
pub const fn ordered_at(n: usize) -> bool {
    let mut index = 0usize;
    while index + 1 < Shape::ALL.len() {
        if Shape::ALL[index].bits(n) >= Shape::ALL[index + 1].bits(n) {
            return false;
        }
        index += 1;
    }
    true
}

/// The first bit length at which the whole chain is in order.
///
/// ```
/// use maph::rate::first_ordered_from;
///
/// assert_eq!(first_ordered_from(), 64);
/// ```
pub const fn first_ordered_from() -> usize {
    let mut n = 1usize;
    while n < 4096 {
        if ordered_at(n) {
            return n;
        }
        n += 1;
    }
    n
}

/// How many heights below `LIMIT` have the whole chain in order.
///
/// ```
/// use maph::rate::ordered_heights_below;
///
/// // the ordering holds in windows, so most heights have it and most are not it
/// assert!(ordered_heights_below(256) > 0);
/// assert!(ordered_heights_below(256) < 256);
/// ```
pub const fn ordered_heights_below(limit: usize) -> usize {
    let mut count = 0usize;
    let mut n = 1usize;
    while n < limit {
        if ordered_at(n) {
            count += 1;
        }
        n += 1;
    }
    count
}

// The rate chain is ordered **in windows**, not eventually -- and that is the encoding's limit.
//
// The functions themselves are ordered for every large `T`:
//
// ```text
//   constant  <  sqrt(log log T)  <  log log T  <  log T / log log T  <  log T  <  T^(1/2)  <  T
// ```
//
// The **bit-length encoding** is not, because it keeps whole bits. At a height of 64 bits
// `log log T` is three bits and `log T / log log T` is four, so the order holds; at 32 bits both are
// three, and at 128 bits both are four. So the chain is ordered in windows and unordered in between.
//
// That is worth a claim rather than a footnote: it is the difference between a theorem and its
// measurement, and every rate statement in this crate is a measurement. [`crate::error`]'s ladder is
// safe for the same reason -- it compares *the same* encoding on both sides, so a coarse window cannot
// reverse a comparison that the encoding made in the first place.
//
// ```
// use maph::rate::TheRateChainIsOrderedInWindows;
//
// let _ = TheRateChainIsOrderedInWindows::witness();
// ```
#[maph]
fn the_rate_chain_is_ordered_in_windows() {
    // a window where the whole chain is in order
    assert!(
        ordered_at(64),
        "the chain was not in order at a height of 64 bits"
    );
    // and its two neighbours, where the coarse bits reorder it
    assert!(!ordered_at(32), "32 bits had the chain in order after all");
    assert!(
        !ordered_at(128),
        "128 bits had the chain in order, so the window is wider than claimed"
    );
    // so most heights are not ordered, which is the whole point
    assert!(
        ordered_heights_below(256) < 256,
        "every height below 256 was ordered, so there are no windows"
    );
    assert!(
        ordered_heights_below(256) > 0,
        "no height below 256 was ordered, so there is no order at all"
    );
    // and the two error terms really are an order of magnitude apart where it counts
    assert!(
        Shape::Log.bits(64) * 4 < Shape::Root.bits(64),
        "the wobble and the counting error stopped being far apart"
    );
}

/// The claim that **the chain fits in one word**.
///
/// The tower packs a coefficient and an exponent into one integer by interleaving their bits — the Morton code — so
/// that a pair becomes one number whose halves can be read back with a stride of two. The square-root trade of
/// [`QuadraticCostMeetsBudget`] is exactly that kind of pair: a chain of `m` lifts costs `m²`, so `(m, m²)` is a
/// small number and a big one, and the interleaved word orders the chain by cost **without a multiplication**:
///
/// ```text
///   fits(m, budget)  <=>  interleave(m, m*m) <= interleave(isqrt(budget), budget)
/// ```
///
/// The sweep checks the two spellings agree for every chain up to sixty-four steps against every budget below
/// five hundred and twelve, and that the words are strictly increasing along the chain, which is what lets a
/// comparison stand in for the product.
///
/// What it does not do: the word is two thirty-two-bit fields, so it holds a bounded chain. The skirt's shortfall
/// ([`crate::sphere::the_skirt_is_short_by_the_levels_of_the_levels`]) has no ceiling, so this encoding buys the
/// near field and no more.
#[maph(subject = crate::subject::Analysis)]
pub struct TheChainFitsInOneWord;

impl TheChainFitsInOneWord {
    /// The word for a chain of `steps` lifts: the steps on the even bits, their cost on the odd ones.
    pub const fn word(steps: usize) -> u64 {
        crate::number::tower::interleave(steps as u32, (steps * steps) as u32)
    }

    /// The word a budget allows: the longest chain it permits, and the budget itself.
    pub const fn allowance_word(budget: usize) -> u64 {
        crate::number::tower::interleave(crate::error::isqrt(budget) as u32, budget as u32)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // strictly increasing along the chain, so the word carries the order
        let mut steps = 1usize;
        while steps < 64 {
            assert!(
                Self::word(steps) < Self::word(steps + 1),
                "the words stopped increasing along the chain, so the order is not carried"
            );
            steps += 1;
        }

        // and the fit test is one comparison, for every chain against every budget in reach
        let mut budget = 1usize;
        while budget <= 512 {
            let allowance = Self::allowance_word(budget);
            let mut chain = 1usize;
            while chain <= 64 {
                assert!(
                    (chain * chain <= budget) == (Self::word(chain) <= allowance),
                    "the comparison and the product disagree about whether the chain fits"
                );
                chain += 1;
            }
            budget += 1;
        }
        Self
    }
}
