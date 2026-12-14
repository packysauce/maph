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
/// [`reduce`] is the const-generic, unsigned spelling; [`crate::frac::Frac`] is the runtime, signed one. Ten
/// modules use one or the other, and nothing compared them until `maph function` showed the two files sharing no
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
            let frac = crate::frac::Frac::new(numerator as i128, denominator as i128);
            assert!(
                frac.numerator() == reduced_numerator as i128
                    && frac.denominator() == reduced_denominator as i128,
                "the two spellings reduced the same fraction differently"
            );
            let negative = crate::frac::Frac::new(-(numerator as i128), denominator as i128);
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
            let frac = crate::frac::Frac::new(numerator as i128, denominator as i128);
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

/// The complement `1 - n/d = (d - n)/d`, for a fraction at most one.
///
/// One formula with two callers: [`Ratio::complement`] here, and
/// [`crate::symbol::RootOfUnity::conjugate`], which reduces its index modulo `N` first. The
/// assertion is the whole reason this is a function rather than two copies -- the copy of it in
/// `symbol` did not reduce, so an index past a whole turn underflowed.
pub const fn complement(n: usize, d: usize) -> (usize, usize) {
    assert!(n <= d, "a complement is only defined up to one");
    (d - n, d)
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
        complement(N, D)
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

/// **A margin leaves an exponent, and only a half margin leaves a square root — for every margin the predicate is
/// handed.**
///
/// If every zero keeps margin `m = MN/MD`, its term decays like `x^(1 - m)`, so the exponent and the margin are the
/// two parts of one whole. The predicate computes `1 - m` from the margin, checks that the two parts fill one, and
/// checks that the exponent is a half **exactly when** the margin is: `2(MD - MN) = MD` is the same statement as
/// `2 MN = MD`. The fuzz registry walks every margin its two words name, and the type-level witness runs its own
/// `MN/MD` through the same predicate.
///
/// ```
/// use maph::ratio::{a_half_margin_leaves_a_square_root, RootBound};
///
/// let _ = RootBound::<1, 2>::witness();
/// assert!(a_half_margin_leaves_a_square_root(1, 2));
/// // the same margin written unreduced is still one half
/// assert!(a_half_margin_leaves_a_square_root(2, 4));
/// // a quarter leaves three quarters, which is not a square root
/// assert!(!a_half_margin_leaves_a_square_root(1, 4));
/// ```
#[maph(
    subject = crate::subject::Numbers,
    fault("a reduced margin only", a_reduced_margin_only)
)]
pub const fn a_half_margin_leaves_a_square_root(mn: usize, md: usize) -> bool {
    if md == 0 || mn > md {
        return false;
    }
    // the exponent `1 - m`, as a fraction over the margin's own denominator
    let (exponent_numerator, exponent_denominator) = (md - mn, md);
    // the margin and the exponent are the two parts of one
    let fills_one = exponent_numerator + mn == md;
    // a square root is the exponent one half: squaring it gives one half, `2 e_n = e_d`
    let exponent_is_half = 2 * exponent_numerator == exponent_denominator;
    // which is the same statement as `m = 1/2`, cross-multiplied
    let margin_is_half = 2 * mn == md;
    fills_one && exponent_is_half && margin_is_half
}

