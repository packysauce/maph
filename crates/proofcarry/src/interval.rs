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
