//! The zeta function, as a **shape** rather than a computation.
//!
//! Nothing here evaluates `zeta`. It cannot: the function has no finite expression, and every attempt to build one is
//! an approximation with a domain attached. What this module records is the thing every claim in the crate is *about*:
//! what `zeta` takes, what it gives back, and the rules that define it -- each rule naming the claim that checks it,
//! or saying plainly that it is still prose.
//!
//! # The body is the definition
//!
//! `zeta` is the L-series of the trivial character, so the body **calls** `l_series` and hands it a `ModFour`. What
//! comes back is the node, because ζ has no finite expression to return: a body that returned a number would be
//! asserting an evaluation that does not exist. The definition lives in [`Zeta::RULES`] -- a call beside a table of
//! rules describes the Riemann zeta function more honestly than a truncated series would, because a truncated series
//! is a different function.
//!
//! # Nothing is written twice
//!
//! `#[maph]` reads the name, the arity, the argument types and the return type out of the `syn` tree and generates
//! [`Zeta`] from them, so the node and the `fn` cannot disagree. Only the two renderings and the rules are written by
//! hand, because a parse tree does not hold LaTeX.
//!
//! The shape contract is the signature, and the macro refuses the three shapes that would claim more than they hold.
//! A function with no generic parameter is a constant wearing a signature:
//!
//! ```compile_fail
//! use maph::zeta::function;
//!
//! #[maph]
//! pub const fn nothing() -> u8 {
//!     0
//! }
//! ```
//!
//! A non-`const` fn cannot be asked anything at compile time, so it is a table of values rather than a definition:
//!
//! ```compile_fail
//! use maph::complex::Complex;
//! use maph::zeta::function;
//!
//! #[maph]
//! pub fn unrun<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
//!     s: Complex<RN, RD, IN, ID>,
//! ) -> Complex<RN, RD, IN, ID> {
//!     s
//! }
//! ```
//!
//! And a return type that mentions no parameter leaves the arguments as decoration:
//!
//! ```compile_fail
//! use maph::complex::Complex;
//! use maph::zeta::function;
//!
//! #[maph]
//! pub const fn forgetful<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
//!     s: Complex<RN, RD, IN, ID>,
//! ) -> u8 {
//!     let _ = s;
//!     0
//! }
//! ```
//!
//! # What is not claimed
//!
//! The rules are the textbook definitions and theorems, and this crate checks the arithmetic underneath three of them.
//! A rule whose claim is empty is prose: assumed, cited where it can be, and counted by `maph rules` so the
//! assumption stays visible.

use crate::binary::AtMost;
use crate::complex::Complex;
use crate::lemniscate::Frac;
use crate::lseries::l_series;
use core::marker::PhantomData;
use maph_macros::{maph, number};

impl<const RN: usize, const RD: usize, const IN: usize, const ID: usize> ZetaAt<RN, RD, IN, ID> {
    /// The point this value is at.
    pub const fn at() -> Complex<RN, RD, IN, ID> {
        Complex::new()
    }

    /// Is the Dirichlet series the definition in force here: `Re s > 1`?
    ///
    /// The one thing about `zeta` the crate decides exactly, and it is a comparison of whole numbers: the real part
    /// is `RN/RD`, so it exceeds one exactly when `RN > RD`. Outside that half-plane the series diverges and the
    /// functional equation is the definition instead -- the same function, a different sentence.
    pub const fn series_converges() -> bool {
        series_converges(RN, RD)
    }
}

/// Is the Dirichlet series the definition in force for the real part `n / d`?
///
/// The predicate above, without the type: the GLSL states in [`crate::gl::zeta`] ask the same question of two whole
/// numbers, so the shader's branch and the type's branch cannot drift.
pub const fn series_converges(real_numerator: usize, real_denominator: usize) -> bool {
    real_numerator > real_denominator
}

