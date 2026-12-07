//! Fractions of whole numbers, kept in lowest terms.
//!
//! The tower stops at whole numbers, which is fine until a claim needs to say
//! `Re(s) = 1/2`. A ratio is the smallest thing that can say it: two whole
//! numbers and a rule about when they name the same quantity.
//!
//! # Two levels, again
//!
//! The *type* carries the fraction — `Ratio<1, 2>` — so a claim can name one.
//! The *checking* happens in `const fn` bodies, because `{A * D == C * B}` in a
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

use crate::claims::True;
use maph_macros::maph;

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

/// The two spellings of an exact fraction agree.
///
/// [`reduce`] is the const-generic, unsigned spelling; [`crate::lemniscate::Frac`] is the runtime, signed one. Ten
/// modules use one or the other, and nothing compared them until `carry function` showed the two files sharing no
/// edge at all -- the map's own answer to "where is the connection nobody wrote down".
///
/// Over a window they must reduce to the same pair, and the sign must be the only difference: `Frac` keeps it in the
/// numerator with the denominator positive, which is the `signed` module's rule in a second place.
#[maph(subject = crate::subject::Numbers)]
fn the_two_fraction_spellings_agree() {
    let mut denominator = 1usize;
    while denominator <= 256 {
        let mut numerator = 0usize;
        while numerator <= denominator {
            let (reduced_numerator, reduced_denominator) = reduce(numerator, denominator);
            let frac = crate::lemniscate::Frac::new(numerator as i128, denominator as i128);
            assert!(
                frac.numerator() == reduced_numerator as i128
                    && frac.denominator() == reduced_denominator as i128,
                "the two spellings reduced the same fraction differently"
            );
            let negative = crate::lemniscate::Frac::new(-(numerator as i128), denominator as i128);
            assert!(
                negative.numerator() == -(reduced_numerator as i128)
                    && negative.denominator() == reduced_denominator as i128,
                "the sign did not move to the numerator"
            );
            numerator += 1;
        }
        denominator += 1;
    }
}

