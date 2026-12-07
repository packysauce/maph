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
//! A rule whose claim is empty is prose: assumed, cited where it can be, and counted by `carry rules` so the
//! assumption stays visible.

use crate::complex::Complex;
use crate::lemniscate::Frac;
use crate::lseries::l_series;
use core::marker::PhantomData;
use maph_macros::maph;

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
        "zeta has a simple pole at one, with residue one",
        "at s = 1 the series is the harmonic series, which grows without bound",
        ""
    ),
    rule(
        "zeta is symmetric under s -> 1 - s, the functional equation",
        "Riemann (1859); not checked here -- no claim in this crate proves the equation. `the_functional_equation_holds` \
         defines its shape, and `the_functional_equation_squared_is_the_identity` checks the consequences: applying it \
         twice returns, and the root number squares to one. A quarter-turn trig identity is geometry, not this."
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
    tex = r"\zeta(\rho) = 0",
    definition = r"\zeta(\rho) = 0,\ \rho \ne 1,\ \rho \notin \{-2, -4, \ldots\} \implies \Re \rho = \tfrac{1}{2}",
    definition_typst = "zeta(rho) = 0, rho != 1, rho notin {-2, -4, ...} => Re rho = 1/2",
    rule(
        "the fixed set of the half-turn rotor is exactly the critical line",
        "the half turn, read as the reflection in Re = 1/2",
        "the_half_turn_fixes_exactly_the_critical_line"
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

/// The plausible slip: a mirror that fixes everything at or below the half, so the line becomes a half-plane.
pub const fn the_mirror_is_the_lower_half(numerator: usize, denominator: usize) -> bool {
    let (numerator, denominator) = crate::ratio::reduce(numerator, denominator);
    if denominator == 0 || numerator > denominator {
        return false;
    }
    numerator * 2 <= denominator
}
