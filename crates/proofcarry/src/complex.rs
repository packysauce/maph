//! Points of the plane, as pairs of fractions.
//!
//! `x = 1/2` needed fractions; a *point* needs two of them. That is what a
//! complex number is when you refuse to say the word: `x + i y`, with `x` and
//! `y` exact.
//!
//! # What this is, and is not
//!
//! This is the **object**: the plane, its points, the critical line, and the
//! modulus. It is not the **functions**: there is no `exp`, no `Gamma`, no `pi`
//! and no limit here, because those are analytic and this is arithmetic. Zeta
//! itself stays a citation.
//!
//! # Ordinates are not rational
//!
//! The first zero sits at `y = 14.134725...`, which is not a fraction of whole
//! numbers. A type can hold `1/2 + 3/4 i`; it cannot hold the zero. That is the
//! boundary in one line: representation reaches the strip, analysis reaches the
//! zeros.

use crate::claims::Claim;
use crate::ratio::{Ratio, SameRatio};

/// A point of the plane: a real part and an imaginary part, both exact.
///
/// ```
/// use proofcarry::complex::{Complex, OnCriticalLine};
///
/// // 1/2 + 3/4 i lives on the critical line
/// let on_the_line: Complex<1, 2, 3, 4> = Complex::new();
/// assert_eq!(on_the_line.re().denominator(), 2);
/// let witness = OnCriticalLine::<1, 2, 3, 4>::witness();
/// # let _ = witness;
/// ```
///
/// A point off the line has no such witness:
///
/// ```compile_fail
/// use proofcarry::complex::OnCriticalLine;
/// // x is 1/3, not 1/2
/// const WRONG: OnCriticalLine<1, 3, 3, 4> = OnCriticalLine::<1, 3, 3, 4>::witness();
/// ```
pub struct Complex<const RN: usize, const RD: usize, const IN: usize, const ID: usize>;

impl<const RN: usize, const RD: usize, const IN: usize, const ID: usize>
    Complex<RN, RD, IN, ID>
{
    /// The point, provided both parts are in lowest terms.
    pub const fn new() -> Self {
        // building the parts is what checks them
        let _ = Ratio::<RN, RD>::new();
        let _ = Ratio::<IN, ID>::new();
        Self
    }

    /// The real part.
    pub const fn re(&self) -> Ratio<RN, RD> {
        Ratio::<RN, RD>::new()
    }

    /// The imaginary part.
    pub const fn im(&self) -> Ratio<IN, ID> {
        Ratio::<IN, ID>::new()
    }
}

impl<const RN: usize, const RD: usize, const IN: usize, const ID: usize> Copy
    for Complex<RN, RD, IN, ID>
{
}
impl<const RN: usize, const RD: usize, const IN: usize, const ID: usize> Clone
    for Complex<RN, RD, IN, ID>
{
    fn clone(&self) -> Self {
        *self
    }
}

/// The claim that a point sits on the critical line.
///
/// It is `SameRatio` on x, given a name that reads like the
/// mathematics: `x = 1/2`. The imaginary part is unconstrained, because on
/// the line it may be anything — which is exactly why the hypothesis says the
/// zeros are *there* rather than giving them a value.
pub type OnCriticalLine<const RN: usize, const RD: usize, const IN: usize, const ID: usize> =
    SameRatio<RN, RD, 1, 2>;

/// The reflection `s -> 1 - s`, as a claim about a pair of points.
///
/// The functional equation reflects through the line, so a point and its image
/// share an imaginary part and swap `x` for `1 - x`. Written as `x' = (D - N)/D`
/// so it stays exact: no subtraction of fractions, just a numerator change.
///
/// ```
/// use proofcarry::complex::Reflected;
///
/// // 1/3 + 3/4 i reflects to 2/3 + 3/4 i
/// let mirror = Reflected::<1, 3, 2, 3, 3, 4>::witness();
/// # let _ = mirror;
/// ```
pub struct Reflected<
    const AN: usize,
    const AD: usize,
    const BN: usize,
    const BD: usize,
    const IN: usize,
    const ID: usize,
>;

impl<
        const AN: usize,
        const AD: usize,
        const BN: usize,
        const BD: usize,
        const IN: usize,
        const ID: usize,
    > Reflected<AN, AD, BN, BD, IN, ID>
{
    /// Hand over the reflection, or refuse.
    pub const fn witness() -> Self {
        // same height (they share `IN/ID` by construction), and xs
        // sum to one
        assert!(AD == BD, "the two points must share a scale");
        assert!(AN + BN == AD, "xs must sum to one");
        Self
    }
}

impl<
        const AN: usize,
        const AD: usize,
        const BN: usize,
        const BD: usize,
        const IN: usize,
        const ID: usize,
    > Copy for Reflected<AN, AD, BN, BD, IN, ID>
{
}
impl<
        const AN: usize,
        const AD: usize,
        const BN: usize,
        const BD: usize,
        const IN: usize,
        const ID: usize,
    > Clone for Reflected<AN, AD, BN, BD, IN, ID>
{
    fn clone(&self) -> Self {
        *self
    }
}

