//! The exponential, as the **point on the circle**.
//!
//! `e^(i theta)` is not a number here and never will be: it is the point `theta` of the way round the unit circle, and
//! the crate's exact vocabulary for that point is the turn. So the exponential takes a turn and returns the node at
//! that turn -- and sine and cosine are the two coordinates read off it, which is why [`sine`](crate::turn::sine) and
//! [`cosine`](crate::turn::cosine) are calls rather than series.
//!
//! # Euler's formula is the definition, not an evaluation
//!
//! `e^(i theta) = cos(theta) + i sin(theta)` is what the function *is*, and the two coordinates are **projections** of
//! it rather than series: the point at a turn already holds both readings, so `real` and `imaginary` hand back the
//! node at that turn and nothing is computed. The definition still lives in [`Exponential::RULES`], because a
//! *numeric* reading is exactly what the crate refuses -- a series, a truncation and an error term are three things
//! that are not the exponential, and the projections need none of them.
//!
//! The type system is what keeps the two readings apart: `real` returns a [`CosineAt`] and `imaginary` a [`SineAt`],
//! so a caller cannot read the vertical coordinate down the horizontal axis. That check needs no claim because it
//! cannot compile the wrong way round.
//!
//! # What is exact
//!
//! The four quarter turns, where the pair is `(1,0)`, `(0,1)`, `(-1,0)`, `(0,-1)`. Nothing else has a value: there is no
//! decimal in this crate, so `e^(i/8)` is a point the crate can name and cannot evaluate.

use crate::defined::Defined;
use crate::ratio::Ratio;
use crate::turn::{CosineAt, SineAt, quarter_value};
use core::marker::PhantomData;
use maph_macros::maph;

/// The exponential, as a shape: a turn in, the point at that turn out.
#[maph(
    tex = r"e^{i\theta}",
    typst = "e^(i theta)",
    subject = crate::subject::Geometry,
    definition = r"e^{i\theta} = \cos\theta + i\sin\theta",
    definition_typst = "e^(i theta) = cos(theta) + i sin(theta)",
    rule(
        "exp(a + b) = exp(a) exp(b)",
        "the defining property of the exponential: it turns addition into multiplication",
        "the_turns_add_on_the_circle"
    ),
    rule(
        "exp(0) = 1",
        "the previous rule with b = -a, since 1 is the only such value",
        "the_turns_add_on_the_circle"
    ),
    rule(
        "exp(2 pi i K/N) is the K-th N-th root of unity",
        "Euler's formula at a rational fraction of a full turn, checked by the powers closing",
        "the_turns_add_on_the_circle"
    ),
    rule(
        "exp(i theta) has size exactly one, whatever theta is",
        "Euler's formula with cos^2 + sin^2 = 1, which is the circle"
    ),
    rule(
        "e^(i theta) is the point theta of the way round the unit circle",
        "the exponential's imaginary argument is the angle, by Euler's formula",
        "the_quarter_turns_are_exact"
    ),
    rule(
        "e^(i(t + 1/2)) = -e^(i t)",
        "half a turn is the reflection through the centre",
        "the_half_turn_is_a_reflection"
    )
)]
pub const fn exponential<const N: usize, const D: usize>(turn: Ratio<N, D>) -> ExponentialAt<N, D>
where
    // Euler, read upwards: the point is its two projections, and they are what define it. The relation is a bound
    // rather than a call, so the definition is checked by the compiler instead of looping at run time.
    CosineAt<N, D>: Defined,
    SineAt<N, D>: Defined,
{
    let _ = turn;
    // Euler's read of the point is the circle's, and the circle is the quarter turns
    let _ = crate::turn::the_quarter_turns_are_exact();
    let _ = crate::turn::the_half_turn_is_a_reflection();
    // and the arithmetic underneath: turns add, which is what makes this a group and not a table
    the_turns_add_on_the_circle();
    ExponentialAt(PhantomData)
}

impl<const N: usize, const D: usize> Defined for ExponentialAt<N, D> {}

impl Exponential {
    /// The point a rational fraction of a turn reaches, as `(numerator, denominator)`.
    ///
    /// The reduced turn, which is what makes `2/8` and `1/4` the same point rather than two spellings of one.
    ///
    /// ```
    /// use maph::exp::Exponential;
    ///
    /// // a quarter of a turn is the fourth root of unity
    /// assert_eq!(Exponential::at_turn(1, 4), (1, 4));
    /// // no turn at all is the point one
    /// assert_eq!(Exponential::at_turn(0, 1), (0, 1));
    /// ```
    pub const fn at_turn(turns: usize, per_turn: usize) -> (usize, usize) {
        assert!(per_turn >= 1, "a turn needs at least one division");
        let numerator = turns % per_turn;
        let divisor = crate::ratio::gcd(numerator, per_turn);
        if divisor == 0 {
            (0, 1)
        } else {
            (numerator / divisor, per_turn / divisor)
        }
    }

