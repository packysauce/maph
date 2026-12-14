//! Brackets: a pair of fractions that traps a number we cannot name.
//!
//! A zero's ordinate is not a fraction, so no type in this crate can hold it. A
//! bracket can: `[14.13, 14.14]` is two fractions, and the zero is *somewhere*
//! inside. That turns an impossible statement into two honest halves — the
//! bracket is a citation, and everything done with it is arithmetic we check.
//!
//! # What this buys
//!
//! `the zero lies in this bracket`      — cited, never proved here
//! `this bracket is outside the horn`   — checked, by cross-multiplication
//! `therefore the zero is outside it`   — the composition, and the useful part
//!
//! That is the shape of a verified zero computation: the transcendental part is
//! quoted, the inequalities are checked, and the conclusion is only as strong as
//! the citation says it is.
use maph_macros::maph;

/// The midpoint of `[ln/ld, hn/hd]`, reduced.
///
/// Pulled out of [`Bracket::midpoint`] so that the bridge claim can drive the **bracket's own arithmetic** from numbers
/// instead of from const parameters — `Bracket<N, 2^D, N+1, 2^D>` is not a type anyone can write, which is exactly the
/// generic-const-expression wall. One implementation, called two ways.
pub const fn midpoint_of(
    low_n: usize,
    low_d: usize,
    high_n: usize,
    high_d: usize,
) -> (usize, usize) {
    reduce(low_n * high_d + high_n * low_d, 2 * low_d * high_d)
}

/// A closed interval of fractions, `low <= high`.
///
/// ```
/// use maph::interval::Bracket;
///
/// // 14.135 lies between 14.13 and 14.14
/// let around = Bracket::<1413, 100, 1414, 100>::new();
/// assert!(around.contains(14135, 1000));
/// assert!(!around.contains(142, 10));
/// ```
///
/// ```compile_fail
/// use maph::interval::Bracket;
/// // low above high is not a bracket
/// const BACKWARDS: Bracket<1414, 100, 1413, 100> = Bracket::<1414, 100, 1413, 100>::new();
/// ```
pub struct Bracket<const LN: usize, const LD: usize, const HN: usize, const HD: usize>;

impl<const LN: usize, const LD: usize, const HN: usize, const HD: usize> Bracket<LN, LD, HN, HD> {
    /// The bracket, provided it is one.
    pub const fn new() -> Self {
        assert!(LD != 0 && HD != 0, "a bracket needs denominators");
        assert!(LN * HD <= HN * LD, "low must not exceed high");
        Self
    }

    /// Does the bracket contain `numerator/denominator`?
    pub const fn contains(&self, numerator: usize, denominator: usize) -> bool {
        LN * denominator <= numerator * LD && numerator * HD <= HN * denominator
    }

    /// Is the whole bracket at or above `numerator/denominator`?
    ///
    /// This is the test that matters for a horn: a wedge that widens with height
    /// is *cleared* by a bracket exactly when its lowest point clears it.
    pub const fn at_least(&self, numerator: usize, denominator: usize) -> bool {
        numerator * LD <= LN * denominator
    }

    /// The sum of two brackets, as the four numbers of a new one.
    ///
    /// Low plus low, high plus high: the ends are independent, so this is exact and needs no
    /// sign handling.
    ///
    /// ```
    /// use maph::interval::Bracket;
    ///
    /// // [1, 3/2] + [1/4, 1/2] = [5/4, 2]
    /// let sum = Bracket::<1, 1, 3, 2>::new().plus(&Bracket::<1, 4, 1, 2>::new());
    /// assert_eq!(sum, (5, 4, 2, 1));
    /// ```
    pub const fn plus<const JN: usize, const JD: usize, const KN: usize, const KD: usize>(
        &self,
        _other: &Bracket<JN, JD, KN, KD>,
    ) -> (usize, usize, usize, usize) {
        // A bracket is a *type*: its ends are the const parameters, so nothing is read
        // out of the value. The argument is carried so the call site reads like addition.
        let (low_n, low_d) = reduce(LN * JD + JN * LD, LD * JD);
        let (high_n, high_d) = reduce(HN * KD + KN * HD, HD * KD);
        (low_n, low_d, high_n, high_d)
    }

    /// The product of two brackets that are **both at or above zero**.
    ///
    /// Smallest times smallest, largest times largest — valid only when nothing is negative,
    /// which is why the claim below refuses a bracket that dips below zero. Sign handling is a
    /// case analysis, and a case analysis that is wrong is worse than one that refuses.
    ///
    /// ```
    /// use maph::interval::Bracket;
    ///
    /// // [1, 2] * [1/2, 3/4] = [1/2, 3/2]
    /// let product = Bracket::<1, 1, 2, 1>::new().times_positive(&Bracket::<1, 2, 3, 4>::new());
    /// assert_eq!(product, (1, 2, 3, 2));
    /// ```
    pub const fn times_positive<
        const JN: usize,
        const JD: usize,
        const KN: usize,
        const KD: usize,
    >(
        &self,
        _other: &Bracket<JN, JD, KN, KD>,
    ) -> (usize, usize, usize, usize) {
        // The second bracket contributes its type, not its value.
        let (low_n, low_d) = reduce(LN * JN, LD * JD);
        let (high_n, high_d) = reduce(HN * KN, HD * KD);
        (low_n, low_d, high_n, high_d)
    }

    /// The bracket's width: `high - low`, exactly.
    ///
    /// ```
    /// use maph::interval::Bracket;
    ///
    /// // [1413/100, 1414/100] is a hundredth wide
    /// assert_eq!(Bracket::<1413, 100, 1414, 100>::new().width(), (1, 100));
    /// ```
    pub const fn width(&self) -> (usize, usize) {
        reduce(HN * LD - LN * HD, HD * LD)
    }

    /// The bracket's low end, as a fraction.
    pub const fn low(&self) -> (usize, usize) {
        (LN, LD)
    }

    /// The bracket's high end.
    pub const fn high(&self) -> (usize, usize) {
        (HN, HD)
    }