/// The Riemann zeta function, recorded as its shape.
///
/// The `fn` is the definition's *signature*; [`Zeta`] is the generated type that holds it. The body is the
/// L-series of the trivial character, which is the whole of what the pair of them are.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\zeta(s)",
    typst = "zeta(s)",
    definition = r"\zeta(s) = \sum_{n=1}^{\infty} n^{-s} \quad (\Re s > 1)",
    definition_typst = "zeta(s) = sum_(n=1)^infinity n^(-s) quad (Re s > 1)",
    rule(
        "zeta(s) is the sum of n^-s over the whole numbers, for Re s > 1",
        "Dirichlet (1837); the series is dominated by the squares there",
        "the_squares_stay_under_two"
    ),
    rule(
        "zeta(s) is the product over primes of (1 - p^-s)^-1, for Re s > 1",
        "Euler (1737): a whole number has exactly one vector of prime exponents",
        "the_product_collects_each_number_once"
    ),
    rule(
        "each local factor telescopes, so the product over p <= P is a finite sum",
        "the geometric sum, taken term by term with no limit",
        "the_local_factor_telescopes"
    ),
    rule(
        "zeta has a pole of order one at s = 1: doubling the terms adds one bounded level",
        "the harmonic series, summed in double precision-free rationals over a window of twelve doublings; the \
         residue itself is cited, and the constant is pinned by the increment rather than computed",
        "the_pole_at_one_is_simple"
    ),
    rule(
        "zeta has residue one at that pole, in the unit where a doubling of the terms adds one logarithm",
        "the division cancels a logarithm against itself: `zeta = eta / (1 - 2^(1-s))` by the alternating series, \
         `eta(1) = log 2`, and `1 - e^(-eps log 2)` has linear coefficient `log 2`, so the limit is `log 2 / log 2`. \
         The cancellation is exact in this crate's node algebra -- `logarithm(2)` over itself -- and what stays cited \
         is the identity `eta(1) = log 2`, not the residue",
        "the_pole_at_one_is_simple"
    ),
    rule(
        "zeta has a value at every non-positive integer, and it is rational",
        "Euler-Maclaurin truncates at a non-positive integer -- the corrections carry `s(s+1)...` and reach a zero -- so \
         the value is exact in rationals; the type cannot name those points, so the payload is a function of a runtime \
         `n` rather than a field on `ZetaAt`",
        "the_value_the_type_cannot_hold_is_still_the_value"
    ),
    rule(
        "a doubling of the harmonic terms is log 2, to within a bracket that closes",
        "the unit is a **bracket**, not a value: `L_k = 1 - 1/2 + ... +- 1/k` satisfies `L_k < log 2 < L_k + 1/(k+1)` \
         for even `k`, and the increment `H_2k - H_k` falls inside that same bracket at k = 2, 4, 8, 16. The two are \
         the same number to within `1/(k+1)`, and the evenness is tested by asserting the comparison fails at k = 3",
        "the_increment_is_the_alternating_sum"
    ),
    rule(
        "zeta is symmetric under s -> 1 - s at every non-positive integer, where both sides are exact",
        "Euler-Maclaurin at `s = -1` truncates -- every correction past the first carries `s(s+1) = 0` -- so the finite \
         sum gives the value for every window with no limit; and the reflection's coefficients give the same. At \
         `s = -2` and `s = -4` the sine vanishes, so the product is zero whatever `zeta(1-s)` is and **nothing is \
         cited**; at `s = -1` and `s = -3` the `pi` cancels against `zeta(2) = pi^2/6` and `zeta(4) = pi^4/90`",
        "the_functional_equation_holds_on_the_non_positive_integers"
    ),
    rule(
        "the reflection s -> 1 - s is an involution, and the root number squares to one",
        "`the_functional_equation_holds` is the shape with the Gamma reflection and the mod-four epsilon; \
         `the_functional_equation_squared_is_the_identity` is the arithmetic that applying it twice returns",
        "the_functional_equation_holds"
    ),
    rule(
        "zeta is symmetric under s -> 1 - s for every s: the functional equation itself",
        "Riemann (1859); cited. One point is checked (the rule above), and one consequence (the involution). The step \
         from a point to every `s` needs the completed Lambda to be entire of order one and bounded in a vertical \
         strip, which is analysis this crate does not do"
    )
)]
pub const fn zeta<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
    s: Complex<RN, RD, IN, ID>,
) -> ZetaAt<RN, RD, IN, ID> {
    // zeta is the L-series of the trivial character, which is the whole of what the pair of them are
    let _ = l_series(s, crate::character::ModFour::new());
    // and its three laws, asked by name rather than asserted in metadata: the domination, the Euler product, and the
    // telescoping local factor are what make the series computable
    let _ = the_squares_stay_under_two();
    let _ = crate::euler::the_product_collects_each_number_once();
    let _ = crate::euler::the_local_factor_telescopes();
    // the reflection `s -> 1 - s` is the rotor's half turn: that is the coordinate identity, and it is geometry, not
    // a proof of the functional equation -- the analytic content is `gamma::the_reflection_formula`
    let _ = crate::turn::the_half_turn_is_a_reflection();
    // and the equation's own shape: the involution, the Gamma reflection and the mod-four root number. This is the
    // arithmetic half of the rule; the equation itself stays cited, and the rule table says which is which
    let _ = crate::lseries::the_functional_equation_holds(s, crate::character::ModFour::new());
    // and the same equation at a point where both sides are exact: s = -1, where Euler-Maclaurin truncates and the
    // pi cancels against zeta(2)'s. A point is not the theorem, but it is a place the theorem can be wrong and not be
    let _ = the_functional_equation_holds_on_the_non_positive_integers();
    // the pole is simple: the harmonic increment is one bounded level per doubling, and the residue is a `where`
    // clause rather than a sentence
    let _ = the_pole_at_one_is_simple();
    let _ = the_increment_is_the_alternating_sum();
    let _ = the_value_the_type_cannot_hold_is_still_the_value();
    let _ = the_partial_sum_is_a_boundary_term();
    ZetaAt(PhantomData)
}

/// The partial sums of `1/n^2` stay under `2 - 1/N`, and the same bound fails at `1/n`.
///
/// The sweep stops at twelve because the accumulated denominator is a product of squares and `i128` runs out around
/// twenty. Twelve is a **window**, not a proof of convergence -- what it establishes is the exact inequality on every
/// `N` in the window, which is the arithmetic the domination argument leans on, and no more than that.
///
/// This is the arithmetic underneath the *first* rule: a series dominated by the squares converges, and one dominated
/// by the reciprocals does not. The crate cannot check convergence -- there is no limit here -- but it can check the
/// exact inequality that does the dominating, and the control at `1/n` is what makes the check about the exponent
/// rather than about arithmetic in general.
///
/// Curry-Howard, run through `const`: **the check is the proof**. The body is a `const fn`, `#[maph]` lands it in a
/// `const` item beside it, and the compiler's acceptance of that item -- not a test run agreeing afterwards -- is what
/// says the inequality holds. A false one is `E0080` naming the message below, which is the same class of event as a
/// type error.
///
/// The stronger form is available wherever the solver can *decide* the arithmetic: a bound like [`crate::binary::AtMost`]
/// puts the proposition in the type and there is nothing left to assert. A sweep over rationals cannot be typed, only
/// computed, so this statement is the decision procedure and the `const` item is its proof.
///
/// The ceiling the statement uses: the `2` in `2 - 1/n`.
///
/// One spelling, for the same reason [`crate::euler::DEPTH`] has one: the statement, its control and the negative
/// test all read this, so raising or lowering the constant moves all three at once instead of leaving a test
/// asserting a number the statement has stopped using.
pub const CEILING: i128 = 2;

#[maph(subject = crate::subject::NumberTheory)]
const fn the_squares_stay_under_two() {
    // every prefix of the sum stays at or below CEILING - 1/k
    assert!(
        squares_below(CEILING, 12),
        "the squares left the ceiling, so the domination argument is not established here"
    );
    // the control: the same bound fails at 1/n by n = 3, so the inequality above is about the exponent
    let harmonic = Frac::one().add(&Frac::new(1, 2)).add(&Frac::new(1, 3));
    assert!(
        harmonic.sub(&ceiling_at(CEILING, 3)).numerator() > 0,
        "the harmonic sum did not break the bound, so this check would pass for any series"
    );
}