    /// Compose two points of the circle: the turns **add**.
    ///
    /// `p/q` and `r/s` go to `(ps + rq)/(qs)`, reduced. This is `exp(a + b) = exp(a) exp(b)` on the one grid the
    /// crate has exact values on, and it is why a power of a root of unity is a turn root rather than a second object.
    ///
    /// ```
    /// use maph::exp::Exponential;
    ///
    /// // a quarter and a quarter is a half
    /// assert_eq!(
    ///     Exponential::compose(Exponential::at_turn(1, 4), Exponential::at_turn(1, 4)),
    ///     Exponential::at_turn(1, 2)
    /// );
    /// ```
    pub const fn compose(first: (usize, usize), second: (usize, usize)) -> (usize, usize) {
        let (p, q) = first;
        let (r, s) = second;
        Self::at_turn(p * s + r * q, q * s)
    }
}

/// Are these two points the same one? Field-free comparison, because a tuple's `==` is not a `const fn`.
const fn same_point(first: (usize, usize), second: (usize, usize)) -> bool {
    first.0 == second.0 && first.1 == second.1
}

/// The turns are a **group**, and the circle is what they are a group of.
///
/// `at_turn` takes turns added to points composed, which is the exponential's defining property
/// `exp(a + b) = exp(a) exp(b)` -- checked where the crate has values, on the reduced rational turns, rather than
/// written as the sentence that property is.
///
/// Three things, and the third is the one that earns the node: the point at no turn is one, turns add, and `n` steps
/// of one `n`-th of a turn close at one and at **no fewer**. The last is what `e^(2 pi i K/N)` being an `N`-th root of
/// unity means, and a homomorphism alone does not give it -- a map into the circle that sent every turn to one would
/// satisfy the first two.
#[maph(subject = crate::subject::Geometry)]
fn the_turns_add_on_the_circle() {
    // no turn at all is the point one, at every division the grid has
    let mut per_turn = 1usize;
    while per_turn <= 12 {
        assert!(
            same_point(Exponential::at_turn(0, per_turn), (0, 1)),
            "no turn did not land on the point one"
        );
        per_turn += 1;
    }

    // the homomorphism, at every pair of turns inside the grid
    let mut q = 1usize;
    while q <= 12 {
        let mut p = 0usize;
        while p < q {
            let mut r = 0usize;
            while r < q {
                let added = Exponential::at_turn(p + r, q);
                let composed =
                    Exponential::compose(Exponential::at_turn(p, q), Exponential::at_turn(r, q));
                assert!(
                    same_point(added, composed),
                    "turns did not add up to composed points"
                );
                r += 1;
            }
            p += 1;
        }
        q += 1;
    }

    // the order: `n` steps of one `n`-th of a turn come back to one, and nothing short of `n` does
    let mut n = 1usize;
    while n <= 12 {
        let mut point = (0usize, 1usize);
        let mut steps = 0usize;
        while steps < n {
            point = Exponential::compose(point, Exponential::at_turn(1, n));
            steps += 1;
            if steps < n {
                assert!(
                    !same_point(point, (0, 1)),
                    "one n-th of a turn came back to one before n steps"
                );
            }
        }
        assert!(
            same_point(point, (0, 1)),
            "n steps of one n-th of a turn did not close"
        );
        n += 1;
    }
}

impl<const N: usize, const D: usize> ExponentialAt<N, D> {
    /// The point's horizontal coordinate, which is `cos`.
    ///
    /// A projection, not a computation: the node at turn `N/D` *is* the pair, and this reads the first of the two. The
    /// value, where there is one, comes from [`CosineAt::exact`] -- which is a quarter turn or nothing.
    pub const fn real(&self) -> CosineAt<N, D> {
        CosineAt(PhantomData)
    }

    /// The point's vertical coordinate, which is `sin`.
    pub const fn imaginary(&self) -> SineAt<N, D> {
        SineAt(PhantomData)
    }
}

/// `(cos, sin)` at the turn `N/4`, reached **through the exponential's own projections**.
///
/// The two annotations are the check that the projections are the ones they claim: `real` must hand back a
/// [`CosineAt`] and `imaginary` a [`SineAt`], and the wrong way round does not compile. `exact` carries no receiver,
/// so the value is read by type -- the node names the turn, and the turn names the value.
const fn pair_at<const N: usize>() -> (i64, i64) {
    let point = ExponentialAt::<N, 4>(PhantomData);
    let horizontal: CosineAt<N, 4> = point.real();
    let vertical: SineAt<N, 4> = point.imaginary();
    let _ = (horizontal, vertical);
    (
        quarter_value(CosineAt::<N, 4>::exact()),
        quarter_value(SineAt::<N, 4>::exact()),
    )
}