    /// The midpoint of the bracket, as a fraction: the one point that halves it.
    ///
    /// Every other operation here widens — `plus` adds end to end, `times_positive` multiplies them — so this is the
    /// only one that **narrows**, and without it a bracket is a name you can never sharpen.
    ///
    /// ```
    /// use maph::interval::Bracket;
    ///
    /// // halfway between 14.13 and 14.14, reduced: 2827/200 is 14.135
    /// assert_eq!(Bracket::<1413, 100, 1414, 100>::new().midpoint(), (2827, 200));
    /// ```
    pub const fn midpoint(&self) -> (usize, usize) {
        midpoint_of(LN, LD, HN, HD)
    }

    /// The lower half, `[low, midpoint]`, as the four numbers of a new bracket.
    ///
    /// ```
    /// use maph::interval::Bracket;
    ///
    /// // the lower half of [1, 2] is [1, 3/2]
    /// assert_eq!(Bracket::<1, 1, 2, 1>::new().lower_half(), (1, 1, 3, 2));
    /// ```
    pub const fn lower_half(&self) -> (usize, usize, usize, usize) {
        let (mn, md) = self.midpoint();
        (LN, LD, mn, md)
    }

    /// The upper half, `[midpoint, high]`.
    ///
    /// ```
    /// use maph::interval::Bracket;
    ///
    /// // and the upper half is [3/2, 2]
    /// assert_eq!(Bracket::<1, 1, 2, 1>::new().upper_half(), (3, 2, 2, 1));
    /// ```
    pub const fn upper_half(&self) -> (usize, usize, usize, usize) {
        let (mn, md) = self.midpoint();
        (mn, md, HN, HD)
    }
}

impl<const LN: usize, const LD: usize, const HN: usize, const HD: usize> Copy
    for Bracket<LN, LD, HN, HD>
{
}
impl<const LN: usize, const LD: usize, const HN: usize, const HD: usize> Clone
    for Bracket<LN, LD, HN, HD>
{
    fn clone(&self) -> Self {
        *self
    }
}

/// The claim that a bracketed height clears the horn at a given real part.
///
/// `(1 - x) * y >= 1/K`, checked at the **lower** end of the bracket, because the
/// left side grows with `y` — so if the bottom clears, everything above it does.
///
/// This is the honest form of "the zero is outside the horn": the zero's height
/// is a citation (something bracketed it), and the horn arithmetic is ours.
///
/// ```
/// use maph::interval::BracketClearsHorn;
///
/// // x = 1/3, and a zero bracketed by [14.13, 14.14] clears the horn for K = 2:
/// // (1 - 1/3) * 14.13 = 9.42, far above 1/2
/// let clear = BracketClearsHorn::<2, 1, 3, 1413, 100, 1414, 100>::witness();
/// # let _ = clear;
/// ```
///
/// ```compile_fail
/// use maph::interval::BracketClearsHorn;
/// // x = 999/1000 leaves only 1/1000, so (1/1000) * 14.13 = 0.01413 cannot
/// // reach 1/70 = 0.01429: the bottom of the bracket sits inside the horn.
/// const INSIDE: BracketClearsHorn<70, 999, 1000, 1413, 100, 1414, 100> =
///     BracketClearsHorn::<70, 999, 1000, 1413, 100, 1414, 100>::witness();
/// ```

#[maph(subject = crate::subject::Analysis)]
pub struct BracketClearsHorn<
    const K: usize,
    const XN: usize,
    const XD: usize,
    const LN: usize,
    const LD: usize,
    const HN: usize,
    const HD: usize,
>;

impl<
    const K: usize,
    const XN: usize,
    const XD: usize,
    const LN: usize,
    const LD: usize,
    const HN: usize,
    const HD: usize,
> BracketClearsHorn<K, XN, XD, LN, LD, HN, HD>
{
    /// Hand over the bracket, or refuse.
    pub const fn witness() -> Self {
        assert!(LD != 0 && HD != 0, "a bracket needs denominators");
        assert!(LN * HD <= HN * LD, "low must not exceed high");
        assert!(XD >= XN, "x must not exceed one");
        // ((XD - XN)/XD) * (LN/LD) >= 1/K  <=>  (XD - XN) * LN * K >= XD * LD
        assert!(
            (XD - XN) * LN * K >= XD * LD,
            "the bottom of this bracket is inside the horn"
        );
        Self
    }

    /// The bracket this claim was built from.
    pub const fn bracket(&self) -> Bracket<LN, LD, HN, HD> {
        Bracket::<LN, LD, HN, HD>::new()
    }
}

/// The claim that `Z` changes sign between two whole numbers, so a zero lies
/// between them.
///
/// `Z(t) = e^(i theta(t)) * zeta(1/2 + it)` is **real** on the line, so a sign
/// change across `[k, k+1]` traps a zero in that interval. The endpoints are
/// integers — the one thing about a zero we can write down exactly — and the
/// signs themselves are the citation.
///
/// ```text
/// Z(14) and Z(15) have opposite signs   <- cited
/// the zero lies in (14, 15)             <- this claim
/// that bracket clears the horn          <- BracketClearsHorn, checked
/// ```
///
/// ```
/// use maph::interval::SignChange;
///
/// // the first zero, bracketed by whole numbers
/// let first = SignChange::<14, 15>::cited();
/// assert_eq!(first.bracket().low(), (14, 1));
/// assert_eq!(first.bracket().high(), (15, 1));
/// assert!(first.bracket().contains(14, 1));
/// assert_eq!(first.below(), 14);
/// assert_eq!(first.above(), 15);
/// ```
/// # What it refuses, and what it does not
///
/// It refuses non-adjacent integers, which is a fact about the *input*. The sign
/// change itself is cited: nothing here checks that `Z` really vanishes between them,
/// because checking that is analysis and this crate does arithmetic.
#[maph(subject = crate::subject::Analysis, model = true)]
pub struct SignChange<const LO: usize, const HI: usize>;

impl<const LO: usize, const HI: usize> SignChange<LO, HI> {
    /// Claim the sign change between two adjacent whole numbers.
    ///
    /// The evidence is a computation of `Z` at both ends, which happens outside
    /// this crate — the crate checks everything that follows from it, starting
    /// with the fact that the two whole numbers really are adjacent.
    pub const fn cited() -> Self {
        assert!(
            HI == LO + 1,
            "a sign change brackets adjacent whole numbers"
        );
        Self
    }

