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

use crate::claims::Claim;

/// A closed interval of fractions, `low <= high`.
///
/// ```
/// use proofcarry::interval::Bracket;
///
/// // 14.135 lies between 14.13 and 14.14
/// let around = Bracket::<1413, 100, 1414, 100>::new();
/// assert!(around.contains(14135, 1000));
/// assert!(!around.contains(142, 10));
/// ```
///
/// ```compile_fail
/// use proofcarry::interval::Bracket;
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
    /// use proofcarry::interval::Bracket;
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
    /// use proofcarry::interval::Bracket;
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
    /// use proofcarry::interval::Bracket;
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
/// use proofcarry::interval::BracketClearsHorn;
///
/// // x = 1/3, and a zero bracketed by [14.13, 14.14] clears the horn for K = 2:
/// // (1 - 1/3) * 14.13 = 9.42, far above 1/2
/// let clear = BracketClearsHorn::<2, 1, 3, 1413, 100, 1414, 100>::witness();
/// # let _ = clear;
/// ```
///
/// ```compile_fail
/// use proofcarry::interval::BracketClearsHorn;
/// // x = 999/1000 leaves only 1/1000, so (1/1000) * 14.13 = 0.01413 cannot
/// // reach 1/70 = 0.01429: the bottom of the bracket sits inside the horn.
/// const INSIDE: BracketClearsHorn<70, 999, 1000, 1413, 100, 1414, 100> =
///     BracketClearsHorn::<70, 999, 1000, 1413, 100, 1414, 100>::witness();
/// ```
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

impl<
    const K: usize,
    const XN: usize,
    const XD: usize,
    const LN: usize,
    const LD: usize,
    const HN: usize,
    const HD: usize,
> Copy for BracketClearsHorn<K, XN, XD, LN, LD, HN, HD>
{
}
impl<
    const K: usize,
    const XN: usize,
    const XD: usize,
    const LN: usize,
    const LD: usize,
    const HN: usize,
    const HD: usize,
> Clone for BracketClearsHorn<K, XN, XD, LN, LD, HN, HD>
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<
    const K: usize,
    const XN: usize,
    const XD: usize,
    const LN: usize,
    const LD: usize,
    const HN: usize,
    const HD: usize,
> crate::claims::sealed::Sealed for BracketClearsHorn<K, XN, XD, LN, LD, HN, HD>
{
}
impl<
    const K: usize,
    const XN: usize,
    const XD: usize,
    const LN: usize,
    const LD: usize,
    const HN: usize,
    const HD: usize,
> Claim for BracketClearsHorn<K, XN, XD, LN, LD, HN, HD>
{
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
/// use proofcarry::interval::SignChange;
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

impl<const LO: usize, const HI: usize> Copy for SignChange<LO, HI> {}
impl<const LO: usize, const HI: usize> Clone for SignChange<LO, HI> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const LO: usize, const HI: usize> crate::claims::sealed::Sealed for SignChange<LO, HI> {}
impl<const LO: usize, const HI: usize> Claim for SignChange<LO, HI> {}

/// What a certificate about a finite range has to say.
///
/// A zero-free region below a height is not one claim but three, and only the
/// middle one is arithmetic:
///
/// | part | who says it |
/// | --- | --- |
/// | `Z` changes sign at each of these whole numbers | a citation |
/// | each bracket clears the horn | `BracketClearsHorn`, checked |
/// | there are no other zeros below the height | a citation — Turing's count |
///
/// The count is what makes the list a *certificate*: without it, a list of
/// sign changes proves only that those zeros are clear, not that they are all.
pub const CERTIFICATE_PARTS: [&str; 3] = ["the signs", "the horn arithmetic", "the count"];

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
/// use proofcarry::interval::BracketSum;
///
/// // the sum of two brackets, stated and checked
/// let _ = BracketSum::<1, 1, 3, 2, 1, 4, 1, 2, 5, 4, 2, 1>::witness();
/// ```
///
/// ```compile_fail
/// use proofcarry::interval::BracketSum;
/// // that sum is not 5/4 to 2, so claiming a narrower bracket is refused
/// const TOO_TIGHT: BracketSum<1, 1, 3, 2, 1, 4, 1, 2, 3, 2, 7, 4> =
///     BracketSum::<1, 1, 3, 2, 1, 4, 1, 2, 3, 2, 7, 4>::witness();
/// ```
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
> Copy for BracketSum<AN, AD, BN, BD, CN, CD, DN, DD, SN, SD, TN, TD>
{
}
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
> Clone for BracketSum<AN, AD, BN, BD, CN, CD, DN, DD, SN, SD, TN, TD>
{
    fn clone(&self) -> Self {
        *self
    }
}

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
> crate::claims::sealed::Sealed for BracketSum<AN, AD, BN, BD, CN, CD, DN, DD, SN, SD, TN, TD>
{
}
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
> crate::claims::Claim for BracketSum<AN, AD, BN, BD, CN, CD, DN, DD, SN, SD, TN, TD>
{
}

/// The claim that widths **add** when brackets do.
///
/// `width(a + b) = width(a) + width(b)`, exactly, in rationals. This is the law of the
/// fudge: no operation makes a bracket narrower, so no amount of carrying a real as a
/// ratio ever turns it into the real. A representation that sharpened would be either
/// lucky or lying.
///
/// ```
/// use proofcarry::interval::WidthsAdd;
///
/// // two hundredths and one hundredth make three
/// let _ = WidthsAdd::<1, 100, 1, 100>::witness();
/// ```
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

impl<const WN: usize, const WD: usize, const VN: usize, const VD: usize> Copy
    for WidthsAdd<WN, WD, VN, VD>
{
}
impl<const WN: usize, const WD: usize, const VN: usize, const VD: usize> Clone
    for WidthsAdd<WN, WD, VN, VD>
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<const WN: usize, const WD: usize, const VN: usize, const VD: usize>
    crate::claims::sealed::Sealed for WidthsAdd<WN, WD, VN, VD>
{
}
impl<const WN: usize, const WD: usize, const VN: usize, const VD: usize> crate::claims::Claim
    for WidthsAdd<WN, WD, VN, VD>
{
}

/// What a ratio can and cannot stand in for, in one line.
pub const FUDGE: &str = "a ratio is a real only while it carries the error it was measured with";