/// The cosine of the turn `N/4`.
const fn read_cosine<const N: usize>() -> i64 {
    pair_at::<N>().0
}

/// The sine of the turn `N/4`, the same way.
const fn read_sine<const N: usize>() -> i64 {
    pair_at::<N>().1
}

/// Do two coordinate pairs add the way their angles do?
const fn adds_like_the_angle(
    cos_p: i64,
    sin_p: i64,
    cos_q: i64,
    sin_q: i64,
    cos_sum: i64,
    sin_sum: i64,
) -> bool {
    cos_sum == cos_p * cos_q - sin_p * sin_q && sin_sum == sin_p * cos_q + cos_p * sin_q
}

/// **The two readings compose the way the angles add** -- the payoff of the projections being projections.
///
/// `exp` turns addition of turns into composition of points, which the exponential's own claim already states. Reading
/// that composition through the two coordinates gives the addition formulae, and they are a **different computation**
/// from the one the homomorphism claim makes: there the turns add and the points compose, here five separate exact
/// values multiply and subtract. The two paths agreeing is the content.
///
/// ```text
///   cos(p + q) = cos p cos q - sin p sin q
///   sin(p + q) = sin p cos q + cos p sin q
/// ```
///
/// Both are checked at quarter turns, where the crate has exact values, and both are checked on the readings that
/// [`ExponentialAt::real`] and [`ExponentialAt::imaginary`] hand back. The signs are what a wrong reading breaks: a
/// sum where the difference belongs fails on the first case that has a nonzero product, which is `q` and `q`.
#[maph(subject = crate::subject::Geometry, const_check = true)]
pub struct TheReadsComposeLikeTheAngleAdds;

impl TheReadsComposeLikeTheAngleAdds {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // quarter plus quarter is the half turn: the one case where the minus sign has work to do
        assert!(
            adds_like_the_angle(
                read_cosine::<1>(),
                read_sine::<1>(),
                read_cosine::<1>(),
                read_sine::<1>(),
                read_cosine::<2>(),
                read_sine::<2>()
            ),
            "a quarter plus a quarter is not the half turn, so the coordinates do not add like the angle"
        );
        // quarter plus half is three quarters
        assert!(
            adds_like_the_angle(
                read_cosine::<1>(),
                read_sine::<1>(),
                read_cosine::<2>(),
                read_sine::<2>(),
                read_cosine::<3>(),
                read_sine::<3>()
            ),
            "a quarter plus a half is not three quarters"
        );
        // three quarters plus a quarter is the whole turn, where the pair comes home to one
        assert!(
            adds_like_the_angle(
                read_cosine::<3>(),
                read_sine::<3>(),
                read_cosine::<1>(),
                read_sine::<1>(),
                read_cosine::<4>(),
                read_sine::<4>()
            ),
            "three quarters plus a quarter did not come home to one"
        );
        // half plus half is the whole turn: a square, and the minus sign again
        assert!(
            adds_like_the_angle(
                read_cosine::<2>(),
                read_sine::<2>(),
                read_cosine::<2>(),
                read_sine::<2>(),
                read_cosine::<4>(),
                read_sine::<4>()
            ),
            "a half turn plus a half turn is not the whole turn"
        );
        // and with no angle at all the pair is untouched, which is the identity element
        assert!(
            adds_like_the_angle(
                read_cosine::<0>(),
                read_sine::<0>(),
                read_cosine::<2>(),
                read_sine::<2>(),
                read_cosine::<2>(),
                read_sine::<2>()
            ),
            "adding no angle moved the point"
        );
        // the size is one at every quarter turn, read through the same two projections
        assert!(
            read_cosine::<0>() * read_cosine::<0>() + read_sine::<0>() * read_sine::<0>() == 1
                && read_cosine::<1>() * read_cosine::<1>() + read_sine::<1>() * read_sine::<1>()
                    == 1
                && read_cosine::<2>() * read_cosine::<2>() + read_sine::<2>() * read_sine::<2>()
                    == 1
                && read_cosine::<3>() * read_cosine::<3>() + read_sine::<3>() * read_sine::<3>()
                    == 1,
            "a quarter turn is not on the unit circle, so the two readings do not describe one point"
        );
        Self
    }
}