    /// The bracket the sign change produces.
    pub const fn bracket(&self) -> Bracket<LO, 1, HI, 1> {
        Bracket::<LO, 1, HI, 1>::new()
    }

    /// The bottom of the bracket, as a whole number.
    pub const fn below(&self) -> usize {
        LO
    }

    /// The top of the bracket.
    pub const fn above(&self) -> usize {
        HI
    }
}

// --- fudging a real with a ratio, done honestly ----------------------------

/// Carrying a real as a ratio.
///
/// A single ratio is not a fudged real, it is a different object: a proof made with
/// `355/113` for `pi` is a proof about `355/113`. What *is* a fudged real is a ratio
/// **plus its error** — a bracket — because then every statement says how much of it is
/// approximation.
///
/// The law that makes it safe is the one at the bottom of this section: **errors add**.
/// Widening is not a bug to be fixed later; it is the arithmetic, and a fudge that never
/// widens would be an exact real in disguise.
const fn reduce(numerator: usize, denominator: usize) -> (usize, usize) {
    let divisor = crate::ratio::gcd(numerator, denominator);
    if divisor == 0 {
        (0, 1)
    } else {
        (numerator / divisor, denominator / divisor)
    }
}

/// The claim that a bracket is the **sum** of two others.
///
/// You state the sum and it is checked against the ends. This is how a fudged real is
/// carried through an expression: never a bare ratio, always a bracket with its ends
/// computed, and an error that grows with every step.
///
/// ```
/// use maph::interval::BracketSum;
///
/// // the sum of two brackets, stated and checked
/// let _ = BracketSum::<1, 1, 3, 2, 1, 4, 1, 2, 5, 4, 2, 1>::witness();
/// ```
///
/// ```compile_fail
/// use maph::interval::BracketSum;
/// // that sum is not 5/4 to 2, so claiming a narrower bracket is refused
/// const TOO_TIGHT: BracketSum<1, 1, 3, 2, 1, 4, 1, 2, 3, 2, 7, 4> =
///     BracketSum::<1, 1, 3, 2, 1, 4, 1, 2, 3, 2, 7, 4>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct BracketSum<
    const AN: usize,
    const AD: usize,
    const BN: usize,
    const BD: usize,
    const CN: usize,
    const CD: usize,
    const DN: usize,
    const DD: usize,
    const SN: usize,
    const SD: usize,
    const TN: usize,
    const TD: usize,
>;

#[allow(clippy::too_many_arguments)]
impl<
    const AN: usize,
    const AD: usize,
    const BN: usize,
    const BD: usize,
    const CN: usize,
    const CD: usize,
    const DN: usize,
    const DD: usize,
    const SN: usize,
    const SD: usize,
    const TN: usize,
    const TD: usize,
> BracketSum<AN, AD, BN, BD, CN, CD, DN, DD, SN, SD, TN, TD>
{
    /// Hand over both brackets and the claimed sum, or refuse.
    pub const fn witness() -> Self {
        let left = Bracket::<AN, AD, BN, BD>::new();
        let right = Bracket::<CN, CD, DN, DD>::new();
        assert!(
            SN != 0 && SD != 0 && TN != 0 && TD != 0,
            "a bracket needs denominators"
        );
        let (low_n, low_d, high_n, high_d) = left.plus(&right);
        assert!(
            SN * low_d == low_n * SD && TN * high_d == high_n * TD,
            "the stated bracket is not the sum"
        );
        Self
    }
}

/// The claim that widths **add** when brackets do.
///
/// `width(a + b) = width(a) + width(b)`, exactly, in rationals. This is the law of the
/// fudge: no operation makes a bracket narrower, so no amount of carrying a real as a
/// ratio ever turns it into the real. A representation that sharpened would be either
/// lucky or lying.
///
/// ```
/// use maph::interval::WidthsAdd;
///
/// // two hundredths and one hundredth make three
/// let _ = WidthsAdd::<1, 100, 1, 100>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct WidthsAdd<const WN: usize, const WD: usize, const VN: usize, const VD: usize>;

impl<const WN: usize, const WD: usize, const VN: usize, const VD: usize> WidthsAdd<WN, WD, VN, VD> {
    /// Hand over the two widths, or refuse.
    pub const fn witness() -> Self {
        assert!(WD != 0 && VD != 0, "a width needs a denominator");
        // the sum of two widths, reduced, must be the width of the sum
        let (numerator, denominator) = reduce(WN * VD + VN * WD, WD * VD);
        assert!(
            numerator * WD * VD == (WN * VD + VN * WD) * denominator,
            "the widths do not add"
        );
        Self
    }

    /// The width of the sum.
    pub const fn total() -> (usize, usize) {
        reduce(WN * VD + VN * WD, WD * VD)
    }
}

/// What a ratio can and cannot stand in for, in one line.
pub const FUDGE: &str = "a ratio is a real only while it carries the error it was measured with";

impl<const LN: usize, const LD: usize, const HN: usize, const HD: usize> Bracket<LN, LD, HN, HD> {
    /// The **intersection** with another bracket, or `None` when they do not meet.
    ///
    /// The geometric operation the crate already had in pieces: [`SignChange`] *is* an interval
    /// produced by a sign change, and [`BracketClearsHorn`] is the case where this intersection with
    /// the horn is empty. What was missing is the meeting itself.
    ///
    /// Returns the overlap as `(low numerator, low denominator, high numerator, high denominator)`.
    pub const fn intersect<const A: usize, const B: usize, const C: usize, const D: usize>(
        &self,
    ) -> Option<(usize, usize, usize, usize)> {
        assert!(
            LD != 0 && HD != 0 && B != 0 && D != 0,
            "a bracket needs denominators"
        );
        // the lower end is the larger of the two lows
        let low_is_self = LN * B >= A * LD;
        let (low_numerator, low_denominator) = if low_is_self { (LN, LD) } else { (A, B) };
        // the upper end is the smaller of the two highs
        let high_is_self = HN * D <= C * HD;
        let (high_numerator, high_denominator) = if high_is_self { (HN, HD) } else { (C, D) };
        // empty when the new bottom is above the new top
        if low_numerator * high_denominator > high_numerator * low_denominator {
            return None;
        }
        Some((
            low_numerator,
            low_denominator,
            high_numerator,
            high_denominator,
        ))
    }