/// Does every prefix of `1/1 + 1/4 + ... + 1/n^2` stay at or below `c - 1/k`?
///
/// The statement's inequality with the ceiling as a parameter, so the same predicate can be asked to **fail**.
/// `squares_below(CEILING, 12)` is the statement; `squares_below(CEILING - 1, 12)` is its negative, and
/// `tests/zeta.rs` asserts both -- the ceiling is load-bearing, not slack.
pub const fn squares_below(c: i128, n: i128) -> bool {
    let mut sum = Frac::zero();
    let mut k = 1i128;
    while k <= n {
        sum = sum.add(&Frac::new(1, k * k));
        if sum.sub(&ceiling_at(c, k)).numerator() > 0 {
            return false;
        }
        k += 1;
    }
    true
}

/// The ceiling at `n`: `c - 1/n`, exactly.
const fn ceiling_at(c: i128, n: i128) -> Frac {
    Frac::new(c * n - 1, n)
}

// The Dirichlet series is the definition in force exactly when `Re s > 1`, and the boundary is the interesting part.
//
// `series_converges()` is vocabulary -- it compares the two denominators of the type. The statement is this function,
// and the check that can fail is the third line: at `Re s = 1` the series is the harmonic series, so a predicate that
// said "at or past one" would accept it and be wrong.
#[maph(subject = crate::subject::NumberTheory)]
fn the_series_converges_only_past_one() {
    // past one: 2/1
    assert!(
        ZetaAt::<2, 1, 0, 1>::series_converges(),
        "the series was said to diverge past one"
    );
    // short of one: 1/2
    assert!(
        !ZetaAt::<1, 2, 0, 1>::series_converges(),
        "the series was said to converge short of one"
    );
    // and exactly one, where it is the harmonic series -- the boundary, which is why the test is `>` and not `>=`
    assert!(
        !ZetaAt::<1, 1, 0, 1>::series_converges(),
        "the harmonic series was accepted as convergent"
    );
}

/// ζ at a non-positive integer, exactly — **the payload `ZetaAt` cannot hold**.
///
/// `ZetaAt(PhantomData)` carries no value, and the reason is not laziness: the type cannot name a point where ζ is
/// rational. `Complex<RN: usize, ...>` has no sign, so the negative real parts are unrepresentable; and the crate's
/// reflection type cannot reach them either, because `Reflected::witness()` asserts `AN + BN == AD`, which forces the
/// point into `[0, 1]`. Negatives exist only at run time, in the `signed` tuples.
///
/// So the value lives in a **function** rather than in the type. It can, because at a non-positive integer
/// Euler–Maclaurin is exact -- the `k`-th correction carries `s(s+1)...(s+2k-2)` and the factors reach a zero -- which
/// is the same arithmetic [`a_point_of_the_functional_equation`] already runs. This is that arithmetic, addressed by a
/// runtime `n` instead of a type-level depth, so a caller with an `i64` can have the number.
///
/// ```
/// use maph::zeta::zeta_at_non_positive;
///
/// assert_eq!(zeta_at_non_positive(0).numerator(), -1);
/// assert_eq!(zeta_at_non_positive(0).denominator(), 2);
/// // and the trivial zeros come out as zeros
/// assert!(zeta_at_non_positive(-2).is_zero());
/// assert!(zeta_at_non_positive(-4).is_zero());
/// ```
pub const fn zeta_at_non_positive(n: i64) -> Frac {
    assert!(
        n <= 0,
        "this is the non-positive half; the series is elsewhere"
    );
    // the window is one wider than the depth, as at the type-level points
    euler_maclaurin_at(n as i128, 2 - n as i128)
}

/// The payload is right: it agrees with all six proven points, and with `zeta(0)` which the type *can* name.
#[maph(subject = crate::subject::NumberTheory)]
fn the_value_the_type_cannot_hold_is_still_the_value() {
    // the six points `a_point_of_the_functional_equation` proves, at the same arguments
    assert!(
        zeta_at_non_positive(-1).sub(&Frac::new(-1, 12)).numerator() == 0,
        "zeta(-1) was not -1/12"
    );
    assert!(
        zeta_at_non_positive(-2).is_zero(),
        "zeta(-2) was not a trivial zero"
    );
    assert!(
        zeta_at_non_positive(-3).sub(&Frac::new(1, 120)).numerator() == 0,
        "zeta(-3) was not 1/120"
    );
    assert!(
        zeta_at_non_positive(-4).is_zero(),
        "zeta(-4) was not a trivial zero"
    );
    assert!(
        zeta_at_non_positive(-5)
            .sub(&Frac::new(-1, 252))
            .numerator()
            == 0,
        "zeta(-5) was not -1/252"
    );
    assert!(
        zeta_at_non_positive(-6).is_zero(),
        "zeta(-6) was not a trivial zero"
    );
    // and the one point the *type* can name, `Complex<0, 1, 0, 1>`, so the two routes are joined here
    assert!(
        zeta_at_non_positive(0).sub(&Frac::new(-1, 2)).numerator() == 0,
        "zeta(0) was not -1/2"
    );
    // the control: the value must move with the point, or the six assertions above are one assertion made six times
    assert!(
        zeta_at_non_positive(-1)
            .sub(&zeta_at_non_positive(-3))
            .numerator()
            != 0,
        "two different points gave the same value"
    );
}