/// The claim that **the exponential returns to one exactly at whole turns**.
///
/// This is the knot tied. Three strands that were neighbours become one statement:
///
/// - [`ExponentialAt`] is the point `e^(i theta)`, read through its two projections.
/// - [`TwoTorsion`](crate::symbol::TwoTorsion) says the half turn is the only order-two point besides standing still,
///   so the period is **not** half a turn.
/// - [`TheOrderIsTheQuotient`](crate::symbol::TheOrderIsTheQuotient) says the return steps are exactly the multiples
///   of an order, so the period is not a proper divisor either.
///
/// Together: `e^(i theta) = 1` **iff** `theta` is a whole number of turns, and one turn is the generator. That is what
/// makes `2 pi` the period rather than a period, and it is the same sentence as `pi` being half of it — `pi` is where
/// the exponential has gone as far as it can without coming back.
///
/// Everything here is a count. The point is a reduced pair of integers, the return is divisibility, and the value is
/// read from the four quarter turns; nothing is approximated, and a turn the crate cannot evaluate is a `None` rather
/// than a guess.
///
/// ```
/// use maph::exp::TheExponentialReturnsAtWholeTurns;
///
/// // two whole turns is the identity
/// let _ = TheExponentialReturnsAtWholeTurns::<2, 1>::witness();
/// assert_eq!(
///     TheExponentialReturnsAtWholeTurns::<2, 1>::reads_one(),
///     Some(true)
/// );
/// // a quarter turn is not, and it is still exact enough to say so
/// let _ = TheExponentialReturnsAtWholeTurns::<1, 4>::witness();
/// assert_eq!(
///     TheExponentialReturnsAtWholeTurns::<1, 4>::reads_one(),
///     Some(false)
/// );
/// // and an eighth is exact at nothing: the crate names the point and cannot evaluate it
/// let _ = TheExponentialReturnsAtWholeTurns::<1, 8>::witness();
/// assert_eq!(TheExponentialReturnsAtWholeTurns::<1, 8>::reads_one(), None);
/// ```
///
/// ```compile_fail
/// use maph::exp::TheExponentialReturnsAtWholeTurns;
/// // a turn divided into no parts is not a turn
/// const NONE: TheExponentialReturnsAtWholeTurns<1, 0> = TheExponentialReturnsAtWholeTurns::<1, 0>::witness();
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct TheExponentialReturnsAtWholeTurns<const N: usize, const D: usize>;

impl<const N: usize, const D: usize> TheExponentialReturnsAtWholeTurns<N, D> {
    /// The point the turn reaches, reduced: `1` is `(0, 1)`.
    pub const fn point() -> (usize, usize) {
        Exponential::at_turn(N, D)
    }

    /// Does the exponential read one here? `None` when the turn is not one the crate can evaluate.
    ///
    /// One is the pair `(cos, sin) = (1, 0)`: size one, pointing along the axis. Any other exact pair is a different
    /// point, and a turn off the quarter grid has no pair at all.
    pub const fn reads_one() -> Option<bool> {
        match (CosineAt::<N, D>::exact(), SineAt::<N, D>::exact()) {
            (Some(cosine), Some(sine)) => Some(cosine == 1 && sine == 0),
            (_, _) => None,
        }
    }

    /// Is this a whole number of turns, by the arithmetic of the turn itself?
    pub const fn is_a_whole_turn() -> bool {
        assert!(D >= 1, "a turn needs at least one division");
        N % D == 0
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let whole = Self::is_a_whole_turn();
        match Self::reads_one() {
            // where the pair is exact it must agree with the turn arithmetic
            Some(read) => assert!(
                read == whole,
                "the exact pair and the turn arithmetic disagree about whether this turn is whole"
            ),
            // and a whole turn is always exact, because it is the zeroth quarter turn
            None => assert!(
                !whole,
                "a whole turn had no exact value, so the identity is not being read off the circle"
            ),
        }
        // the kernel over a grid, so the claim is not one point agreeing with itself
        assert!(
            every_turn_returns_at_whole_turns(12),
            "some turn returned at one that is not a whole number of turns"
        );
        // and the generator is a whole turn, not a half: the half turn is minus one, not one.
        // Tuple `==` is not const, so the pair is matched rather than compared.
        let half = (SineAt::<1, 2>::exact(), CosineAt::<1, 2>::exact());
        let half_is_the_identity = match half {
            (Some(sine), Some(cosine)) => sine == 0 && cosine == 1,
            (_, _) => false,
        };
        assert!(
            !half_is_the_identity,
            "the half turn read as the identity, so the period is not one turn"
        );
        Self
    }
}

/// Does every turn up to `bound` divisions return to one at exactly its whole turns?
///
/// The sweep behind the claim: `n` over `d`, the point reduced, and the return compared with `d | n`. Both directions
/// — a whole turn returns, and nothing else does.
pub const fn every_turn_returns_at_whole_turns(bound: usize) -> bool {
    let mut d = 1usize;
    while d <= bound {
        let mut n = 0usize;
        while n <= 2 * d {
            let point = Exponential::at_turn(n, d);
            let returned = point.0 == 0 && point.1 == 1;
            if returned != (n % d == 0) {
                return false;
            }
            n += 1;
        }
        d += 1;
    }
    true
}
