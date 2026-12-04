//! A type that *is* a path down the Stern–Brocot tree.
//!
//! Start with `0/1` and `1/0` as the left and right neighbours of everything, take mediants,
//! and you build every positive rational exactly once. A path is a word in `L` and `R`, so
//! a path is a *type*:
//!
//! ```text
//!   L<R<L<End>>>      go left, right, left, from the root
//! ```
//!
//! The fold is the trait recursion: each step replaces one neighbour with the mediant of the
//! pair, and hands the narrowed bracket to the rest of the path. Nothing here is a value —
//! the path is the type, and the fraction falls out of it.
//!
//! ```
//! use proofcarry::stern::{path, End, L, R};
//!
//! assert_eq!(path::<End>(), (1, 1));                 // the root's mediant
//! assert_eq!(path::<L<End>>(), (1, 2));              // one left
//! assert_eq!(path::<R<End>>(), (2, 1));              // one right
//! assert_eq!(path::<L<L<End>>>(), (1, 3));
//! assert_eq!(path::<R<R<End>>>(), (3, 1));
//! ```
//!
//! # Why it is worth having
//!
//! Every fraction this produces is **already in lowest terms**, and the reason is a
//! determinant: the two neighbours `a/b` and `c/d` stay unimodular (`bc - ad = 1`) after
//! every step, so their mediant `(a+c)/(b+d)` cannot have a common factor either.
//! [`Unimodular`] checks that at every level, and [`Reduced`] states it about the answer.

/// The end of a path: no more steps.
pub struct End;

/// A step to the left: the new fraction lies between the left neighbour and the mediant.
pub struct L<P>(core::marker::PhantomData<P>);

/// A step to the right: between the mediant and the right neighbour.
pub struct R<P>(core::marker::PhantomData<P>);

/// The fold: a path walks a bracket down the tree.
///
/// The bracket is `(a, b, c, d)` for the neighbours `a/b` and `c/d`. Each step replaces one
/// of them with the mediant and recurses, so the bracket shrinks toward the target with every
/// symbol in the path.
pub trait Walk {
    /// Walk from this bracket to the tighter one the path describes.
    fn walk(a: usize, b: usize, c: usize, d: usize) -> (usize, usize, usize, usize);
}

impl Walk for End {
    fn walk(a: usize, b: usize, c: usize, d: usize) -> (usize, usize, usize, usize) {
        (a, b, c, d)
    }
}

impl<P: Walk> Walk for L<P> {
    fn walk(a: usize, b: usize, c: usize, d: usize) -> (usize, usize, usize, usize) {
        // the mediant becomes the new right neighbour; the left one stays
        P::walk(a, b, a + c, b + d)
    }
}

impl<P: Walk> Walk for R<P> {
    fn walk(a: usize, b: usize, c: usize, d: usize) -> (usize, usize, usize, usize) {
        // the mediant becomes the new left neighbour; the right one stays
        P::walk(a + c, b + d, c, d)
    }
}

/// The fraction a path names: the mediant of the bracket it ends on.
///
/// ```
/// use proofcarry::stern::{path, End, L, R};
///
/// // the golden ratio's convergents, by alternating left and right: 1, 1/2, 2/3, 3/5, 5/8
/// assert_eq!(path::<End>(), (1, 1));
/// assert_eq!(path::<L<End>>(), (1, 2));
/// assert_eq!(path::<L<R<End>>>(), (2, 3));
/// assert_eq!(path::<L<R<L<End>>>>(), (3, 5));
/// assert_eq!(path::<L<R<L<R<End>>>>>(), (5, 8));
/// ```
pub fn path<P: Walk>() -> (usize, usize) {
    let (a, b, c, d) = P::walk(0, 1, 1, 0);
    // 1/0 is the right neighbour at the start, which is infinite, not a fraction
    assert!(b != 0 || a != 0, "an empty bracket names nothing");
    (a + c, b + d)
}

/// The claim that you hand over the fraction a path names.
///
/// The house pattern: state the answer, and the compiler checks the walk agrees. A wrong
/// numerator or denominator is refused — which is what makes this a gate rather than a
/// lookup table.
///
/// ```
/// use proofcarry::stern::{Mediant, End, L, R};
///
/// // five eighths is left, right, left, right from the root
/// let _ = Mediant::<L<R<L<R<End>>>>, 5, 8>::witness();
/// // one half is one left
/// let _ = Mediant::<L<End>, 1, 2>::witness();
/// ```
///
/// The refusal is at runtime, not at compile time: a trait method cannot be `const`, so the
/// fold runs when you ask for it. `tests/stern.rs` catches the panic.
///
/// ```should_panic
/// use proofcarry::stern::{Mediant, End, L};
///
/// // one left is a half, not a third
/// let _ = Mediant::<L<End>, 1, 3>::witness();
/// ```
pub struct Mediant<P, const NUMERATOR: usize, const DENOMINATOR: usize>(
    core::marker::PhantomData<P>,
);