/// The same sweep, the upper half: `257 ..= 512`.
///
/// Two statements rather than one, because rustc's const evaluator has a wall-clock limit per *item*: one loop to
/// 256 takes 2.8 s of the build, and a single loop to 384 is refused with "constant evaluation is taking a long time"
/// at 3.5 s. The limit is per evaluation, so the trick is to split the sweep across items -- each stays under the
/// wall and the whole square is checked while the crate builds, 131k pairs in all, at a cost no runtime test would
/// even blink at.
#[maph(subject = crate::subject::Numbers)]
fn the_two_fraction_spellings_agree_above() {
    let mut denominator = 257usize;
    while denominator <= 512 {
        let mut numerator = 0usize;
        while numerator <= denominator {
            let (reduced_numerator, reduced_denominator) = reduce(numerator, denominator);
            let frac = crate::lemniscate::Frac::new(numerator as i128, denominator as i128);
            assert!(
                frac.numerator() == reduced_numerator as i128
                    && frac.denominator() == reduced_denominator as i128,
                "the two spellings reduced the same fraction differently"
            );
            numerator += 1;
        }
        denominator += 1;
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
/// use maph::ratio::{Half, Ratio};
///
/// let half: Half = Ratio::new();
/// assert_eq!(half.numerator(), 1);
/// assert_eq!(half.denominator(), 2);
/// assert!(half.is_reduced());
/// ```
///
/// ```compile_fail
/// use maph::ratio::Ratio;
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

    /// The complement `1 - N/D = (D - N)/D`, for a fraction at most one.
    pub const fn complement(&self) -> (usize, usize) {
        assert!(N <= D, "a complement is only defined up to one");
        (D - N, D)
    }

    /// Is the fraction exactly one half?
    pub const fn is_half(&self) -> bool {
        D != 0 && 2 * N == D
    }

    /// Is this fraction at most `M/E`? Cross-multiplied, exactly.
    pub const fn at_most(&self, m: usize, e: usize) -> bool {
        N * e <= m * D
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
/// use maph::ratio::SameRatio;
///
/// // 1/2 and 2/4 are the same quantity
/// let same = SameRatio::<1, 2, 2, 4>::witness();
/// ```
///
/// ```compile_fail
/// use maph::ratio::SameRatio;
/// // 1/2 is not 1/3, so there is no witness to build
/// const WRONG: SameRatio<1, 2, 1, 3> = SameRatio::<1, 2, 1, 3>::witness();
/// ```

#[maph(subject = crate::subject::Numbers)]
pub struct SameRatio<const AN: usize, const AD: usize, const BN: usize, const BD: usize>;

impl<const AN: usize, const AD: usize, const BN: usize, const BD: usize> SameRatio<AN, AD, BN, BD> {
    /// Hand over the equality, or refuse.
    pub const fn witness() -> Self {
        assert!(
            AN * BD == BN * AD,
            "these two fractions are not the same quantity"
        );
        Self
    }
}

/// The claim that a fraction is one half — the critical line, as a type.
///
/// ```
/// use maph::ratio::{IsHalf, SameRatio};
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
/// use maph::ratio::RootBound;
///
/// // margin 1/2 leaves exponent 1/2: the square root
/// let half = RootBound::<1, 2>::witness();
/// // the same margin written differently is still one half
/// let same = RootBound::<2, 4>::witness();
/// # let _ = (half, same);
/// ```
///
/// ```compile_fail
/// use maph::ratio::RootBound;
/// // margin 1/4 leaves exponent 3/4, which is not a square root
/// const NOT_A_ROOT: RootBound<1, 4> = RootBound::<1, 4>::witness();
/// ```
#[maph(subject = crate::subject::Numbers)]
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

/// The **rate** of an error term: the exponent `N/D` in `x^(N/D)`.
///
/// It is a [`Ratio`] because an exponent is a fraction and nothing else: one half is the square root,
/// one is the main term, and the reflection of a zero sends `r` to `1 - r`. The explicit formula is the
/// bridge that makes the same type serve both sides — if the error is `O(x^R)`, every zero has real part
/// at most `R` — and [`TheRatePinsTheLine`] is the arithmetic that follows.
pub type Rate<const N: usize, const D: usize> = Ratio<N, D>;

/// **Only a half rate pins the line**, and a rate of one half pins it exactly.
///
/// The explicit formula turns a rate bound into a zero bound: if the error is `O(x^(EN/ED))`, every zero
/// `rho` has `Re rho <= EN/ED`. The functional equation reflects `rho` to `1 - rho`, so the same bound
/// applies to the mirror. Writing `r = RN/RD` for the zero's real part, the two premises are
///
/// ```text
///   r <= R          the zero, from the error rate
///   1 - r <= R      the mirror, from the same bound
/// ```
///
/// and their solution set is **empty** for `R < 1/2`, a **point** for `R = 1/2`, and an interval for
/// `R > 1/2`. The point is `r = 1/2`. So the pinning step is not a blank: the rate is the type, the two
/// bounds are the premises, and the conclusion is exact arithmetic. The analytic bridge is the explicit
/// formula, cited; everything after it is `2 RN <= RD <= 2 RN`.
///
/// ```
/// use maph::ratio::TheRatePinsTheLine;
///
/// // an error rate of one half pins a zero at one half
/// let _ = TheRatePinsTheLine::<1, 2, 1, 2>::witness();
/// ```
///
/// ```compile_fail
/// use maph::ratio::TheRatePinsTheLine;
/// // a zero at one third is below a half-rate, but its mirror two thirds is not
/// const OFF: TheRatePinsTheLine<1, 3, 1, 2> = TheRatePinsTheLine::<1, 3, 1, 2>::witness();
/// ```
///
/// ```compile_fail
/// use maph::ratio::TheRatePinsTheLine;
/// // a rate of one third admits no zero at all: the two bounds are disjoint
/// const NONE: TheRatePinsTheLine<1, 3, 1, 3> = TheRatePinsTheLine::<1, 3, 1, 3>::witness();
/// ```
///
/// ```compile_fail
/// use maph::ratio::TheRatePinsTheLine;
/// // a rate of three quarters leaves an interval, so no single rate pins the line
/// const SLACK: TheRatePinsTheLine<1, 2, 3, 4> = TheRatePinsTheLine::<1, 2, 3, 4>::witness();
/// ```
#[maph(subject = crate::subject::Numbers)]
pub struct TheRatePinsTheLine<const RN: usize, const RD: usize, const EN: usize, const ED: usize>;

impl<const RN: usize, const RD: usize, const EN: usize, const ED: usize>
    TheRatePinsTheLine<RN, RD, EN, ED>
{
    /// Hand over the zero and the rate, or refuse.
    pub const fn witness() -> Self {
        assert!(RD != 0 && ED != 0, "a rate needs a denominator");
        // only a square-root rate has a point, not an interval or nothing, as its solution set
        assert!(2 * EN == ED, "only a square-root rate pins the line");
        // the zero, from the explicit formula
        assert!(RN * ED <= EN * RD, "the zero is above the error rate");
        // the mirror, from the functional equation and the same formula
        assert!(
            (RD - RN) * ED <= EN * RD,
            "the reflected zero is above the error rate"
        );
        // the two inequalities are one: RD <= 2RN <= RD
        assert!(RD == 2 * RN, "the two bounds did not meet");
        Self
    }
}

/// At a half rate the two bounds have exactly one solution: the line.
///
/// `r <= 1/2` is `2N <= D`; `1 - r <= 1/2` is `2(D - N) <= D`; together they are `D <= 2N <= D`. The
/// **universal** is a verdict, not a window: `(below && mirror) == (D == 2N)` for every pair the fraction admits,
/// and the damaged sibling drops the mirror bound, which `N = 0` catches. The 64-row window it used to sweep is
/// [`the_half_rate_window`], evaluated while the crate builds.
#[maph(
    subject = crate::subject::Numbers,
    fault("the lower bound alone", the_lower_bound_alone)
)]
pub const fn a_half_rate_leaves_only_the_line(numerator: usize, denominator: usize) -> bool {
    if denominator == 0 || numerator > denominator {
        return false;
    }
    let below = numerator <= denominator / 2;
    let mirror = denominator - numerator <= denominator / 2;
    (below && mirror) == (denominator == 2 * numerator)
}

/// The lower bound alone: every rate at or below a half passes, so the pair is not pinned.
pub const fn the_lower_bound_alone(numerator: usize, denominator: usize) -> bool {
    if denominator == 0 || numerator > denominator {
        return false;
    }
    numerator <= denominator / 2
}

/// The window: the verdict above on every fraction with a denominator up to 64.
///
/// A window is a window — it samples the universal rather than proving it — and it is worth keeping because it runs
/// while the crate builds, so a change to the verdict that breaks a small case fails the build rather than the fuzzer.
#[maph(subject = crate::subject::Numbers)]
fn the_half_rate_window() {
    let mut denominator = 1usize;
    while denominator <= 64 {
        let mut numerator = 0usize;
        while numerator <= denominator {
            assert!(
                a_half_rate_leaves_only_the_line(numerator, denominator),
                "the half-rate bounds met somewhere other than the line"
            );
            numerator += 1;
        }
        denominator += 1;
    }
    // and a pair the fraction does not admit is not a claim about the line
    assert!(
        !a_half_rate_leaves_only_the_line(3, 2),
        "a numerator above the denominator was read as a rate"
    );
}