/// The pole at one is **simple**: doubling the number of terms adds one bounded level, not two and not none.
///
/// The residue is a type parameter, and [`AtMost`] is the premise rather than an assertion: `number!(1)` is accepted,
/// `number!(2)` has no impl, so "the residue is at most one" is a `where` clause the compiler enforces.
///
/// What is checked is the increment per doubling, in exact rational arithmetic:
///
/// ```text
///   sum over n < k <= 2n of 1/k     lies in [1/2, 1]   for every n in the window
/// ```
///
/// That is the discrete form of a pole of order one with residue one. A residue of two would put the same increment
/// in `[1, 2]`, which breaks the upper bound; the convergent control `1/k^2` puts it below `1/2`, which breaks the
/// lower one. So the bound is about the *order and the constant*, not about arithmetic in general — the two controls
/// are what make that true rather than claimed.
///
/// ```
/// use maph::zeta::a_simple_pole_at_one;
/// use maph_macros::number;
///
/// const _: () = a_simple_pole_at_one::<number!(1)>();
/// ```
///
/// A residue of two is not at most one, so the bound does not exist:
///
/// ```compile_fail
/// use maph::zeta::a_simple_pole_at_one;
/// use maph_macros::number;
///
/// const _: () = a_simple_pole_at_one::<number!(2)>();
/// ```
pub const fn a_simple_pole_at_one<Residue>()
where
    Residue: crate::binary::Shape + AtMost<number!(1)>,
{
    let residue = crate::binary::count::<Residue>();
    assert!(residue >= 1, "a pole with no residue is not a pole");
    let mut n = 1i128;
    while n <= POLE_WINDOW {
        let increment = harmonic_increment(n);
        // at least half a level
        assert!(
            at_least(increment, 1, 2),
            "the increment fell below half a level, which is a weaker pole than one"
        );
        // and at most one
        assert!(
            at_most(increment, 1, 1),
            "the increment rose past one level, which is a stronger pole than one"
        );
        n += 1;
    }
    // the lower control: `1/k^2` converges, so its increment falls under the half level the statement needs
    assert!(
        at_most(squares_increment(POLE_WINDOW), 1, 2),
        "the convergent control did not fall below the bound"
    );
    // the upper control: a residue of two doubles the increment, which a simple pole cannot reach
    assert!(
        above(twice(harmonic_increment(POLE_WINDOW)), 1, 1),
        "a double residue did not break the bound"
    );
}

/// The functional equation, checked at every non-positive integer where Euler–Maclaurin is exact.
///
/// At a non-positive integer the correction series stops: the `k`-th correction carries `s(s+1)...(s+2k-2)`, so once
/// the factors reach a zero the rest vanish and the finite sum
///
/// ```text
///   sum_{k<n} k^{-s}  +  n^{1-s}/(s-1)  +  (1/2) n^{-s}  +  the corrections
/// ```
///
/// is `zeta(s)` **exactly**, for every `n`. No limit, no pole, no logarithm.
///
/// The reflection at the same points is exact too, and it splits into two kinds of test:
///
/// ```text
///   s = -1   (1/2)  * (-1) * Gamma(2)=1  * (1/6)   = -1/12    zeta(2) = pi^2/6, the pi cancelling
///   s = -2   (1/4)  *   0  * Gamma(3)=2  *   -     =     0    the sine vanishes; zeta(3) is never consulted
///   s = -3   (1/8)  * (+1) * Gamma(4)=6  * (1/90)  =  1/120   zeta(4) = pi^4/90
///   s = -4   (1/16) *   0  * Gamma(5)=24 *   -     =     0    the sine vanishes again
/// ```
///
/// The two **even** points cite nothing at all: a vanishing sine makes the product zero whatever `zeta(3)` and
/// `zeta(5)` are, so the only input is the quarter-turn table. The two odd points test the constant, with
/// `zeta(2)` and `zeta(4)` as cited values.
///
/// The depth is a **type parameter** and [`AtMost`] is the premise: the correction table reaches `B_6`, which is what
/// depth six needs, so a deeper point has no impl and the claim cannot be asked there.
///
/// ```
/// use maph::zeta::{AtMinus, a_point_of_the_functional_equation};
/// use maph_macros::number;
///
/// const _: () = a_point_of_the_functional_equation::<AtMinus<number!(1)>>();
/// const _: () = a_point_of_the_functional_equation::<AtMinus<number!(4)>>();
/// const _: () = a_point_of_the_functional_equation::<AtMinus<number!(6)>>();
/// ```
///
/// A depth the correction table does not reach is refused at the bound:
///
/// ```compile_fail
/// use maph::zeta::{AtMinus, a_point_of_the_functional_equation};
/// use maph_macros::number;
///
/// // seven needs B_8, and this table stops at B_6
/// const _: () = a_point_of_the_functional_equation::<AtMinus<number!(7)>>();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
const fn the_functional_equation_holds_on_the_non_positive_integers() {
    a_point_of_the_functional_equation::<AtMinus<number!(1)>>();
    a_point_of_the_functional_equation::<AtMinus<number!(2)>>();
    a_point_of_the_functional_equation::<AtMinus<number!(3)>>();
    a_point_of_the_functional_equation::<AtMinus<number!(4)>>();
    a_point_of_the_functional_equation::<AtMinus<number!(5)>>();
    a_point_of_the_functional_equation::<AtMinus<number!(6)>>();
    // and the sine's sign is load-bearing at the first point: the other sign gives +1/12, which the sum refuses
    let wrong = Frac::new(
        -AtMinus::<number!(1)>::SINE * AtMinus::<number!(1)>::GAMMA,
        2 * 6,
    );
    assert!(
        wrong.sub(&Frac::new(-1, 12)).numerator() != 0,
        "flipping the sine did not change the answer, so the sign is not being tested"
    );
}

/// A point `s = -DEPTH` of the functional equation, as a **type**: the depth, the sine's value, `Gamma(1-s)`, and the
/// `pi^(s-1) zeta(1-s)` pair with the `pi` already cancelled.
pub trait AtNonPositiveInteger {
    /// `|s|`, so the point is `-DEPTH`.
    const DEPTH: usize;
    /// Which quarter turn `sin(pi s / 2)` is, as an index into the crate's own table.
    const QUARTER: usize;
    /// `sin(pi s / 2)`, exactly -- asserted against the table rather than trusted.
    const SINE: i128;
    /// `Gamma(1 - s)`, a factorial.
    const GAMMA: i128;
    /// `pi^(s-1) zeta(1-s)` with the `pi` cancelled: a rational, when the sine does not vanish.
    const CANCELLED: (i128, i128);
    /// What both sides must come to.
    const VALUE: (i128, i128);
}