/// The claim that a point keeps a fixed distance from the pole at one.
///
/// `1 - x >= margin`, cross-multiplied so no division happens. A constant margin is
/// the simplest zero-free strip, and the shape every stronger region refines.
///
/// ```
/// use proofcarry::complex::AtLeastFromOne;
///
/// // 1/3 + 3/4 i is 2/3 away from one, so a margin of 1/2 is safe
/// let clear = AtLeastFromOne::<1, 2, 1, 3>::witness();
/// # let _ = clear;
/// ```
///
/// ```compile_fail
/// use proofcarry::complex::AtLeastFromOne;
/// // 9/10 leaves only 1/10, which is not half
/// const TOO_CLOSE: AtLeastFromOne<1, 2, 9, 10> = AtLeastFromOne::<1, 2, 9, 10>::witness();
/// ```
pub struct AtLeastFromOne<const DN: usize, const DD: usize, const RN: usize, const RD: usize>;

impl<const MN: usize, const MD: usize, const XN: usize, const XD: usize>
    AtLeastFromOne<MN, MD, XN, XD>
{
    /// Hand over the margin, or refuse.
    pub const fn witness() -> Self {
        assert!(XD >= XN, "x must not exceed one");
        // (1 - RN/RD) >= DN/DD  <=>  (XD - XN) * MD >= MN * XD
        assert!(
            (XD - XN) * MD >= MN * XD,
            "this point is closer to one than the margin"
        );
        Self
    }
}

impl<const MN: usize, const MD: usize, const XN: usize, const XD: usize> Copy
    for AtLeastFromOne<MN, MD, XN, XD>
{
}
impl<const MN: usize, const MD: usize, const XN: usize, const XD: usize> Clone
    for AtLeastFromOne<MN, MD, XN, XD>
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<const MN: usize, const MD: usize, const XN: usize, const XD: usize>
    crate::claims::sealed::Sealed for AtLeastFromOne<MN, MD, XN, XD>
{
}
impl<const MN: usize, const MD: usize, const XN: usize, const XD: usize> Claim
    for AtLeastFromOne<MN, MD, XN, XD>
{
}

/// The claim that a point lies outside a horn that narrows as it rises.
///
/// de la Vallee Poussin's zero-free region has the shape `x >= 1 - c / log y`.
/// The logarithm is out of reach here, so this is the **linear** horn beside it —
/// the same wedge in different clothes:
///
/// ```text
/// (1 - x) * y >= 1 / K
/// ```
///
/// Widening with height, so it says less and less as `y` grows. That is why it
/// proves a weaker statement than GRH: it is a region, not a line.
///
/// ```
/// use proofcarry::complex::OutsideHorn;
///
/// // 1/3 + 3/4 i: (2/3)(3/4) = 1/2, which clears K = 2
/// let clear = OutsideHorn::<2, 1, 3, 3, 4>::witness();
/// # let _ = clear;
/// ```
///
/// ```compile_fail
/// use proofcarry::complex::OutsideHorn;
/// // 9/10 + 3/4 i: (1/10)(3/4) = 3/40, which is nothing like 1/2
/// const INSIDE: OutsideHorn<2, 9, 10, 3, 4> = OutsideHorn::<2, 9, 10, 3, 4>::witness();
/// ```
pub struct OutsideHorn<
    const K: usize,
    const XN: usize,
    const XD: usize,
    const YN: usize,
    const YD: usize,
>;

impl<const K: usize, const XN: usize, const XD: usize, const YN: usize, const YD: usize>
    OutsideHorn<K, XN, XD, YN, YD>
{
    /// Hand over the horn, or refuse.
    pub const fn witness() -> Self {
        assert!(XD >= XN, "x must not exceed one");
        // ((XD - XN)/XD) * (YN/YD) >= 1/K  <=>  (XD - XN) * YN * K >= XD * YD
        assert!(
            (XD - XN) * YN * K >= XD * YD,
            "this point is inside the horn"
        );
        Self
    }
}

impl<const K: usize, const XN: usize, const XD: usize, const YN: usize, const YD: usize> Copy
    for OutsideHorn<K, XN, XD, YN, YD>
{
}
impl<const K: usize, const XN: usize, const XD: usize, const YN: usize, const YD: usize> Clone
    for OutsideHorn<K, XN, XD, YN, YD>
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<const K: usize, const XN: usize, const XD: usize, const YN: usize, const YD: usize>
    crate::claims::sealed::Sealed for OutsideHorn<K, XN, XD, YN, YD>
{
}
impl<const K: usize, const XN: usize, const XD: usize, const YN: usize, const YD: usize> Claim
    for OutsideHorn<K, XN, XD, YN, YD>
{
}