/// The damaged sibling: insist the margin be written in lowest terms, which refuses `2/4` -- the statement is about
/// the margin, not about how it is spelled.
pub const fn a_reduced_margin_only(mn: usize, md: usize) -> bool {
    a_half_margin_leaves_a_square_root(mn, md) && gcd(mn, md) == 1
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
/// The arithmetic lives in [`a_half_margin_leaves_a_square_root`]; this type is the same statement at one margin.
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
        assert!(
            a_half_margin_leaves_a_square_root(MN, MD),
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

/// The numerator and denominator of a [`Rate`], as associated constants.
///
/// The alias is a type; this trait is how a generic proof reads it. `rate_bound::<Rate<1, 2>, Rate<1, 2>>()` names
/// the rates as types, not four loose integers.
pub trait RateType {
    /// The exponent's numerator.
    const NUMERATOR: usize;
    /// The exponent's denominator.
    const DENOMINATOR: usize;
}

impl<const N: usize, const D: usize> RateType for Ratio<N, D> {
    const NUMERATOR: usize = N;
    const DENOMINATOR: usize = D;
}

/// **The two bounds meet on the line, and nowhere else — for every zero and every rate the predicate is handed.**
///
/// With the error `O(x^R)` and the functional equation, a zero `r = RN/RD` satisfies both
///
/// ```text
///   r <= R              from the error rate
///   1 - r <= R          for its mirror
/// ```
///
/// The predicate checks that the rate is a half, checks both bounds by cross-multiplication, and checks that they
/// meet in one point: `RD = 2 RN`. The last is not a fourth assumption — it is what the first three force, which is
/// why the arithmetic is the whole pinning step and the type-level witness is one instance of it. The fuzz registry
/// walks every zero and rate its four words name.
///
/// ```
/// use maph::ratio::{the_two_bounds_meet_on_the_line, TheRatePinsTheLine};
///
/// let _ = TheRatePinsTheLine::<1, 2, 1, 2>::witness();
/// assert!(the_two_bounds_meet_on_the_line(1, 2, 1, 2));
/// // a zero at a third is below a half rate, but its mirror at two thirds is not
/// assert!(!the_two_bounds_meet_on_the_line(1, 3, 1, 2));
/// // a rate of a quarter admits no zero at all
/// assert!(!the_two_bounds_meet_on_the_line(1, 3, 1, 4));
/// ```
#[maph(
    subject = crate::subject::Numbers,
    fault("the strict zero bound", the_strict_bound)
)]
pub const fn the_two_bounds_meet_on_the_line(rn: usize, rd: usize, en: usize, ed: usize) -> bool {
    if rd == 0 || ed == 0 || rn > rd {
        return false;
    }
    // only a square-root rate has a point, not an interval or nothing, as its solution set
    if 2 * en != ed {
        return false;
    }
    // the zero, from the explicit formula: r <= R
    let zero_below = rn * ed <= en * rd;
    // the mirror, from the functional equation and the same formula: 1 - r <= R
    let mirror_below = (rd - rn) * ed <= en * rd;
    // the two inequalities are one: RD <= 2 RN <= RD
    zero_below && mirror_below && rd == 2 * rn
}

/// The damaged sibling: the same two bounds with the zero's made **strict**, which refuses the line itself -- the
/// one zero a half rate pins is on the bound, not inside it.
pub const fn the_strict_bound(rn: usize, rd: usize, en: usize, ed: usize) -> bool {
    if rd == 0 || ed == 0 || rn > rd || 2 * en != ed {
        return false;
    }
    rn * ed < en * rd && (rd - rn) * ed <= en * rd && rd == 2 * rn
}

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
/// bounds are the premises, and the conclusion is exact arithmetic — [`the_two_bounds_meet_on_the_line`]
/// carries it, and this type is its face at one zero and one rate.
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
        assert!(
            the_two_bounds_meet_on_the_line(RN, RD, EN, ED),
            "the two bounds did not meet on the line"
        );
        Self
    }
}

/// **The algebraic lemma: at an admissible rate the two bounds hold together exactly when the zero is on the line.**
///
/// `r <= 1/2` is `2N <= D`; `1 - r <= 1/2` is `2(D - N) <= D`; together they are `D <= 2N <= D`, which is `D == 2N`.
/// So `(below && mirror) == (D == 2N)` is an **identity** over the pairs the fraction admits — it says the two
/// spellings of "on the line" are one statement, and no admissible input can make it return false. That is why it is
/// the lemma and not the theorem: the check that can fail is
/// [`the_solution_set_has_the_size_the_rate_names`], which *counts* the zeros the same two bounds admit and finds
/// none below a half, exactly one on it, and an interval above. [`the_half_rate_window`] sweeps both.
///
/// The damaged sibling drops the mirror bound, so it refuses every rate above a half — it is killed at `3/4`.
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

/// The claim that **the twining is a reflection, and the line is its mirror**.
///
/// The functional equation pairs a zero with `1 - conj(rho)`. Writing `rho = N/D + i t`, the twin is
/// `(D - N)/D + i t` — the height is untouched and only the real part moves. So the pairing
///
/// ```text
///   twin(N, D) = (D - N, D)      twice is the identity      fixed  <=>  D = 2 N
/// ```
///
/// is an **involution** whose fixed points are exactly the critical line, and `D == 2N` is the same integer
/// [`TheRatePinsTheLine`] arrives at from the bounds. Two spellings of one mirror: the rate pins the line by
/// squeezing it between two estimates, and the twining fixes it by reflection. Off the mirror, a point and its twin
/// sit on opposite sides.
#[maph(subject = crate::subject::Numbers)]
pub struct TheTwiningIsAReflection;

impl TheTwiningIsAReflection {
    /// The twin's numerator, over the same denominator.
    pub const fn twin(numerator: usize, denominator: usize) -> usize {
        denominator - numerator
    }