impl<P: Walk, const NUMERATOR: usize, const DENOMINATOR: usize> Mediant<P, NUMERATOR, DENOMINATOR> {
    /// Hand over the path and the fraction, or refuse.
    pub fn witness() -> Self {
        let (a, b, c, d) = P::walk(0, 1, 1, 0);
        let (numerator, denominator) = (a + c, b + d);
        assert!(
            NUMERATOR == numerator && DENOMINATOR == denominator,
            "the path does not name that fraction"
        );
        Self(core::marker::PhantomData)
    }

    /// The fraction, as a pair.
    pub fn fraction() -> (usize, usize) {
        let (a, b, c, d) = P::walk(0, 1, 1, 0);
        (a + c, b + d)
    }
}

impl<P, const NUMERATOR: usize, const DENOMINATOR: usize> Copy
    for Mediant<P, NUMERATOR, DENOMINATOR>
{
}
impl<P, const NUMERATOR: usize, const DENOMINATOR: usize> Clone
    for Mediant<P, NUMERATOR, DENOMINATOR>
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<P, const NUMERATOR: usize, const DENOMINATOR: usize> crate::claims::sealed::Sealed
    for Mediant<P, NUMERATOR, DENOMINATOR>
{
}
impl<P: Walk, const NUMERATOR: usize, const DENOMINATOR: usize> crate::claims::Claim
    for Mediant<P, NUMERATOR, DENOMINATOR>
{
}

/// The claim that a path's bracket stays **unimodular**: `bc - ad = 1` at every level.
///
/// That determinant is why every mediant is in lowest terms. After a left step the bracket
/// becomes `(a, b, a+c, b+d)`, so the new determinant is `b(a+c) - a(b+d) = bc - ad` — the
/// same number. After a right step it is `(a+c)d - (b+d)c = ad - bc`, which is `-1`,
/// so the sign alternates and the *magnitude* is always one. A common factor of numerator and
/// denominator would divide the determinant, so there can be none.
///
/// ```
/// use proofcarry::stern::{Unimodular, End, L, R};
///
/// let _ = Unimodular::<End>::witness();
/// let _ = Unimodular::<L<R<L<R<L<End>>>>>>::witness();
/// assert_eq!(Unimodular::<R<R<End>>>::determinant(), 1);
/// ```
pub struct Unimodular<P>(core::marker::PhantomData<P>);

impl<P: Walk> Unimodular<P> {
    /// Hand over the path, or refuse.
    pub fn witness() -> Self {
        Self::check();
        Self(core::marker::PhantomData)
    }

    fn check() {
        let (a, b, c, d) = P::walk(0, 1, 1, 0);
        let determinant = b as i64 * c as i64 - a as i64 * d as i64;
        assert!(
            determinant == 1 || determinant == -1,
            "the bracket stopped being unimodular"
        );
    }

    /// The determinant of the bracket the path ends on.
    pub fn determinant() -> i64 {
        let (a, b, c, d) = P::walk(0, 1, 1, 0);
        b as i64 * c as i64 - a as i64 * d as i64
    }
}

impl<P> Copy for Unimodular<P> {}
impl<P> Clone for Unimodular<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> crate::claims::sealed::Sealed for Unimodular<P> {}
impl<P: Walk> crate::claims::Claim for Unimodular<P> {}

/// The claim that a path names a fraction in lowest terms.
///
/// A consequence of [`Unimodular`], stated about the answer rather than the bracket, and
/// checked by the same walk.
///
/// ```
/// use proofcarry::stern::{Reduced, End, L, R};
///
/// let _ = Reduced::<L<R<L<R<End>>>>>::witness();
/// assert_eq!(Reduced::<L<R<L<R<End>>>>>::gcd_of_answer(), 1);
/// ```
pub struct Reduced<P>(core::marker::PhantomData<P>);

impl<P: Walk> Reduced<P> {
    /// Hand over the path, or refuse.
    pub fn witness() -> Self {
        assert_eq_gcd(Self::gcd_of_answer());
        Self(core::marker::PhantomData)
    }

    /// The greatest common divisor of the numerator and denominator the path names.
    pub fn gcd_of_answer() -> usize {
        let (a, b, c, d) = P::walk(0, 1, 1, 0);
        crate::ratio::gcd(a + c, b + d)
    }
}

fn assert_eq_gcd(gcd: usize) {
    assert!(gcd == 1, "the fraction was not in lowest terms");
}

impl<P> Copy for Reduced<P> {}
impl<P> Clone for Reduced<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> crate::claims::sealed::Sealed for Reduced<P> {}
impl<P: Walk> crate::claims::Claim for Reduced<P> {}