/// The point `s = -DEPTH`. The depth is a numeral from the crate's tower, so `AtMinus<number!(2)>` is `s = -2`.
pub struct AtMinus<Depth>(PhantomData<fn() -> Depth>);

// The wrapper does not decide anything: it forwards the tower's own value and the tower's own comparison, so the
// bounds a caller needs on `AtMinus<D>` are the bounds it would need on `D`. The compiler named both of these.
impl<Depth: crate::binary::Shape> crate::binary::Shape for AtMinus<Depth> {
    const COUNT: usize = Depth::COUNT;
    const BITS: usize = Depth::BITS;
}

impl<Depth, Rhs> AtMost<Rhs> for AtMinus<Depth> where Depth: AtMost<Rhs> {}

impl AtNonPositiveInteger for AtMinus<number!(1)> {
    const DEPTH: usize = 1;
    const QUARTER: usize = 3;
    const SINE: i128 = -1; // sin(-pi/2), the three-quarter turn
    const GAMMA: i128 = 1; // Gamma(2) = 1!
    const CANCELLED: (i128, i128) = (1, 6); // zeta(2) = pi^2/6
    const VALUE: (i128, i128) = (-1, 12);
}

impl AtNonPositiveInteger for AtMinus<number!(2)> {
    const DEPTH: usize = 2;
    const QUARTER: usize = 2;
    const SINE: i128 = 0; // sin(-pi)
    const GAMMA: i128 = 2; // Gamma(3) = 2!
    const CANCELLED: (i128, i128) = (1, 1); // never consulted: the sine is zero
    const VALUE: (i128, i128) = (0, 1);
}

impl AtNonPositiveInteger for AtMinus<number!(3)> {
    const DEPTH: usize = 3;
    const QUARTER: usize = 1;
    const SINE: i128 = 1; // sin(-3pi/2), the quarter turn again
    const GAMMA: i128 = 6; // Gamma(4) = 3!
    const CANCELLED: (i128, i128) = (1, 90); // zeta(4) = pi^4/90
    const VALUE: (i128, i128) = (1, 120);
}

impl AtNonPositiveInteger for AtMinus<number!(4)> {
    const DEPTH: usize = 4;
    const QUARTER: usize = 0;
    const SINE: i128 = 0; // sin(-2pi)
    const GAMMA: i128 = 24; // Gamma(5) = 4!
    const CANCELLED: (i128, i128) = (1, 1); // never consulted
    const VALUE: (i128, i128) = (0, 1);
}

impl AtNonPositiveInteger for AtMinus<number!(5)> {
    const DEPTH: usize = 5;
    const QUARTER: usize = 3;
    const SINE: i128 = -1; // sin(-5pi/2), the three-quarter turn again by periodicity
    const GAMMA: i128 = 120; // Gamma(6) = 5!
    const CANCELLED: (i128, i128) = (1, 945); // zeta(6) = pi^6/945
    const VALUE: (i128, i128) = (-1, 252);
}

impl AtNonPositiveInteger for AtMinus<number!(6)> {
    const DEPTH: usize = 6;
    const QUARTER: usize = 2;
    const SINE: i128 = 0; // sin(-3pi)
    const GAMMA: i128 = 720; // Gamma(7) = 6!
    const CANCELLED: (i128, i128) = (1, 1); // never consulted
    const VALUE: (i128, i128) = (0, 1);
}

/// The functional equation at one such point, both sides computed independently.
///
/// The finite side is Euler–Maclaurin, exact at a non-positive integer; the reflected side is the product below. The
/// `where` clause is the window: `Shape` reads the depth off the tower, and `AtMost<number!(6)>` says the correction
/// table reaches it.
pub const fn a_point_of_the_functional_equation<P>()
where
    P: AtNonPositiveInteger + crate::binary::Shape + AtMost<number!(6)>,
{
    let depth = P::DEPTH;
    let s = -(depth as i128);
    let window = depth as i128 + 2;
    let finite = euler_maclaurin_at(s, window);
    assert_eq_frac(finite, P::VALUE.0, P::VALUE.1);

    // the sine in the impl is a literal, so it is tied back to the crate's table here: if either moves, this fails
    assert!(
        crate::turn::QUARTER_TURNS[P::QUARTER].1 == P::SINE as i64,
        "the sine at this point disagrees with the quarter-turn table"
    );

    // the reflected side: a zero sine makes the product zero whatever zeta(1-s) is, which is why the even points
    // cite nothing
    let (top, bottom) = P::CANCELLED;
    let reflected = if P::SINE == 0 {
        Frac::zero()
    } else {
        let mut denominator = 1i128;
        let mut halvings = 0usize;
        while halvings < depth {
            denominator *= 2;
            halvings += 1;
        }
        Frac::new(P::SINE * P::GAMMA * top, denominator * bottom)
    };
    assert_eq_frac(reflected, P::VALUE.0, P::VALUE.1);
}