    /// Is the point on the mirror? `D = 2N`.
    pub const fn on_the_mirror(numerator: usize, denominator: usize) -> bool {
        denominator == 2 * numerator
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut denominator = 2usize;
        while denominator <= 64 {
            let mut numerator = 0usize;
            while numerator <= denominator {
                let once = Self::twin(numerator, denominator);
                let twice = Self::twin(once, denominator);
                // an involution
                assert!(
                    twice == numerator,
                    "twice the twining is not the identity, so it is not a reflection"
                );
                // fixed exactly on the mirror, and nowhere else
                assert!(
                    (once == numerator) == Self::on_the_mirror(numerator, denominator),
                    "the fixed points are not exactly the line"
                );
                // and off the mirror the twin is on the other side
                if numerator * 2 != denominator {
                    assert!(
                        (numerator * 2 < denominator) != (once * 2 < denominator),
                        "a point and its twin were on the same side of the mirror"
                    );
                }
                numerator += 1;
            }
            denominator += 1;
        }
        Self
    }
}

/// The **count of reduced zeros** `r = RN/RD` with `RD <= D` that satisfy both bounds of a rate `N/D`.
///
/// The two bounds are `r <= N/D` and `1 - r <= N/D`, cross-multiplied so no division is needed. Counting **reduced**
/// fractions is what makes this a count of *values*: `1/2` is one zero however many spellings of it the window has
/// room for. The window is the rate's own denominator, so no separate bound can drift from it; and at `RD <= D` the
/// two endpoints of a nonempty interval, `1 - N/D` and `N/D`, are both in it, which is what the "more than one" case
/// rests on.
///
/// ```
/// use maph::ratio::admissible_zeros;
///
/// // below a half the two bounds are disjoint
/// assert_eq!(admissible_zeros(1, 3), 0);
/// // on it they meet in one point: the line, written once
/// assert_eq!(admissible_zeros(1, 2), 1);
/// // above it they leave an interval, and more than one rational is in it
/// assert!(admissible_zeros(3, 4) > 1);
/// ```
pub const fn admissible_zeros(numerator: usize, denominator: usize) -> usize {
    assert!(denominator != 0, "a rate needs a denominator");
    assert!(
        numerator <= denominator,
        "a real part of a zero is at most one"
    );
    let mut count = 0usize;
    let mut rd = 1usize;
    while rd <= denominator {
        let mut rn = 0usize;
        while rn <= rd {
            if gcd(rn, rd) == 1 {
                // the zero's bound and its mirror's, cross-multiplied
                let below = rn * denominator <= numerator * rd;
                let mirror = (rd - rn) * denominator <= numerator * rd;
                if below && mirror {
                    count += 1;
                }
            }
            rn += 1;
        }
        rd += 1;
    }
    count
}

/// **The solution set of the two bounds has the size the rate names: none below a half, exactly one on it, an interval
/// above.**
///
/// This is the statement the algebraic lemma cannot make: for a rate `R = N/D`, count the reduced zeros
/// `r = RN/RD` with `RD <= D` that satisfy `r <= R` and `1 - r <= R`, and check the count against the case:
///
/// ```text
///   2N < D     the interval [1 - R, R] is empty         count = 0
///   2N = D     it is the point 1/2                      count = 1
///   2N > D     it is an interval                        count > 1
/// ```
///
/// The count walks every fraction up to the rate's denominator, so it is a real computation and not a rearrangement:
/// a change to either bound, or to the window, changes the number. The fuzz registry walks every rate its two words
/// name; [`the_half_rate_window`] sweeps it at build time and `tests/ratio.rs` sweeps the full window at test time.
///
/// ```
/// use maph::ratio::the_solution_set_has_the_size_the_rate_names;
///
/// // a third has no solution, a half has one, three quarters have an interval
/// assert!(the_solution_set_has_the_size_the_rate_names(1, 3));
/// assert!(the_solution_set_has_the_size_the_rate_names(1, 2));
/// assert!(the_solution_set_has_the_size_the_rate_names(3, 4));
/// ```
#[maph(
    subject = crate::subject::Numbers,
    fault("the mirror bound left out", the_mirror_bound_left_out)
)]
pub const fn the_solution_set_has_the_size_the_rate_names(
    numerator: usize,
    denominator: usize,
) -> bool {
    if denominator == 0 || numerator > denominator {
        return false;
    }
    let count = admissible_zeros(numerator, denominator);
    if 2 * numerator < denominator {
        count == 0
    } else if 2 * numerator == denominator {
        count == 1
    } else {
        count > 1
    }
}