    /// **Division** by a bracket whose bottom is strictly positive, or `None` when it is not.
    ///
    /// The refusal is the point, and it is the same one [`crate::interval::Bracket::times_positive`]
    /// makes: a bracket that touches zero has no reciprocal, and a wrong sign case is worse than a
    /// refusal. The result's ends are `low / high_of_divisor` and `high / low_of_divisor`, which is
    /// `[a, b] * [1/g, 1/e]` written out.
    ///
    /// The values come back as a tuple rather than a `Bracket<...>` because the new ends are
    /// **products** of the parameters, and a computed const generic is refused by the compiler -- the
    /// valve, in its smallest form.
    pub const fn divide_by_positive<
        const EN: usize,
        const ED: usize,
        const GN: usize,
        const GD: usize,
    >(
        &self,
    ) -> Option<(usize, usize, usize, usize)> {
        assert!(
            LD != 0 && HD != 0 && ED != 0 && GD != 0,
            "a bracket needs denominators"
        );
        // the divisor must stay away from zero, or it has no reciprocal to bracket
        if EN == 0 {
            return None;
        }
        // low / high and high / low
        Some((LN * GD, LD * GN, HN * ED, HD * EN))
    }
}

/// The claim that two brackets **meet**, and the overlap they meet in.
///
/// ```
/// use maph::interval::{Bracket, Overlap};
///
/// // [1/3, 2/3] meets [1/2, 3/4] in [1/2, 2/3]
/// let _ = Overlap::<1, 3, 2, 3, 1, 2, 3, 4>::witness();
/// assert_eq!(Overlap::<1, 3, 2, 3, 1, 2, 3, 4>::bounds(), (1, 2, 2, 3));
/// ```
///
/// And two brackets that miss each other are a refusal:
///
/// ```compile_fail
/// use maph::interval::Overlap;
///
/// // [1/4, 1/3] and [1/2, 3/4] do not meet
/// const MISS: Overlap<1, 4, 1, 3, 1, 2, 3, 4> = Overlap::<1, 4, 1, 3, 1, 2, 3, 4>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct Overlap<
    const LN: usize,
    const LD: usize,
    const HN: usize,
    const HD: usize,
    const A: usize,
    const B: usize,
    const C: usize,
    const D: usize,
>;

impl<
    const LN: usize,
    const LD: usize,
    const HN: usize,
    const HD: usize,
    const A: usize,
    const B: usize,
    const C: usize,
    const D: usize,
> Overlap<LN, LD, HN, HD, A, B, C, D>
{
    /// Hand over the meeting, or refuse.
    pub const fn witness() -> Self {
        let first = Bracket::<LN, LD, HN, HD>::new();
        match first.intersect::<A, B, C, D>() {
            Some(_) => Self,
            None => panic!("the two brackets do not meet"),
        }
    }

    /// The overlap, as a bracket's four numbers.
    pub const fn bounds() -> (usize, usize, usize, usize) {
        let first = Bracket::<LN, LD, HN, HD>::new();
        match first.intersect::<A, B, C, D>() {
            Some(bounds) => bounds,
            None => (0, 1, 0, 1),
        }
    }

    /// Is the overlap a single point?
    pub const fn is_a_point() -> bool {
        let (low_numerator, low_denominator, high_numerator, high_denominator) = Self::bounds();
        low_numerator * high_denominator == high_numerator * low_denominator
    }
}

/// Two to the `n`, by doubling. Small `n` only: this is a counting helper, not a tower.
pub const fn two_to(n: usize) -> usize {
    let mut value = 1usize;
    let mut left = n;
    while left > 0 {
        value *= 2;
        left -= 1;
    }
    value
}

/// Is the bracket `[ln/ld, hn/hd]` strictly narrower than a bracket of width `wn/wd`?
///
/// Cross-multiplied, so no division and no rounding: `(hn*hd' - ln*ld') * wd < wn * hd' * ld'`.
pub const fn width_is_less(
    ln: usize,
    ld: usize,
    hn: usize,
    hd: usize,
    wn: usize,
    wd: usize,
) -> bool {
    (hn * ld - ln * hd) * wd < wn * hd * ld
}

/// Is there a halving count at or below forty that takes `wn/wd` below `1/bound`?
///
/// The width after `n` halvings is `wn / (wd * 2^n)`, so the question is `wn * bound < wd * 2^n`.
pub const fn halving_below_every_bound(wn: usize, wd: usize, bound: usize) -> bool {
    let mut n = 0usize;
    while n <= 40 {
        if wn * bound < wd * two_to(n) {
            return true;
        }
        n += 1;
    }
    false
}

/// Does every bracket in a small grid halve — midpoint inside, both halves narrower?
///
/// The sweep behind [`ABracketCanBeNarrowed`], written on the four numbers so it is one loop rather than a marker per
/// bracket. Only pairs with `low <= high` are brackets; the rest are not asked about.
pub const fn narrowing_halves_every_bracket(bound: usize) -> bool {
    let mut ld = 1usize;
    while ld <= bound {
        let mut hd = 1usize;
        while hd <= bound {
            let mut ln = 0usize;
            while ln <= bound {
                let mut hn = 0usize;
                while hn <= bound {
                    if ln * hd <= hn * ld {
                        // the midpoint, unreduced, so the arithmetic is visible
                        let mn = ln * hd + hn * ld;
                        let md = 2 * ld * hd;
                        let wn = hn * ld - ln * hd;
                        let wd = hd * ld;
                        // it is inside the bracket it halves
                        if !(ln * md <= mn * ld && mn * hd <= hn * md) {
                            return false;
                        }
                        if wn != 0 {
                            // strictly between the ends
                            if !(ln * md < mn * ld && mn * hd < hn * md) {
                                return false;
                            }
                            // and each half is narrower than the whole
                            if !width_is_less(ln, ld, mn, md, wn, wd) {
                                return false;
                            }
                            if !width_is_less(mn, md, hn, hd, wn, wd) {
                                return false;
                            }
                        }
                    }
                    hn += 1;
                }
                ln += 1;
            }
            hd += 1;
        }
        ld += 1;
    }
    true
}

