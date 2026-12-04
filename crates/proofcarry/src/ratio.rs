//! Fractions of whole numbers, kept in lowest terms.
//!
//! The tower stops at whole numbers, which is fine until a claim needs to say
//! `Re(s) = 1/2`. A ratio is the smallest thing that can say it: two whole
//! numbers and a rule about when they name the same quantity.
//!
//! # Two levels, again
//!
//! The *type* carries the fraction — `Ratio<1, 2>` — so a claim can name one.
//! The *checking* happens in `const fn` bodies, because `{ A * D == C * B }` in a
//! type position is a generic const operation and is refused. The gate pattern
//! from `examples/bertrand_bounded` applies unchanged: the maker calls a `const
//! fn` that panics, and a false instance is `E0080` with a message a reader can
//! act on.
//!
//! # What this does not do
//!
//! Nothing here is analytic. There is no `pi`, no `Gamma`, no limit — a ratio is
//! exact arithmetic over whole numbers, and the transcendental side of zeta stays
//! where it belongs: in the citation.

use core::cmp::Ordering;

use crate::claims::{Claim, True, sealed};

/// Greatest common divisor of two values, by Euclid's remainder loop.
pub const fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let next = a % b;
        a = b;
        b = next;
    }
    a
}

/// A fraction in lowest terms, or a refusal.
///
/// A zero denominator is not a fraction anybody means, so it panics rather than
/// producing a value that would quietly be wrong in every comparison.
pub const fn reduce(numerator: usize, denominator: usize) -> (usize, usize) {
    assert!(denominator != 0, "a ratio needs a non-zero denominator");
    let divisor = gcd(numerator, denominator);
    if divisor == 0 {
        (0, 1)
    } else {
        (numerator / divisor, denominator / divisor)
    }
}