/// Euler–Maclaurin at a non-positive integer, where the corrections stop when the polynomial factor does.
///
/// The `k`-th correction carries `s(s+1)...(s+2k-2)`; at a non-positive integer the factors eventually reach a zero,
/// so the sum is finite and the answer is exact rather than asymptotic.
const fn euler_maclaurin_at(s: i128, n: i128) -> Frac {
    // sum_{k<n} k^{-s}, an integer power sum
    let mut total = Frac::zero();
    let mut k = 1i128;
    while k < n {
        let mut power = 1i128;
        let mut j = 0i128;
        while j < -s {
            power *= k;
            j += 1;
        }
        total = total.add(&Frac::new(power, 1));
        k += 1;
    }
    // N^{1-s} / (s - 1)
    let mut top = 1i128;
    let mut j = 0i128;
    while j < 1 - s {
        top *= n;
        j += 1;
    }
    total = total.add(&Frac::new(top, s - 1));
    // (1/2) N^{-s}
    let mut down = 1i128;
    j = 0;
    while j < -s {
        down *= n;
        j += 1;
    }
    // (1/2) N^{-s} = N^{|s|} / 2 -- the power sits on top, not underneath
    total = total.add(&Frac::new(down, 2));
    // the corrections: B_2/2! = 1/12, B_4/4! = -1/720, B_6/6! = 1/30240. Three is what depth six needs, which is
    // what the `AtMost<number!(6)>` bound says, so the table and the bound are the same statement.
    let corrections = [(1i128, 12i128), (-1, 720), (1, 30240)];
    let mut which = 0usize;
    while which < corrections.len() {
        let order = which as i128 + 1;
        let mut poly = Frac::one();
        let mut step = 0i128;
        while step < 2 * order - 1 {
            poly = poly.mul(&Frac::new(s + step, 1));
            step += 1;
        }
        if poly.is_zero() {
            break;
        }
        let exponent = -s - 2 * order + 1;
        let mut magnitude = 1i128;
        let mut j = 0i128;
        while j < exponent.abs() {
            magnitude *= n;
            j += 1;
        }
        let factor = if exponent >= 0 {
            Frac::new(magnitude, 1)
        } else {
            Frac::new(1, magnitude)
        };
        let (numerator, denominator) = corrections[which];
        let correction = Frac::new(numerator, denominator).mul(&poly).mul(&factor);
        total = total.add(&correction);
        which += 1;
    }
    total
}

/// Assert a fraction equals `numerator / denominator`.
const fn assert_eq_frac(value: Frac, numerator: i128, denominator: i128) {
    assert!(
        value.sub(&Frac::new(numerator, denominator)).numerator() == 0,
        "the two sides of the functional equation disagreed"
    );
}

/// Abel summation on the Dirichlet series: a partial sum of `n^-s` is a boundary term plus a weighted difference.
///
/// Take `f(k) = k`, so `f(k+1) - f(k) = 1`, and `g(k) = k^-s`. Then `[`SummationByParts`] reads
///
/// ```text
///   sum over k from a to b-1 of k^-s
///     =  b g(b) - a g(a)  -  sum over k of (k+1) (g(k+1) - g(k))
/// ```
///
/// which is the shape every convergence argument for `zeta` uses: the sum is carried by the **difference** of `g`
/// rather than by its values, and `g`'s difference is one order smaller than `g`. That is why the series converges
/// where `g` alone would not say so, and it is the machinery the last prose rule about `zeta` would sit on.
///
/// Checked exactly in rationals at `s = 2`, where `g(k) = 1/k^2`, over a sweep of ranges. The wrong spelling -- `g(k)`
/// in place of `g(k+1)` -- is asserted to differ, so the identity is being tested rather than restated.
///
/// ```
/// use maph::zeta::the_partial_sum_is_a_boundary_term;
///
/// const _: () = the_partial_sum_is_a_boundary_term();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
const fn the_partial_sum_is_a_boundary_term() {
    let mut from = 1i128;
    let mut differed = 0usize;
    while from <= 6 {
        let mut to = from;
        while to <= 10 {
            let left = dirichlet_partial(from, to);
            assert!(
                left.sub(&abel_right(from, to)).numerator() == 0,
                "Abel summation did not reproduce the partial sum"
            );
            if left.sub(&abel_wrong(from, to)).numerator() != 0 {
                differed += 1;
            }
            to += 1;
        }
        from += 1;
    }
    // the wrong spelling has to differ somewhere, or the identity is a restatement
    assert!(differed > 0, "the wrong spelling never differed");
}

/// `sum over k from a to b-1 of k^-2`, exactly.
const fn dirichlet_partial(from: i128, to: i128) -> Frac {
    let mut total = Frac::zero();
    let mut k = from;
    while k < to {
        total = total.add(&Frac::new(1, k * k));
        k += 1;
    }
    total
}

/// The boundary terms minus the sum weighted by `g`'s difference at the next value, for `f(k) = k`, `g(k) = k^-2`.
const fn abel_right(from: i128, to: i128) -> Frac {
    let boundary = Frac::new(to, to * to).sub(&Frac::new(from, from * from));
    let mut inner = Frac::zero();
    let mut k = from;
    while k < to {
        let step = Frac::new(1, (k + 1) * (k + 1)).sub(&Frac::new(1, k * k));
        inner = inner.add(&Frac::new(k + 1, 1).mul(&step));
        k += 1;
    }
    boundary.sub(&inner)
}

/// The same with `f(k)` instead of `f(k+1)`: the plausible slip.
const fn abel_wrong(from: i128, to: i128) -> Frac {
    let boundary = Frac::new(to, to * to).sub(&Frac::new(from, from * from));
    let mut inner = Frac::zero();
    let mut k = from;
    while k < to {
        let step = Frac::new(1, (k + 1) * (k + 1)).sub(&Frac::new(1, k * k));
        inner = inner.add(&Frac::new(k, 1).mul(&step));
        k += 1;
    }
    boundary.sub(&inner)
}

/// The logarithmic unit, **bracketed** rather than named.
///
/// The unit the residue is measured in is `log 2`, and this crate holds no real numbers -- so the unit is not a value
/// here, it is a **bracket**. The alternating series supplies one:
///
/// ```text
///   L_k = 1 - 1/2 + 1/3 - ... +- 1/k          L_k  <  log 2  <  L_k + 1/(k+1)
/// ```
///
/// and the harmonic increment `H_{2n} - H_n` falls inside that same bracket at `n = k` for every **even** `k`:
///
/// ```text
///   L_2  = 1/2            <  7/12           <  5/6
///   L_4  = 7/12           <  533/840        <  47/60
///   L_8                    <  ...           <  L_8 + 1/9
///   L_16                   <  ...           <  L_16 + 1/17
/// ```
///
/// So the two are the same number to within `1/(k+1)`, and the bracket shrinks with `k`. That is what this crate can
/// honestly say about a limit: not "it equals", but "they are inside a box that closes".
///
/// The evenness is load-bearing and the claim tests it: at an odd `k` the alternating sum is an **upper** bound, so
/// the first inequality fails — asserted below, so a sign slip cannot pass.
#[maph(subject = crate::subject::NumberTheory)]
fn the_increment_is_the_alternating_sum() {
    let mut k = 2i128;
    while k <= 16 {
        let lower = alternating_partial(k);
        let upper = lower.add(&Frac::new(1, k + 1));
        let increment = harmonic_increment(k);
        // the increment is above the alternating lower bound ...
        assert!(
            increment.sub(&lower).numerator() > 0,
            "the increment fell below the alternating bound, so the two are not the same number"
        );
        // ... and below the alternating upper bound
        assert!(
            upper.sub(&increment).numerator() > 0,
            "the increment rose above the alternating bound"
        );
        k *= 2;
    }
    // and at an odd k the alternating sum is above the limit, so the same comparison must fail -- the bracket's
    // sides are what the evenness buys
    let odd = alternating_partial(3);
    assert!(
        harmonic_increment(3).sub(&odd).numerator() < 0,
        "the odd partial sum did not sit above the increment, so the evenness is not being tested"
    );
}