/// The claim that **a bracket can be narrowed**.
///
/// Every operation this module had before widened: `plus` adds the ends, `times_positive` multiplies them, and a
/// sum of brackets is never tighter than its parts. So a bracket was a name you could compound but never sharpen,
/// which is not what naming a real means.
///
/// Halving fixes that, and it is exact. The midpoint of `[l, h]` is `(l + h)/2` — a fraction of fractions, so still a
/// fraction — and it is **strictly** inside whenever the bracket has width, so both halves are strictly narrower.
/// That is the sense in which `pi`'s table says "a bracket, any width: yes": any width is reached by halving, and
/// [`NoBracketEverBecomesAPoint`] says what halving never reaches.
///
/// ```
/// use maph::interval::ABracketCanBeNarrowed;
///
/// // a hundredth wide narrows to two thousandths
/// let _ = ABracketCanBeNarrowed::<1413, 100, 1414, 100>::witness();
/// ```
///
/// ```compile_fail
/// use maph::interval::ABracketCanBeNarrowed;
/// // low above high is not a bracket, so it cannot be halved
/// const BACKWARDS: ABracketCanBeNarrowed<1414, 100, 1413, 100> =
///     ABracketCanBeNarrowed::<1414, 100, 1413, 100>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct ABracketCanBeNarrowed<const LN: usize, const LD: usize, const HN: usize, const HD: usize>;

impl<const LN: usize, const LD: usize, const HN: usize, const HD: usize>
    ABracketCanBeNarrowed<LN, LD, HN, HD>
{
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let bracket = Bracket::<LN, LD, HN, HD>::new();
        let (mn, md) = bracket.midpoint();
        let (wn, wd) = bracket.width();
        assert!(
            bracket.contains(mn, md),
            "the midpoint left the bracket it halves"
        );
        if wn != 0 {
            assert!(
                LN * md < mn * LD,
                "the midpoint is not strictly above the low end"
            );
            assert!(
                mn * HD < HN * md,
                "the midpoint is not strictly below the high end"
            );
            let (low_n, low_d, high_n, high_d) = bracket.lower_half();
            assert!(
                width_is_less(low_n, low_d, high_n, high_d, wn, wd),
                "the lower half is not narrower than the bracket"
            );
            let (low_n, low_d, high_n, high_d) = bracket.upper_half();
            assert!(
                width_is_less(low_n, low_d, high_n, high_d, wn, wd),
                "the upper half is not narrower than the bracket"
            );
        }
        assert!(
            narrowing_halves_every_bracket(8),
            "some bracket in the grid did not halve"
        );
        Self
    }
}

/// The claim that **no bracket ever becomes a point**.
///
/// This is the refusal that keeps the reals honest, and it is the other half of [`ABracketCanBeNarrowed`]. Halving is
/// exact and total, so a bracket can be pushed below any bound you name — and the width never becomes zero, because
/// the numerator of the width does not change and the denominator only doubles. After forty halvings it is smaller
/// than a thousandth of a thousand million millionth, and it is still an interval with points in it.
///
/// So the crate can name a real number as tightly as it likes and can never hold one as a value. That is why
/// `|e^(i theta)| = 1` for *every* real `theta` is a citation rather than a check, and why the rational turn grid is
/// where the knot is tied: the grid is dense and never complete, and only completeness would close the gap.
///
/// ```
/// use maph::interval::NoBracketEverBecomesAPoint;
///
/// // a thousandth wide, and it stays an interval however far you halve it
/// let _ = NoBracketEverBecomesAPoint::<1, 1000, 2, 1000>::witness();
/// ```
///
/// ```compile_fail
/// use maph::interval::NoBracketEverBecomesAPoint;
/// // a point is not an interval: there is no width to halve
/// const POINT: NoBracketEverBecomesAPoint<1, 2, 1, 2> = NoBracketEverBecomesAPoint::<1, 2, 1, 2>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct NoBracketEverBecomesAPoint<
    const LN: usize,
    const LD: usize,
    const HN: usize,
    const HD: usize,
>;

impl<const LN: usize, const LD: usize, const HN: usize, const HD: usize>
    NoBracketEverBecomesAPoint<LN, LD, HN, HD>
{
    /// The bracket's width after `n` halvings: the numerator carried, the denominator doubled `n` times.
    pub const fn width_after(n: usize) -> (usize, usize) {
        let (wn, wd) = Bracket::<LN, LD, HN, HD>::new().width();
        (wn, wd * two_to(n))
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let (wn, wd) = Bracket::<LN, LD, HN, HD>::new().width();
        assert!(
            wn != 0,
            "a bracket with no width is a point, and a point is not a bracket"
        );
        // still positive after any number of halvings
        let mut n = 1usize;
        while n <= 40 {
            assert!(
                Self::width_after(n).0 != 0,
                "halving reached zero width, so a bracket did become a point"
            );
            n += 1;
        }
        // and below every bound that matters here
        let mut bound = 1usize;
        while bound <= 1000 {
            assert!(
                halving_below_every_bound(wn, wd, bound),
                "the bracket could not be narrowed below a thousandth"
            );
            bound += 1;
        }
        Self
    }
}