/// The damaged sibling: count with the zero's bound alone, so a rate below a half looks like it admits zeros.
pub const fn the_mirror_bound_left_out(numerator: usize, denominator: usize) -> bool {
    if denominator == 0 || numerator > denominator {
        return false;
    }
    let mut count = 0usize;
    let mut rd = 1usize;
    while rd <= denominator {
        let mut rn = 0usize;
        while rn <= rd {
            if gcd(rn, rd) == 1 && rn * denominator <= numerator * rd {
                count += 1;
            }
            rn += 1;
        }
        rd += 1;
    }
    if 2 * numerator < denominator {
        count == 0
    } else if 2 * numerator == denominator {
        count == 1
    } else {
        count > 1
    }
}

/// The lemma over one range of denominators: cheap, two comparisons per rate.
const fn sweep_the_lemma(from: usize, to: usize) {
    let mut denominator = from;
    while denominator <= to {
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
}

/// The solution-set count over one range of denominators: the expensive sweep.
///
/// The count walks every reduced fraction up to the rate's denominator, so the work grows with the fourth power of the
/// range, and the const evaluator's wall is **per item**. The window is therefore split across items the way
/// `the_two_fraction_spellings_agree` and its `_above` are split: each stays under the wall, and `tests/ratio.rs`
/// carries the full `1 ..= 64` sweep at test time.
const fn sweep_the_count(from: usize, to: usize) {
    let mut denominator = from;
    while denominator <= to {
        let mut numerator = 0usize;
        while numerator <= denominator {
            assert!(
                the_solution_set_has_the_size_the_rate_names(numerator, denominator),
                "the solution set had a size the rate does not name"
            );
            numerator += 1;
        }
        denominator += 1;
    }
}

/// The window: the lemma at **every** fraction with a denominator up to 64, and the **solution-set count** -- the
/// check that can fail -- at every rate with a denominator up to 40, plus the named rates at the edges.
///
/// The lemma is a pair of comparisons per rate, so it keeps its 64. The count walks every reduced fraction up to the
/// rate's denominator: one item swept to 64 is refused with "constant evaluation is taking a long time", so the count
/// is split into two items (this one to 32, [`the_half_rate_window_above`] from 33 to 40) and the full `1 ..= 64` is
/// swept by `tests/ratio.rs`, where a test's budget is a thousand times the evaluator's. A window is a window -- it
/// samples the universal rather than proving it -- and it is worth keeping because it runs while the crate builds, so
/// a change to a small case fails the build rather than the fuzzer.
#[maph(subject = crate::subject::Numbers)]
fn the_half_rate_window() {
    sweep_the_lemma(1, 64);
    sweep_the_count(1, 32);
    // the named rates at the edges of the window: below a half, on it (twice written), and above it
    let large = [
        (1usize, 32usize),
        (16, 32),
        (31, 32),
        (1, 64),
        (32, 64),
        (63, 64),
    ];
    let mut index = 0usize;
    while index < large.len() {
        let (numerator, denominator) = large[index];
        assert!(
            the_solution_set_has_the_size_the_rate_names(numerator, denominator),
            "the solution set had a size the rate does not name"
        );
        index += 1;
    }
    // and a pair the fraction does not admit is not a claim about the line
    assert!(
        !a_half_rate_leaves_only_the_line(3, 2),
        "a numerator above the denominator was read as a rate"
    );
    assert!(
        !the_solution_set_has_the_size_the_rate_names(3, 2),
        "a numerator above the denominator was read as a rate"
    );
}

/// The window, above the first item: the solution-set count at every rate with a denominator from 33 to 40.
///
/// Split from [`the_half_rate_window`] because the const evaluator's wall is per item; `tests/ratio.rs` carries the
/// sweep on to 64.
#[maph(subject = crate::subject::Numbers)]
fn the_half_rate_window_above() {
    sweep_the_count(33, 40);
}

/// The step, known at compile time, as a node.
impl crate::defined::Defined for TheRatioAt {}

/// A fraction of a turn, carried in the type: `N/D`.
///
/// The trunk starts here. The integer below it is ambient -- `usize` is the language's -- so the node
/// rests on nothing rather than inventing a node for a primitive.
#[maph(
    subject = crate::subject::Numbers,
    definition = r"\frac{N}{D}",
    definition_typst = "N / D"
)]
pub const fn the_ratio() -> TheRatioAt {
    TheRatioAt(core::marker::PhantomData)
}