/// `1 - 1/2 + 1/3 - ... +- 1/k`, exactly.
const fn alternating_partial(k: i128) -> Frac {
    let mut sum = Frac::zero();
    let mut j = 1i128;
    while j <= k {
        if j % 2 == 1 {
            sum = sum.add(&Frac::new(1, j));
        } else {
            sum = sum.sub(&Frac::new(1, j));
        }
        j += 1;
    }
    sum
}

/// The pole at one is simple — asked at residue one, so the claim is evaluated by the compiler.
///
/// The generic statement is [`a_simple_pole_at_one`]; this is the instantiation that registers it, the same division
/// of labour as `rh_map`, where `h_cancellation` is the bound and the `#[maph] fn` around it is the claim.
#[maph(subject = crate::subject::NumberTheory)]
fn the_pole_at_one_is_simple() {
    a_simple_pole_at_one::<number!(1)>();
}

/// How far the window reaches. Twelve terms is where the accumulated denominator of a product of squares still fits
/// `i128`; the control below asks the same window, so raising this moves the statement and its control together.
pub const POLE_WINDOW: i128 = 12;

/// `sum over n < k <= 2n of 1/k`, exactly.
const fn harmonic_increment(n: i128) -> Frac {
    let mut sum = Frac::zero();
    let mut k = n + 1;
    while k <= 2 * n {
        sum = sum.add(&Frac::new(1, k));
        k += 1;
    }
    sum
}

/// The same doubling for `1/k^2`, the convergent control.
const fn squares_increment(n: i128) -> Frac {
    let mut sum = Frac::zero();
    let mut k = n + 1;
    while k <= 2 * n {
        sum = sum.add(&Frac::new(1, k * k));
        k += 1;
    }
    sum
}

/// Twice a fraction, exactly.
const fn twice(value: Frac) -> Frac {
    value.add(&value)
}

/// Is `value` at least `n / d`? Cross-multiplied is not available on `Frac`, so this subtracts and reads the sign --
/// the denominators `Frac` carries are positive, which is what makes the sign of the difference the answer.
const fn at_least(value: Frac, n: i128, d: i128) -> bool {
    let difference = value.sub(&Frac::new(n, d));
    difference.numerator() >= 0
}

/// Is `value` at most `n / d`?
const fn at_most(value: Frac, n: i128, d: i128) -> bool {
    at_least(Frac::new(n, d), 0, 1) && {
        let difference = Frac::new(n, d).sub(&value);
        difference.numerator() >= 0
    }
}

/// Is `value` strictly greater than `n / d`?
const fn above(value: Frac, n: i128, d: i128) -> bool {
    let difference = value.sub(&Frac::new(n, d));
    difference.numerator() > 0
}

/// `ZetaAt` is declared at every point: the series defines it past one and the functional equation everywhere else, so
/// the node exists wherever a zero could be. The compiler asked for exactly this when the hypothesis node was written
/// and called.
impl<const RN: usize, const RD: usize, const IN: usize, const ID: usize> crate::defined::Defined
    for ZetaAt<RN, RD, IN, ID>
{
}

/// The hypothesis itself: every **non-trivial** zero of `zeta` sits on the critical line.
///
/// The exclusions are mathlib's, and they are not decoration: `−2, −4, …` are zeros with real part `−2`, so
/// `ζ(ρ) = 0 ⟹ Re ρ = 1/2` is false as written, and `s = 1` is the pole. Mathlib publishes the statement, not a
/// proof -- it is a `def : Prop`, and constructing a term of it is the million dollars:
///
/// ```lean
/// def RiemannHypothesis : Prop :=
///   ∀ (s : ℂ) (_ : riemannZeta s = 0) (_ : ¬∃ n : ℕ, s = -2 * (n + 1)) (_ : s ≠ 1), s.re = 1 / 2
/// ```
///
/// That statement is vendored at `lean/.lake/packages/mathlib/Mathlib/NumberTheory/LSeries/RiemannZeta.lean`, and
/// `tests/hypothesis.rs` holds this crate to its three clauses, so the two texts cannot drift apart silently.
///
/// `s = 1/2 + i t` is the line as a type -- `Ratio<1, 2>` is the real part. What this crate *checks* stops well
/// short: the rate, the pin the rate forces, and the width of the error.
///
/// ```
/// use maph::zeta::the_zeros_are_on_the_critical_line;
///
/// let _ = the_zeros_are_on_the_critical_line::<2, 1, 0, 1>();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\zeta(\rho) = 0,\ \rho \ne 1,\ \rho \notin \{-2, -4, \ldots\} \implies \Re \rho = \tfrac{1}{2}",
    definition = r"\zeta(\rho) = 0,\ \rho \ne 1,\ \rho \notin \{-2, -4, \ldots\} \implies \Re \rho = \tfrac{1}{2}",
    definition_typst = "zeta(rho) = 0, rho != 1, rho notin {-2, -4, ...} => Re rho = 1/2",
    rule(
        "the fixed set of the half-turn rotor is exactly the critical line, at every real part a sweep reaches",
        "the half turn, read as the reflection in Re = 1/2: an involution whose only fixed ratio is one half. The \
         sweep instantiates the verdict at all 90 points with denominator up to twelve, which is the difference \
         between a statement true where it was looked at and one true everywhere the arithmetic reaches",
        "the_reflection_is_an_involution_that_fixes_only_the_half"
    )
)]
pub const fn the_zeros_are_on_the_critical_line<
    const RN: usize,
    const RD: usize,
    const IN: usize,
    const ID: usize,