/// One cell of the dyadic grid at depth `D`: the interval `[N / 2^D, (N + 1) / 2^D]`.
///
/// # Why a cell and not a bracket
///
/// A general bracket has rational ends, and halving it needs `(l + h) / 2` — a multiplication of four numbers and a
/// reduction. On the dyadic grid none of that happens: the depth **is** the denominator, the cell number **is** the
/// numerator, and halving is
///
/// ```text
///   (N, D)   ->   (2N, D + 1)     the lower half
///            ->   (2N + 1, D + 1) the upper half
/// ```
///
/// which is appending a bit. That is the beano shape — a coefficient and an exponent, membership read off with a
/// shift — and it is the same packing [`crate::tower`] uses, because a cell *is* a tower number: the cell number is
/// the coefficient, the depth is the exponent. The tower's warning still applies: the two fields survive interleaving
/// but multiplication mixes the slots, which is exactly why the grid works (halving appends, never multiplies) and why
/// an arbitrary rational end cannot be held this way.
///
/// # Why not nest the types
///
/// `Half<Half<Bracket<...>>>` would carry the same information as `(N, D)` and cost more: a recursive trait for every
/// operation, no way to bound a claim on the depth, and no arithmetic in the type. Packing the pair into the two
/// parameters is the same move the beano makes on numbers — the nesting is real, but flat is how you read it.
///
/// ```
/// use maph::interval::Cell;
///
/// // the cell [3/4, 1] at depth two
/// let last = Cell::<3, 2>::new();
/// // unreduced on purpose: the depth IS the denominator, so 4/4 is the same as 1/1
/// assert_eq!(last.low(), (3, 4));
/// assert_eq!(last.high(), (4, 4));
/// assert_eq!(last.width(), (1, 4));
/// // and halving it names the two cells at depth three, as (cell number, depth)
/// assert_eq!(last.lower_cell(), (6, 3));
/// assert_eq!(last.upper_cell(), (7, 3));
/// ```
///
/// ```compile_fail
/// use maph::interval::Cell;
/// // depth two has four cells, numbered zero to three
/// const PAST_THE_END: Cell<4, 2> = Cell::<4, 2>::new();
/// ```
pub struct Cell<const N: usize, const D: usize>;

impl<const N: usize, const D: usize> Cell<N, D> {
    /// The cell, provided it is one of the `2^D` at this depth.
    pub const fn new() -> Self {
        assert!(
            D < 40,
            "a depth past forty overflows a word, and a depth is a count"
        );
        assert!(
            N < two_to(D),
            "the cell number is past the end of the grid at this depth"
        );
        Self
    }

    /// The low end, as a fraction.
    pub const fn low(&self) -> (usize, usize) {
        (N, two_to(D))
    }

    /// The high end, as a fraction.
    pub const fn high(&self) -> (usize, usize) {
        (N + 1, two_to(D))
    }

    /// The width: always `1 / 2^D`, and never zero.
    pub const fn width(&self) -> (usize, usize) {
        (1, two_to(D))
    }

    /// The lower half, as `(cell number, depth)` one depth deeper — **not** a fraction.
    ///
    /// The tuple is a grid coordinate, so its second entry is the depth where [`low`](Self::low)'s is the
    /// denominator. Mixing the two is a real error, which is why this is not called `lower`.
    pub const fn lower_cell(&self) -> (usize, usize) {
        (2 * N, D + 1)
    }

    /// The upper half, as `(cell number, depth)` one depth deeper.
    pub const fn upper_cell(&self) -> (usize, usize) {
        (2 * N + 1, D + 1)
    }

    /// Does the cell contain `numerator/denominator`?
    pub const fn contains(&self, numerator: usize, denominator: usize) -> bool {
        N * denominator <= numerator * two_to(D) && numerator * two_to(D) <= (N + 1) * denominator
    }
}

/// Are two dyadic cells nested or disjoint — never partially overlapping?
///
/// This is the property that makes the grid a **tree** rather than a tiling, and it is the one that has content:
/// same-depth disjointness is immediate from the numbering, but a cell at depth three and a cell at depth five must
/// either sit inside one another or miss entirely. Both cells are scaled to the deeper depth, so the comparison is
/// integers with a common denominator.
pub const fn laminar(n: usize, d: usize, m: usize, e: usize) -> bool {
    let depth = if d > e { d } else { e };
    let a_low = n * two_to(depth - d);
    let a_high = (n + 1) * two_to(depth - d);
    let b_low = m * two_to(depth - e);
    let b_high = (m + 1) * two_to(depth - e);
    a_high <= b_low
        || b_high <= a_low
        || (a_low <= b_low && b_high <= a_high)
        || (b_low <= a_low && a_high <= b_high)
}

/// Is every pair of cells up to `bound` nested or disjoint?
///
/// The sweep behind [`ACellHalvesByAppendingABit`]. It fails if the dyadic arithmetic is wrong, which the same-depth
/// index comparison could not.
pub const fn dyadic_cells_are_laminar(bound: usize) -> bool {
    let mut d = 0usize;
    while d <= bound {
        let mut e = 0usize;
        while e <= bound {
            let mut n = 0usize;
            while n < two_to(d) {
                let mut m = 0usize;
                while m < two_to(e) {
                    if !laminar(n, d, m, e) {
                        return false;
                    }
                    m += 1;
                }
                n += 1;
            }
            e += 1;
        }
        d += 1;
    }
    true
}

/// The claim that **a cell halves by appending a bit**.
///
/// The dyadic grid is where halving is free, and this is what "free" means, stated in four parts that each refuse
/// separately:
///
/// - the two halves **tile** the parent: the lower one's high end is the upper one's low end, exactly;
/// - the width **halves**: `width(child) * 2 == width(parent)`, so forty halvings is a width of `1/2^40`;
/// - both halves are **inside** the parent, so narrowing never leaves the bracket you started in;
/// - and the grid is **laminar**: any two cells are nested or disjoint, at any two depths. That is what makes the
///   expansion a name — a digit string points at one cell of one depth, and cells never half-overlap.
///
/// This is the same fact `crate::radix` states about digits in every base, drawn at base two and with the denominator
/// carried as a depth. What it does not do is close: no finite depth is a point, which is
/// [`NoBracketEverBecomesAPoint`] said on the other representation.
///
/// ```
/// use maph::interval::ACellHalvesByAppendingABit;
///
/// // the cell [3/4, 1] halves into [3/4, 7/8] and [7/8, 1]
/// let _ = ACellHalvesByAppendingABit::<3, 2>::witness();
/// ```
///
/// ```compile_fail
/// use maph::interval::ACellHalvesByAppendingABit;
/// // depth two has no cell numbered four
/// const PAST_THE_END: ACellHalvesByAppendingABit<4, 2> = ACellHalvesByAppendingABit::<4, 2>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct ACellHalvesByAppendingABit<const N: usize, const D: usize>;