/// Compare two fractions by cross-multiplication, so no division is needed.
pub const fn ordering(a: (usize, usize), b: (usize, usize)) -> Ordering {
    let left = a.0 * b.1;
    let right = b.0 * a.1;
    if left < right {
        Ordering::Less
    } else if left > right {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

/// A fraction of two whole numbers.
///
/// ```
/// use proofcarry::ratio::{Half, Ratio};
///
/// let half: Half = Ratio::new();
/// assert_eq!(half.numerator(), 1);
/// assert_eq!(half.denominator(), 2);
/// assert!(half.is_reduced());
/// ```
///
/// ```compile_fail
/// use proofcarry::ratio::Ratio;
/// // not in lowest terms, so the gate refuses during evaluation
/// const WRONG: Ratio<2, 4> = Ratio::new();
/// ```
pub struct Ratio<const N: usize, const D: usize>;

impl<const N: usize, const D: usize> Ratio<N, D> {
    /// The fraction, provided it is in lowest terms.
    pub const fn new() -> Self {
        let (n, d) = reduce(N, D);
        assert!(n == N && d == D, "this ratio is not in lowest terms");
        Self
    }

    /// The top of the fraction.
    pub const fn numerator(&self) -> usize {
        N
    }

    /// The bottom.
    pub const fn denominator(&self) -> usize {
        D
    }

    /// Is it already in lowest terms?
    pub const fn is_reduced(&self) -> bool {
        gcd(N, D) == 1
    }

    /// How this fraction orders against another.
    pub const fn compare<const M: usize, const E: usize>(&self) -> Ordering {
        ordering((N, D), (M, E))
    }
}

impl<const N: usize, const D: usize> Copy for Ratio<N, D> {}
impl<const N: usize, const D: usize> Clone for Ratio<N, D> {
    fn clone(&self) -> Self {
        *self
    }
}

/// One half, as a type. `Re(s) = 1/2` can now be said.
pub type Half = Ratio<1, 2>;

/// The claim that two fractions name the same quantity.
///
/// The maker cross-multiplies and refuses at compile time when they differ, so
/// the evidence lives where every other gate in this crate lives: in a `const fn`
/// body rather than in a type expression.
///
/// ```
/// use proofcarry::ratio::SameRatio;
///
/// // 1/2 and 2/4 are the same quantity
/// let same = SameRatio::<1, 2, 2, 4>::witness();
/// ```
///
/// ```compile_fail
/// use proofcarry::ratio::SameRatio;
/// // 1/2 is not 1/3, so there is no witness to build
/// const WRONG: SameRatio<1, 2, 1, 3> = SameRatio::<1, 2, 1, 3>::witness();
/// ```
pub struct SameRatio<const AN: usize, const AD: usize, const BN: usize, const BD: usize>;

impl<const AN: usize, const AD: usize, const BN: usize, const BD: usize>
    SameRatio<AN, AD, BN, BD>
{
    /// Hand over the equality, or refuse.
    pub const fn witness() -> Self {
        assert!(
            AN * BD == BN * AD,
            "these two fractions are not the same quantity"
        );
        Self
    }
}

impl<const AN: usize, const AD: usize, const BN: usize, const BD: usize> sealed::Sealed
    for SameRatio<AN, AD, BN, BD>
{
}
impl<const AN: usize, const AD: usize, const BN: usize, const BD: usize> Claim
    for SameRatio<AN, AD, BN, BD>
{
}

impl<const AN: usize, const AD: usize, const BN: usize, const BD: usize> Copy
    for SameRatio<AN, AD, BN, BD>
{
}
impl<const AN: usize, const AD: usize, const BN: usize, const BD: usize> Clone
    for SameRatio<AN, AD, BN, BD>
{
    fn clone(&self) -> Self {
        *self
    }
}

/// The claim that a fraction is one half — the critical line, as a type.
///
/// ```
/// use proofcarry::ratio::{IsHalf, SameRatio};
///
/// let on_the_line = IsHalf::<2, 4>::witness();
/// let also = SameRatio::<1, 2, 2, 4>::witness();
/// # let _ = (on_the_line, also);
/// ```
pub type IsHalf<const N: usize, const D: usize> = SameRatio<N, D, 1, 2>;

/// A claim that is true whenever it can be built: the trivial witness, for
/// places that need a claim but have nothing to check.
pub const fn trivially() -> True {
    True
}

/// The claim that a margin leaves a square-root exponent.
///
/// If every zero keeps margin `m` from the pole, its term in the explicit
/// formula decays like `x^(1 - m)`. The exponent is therefore `1 - m`, and the
/// error bound's *shape* is decided by the margin alone — no values, no logs.
///
/// A margin of one half is the square-root case, which is the shape the
/// generalized Riemann hypothesis predicts. Squaring both sides removes the root
/// and leaves only multiplication, which is how the tower compares against it.
///
/// ```
/// use proofcarry::ratio::RootBound;
///
/// // margin 1/2 leaves exponent 1/2: the square root
/// let half = RootBound::<1, 2>::witness();
/// // the same margin written differently is still one half
/// let same = RootBound::<2, 4>::witness();
/// # let _ = (half, same);
/// ```
///
/// ```compile_fail
/// use proofcarry::ratio::RootBound;
/// // margin 1/4 leaves exponent 3/4, which is not a square root
/// const NOT_A_ROOT: RootBound<1, 4> = RootBound::<1, 4>::witness();
/// ```
pub struct RootBound<const MN: usize, const MD: usize>;

impl<const MN: usize, const MD: usize> RootBound<MN, MD> {
    /// Hand over the margin, or refuse.
    pub const fn witness() -> Self {
        assert!(MD != 0, "a margin needs a denominator");
        assert!(MN <= MD, "a margin cannot exceed one");
        // exponent = (MD - MN)/MD, and it is one half exactly when 2*(MD-MN) = MD
        assert!(
            (MD - MN) * 2 == MD,
            "only a margin of one half leaves a square-root exponent"
        );
        Self
    }

    /// The exponent the margin leaves, as a fraction.
    pub const fn exponent(&self) -> (usize, usize) {
        (MD - MN, MD)
    }
}

impl<const MN: usize, const MD: usize> Copy for RootBound<MN, MD> {}
impl<const MN: usize, const MD: usize> Clone for RootBound<MN, MD> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const MN: usize, const MD: usize> sealed::Sealed for RootBound<MN, MD> {}
impl<const MN: usize, const MD: usize> Claim for RootBound<MN, MD> {}