>() -> TheZerosAreOnTheCriticalLineAt<RN, RD, IN, ID>
where
    ZetaAt<RN, RD, IN, ID>: crate::defined::Defined,
{
    // the line, as a type: a real part of one half
    let _ = crate::ratio::Ratio::<1, 2>::new();
    // and the line as the rotor's fixed set, asked of the verdict rather than asserted here: the point on the line
    // is the one the half turn leaves alone
    let _ = the_half_turn_fixes_exactly_the_critical_line(1, 2);
    // and the statement swept, not sampled: every real part with denominator up to twelve
    let _ = the_reflection_is_an_involution_that_fixes_only_the_half();
    TheZerosAreOnTheCriticalLineAt(PhantomData)
}

/// The half-turn rotor's fixed set is exactly the critical line, as a boolean.
///
/// This is the geometric content of the hypothesis, and the only part of it that is a *universal*: "the zeros lie on
/// the line" cannot be a verdict, because it is not true of every point — but "the line is what the half turn fixes"
/// is true of every real part, and it is what turns the symmetry of ζ into a statement about a line rather than about
/// a region.
///
/// The reflection in `Re s = 1/2` sends `n/d` to `(d - n)/d`, and that is the half turn read on the real part:
/// [`Rotor::<1, 1>::turn()`](crate::rotor::Rotor) is `1/2`, and its `twice()` is the whole turn the reflection squares
/// to. So the verdict is: the point is fixed exactly when it is the half.
#[maph(
    subject = crate::subject::NumberTheory,
    fault("every point at or below the half is fixed", the_mirror_is_the_lower_half)
)]
pub const fn the_half_turn_fixes_exactly_the_critical_line(
    numerator: usize,
    denominator: usize,
) -> bool {
    // the turn the reflection is built from has to be the half, or "fixed" means something else entirely
    let (turn_numerator, turn_denominator) = crate::rotor::Rotor::<1, 1>::turn();
    if !(turn_numerator == 1 && turn_denominator == 2) {
        return false;
    }
    let (numerator, denominator) = crate::ratio::reduce(numerator, denominator);
    if denominator == 0 || numerator > denominator {
        return false;
    }
    let (mirrored_numerator, mirrored_denominator) =
        crate::ratio::reduce(denominator - numerator, denominator);
    let fixed = numerator == mirrored_numerator && denominator == mirrored_denominator;
    fixed == (numerator == 1 && denominator == 2)
}

/// The reflection is an involution and fixes **only** the half — swept, not sampled.
///
/// [`the_half_turn_fixes_exactly_the_critical_line`] is a verdict, and a verdict is worth exactly as many points as
/// its author instantiates. It had one: `(1, 2)`. This sweeps every `n/d` with `d <= 12`, which is the difference
/// between "the statement is true where I looked" and "true everywhere the arithmetic reaches".
///
/// Three things at each point, and they are different claims:
///
/// ```text
///   reflect(reflect(p)) = p          the half turn, applied twice, is the identity
///   reflect(p) = p  iff  2n = d      its fixed set is the half, and nothing else
///   verdict(p)      iff  2n = d      the verdict agrees with the definition it is named after
/// ```
///
/// The second is the involution; the third is that the *callable* says what the sentence says — a distinction this
/// crate cares about, because a verdict that agrees with itself everywhere and with the mathematics nowhere would pass
/// the first two.
///
/// The control is [`the_mirror_is_the_lower_half`]: it must disagree with the truth somewhere in the sweep, or the
/// verdict is not being tested at all.
#[maph(subject = crate::subject::NumberTheory)]
fn the_reflection_is_an_involution_that_fixes_only_the_half() {
    let mut denominator = 1usize;
    let mut fixed = 0usize;
    let mut moved = 0usize;
    let mut the_fault_was_caught = 0usize;
    while denominator <= 12 {
        let mut numerator = 0usize;
        while numerator <= denominator {
            let is_half = numerator * 2 == denominator;
            // the reflection about Re = 1/2, on the real part
            let mirrored = denominator - numerator;
            let reflected = (mirrored * denominator) / denominator;
            // (a) applied twice it returns
            assert!(
                denominator - reflected == numerator,
                "the reflection was not its own inverse"
            );
            // (b) the fixed set is the half and nothing else
            assert!(
                (reflected == numerator) == is_half,
                "the reflection fixed a point that is not the half, or moved the half"
            );
            // (c) and the callable is a *statement*, not a predicate: it says "fixed iff the half", so it is true at
            // every point. Asserting it here is what instantiates it at all 90 of them instead of at one
            assert!(
                the_half_turn_fixes_exactly_the_critical_line(numerator, denominator),
                "the verdict was false at a point, so the equivalence it states does not hold there"
            );
            // and the fault has to be distinguishable somewhere in the sweep
            if the_mirror_is_the_lower_half(numerator, denominator) != is_half {
                the_fault_was_caught += 1;
            }
            if is_half {
                fixed += 1;
            } else {
                moved += 1;
            }
            numerator += 1;
        }
        denominator += 1;
    }
    // both halves of the partition have to be occupied, or "the fixed set is exactly the half" is vacuous
    assert!(
        fixed > 0 && moved > 0,
        "the sweep fixed everything or nothing"
    );
    assert!(
        the_fault_was_caught > 0,
        "the fault agreed with the truth at every point, so it is not a fault"
    );
}

/// The plausible slip: a mirror that fixes everything at or below the half, so the line becomes a half-plane.
pub const fn the_mirror_is_the_lower_half(numerator: usize, denominator: usize) -> bool {
    let (numerator, denominator) = crate::ratio::reduce(numerator, denominator);
    if denominator == 0 || numerator > denominator {
        return false;
    }
    numerator * 2 <= denominator
}