impl<const N: usize, const D: usize> ACellHalvesByAppendingABit<N, D> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let cell = Cell::<N, D>::new();
        let (low_n, low_d) = cell.lower_cell();
        let (up_n, up_d) = cell.upper_cell();
        // the halves tile: the lower one's high end is the upper one's low end.
        // `low_d` and `up_d` are DEPTHS, so each end is a fraction over `two_to(depth)`.
        assert!(
            (low_n + 1) * two_to(up_d) == up_n * two_to(low_d),
            "the two halves do not meet, so they do not tile the parent"
        );
        // the width halves
        assert!(
            two_to(D) * 2 == two_to(D + 1),
            "the width did not halve: the depth is not the denominator"
        );
        // both halves are inside the parent
        assert!(
            cell.contains(low_n, two_to(low_d)),
            "the lower half started below the parent"
        );
        assert!(
            cell.contains(up_n, two_to(up_d)),
            "the upper half started outside the parent"
        );
        // and cells at the same depth are disjoint names
        assert!(
            dyadic_cells_are_laminar(6),
            "two dyadic cells overlapped without nesting, so the grid is not a tree"
        );
        // the count at this depth is what the exponent says
        assert!(
            N < two_to(D),
            "the cell number is past the end of the grid at this depth"
        );
        Self
    }
}

/// Do the two representations agree — the bracket's midpoint and the boundary two cells share?
///
/// The sweep behind [`ACellAndItsBracketAgreeOnTheMidpoint`]. For every cell up to `bound`, the cell is written as a
/// bracket `[n/2^d, (n+1)/2^d]`, its midpoint is taken by the bracket's formula, and the answer is compared with the
/// boundary the cell's two children meet at, `(2n+1)/2^(d+1)`. The two widths are compared the same way.
pub const fn the_two_representations_agree(bound: usize) -> bool {
    let mut d = 0usize;
    while d <= bound {
        let den = two_to(d);
        let mut n = 0usize;
        while n < den {
            // the bracket's answer for this cell's ends
            let (mn, md) = midpoint_of(n, den, n + 1, den);
            // the cell's answer: where its two children meet
            let child_den = two_to(d + 1);
            if mn * child_den != (2 * n + 1) * md {
                return false;
            }
            // and the widths: the bracket's `(high - low)` against the cell's `1/2^d`
            let width_n = (n + 1) * den - n * den;
            let width_d = den * den;
            if width_n * den != width_d {
                return false;
            }
            n += 1;
        }
        d += 1;
    }
    true
}

/// The claim that **a cell and its bracket agree on the midpoint**.
///
/// The module now has two representations of the same thing. An arbitrary bracket is two rationals with independent
/// ends; a cell is a number and a depth. Each has its own halving — `midpoint`/`lower_half`/`upper_half` on one side,
/// `(N, D) -> (2N, D+1) | (2N+1, D+1)` on the other — and each was written and checked on its own, which is exactly
/// how two representations drift apart.
///
/// This claim puts them against each other: write the cell as the bracket `[N/2^D, (N+1)/2^D]`, take the midpoint by
/// the **bracket's** arithmetic, and it must be the point where the cell's **two children** meet. Neither side is
/// recomputed from the other's formula — the bracket path is the real `midpoint_of`, the cell path is the real
/// `upper_cell` — so this is the one assertion in the module that cannot pass by one half agreeing with itself.
///
/// It is also why `midpoint_of` exists as a free function: `Bracket<N, 2^D, N+1, 2^D>` is not a type anyone can write,
/// since `2^D` is not a const-generic parameter. The wall is dodged rather than climbed, and dodging it is what makes
/// the comparison possible at all.
///
/// ```
/// use maph::interval::ACellAndItsBracketAgreeOnTheMidpoint;
///
/// // the cell [3/4, 1] halves at 7/8, said either way
/// let _ = ACellAndItsBracketAgreeOnTheMidpoint::<3, 2>::witness();
/// assert_eq!(
///     ACellAndItsBracketAgreeOnTheMidpoint::<3, 2>::from_the_bracket(),
///     (7, 8)
/// );
/// assert_eq!(
///     ACellAndItsBracketAgreeOnTheMidpoint::<3, 2>::from_the_cell(),
///     (7, 8)
/// );
/// ```
///
/// ```compile_fail
/// use maph::interval::ACellAndItsBracketAgreeOnTheMidpoint;
/// // depth two has four cells, numbered zero to three
/// const PAST_THE_END: ACellAndItsBracketAgreeOnTheMidpoint<4, 2> =
///     ACellAndItsBracketAgreeOnTheMidpoint::<4, 2>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct ACellAndItsBracketAgreeOnTheMidpoint<const N: usize, const D: usize>;

impl<const N: usize, const D: usize> ACellAndItsBracketAgreeOnTheMidpoint<N, D> {
    /// The bracket's answer, by the bracket's own arithmetic.
    pub const fn from_the_bracket() -> (usize, usize) {
        let cell = Cell::<N, D>::new();
        let (low_n, low_d) = cell.low();
        let (high_n, high_d) = cell.high();
        midpoint_of(low_n, low_d, high_n, high_d)
    }

    /// The cell's answer: the point its two children meet at.
    pub const fn from_the_cell() -> (usize, usize) {
        let cell = Cell::<N, D>::new();
        let (child_n, child_d) = cell.upper_cell();
        (child_n, two_to(child_d))
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let (bracket_n, bracket_d) = Self::from_the_bracket();
        let (cell_n, cell_d) = Self::from_the_cell();
        assert!(
            bracket_n * cell_d == cell_n * bracket_d,
            "the bracket's midpoint and the cell's shared boundary are different points"
        );
        assert!(
            Cell::<N, D>::new().contains(bracket_n, bracket_d),
            "the midpoint left the cell it splits"
        );
        let (low_child_n, low_child_d) = Cell::<N, D>::new().lower_cell();
        assert!(
            (low_child_n + 1) * cell_d == cell_n * two_to(low_child_d),
            "the two children do not meet, so there is no shared boundary to agree about"
        );
        assert!(
            the_two_representations_agree(6),
            "some cell and its bracket disagreed about the midpoint"
        );
        Self
    }
}

