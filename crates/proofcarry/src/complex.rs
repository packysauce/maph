//! Points of the plane, as pairs of fractions.
//!
//! `Re(s) = 1/2` needed fractions; a *point* needs two of them. That is what a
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
//! The first zero sits at `t = 14.134725…`, which is not a fraction of whole
//! numbers. A type can hold `1/2 + 3/4 i`; it cannot hold the zero. That is the
//! boundary in one line: representation reaches the strip, analysis reaches the
//! zeros.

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
/// // the real part is 1/3, not 1/2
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
/// It is `SameRatio` on the real part, given a name that reads like the
/// mathematics: `Re(s) = 1/2`. The imaginary part is unconstrained, because on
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
        // same height (they share `IN/ID` by construction), and the real parts
        // sum to one
        assert!(AD == BD, "the two points must share a scale");
        assert!(AN + BN == AD, "the real parts must sum to one");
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