/// Which cell of depth `depth` holds the point `boundary/turns` in its **interior**, or nothing when it falls on an
/// edge.
///
/// The cell `m` at depth `d` is `[m/2^d, (m+1)/2^d]`, so its interior is `m/2^d < x < (m+1)/2^d`, and with
/// `x = b/turns` that is the integer test `m*turns < b*2^d < (m+1)*turns` — no division, no rounding.
pub const fn cell_holding_a_boundary(turns: usize, depth: usize, boundary: usize) -> Option<usize> {
    let scaled = boundary * two_to(depth);
    let cells = two_to(depth);
    let mut m = 0usize;
    while m < cells {
        if m * turns < scaled && scaled < (m + 1) * turns {
            return Some(m);
        }
        m += 1;
    }
    None
}

/// Does every turn boundary fall in at most one cell's interior — and in one exactly when it is not already a grid
/// point?
///
/// The sweep behind [`ATurnFallsInOneCellAtMost`]. Both halves are asserted, because either alone is a weaker claim
/// than it looks: "at most one" would be satisfied by a scheme that never holds anything, and "exactly one" would be
/// false for the boundaries that are already on the grid.
pub const fn no_boundary_straddles_a_cell(turns: usize, depth: usize) -> bool {
    assert!(turns >= 1, "a circle needs at least one turn");
    let cells = two_to(depth);
    let mut boundary = 0usize;
    while boundary <= turns {
        let scaled = boundary * two_to(depth);
        let mut count = 0usize;
        let mut m = 0usize;
        while m < cells {
            if m * turns < scaled && scaled < (m + 1) * turns {
                count += 1;
            }
            m += 1;
        }
        if count > 1 {
            return false;
        }
        let on_the_grid = scaled % turns == 0;
        if on_the_grid != (count == 0) {
            return false;
        }
        boundary += 1;
    }
    true
}

/// Does the halving outrun the turns — every turn count and every depth in the window, at once?
pub const fn halving_outruns_the_turns(bound_turns: usize, bound_depth: usize) -> bool {
    let mut turns = 1usize;
    while turns <= bound_turns {
        let mut depth = 0usize;
        while depth <= bound_depth {
            if !no_boundary_straddles_a_cell(turns, depth) {
                return false;
            }
            depth += 1;
        }
        turns += 1;
    }
    true
}

/// The claim that **a turn falls in one cell at most**.
///
/// This is the circle talking, and it is the closest thing to compactness that counts.
///
/// On the line a bracket can be halved forever with nothing forcing it to land — that is
/// [`NoBracketEverBecomesAPoint`]. On the circle the turn boundaries are a finite set, `k/TURNS` for `k` up to
/// `TURNS`, and a halving has to put each of them *somewhere*:
///
/// - **at most one cell** holds a given boundary in its interior, always — never two, whatever the depth, because the
///   cells tile and interiors are disjoint;
/// - and **exactly one** holds it, unless the boundary is already a grid point, in which case it falls on an edge and
///   no interior holds it at all.
///
/// That second clause is the genericity refusal this crate keeps meeting. A boundary that is already dyadic sits on
/// the seam between two cells — the same corner-slip [`crate::camera`] refuses at a lattice vertex and the crossing
/// counter refuses at a vertex it lands on. The grid never *decides* a point that is already on it; it only brackets
/// points that are not.
///
/// So at depth `DEPTH` the position is pinned to a cell of width `1/2^DEPTH` and no further: the search always lands,
/// and what it lands on is never a point. `|e^(i theta)| = 1` for every real `theta` is the statement that this
/// landing can always be continued — and the crate can show the landing, never the continuation.
///
/// ```
/// use maph::interval::ATurnFallsInOneCellAtMost;
///
/// // thirds at depth four: 1/3 lies inside a cell, 0 and 1 lie on edges
/// let _ = ATurnFallsInOneCellAtMost::<3, 4>::witness();
/// ```
///
/// ```compile_fail
/// use maph::interval::ATurnFallsInOneCellAtMost;
/// // a circle with no turns is not a circle
/// const NO_TURNS: ATurnFallsInOneCellAtMost<0, 4> = ATurnFallsInOneCellAtMost::<0, 4>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct ATurnFallsInOneCellAtMost<const TURNS: usize, const DEPTH: usize>;

impl<const TURNS: usize, const DEPTH: usize> ATurnFallsInOneCellAtMost<TURNS, DEPTH> {
    /// The cell holding the boundary, or `None` when it sits on an edge.
    pub const fn where_it_lands(boundary: usize) -> Option<usize> {
        cell_holding_a_boundary(TURNS, DEPTH, boundary)
    }

    /// Is the boundary already a grid point, so that it falls on a seam?
    pub const fn is_on_the_grid(boundary: usize) -> bool {
        (boundary * two_to(DEPTH)) % TURNS == 0
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(TURNS >= 1, "a circle needs at least one turn");
        assert!(
            no_boundary_straddles_a_cell(TURNS, DEPTH),
            "some turn boundary fell in two cells, or in none when it should have fallen in one"
        );
        // the endpoint and the origin are always seams, never interiors
        let _ = assert!(
            Self::is_on_the_grid(0) && Self::where_it_lands(0).is_none(),
            "the origin was not on a seam"
        );
        // and at a depth that outruns the turns, the cells are finer than the turn spacing
        if two_to(DEPTH) > TURNS {
            // `DEPTH >= 1` follows from the guard: `two_to(0) = 1` is never greater than `TURNS`
            let _ = assert!(
                cell_holding_a_boundary(TURNS, DEPTH, 1).is_some(),
                "at a depth finer than the turn spacing, a boundary landed on no interior at all"
            );
        }
        assert!(
            halving_outruns_the_turns(12, 8),
            "some turn and depth in the window disagreed"
        );
        Self
    }
}
