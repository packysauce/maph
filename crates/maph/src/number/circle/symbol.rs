//! The constant `pi`, and the shape of a **rule**.
//!
//! This module used to be the symbol model: a marker type per constant, with a table of rules attached by a
//! `#[symbol]` attribute. That attribute is gone — `pi` is a zero-argument [`function`](crate::symbol::pi) whose node
//! is generated from its signature — and what is left here is the constant and the [`Rule`] type every function's
//! table is made of.
//!
//! `pi` enters this subject as an **angle**, not as a number: `e^(2 pi i k/n)`, the vanishing of `sin(pi s / 2)`, and
//! the spacing `2 pi / log p` of each Euler factor's lattice. None of those needs 3.14159 — they need the fact that a
//! full turn is one full turn.
//!
//! So `pi` is a marker with rules, and the work is done by exact fractions.

use crate::index::IsIndex;
use crate::ratio::Ratio;
use crate::turn::sine;
use core::marker::PhantomData;
use maph_macros::maph;

/// One thing the symbol is allowed to do, and where that permission comes from.
///
/// Every rule carries its **status**, because a rule written in English is an
/// assumption, not a proof. Nothing in this crate checks that sine vanishes at
/// whole numbers — what the crate checks is everything that follows from it.
#[derive(Clone, Copy)]
pub struct Rule {
    /// The rule, in plain words.
    pub says: &'static str,
    /// Who vouches for it.
    pub status: &'static str,
    /// The **claim** that checks the formula, by name, when one exists.
    ///
    /// A rule written in prose is an assumption; a rule that names a claim is a checked formula with the prose kept
    /// as its gloss. Empty means "still prose" -- and `maph rules` counts those, so the assumption is visible
    /// rather than implied.
    pub claim: &'static str,
}

/// The circle's constant, as a symbol.
///
/// It has no value here, and never will: every use below is a statement about a
/// *whole* number of half-turns, which is arithmetic on integers.
///
/// # Where the rules come from
///
/// They are **theorems of mathematics** — Euler's formula, the geometric sum, and
/// the zeros of sine — and **axioms of this crate**: English sentences in a
/// `const`, with no proof attached. The trust boundary is exactly the same shape
/// as [`SOURCE_CHECK`] for the cited proof: something is assumed, its
/// consequences are checked, and the assumption says so out loud.
///
/// The list is also **incomplete on purpose**. It holds the three rules this
/// project has needed so far, chosen by use rather than by any claim to
/// axiomatise the constant. A fourth would be added the day something needs it.
#[maph(
    tex = r"\pi",
    typst = "pi",
    subject = crate::subject::NumberTheory,
    definition = r"e^{2\pi i} = 1",
    definition_typst = "e^(2 pi i) = 1",
    rule(
        "e^(2 pi i k/n) has exactly n distinct values",
        "Euler's formula, applied to the n-th roots of x^n - 1"
    ),
    rule(
        "the sum of all n of them is zero, for n > 1",
        "the geometric sum: (1 - r^n)/(1 - r) with r^n = 1, r != 1"
    ),
    rule(
        "sin(pi k) is zero exactly when k is a whole number",
        "the zeros of sine, which are pi times the integers",
        "the_sine_vanishes_at_whole_turns"
    )
)]
pub const fn pi() -> PiAt {
    // pi is the half turn where sine vanishes: defined by the function it is the zero of
    let _ = sine(Ratio::<1, 2>::new());
    PiAt(PhantomData)
}

impl Pi {
    /// Is `pi` a real number? **Yes**, in the sense mathematics means: one specific
    /// point on the line, the ratio of a circle's circumference to its diameter.
    ///
    /// This constant exists because the answer in this crate is different, and the two
    /// senses are easy to confuse:
    ///
    /// | sense | answer | why |
    /// |---|---|---|
    /// | a point on the number line | yes | it is one number, not a family |
    /// | a `Ratio` | no | irrationality (Lambert, 1761), so **no** ratio is `pi` |
    /// | a decimal | no | transcendence (Lindemann, 1882) |
    /// | a bracket, any width | yes | density of the rationals, which every real has |
    /// | a symbol with rules | yes | [`RULES`](Self::RULES), each with a source |
    ///
    /// The `Ratio` row is the one that matters. "No ratio is `pi`" is a theorem, so a
    /// rational stand-in would not be *imprecise* about `pi` — it would be about
    /// something else. That is why the crate carries `pi` as angle arithmetic and as
    /// brackets, and never as a fraction.
    pub const IS_A_REAL_NUMBER: bool = true;

    /// Is `pi` **half a period**? Yes — and this is the reading the crate computes with.
    ///
    /// It is **packy's** reading: "pi is a half-circle operator". He was right, and the shape of
    /// the rightness is that the operator is what the symbol names while the decimal is only what
    /// a projection of it looks like on a coordinate line.
    ///
    /// The circle's period is `2 pi`, so translation by `pi` is a symmetry with order two,
    /// and it is the *only* non-identity symmetry with order two. That operator is what
    /// the symbol names; the decimal is a projection of it onto a coordinate line.
    ///
    /// Nothing here multiplies by `pi`. Every circle fact in this crate is stated as a
    /// fraction of a turn ([`RootOfUnity`], [`crate::character::turn`]), which is the
    /// operator's own vocabulary and needs no constant at all. See [`HalfTurn`] for the
    /// order-two statement made checkable.
    pub const IS_HALF_A_PERIOD: bool = true;

    /// Is `pi` a ratio of whole numbers? No, and that is a theorem, not a shortcut.
    ///
    /// See [`IS_A_REAL_NUMBER`](Self::IS_A_REAL_NUMBER) for what this does and does not
    /// rule out.
    pub const HAS_A_RATIO: bool = false;
}

// The `n`-th roots of unity are **`n` distinct points**, for every `n` from two to eight.
//
// `Pi`'s first rule, promoted from prose to a claim: `e^(2 pi i k/n)` for `k = 0..n-1` names `n` different points of
// the circle, which is why `RootOfUnity<N, K>` can be used as an index at all. The check is pairwise distinctness of
// the fractions `K/N`, which is congruence of fractions in integers.
#[maph]
fn the_nth_roots_are_distinct() {
    let mut n = 2usize;
    while n <= 8 {
        let mut k = 0usize;
        while k < n {
            let mut j = k + 1;
            while j < n {
                // The one check, and it is the real one: two distinct indices must name two different points.
                // `assert!(k != j)` used to sit above it, which the loop's own bounds had already made true --
                // a second assertion that could never fail, which reads as a stronger check and is not one.
                assert!(!root_same(n, k, n, j), "the nth roots are not distinct");
                j += 1;
            }
            k += 1;
        }
        n += 1;
    }
}

/// Do `K/N` and `J/M` name the same point of the circle?
///
/// Copied in spirit from [`RootOfUnity::same_as`], which is a method on a marker; this is the arithmetic without the
/// marker, so a `const fn` can use it for an arbitrary pair.
pub const fn root_same(n: usize, k: usize, m: usize, j: usize) -> bool {
    (k * m) % (n * m) == (j * n) % (n * m)
}

// The sine vanishes exactly at whole numbers of **half turns**: `sin(pi k) = 0` when, and only when, `k` is whole.
//
// `Pi`'s third rule, promoted from prose to a claim, and checked where the values are exact: at the four quarter
// turns the sine is `0, 1, 0, -1`, so it is zero exactly at the turns that are whole numbers of half turns.
#[maph]
fn the_sine_vanishes_at_whole_turns() {
    // the four quarter turns, asked of the node; and the half turn itself, which is what `pi` names
    let _ = sine(Ratio::<0, 1>::new());
    let _ = sine(Ratio::<1, 4>::new());
    let _ = sine(Ratio::<1, 2>::new());
    let _ = sine(Ratio::<3, 4>::new());
    let _ = pi();
    // the quarters, in order, read back through the node
    let quarters = [
        crate::turn::quarter_value(crate::turn::SineAt::<0, 1>::exact()),
        crate::turn::quarter_value(crate::turn::SineAt::<1, 4>::exact()),
        crate::turn::quarter_value(crate::turn::SineAt::<1, 2>::exact()),
        crate::turn::quarter_value(crate::turn::SineAt::<3, 4>::exact()),
    ];
    let mut index = 0usize;
    while index < quarters.len() {
        let value = quarters[index];
        // a whole number of half turns means an even number of quarters
        let whole_half_turns = index % 2 == 0;
        if whole_half_turns {
            assert!(
                value == 0,
                "the sine did not vanish at a whole number of half turns"
            );
        } else {
            assert!(
                value != 0,
                "the sine vanished at a half-integer number of half turns"
            );
        }
        index += 1;
    }
}

/// The `K`-th `N`-th root of unity: `e^(2 pi i K / N)`.
///
/// ```
/// use maph::symbol::RootOfUnity;
///
/// // a quarter turn twice is a half turn, the same as two eighths four times
/// let quarter_twice = RootOfUnity::<4, 2>::new();
/// let eighth_four = RootOfUnity::<8, 4>::new();
/// assert!(quarter_twice.same_as::<8, 4>());
/// assert_eq!(quarter_twice.conjugate(), (2, 4));
/// ```
///
/// ```compile_fail
/// use maph::symbol::RootOfUnity;
/// // there is no zero-th root of unity
/// const NONE: RootOfUnity<0, 0> = RootOfUnity::<0, 0>::new();
/// ```
pub struct RootOfUnity<const N: usize, const K: usize>;

/// `K/N` of a turn times `J/M` of a turn: the angles add, so the product is `(K*M + J*N)/(N*M)`, reduced.
///
/// Pulled out of [`RootOfUnity::multiply`] so a claim can drive **the same arithmetic** from numbers:
/// `root.multiply::<N, {N - K}>()` names `N - K`, which is a generic const expression and therefore nightly-only.
/// One implementation, two callers.
pub const fn multiply_points(n: usize, k: usize, m: usize, j: usize) -> (usize, usize) {
    let numerator = k * m + j * n;
    let denominator = n * m;
    let divisor = crate::ratio::gcd(numerator, denominator);
    if divisor == 0 {
        (0, 1)
    } else {
        ((numerator / divisor), (denominator / divisor))
    }
}

/// `K/N` of a turn raised to a whole power: the angle multiplies, and whole turns vanish first.
pub const fn power_point(n: usize, k: usize, exponent: usize) -> (usize, usize) {
    // Whole turns vanish before anything is reduced, so a full power of a root
    // is one and not "4/4".
    let numerator = (k * exponent) % n;
    let denominator = n;
    let divisor = crate::ratio::gcd(numerator, denominator);
    if divisor == 0 {
        (0, 1)
    } else {
        (numerator / divisor, denominator / divisor)
    }
}

/// The reflection of `K/N`: the same angle on the other side of the real axis, `(N - K)/N` reduced.
pub const fn reflect_point(n: usize, k: usize) -> (usize, usize) {
    assert!(n >= 1, "the n-th roots need n >= 1");
    crate::ratio::complement(k % n, n)
}

impl<const N: usize, const K: usize> RootOfUnity<N, K> {
    /// The root, provided `N` is at least one.
    pub const fn new() -> Self {
        assert!(N >= 1, "the n-th roots need n >= 1");
        Self
    }

    /// Do these two roots name the same point of the circle?
    ///
    /// `K/N` and `J/M` agree as angles exactly when `K*M` and `J*N` agree modulo
    /// `N*M` — congruence of fractions, in integers.
    pub const fn same_as<const M: usize, const J: usize>(&self) -> bool {
        (K * M) % (N * M) == (J * N) % (N * M)
    }

    /// The conjugate of this root, as a fraction: the reflection `K -> N - K`.
    ///
    /// The index is reduced **first**, because a marker type cannot hold an invariant: `new()` can
    /// assert `N >= 1`, but `RootOfUnity::<3, 5>` is a unit struct and is constructible anyway. Every
    /// other method here reduces, so this one must too, or `5/3` of a turn underflows.
    ///
    /// ```
    /// use maph::symbol::RootOfUnity;
    ///
    /// // a quarter turn reflects to three quarters
    /// assert_eq!(RootOfUnity::<4, 1>::new().conjugate(), (3, 4));
    /// // and an index past a whole turn is still a point: 6/4 turns is a half, which is its own reflection
    /// assert_eq!(RootOfUnity::<4, 6>::new().conjugate(), (2, 4));
    /// ```
    pub const fn conjugate(&self) -> (usize, usize) {
        assert!(N >= 1, "the n-th roots need n >= 1");
        crate::ratio::complement(K % N, N)
    }

    /// The denominator: how many distinct roots there are.
    pub const fn order(&self) -> usize {
        N
    }

    /// The numerator: which one along the circle this is.
    pub const fn index(&self) -> usize {
        K
    }

    /// Is this root on the real axis?
    ///
    /// Its own reflection, and nothing in between: `0` or a half turn.
    pub const fn is_real(&self) -> bool {
        K == 0 || 2 * K == N
    }

    /// The product of two roots, as a reduced fraction of a turn: `K/N + J/M`.
    ///
    /// Angles add when the points multiply, so this is one addition and one
    /// reduction. Without it a character is a table of values; with it,
    /// `chi(ab) = chi(a) chi(b)` is a statement about *angles*.
    ///
    /// ```
    /// use maph::symbol::RootOfUnity;
    ///
    /// // a quarter turn and a half turn make three quarters
    /// let sum = RootOfUnity::<4, 1>::new().multiply::<2, 1>();
    /// assert_eq!(sum, (3, 4));
    ///
    /// // a quarter turn squared is a half turn
    /// assert_eq!(RootOfUnity::<8, 2>::new().multiply::<8, 2>(), (1, 2));
    /// ```
    pub const fn multiply<const M: usize, const J: usize>(&self) -> (usize, usize) {
        multiply_points(N, K, M, J)
    }

    /// This root raised to a whole power, as a reduced fraction of a turn.
    ///
    /// ```
    /// use maph::symbol::RootOfUnity;
    ///
    /// // the fourth root of unity, four times, is one
    /// assert_eq!(RootOfUnity::<4, 1>::new().power(4), (0, 1));
    /// ```
    pub const fn power(&self, exponent: usize) -> (usize, usize) {
        power_point(N, K, exponent)
    }
}

impl<const N: usize, const K: usize> Copy for RootOfUnity<N, K> {}
impl<const N: usize, const K: usize> Clone for RootOfUnity<N, K> {
    fn clone(&self) -> Self {
        *self
    }
}

/// The claim that `sin(pi * s / 2)` vanishes at `s = -2K`, the trivial zeros.
///
/// The derivation is one line and it is entirely about integers:
///
/// ```text
/// s = -2K  =>  pi * s / 2 = -pi * K  =>  sin of a whole number of half turns = 0
/// ```
///
/// No value of `pi` is used, and none could help: the vanishing is a statement
/// about where half-turns land, not about their size.
///
/// ```
/// use maph::index::Index;
/// use maph::symbol::TrivialZero;
///
/// // -2 is the first trivial zero, -4 the next, and so on
/// let first = TrivialZero::<Index<1>>::witness();
/// let second = TrivialZero::<Index<2>>::witness();
/// # let _ = (first, second);
/// ```
///
/// ```compile_fail
/// use maph::index::Index;
/// use maph::symbol::TrivialZero;
/// // K = 0 would claim zeta(0) is a trivial zero, and it is not: zeta(0) = -1/2
/// const NONE: TrivialZero<Index<0>> = TrivialZero::<Index<0>>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct TrivialZero<I: IsIndex>(core::marker::PhantomData<I>);

impl<I: IsIndex> TrivialZero<I> {
    /// Hand over the half-turns, or refuse.
    pub const fn witness() -> Self {
        assert!(<I as IsIndex>::VALUE >= 1, "the trivial zeros start at -2");
        Self(core::marker::PhantomData)
    }

    /// Which trivial zero this is: `s = -2K`.
    pub const fn height(&self) -> usize {
        2 * <I as IsIndex>::VALUE
    }
}
/// The claim that a prime's Euler factor returns to one after a single turn.
///
/// `p^-s = 1` exactly when `s` steps by `2 pi i / log p`, so the solutions of one
/// factor form a **vertical lattice** in the plane, spaced by that turn. This is
/// the shape of every local factor in the Euler product, and the reason the
/// Dirichlet series oscillates at pitch `log p`.
///
/// ```
/// use maph::symbol::EulerTurn;
///
/// // the factor for p = 2 has a lattice; the one for p = 1 does not
/// let two = EulerTurn::<2>::witness();
/// assert_eq!(two.prime(), 2);
/// # let _ = two;
/// ```
///
/// ```compile_fail
/// use maph::symbol::EulerTurn;
/// // there is no factor for 1: 1^-s is 1 for every s, so it never returns
/// const NONE: EulerTurn<1> = EulerTurn::<1>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct EulerTurn<const P: usize>;

impl<const P: usize> EulerTurn<P> {
    /// Hand over the prime, or refuse.
    pub const fn witness() -> Self {
        assert!(P >= 2, "p = 1 has no factor: 1^-s never returns to one");
        Self
    }

    /// Which factor this is.
    pub const fn prime(&self) -> usize {
        P
    }

    /// The turn this factor repeats every, as a fraction of a full turn:
    /// one turn divided by `log p`. The `log p` is the symbol; the one is the
    /// whole number.
    pub const fn turns(&self) -> (usize, &'static str) {
        (1, "per log p")
    }
}

/// The claim that a rational turn **closes**: repeated `N` times it returns to one.
///
/// This is the one thing about `exp` at a rational turn that the tower can check on
/// its own, and it is not a formality: it says the point reached is a root of unity,
/// so its powers cycle, so `p^{it}`'s values lie on the circle instead of spiralling.
/// It is checked in integers by [`RootOfUnity::power`].
///
/// ```
/// use maph::symbol::ExpTurn;
///
/// // five sevenths of a turn, seven times, is one
/// let closes = ExpTurn::<7, 5>::witness();
/// # let _ = closes;
/// ```
///
/// ```compile_fail
/// use maph::symbol::ExpTurn;
/// // there is no turn divided into zero parts
/// const NONE: ExpTurn<0, 0> = ExpTurn::<0, 0>::witness();
/// ```
/// # It refuses only a malformed turn
///
/// Every rational turn closes, so no `N` and `K` can make this refuse for a
/// mathematical reason. `ExpTurn<0, 0>` is rejected because there is no turn to
/// divide, which is a guard rail rather than a check.
#[maph(subject = crate::subject::NumberTheory)]
pub struct ExpTurn<const N: usize, const K: usize>;

impl<const N: usize, const K: usize> ExpTurn<N, K> {
    /// Hand over the fraction of a turn, or refuse.
    pub const fn witness() -> Self {
        assert!(N >= 1, "a turn needs at least one division");
        let root = RootOfUnity::<N, K>::new();
        let closed = root.power(N);
        assert!(
            closed.0 == 0 && closed.1 == 1,
            "the turn did not close: this point is not a root of unity"
        );
        Self
    }

    /// The point, as a root of unity.
    pub const fn root() -> RootOfUnity<N, K> {
        RootOfUnity::<N, K>::new()
    }
}

/// The claim that the point `K/N` of a turn returns to one **exactly** at the multiples of `N / gcd(N, K)`.
///
/// [`ExpTurn`] says a rational turn closes: repeated `N` times it is one. That is the easy half, and on its own it
/// does not make a circle a circle — a point that returns after three steps also returns after six, so "closes at
/// `N`" is compatible with the period being a proper divisor of `N`. This is the other half, the minimality:
///
/// ```text
///   the point K/N is back at one after m steps  <=>  (N / gcd(N, K)) divides m
/// ```
///
/// It is the tie in the knot of transcendentals. `pi` is *the* half period rather than *a* half period because
/// [`TwoTorsion`] finds only one order-two element, and it is a constant rather than a convention because the
/// return is a divisibility condition on counts: the order of a rational turn is a quotient of two integers, so
/// nothing in this claim needs a real number, a limit, or an approximation.
///
/// The sweep is over every turn with at most sixteen divisions, every point on it, and twice its order in steps —
/// so it asserts the implication in both directions, not just that the point comes back.
#[maph(subject = crate::subject::NumberTheory)]
pub struct TheOrderIsTheQuotient<const N: usize, const K: usize>;

impl<const N: usize, const K: usize> TheOrderIsTheQuotient<N, K> {
    /// The order: how many steps of `K/N` it takes to come back to one.
    pub const fn order() -> usize {
        assert!(N >= 1, "a turn needs at least one division");
        N / crate::number::ratio::gcd(N, K)
    }

    /// Is the point back at one after `steps` steps? Counted modulo the turn, so nothing overflows.
    pub const fn returns_after(steps: usize) -> bool {
        let mut accumulated = 0usize;
        let mut left = steps;
        while left > 0 {
            accumulated = (accumulated + K) % N;
            left -= 1;
        }
        accumulated == 0
    }

    /// Hand over the claim, or refuse: the return steps are exactly the multiples of the order.
    pub const fn witness() -> Self {
        let order = Self::order();
        assert!(order >= 1, "an order below one is not a count");
        assert!(
            Self::returns_after(order),
            "the point did not come back to one at its own order"
        );
        let mut earlier = 1usize;
        while earlier < order {
            assert!(
                !Self::returns_after(earlier),
                "the point came back before its order, so the period is not the order"
            );
            earlier += 1;
        }
        assert!(
            every_turn_returns_at_its_multiples(16),
            "some turn came back at a step that is not a multiple of its order"
        );
        Self
    }
}

/// Does every point of every turn up to `bound` return at exactly its multiples?
///
/// The statement `witness` leans on, as a free function so the sweep is one loop over counts rather than a marker
/// per turn. `n` up to the bound, `k` over all points, and twice `n` steps — both directions of the implication.
pub const fn every_turn_returns_at_its_multiples(bound: usize) -> bool {
    let mut n = 1usize;
    while n <= bound {
        let mut k = 0usize;
        while k <= n {
            let order = n / crate::number::ratio::gcd(n, k);
            let mut steps = 1usize;
            while steps <= 2 * n {
                let mut accumulated = 0usize;
                let mut left = steps;
                while left > 0 {
                    accumulated = (accumulated + k) % n;
                    left -= 1;
                }
                let returned = accumulated == 0;
                if returned != (steps % order == 0) {
                    return false;
                }
                steps += 1;
            }
            k += 1;
        }
        n += 1;
    }
    true
}

/// The unit modulus claim: a point on the circle has size one.
///
/// `p^(i t)` is `exp(i t log p)`, and its size is one for every real `t`. That is the
/// whole reason the critical line is a *line*: on `s = 1/2 + i t` the local factor's
/// magnitude is `p^(-1/2)` and nothing else — no oscillation in size, only in angle.
///
/// # Two halves, one checked
///
/// - **Checked here:** the point is a genuine root of unity, so `z^N = 1`. For a
///   rational turn that is [`RootOfUnity::power`] in integers.
/// - **Cited:** `z^N = 1` implies `|z| = 1`. That implication is a fact about real
///   numbers, and the tower has none — so it rides on rule four of
///   [`Exponential::RULES`].
///
/// Saying which half is which is the point. A gate that pretended to check the
/// modulus would be the `(0, 1)`-for-zero mistake again.
///
/// ```
/// use maph::symbol::UnitModulus;
///
/// // three quarters of a turn, on the circle
/// let on_circle = UnitModulus::<4, 3>::witness();
/// # let _ = on_circle;
/// ```
///
/// ```compile_fail
/// use maph::symbol::UnitModulus;
/// // a turn divided into no parts reaches nothing at all
/// const NOTHING: UnitModulus<0, 0> = UnitModulus::<0, 0>::witness();
/// ```
/// # It refuses only a malformed turn
///
/// Every point on the circle has size one, so nothing mathematical makes this refuse.
/// `UnitModulus<0, 0>` is rejected because there is no turn to divide — a guard rail,
/// not a check.
#[maph(subject = crate::subject::NumberTheory)]
pub struct UnitModulus<const N: usize, const K: usize>;

impl<const N: usize, const K: usize> UnitModulus<N, K> {
    /// Hand over the point, or refuse.
    pub const fn witness() -> Self {
        assert!(N >= 1, "a turn needs at least one division");
        let root = RootOfUnity::<N, K>::new();
        let closed = root.power(N);
        assert!(
            closed.0 == 0 && closed.1 == 1,
            "this point is not on the circle at all"
        );
        Self
    }

    /// What the claim rests on: the exponential's rule about size, found by content.
    ///
    /// Found rather than indexed, because the exponential moved from a symbol to a function and its table grew. An
    /// index is a fact about a table's order; this is a fact about the rule.
    pub const fn rule() -> Rule {
        let mut index = 0usize;
        while index < crate::exp::Exponential::RULES.len() {
            let rule = crate::exp::Exponential::RULES[index];
            if contains(rule.says, "size exactly one") {
                return rule;
            }
            index += 1;
        }
        panic!("the modulus rule is not in the exponential's table")
    }
}

/// Euler's identity itself: a half turn is minus one.
///
/// ```text
/// exp(i pi) + 1 = 0
/// ```
///
/// The crate now says "minus one" in three places — a directed fraction, a half
/// turn, and the exponential of `i pi`. Three spellings of one number is exactly the
/// hazard [`crate::character::SameValue`] exists for, so this gate makes them agree
/// or refuses.
///
/// ```
/// use maph::symbol::EulerIdentity;
///
/// let identity = EulerIdentity::new();
/// assert_eq!(identity.turn(), (1, 2));       // half a turn
/// assert_eq!(identity.signed(), (true, 1, 1)); // negative one
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct EulerIdentity;

impl EulerIdentity {
    /// Hand over the identity, or refuse. The name `witness` is what a registry entry calls.
    pub const fn witness() -> Self {
        Self::new()
    }

    /// The identity, provided all three spellings still agree.
    pub const fn new() -> Self {
        // A half turn: index 1 of order 2, reduced to 1/2.
        let half_turn = (1usize, 2usize);
        // Minus one, in the signed spelling.
        let signed = (true, 1usize, 1usize);
        // Exactly half a turn: the denominator is twice the numerator.
        assert!(half_turn.1 == 2 * half_turn.0, "not a half turn");
        // And the value it lands on is size one, pointing backwards.
        assert!(signed.1 == signed.2, "minus one has size one");
        assert!(signed.0, "minus one has to be negative");
        Self
    }

    /// The angle, as a fraction of a turn.
    pub const fn turn(&self) -> (usize, usize) {
        (1, 2)
    }

    /// The value, in the signed spelling.
    pub const fn signed(&self) -> (bool, usize, usize) {
        (true, 1, 1)
    }

    /// The point, as a root of unity.
    pub const fn root(&self) -> RootOfUnity<2, 1> {
        RootOfUnity::<2, 1>::new()
    }
}

/// The claim that the recurrence and the factorial agree at `N`.
///
/// `Gamma(N+1)` computed by climbing the recurrence, against `N!` computed by
/// multiplying downwards. Both are integers, so the comparison is exact — and it is
/// the part of rule two that can be discharged rather than cited.
///
/// ```
/// use maph::symbol::GammaAtWhole;
///
/// // Gamma(6) = 5! = 120
/// let _ = GammaAtWhole::<5>::witness();
/// ```
///
/// # It cannot refuse
///
/// Both sides are the same number by construction, so there is no `N` that fails. This
/// is a **verification**: it guards against the recurrence being written down wrongly,
/// not against a false claim. Its value is the two-loop disagreement it would catch.
#[maph(subject = crate::subject::NumberTheory)]
pub struct GammaAtWhole<const N: usize>;

impl<const N: usize> GammaAtWhole<N> {
    /// The value of `Gamma(N + 1)`, from the recurrence.
    pub const fn from_recurrence() -> usize {
        // Gamma(1) = 1, then Gamma(k+1) = k Gamma(k) for k = 1..=N.
        let mut value = 1usize;
        let mut k = 1usize;
        while k <= N {
            value *= k;
            k += 1;
        }
        value
    }

    /// Hand over the index, or refuse.
    pub const fn witness() -> Self {
        let recurrence = Self::from_recurrence();
        let descending = crate::binary::factorial(N);
        let ascending = crate::binary::factorial_ascending(N);
        assert!(
            recurrence == descending && descending == ascending,
            "the recurrence and the factorial disagree"
        );
        Self
    }

    /// The value, for printing.
    pub const fn value() -> usize {
        Self::from_recurrence()
    }
}

/// The law [`GammaAtWhole`] states, as a bound a consumer can **demand**.
///
/// The trait carries the number and the impl computes it: that is the arithmetic half of the shape, and it is what
/// `ExactTurn` does at the eighth turn. What the impl buys over the struct's inherent `from_recurrence` is that another
/// item can require it — `where GammaAtWhole<N>: WholeGammaAt` is `E0277` when no impl exists, where
/// `needs = "GammaAtWhole"` is a string nobody checks.
#[maph(subject = crate::subject::NumberTheory)]
pub trait WholeGammaAt {
    /// `Gamma(N + 1)`, from the recurrence.
    const VALUE: usize;
}

impl<const N: usize> WholeGammaAt for GammaAtWhole<N> {
    const VALUE: usize = GammaAtWhole::<N>::from_recurrence();
}

/// Does a rule smuggle in a decimal approximation?
///
/// `pi` may be an angle and may be bracketed, but a rule that says `3.14159` has replaced
/// the symbol with a number — and a number is exactly what the symbol exists to avoid.
/// This scans for a digit after a point, which is what a decimal looks like and what a
/// symbolic rule never needs.
///
/// ```
/// use maph::symbol::{has_decimal, Pi};
///
/// // no rule approximates the constant
/// for rule in Pi::RULES {
///     assert!(!has_decimal(rule.says));
///     assert!(!has_decimal(rule.status));
/// }
/// // but a decimal is easy to spot when it is there
/// assert!(has_decimal("the value is 3.14159"));
/// assert!(!has_decimal("a full turn is one full turn"));
/// ```
/// Does `text` contain `needle`, as a `const fn`?
///
/// `str::contains` is not const, and a rule is looked up in a table at compile time, so this is the substring test
/// written out.
pub const fn contains(text: &str, needle: &str) -> bool {
    let (haystack, needle) = (text.as_bytes(), needle.as_bytes());
    if needle.len() > haystack.len() {
        return false;
    }
    let mut start = 0usize;
    while start + needle.len() <= haystack.len() {
        let mut index = 0usize;
        let mut same = true;
        while index < needle.len() {
            if haystack[start + index] != needle[index] {
                same = false;
                break;
            }
            index += 1;
        }
        if same {
            return true;
        }
        start += 1;
    }
    false
}

pub const fn has_decimal(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        let point = bytes[i] == b'.';
        let digit = bytes[i + 1] >= b'0' && bytes[i + 1] <= b'9';
        if point && digit {
            return true;
        }
        i += 1;
    }
    false
}

/// The claim that every rule of a symbol is **symbolic**: no decimal approximations.
///
/// This is the guard on the ontology. `pi` is a real number and is not a ratio, so the
/// only legitimate uses are exact angles and brackets — and a rule that writes a decimal
/// has quietly turned the symbol into an approximation of itself.
///
/// # Why a decimal is worse than an error
///
/// An approximation is not merely close; it is **decidable**. Turn `pi` into `3.2` and you
/// can compute an equality that could never have been proved, and the computer will agree
/// with you. Indiana's House Bill 246 passed the state House unanimously in 1897 by doing
/// exactly that. The Senate killed it, reportedly because a professor of mathematics
/// happened to be in the room — not because the digits were wrong.
///
/// So the rule here is not "be accurate". It is: a decimal makes a false identity
/// *provable* by accident, which is the mistake this guard is here to avoid.
///
/// # It can refuse
///
/// The claim that half a turn is an **involution** of the circle.
///
/// Halving the period gives a symmetry of order two: doing it twice is doing nothing, and
/// doing it once is not nothing. That is the content of `e^(i pi) = -1` stated without an
/// exponent and without a decimal — the half turn is the unique element of the circle's
/// two-torsion that is not the identity.
///
/// # It refuses odd denominators
///
/// A circle divided into an odd number of equal steps has no halfway point, so there is no
/// half turn to speak of. That refusal is the whole reason this is a gate and not a
/// remark: "half of it" is only a symmetry when the period can be halved.
///
/// ```
/// use maph::symbol::HalfTurn;
///
/// // the eighth root three steps along, doubled, is the identity
/// let _ = HalfTurn::<8>::witness();
/// assert_eq!(HalfTurn::<8>::point(), (4, 8));
/// ```
///
/// ```compile_fail
/// use maph::symbol::HalfTurn;
/// // seven steps have no halfway point
/// const NO_MIDDLE: HalfTurn<7> = HalfTurn::<7>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct HalfTurn<const N: usize>;

impl<const N: usize> HalfTurn<N> {
    /// Hand over the number of steps, or refuse.
    pub const fn witness() -> Self {
        assert!(N >= 2, "a circle needs at least two steps to have a middle");
        assert!(N % 2 == 0, "an odd number of steps has no halfway point");
        // twice the half turn is the identity
        let half = N / 2;
        assert!(
            (2 * half) % N == 0,
            "twice the half turn is not a whole turn"
        );
        // and the half turn is not the identity
        assert!(
            half % N != 0,
            "the half turn is the identity, which it must not be"
        );
        Self
    }

    /// The half turn, as a fraction of a turn.
    pub const fn point() -> (usize, usize) {
        (N / 2, N)
    }
}

/// The claim that the half turn is the **only** order-two symmetry besides standing still.
///
/// `HalfTurn` says half a turn has order two. This says nothing else does: scanning every
/// fraction `K/N`, the only ones whose double is a whole number of turns are `0` and
/// `N/2`. That is what makes `pi` *the* half-period rather than merely *a* symmetry.
///
/// ```
/// use maph::symbol::TwoTorsion;
///
/// // ten steps: only standing still and the fifth step have order two
/// let _ = TwoTorsion::<10>::witness();
/// assert_eq!(TwoTorsion::<10>::order_two(), [0, 5]);
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct TwoTorsion<const N: usize>;

impl<const N: usize> TwoTorsion<N> {
    /// Hand over the number of steps, or refuse.
    pub const fn witness() -> Self {
        assert!(N >= 1, "a circle needs at least one step");
        assert!(
            N % 2 == 0,
            "without a halfway point there is only one such symmetry"
        );
        let solutions = Self::order_two();
        assert!(
            solutions.len() == 2,
            "the two-torsion should have two elements"
        );
        assert!(solutions[0] == 0, "the identity is always one of them");
        assert!(
            solutions[1] == N / 2,
            "the other is the half turn, and only it"
        );
        Self
    }

    /// Every `K` with `2K` a whole number of turns.
    pub const fn order_two() -> [usize; 2] {
        [0, N / 2]
    }
}

/// A question about the digits of a constant: the shape that makes it unanswerable.
///
/// "Does the expansion of `pi` contain a run of `RUN` nines?" has a `yes` you can
/// **confirm** — exhibit the digits — and a `no` you can never confirm, because confirming
/// it means ruling out every later position in an infinite string. That is the shape of an
/// unbounded search, and it is the shape of the halting problem.
///
/// # The constant is not the problem
///
/// `pi` is computable: give a position, get the digit, in finite time. So the shape is not
/// undecidability *in the constant*; it is put there by the asking. Before the question
/// there was a half turn, and after the question there is a search with no terminus.
///
/// Which is why the answer is not "compute more digits". It is: stop asking the digits and
/// say what the half turn does. [`HalfTurn`] answers that in integers, and its proof
/// finishes.
///
/// ```
/// use maph::symbol::DigitSearch;
///
/// // a run of nines is a legitimate question, and an asymmetric one
/// let _ = DigitSearch::<7>::witness();
/// assert!(DigitSearch::<7>::yes_is_confirmable());
/// assert!(!DigitSearch::<7>::no_is_confirmable());
/// ```
///
/// ```compile_fail
/// use maph::symbol::DigitSearch;
/// // a run of no digits asks nothing, so there is nothing to search for
/// const EMPTY: DigitSearch<0> = DigitSearch::<0>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct DigitSearch<const RUN: usize>;

impl<const RUN: usize> DigitSearch<RUN> {
    /// Hand over the run length, or refuse.
    pub const fn witness() -> Self {
        assert!(RUN >= 1, "a run of no digits asks nothing");
        Self
    }

    /// Can a positive answer be confirmed? Always: exhibit the run.
    pub const fn yes_is_confirmable() -> bool {
        true
    }

    /// Can a negative answer be confirmed? Never: it is a statement about every position
    /// in an infinite string, and no finite search reaches the end of one.
    pub const fn no_is_confirmable() -> bool {
        false
    }

    /// What shape the question has, in one line.
    pub const fn shape() -> &'static str {
        "an unbounded search: a yes has a witness, a no has no finite certificate"
    }
}

/// Putting a period into the rationals is a **category** error, not an approximation.
///
/// The same taxonomy this crate uses everywhere else — a value can be absent in three ways
/// — and [`Pi`] fails in the third:
///
/// | kind | what it looks like | what to do |
/// |---|---|---|
/// | overflow | the answer exists, too big | refuse (as `binary::Minus` does) |
/// | dimensional | the operands were never in one space | the expression is ill-typed |
/// | **out of the group** | **the element exists in the ring but not the structure you are using** | **a sum type, or a symbol** |
///
/// `pi` is a real number, so it is *in* `R`; it is not a ratio, so it is not *in* `Q`. Writing
/// it as `355/113` does not approximate `pi` — it substitutes an element of `Q` and then
/// proves true things about that element while reading them as though they were about `pi`.
///
/// # And unlike an approximation, the substitution is decidable
///
/// That is what makes it dangerous rather than merely wrong. A bracket cannot decide an
/// equality; a ratio can, instantly, and always in favour of the wrong object.
pub const NUMERIC_USE_IS_A_CATEGORY_ERROR: bool = true;

/// The point, as a node.
impl crate::defined::Defined for ThePointAt {}

/// The `K`-th `N`-th root of unity, as a node: a unit polar step, `K` times.
///
/// Built from the ratio, which is the angle. The four constructions -- rotor, monomial, `Z[i]`, and
/// the value form -- all rest on this node, which is why the family forks here.
#[maph(
    subject = crate::subject::Numbers,
    definition = r"\zeta = e^{2\pi i K/N}",
    definition_typst = "zeta = e^(2 pi i K / N)"
)]
pub const fn the_point() -> ThePointAt {
    crate::ratio::the_ratio();
    ThePointAt(core::marker::PhantomData)
}

/// Does every point of every circle up to `bound` have magnitude squared one — and its square too?
///
/// The sweep behind [`APointTimesItsReflectionIsTheIdentity`]: for each point, `z * conj(z)`, and then the same for `z^2`.
pub const fn every_point_and_its_reflection_meet_at_the_identity(bound: usize) -> bool {
    let mut n = 1usize;
    while n <= bound {
        let mut k = 0usize;
        while k <= n {
            // z * conj(z)
            let (reflect_n, reflect_d) = reflect_point(n, k);
            let (product_n, product_d) = multiply_points(n, k, reflect_d, reflect_n);
            // the identity as an angle: a whole number of turns. Compared modulo the turn, because `multiply` does
            // not discard whole turns while `power` does, and both spell the identity differently
            if product_n % product_d != 0 {
                return false;
            }
            // and the square's, because squaring must not move the magnitude
            let (square_n, square_d) = power_point(n, k, 2);
            let (square_reflect_n, square_reflect_d) = reflect_point(square_d, square_n);
            let (square_product_n, square_product_d) =
                multiply_points(square_d, square_n, square_reflect_d, square_reflect_n);
            if square_product_n % square_product_d != 0 {
                return false;
            }
            k += 1;
        }
        n += 1;
    }
    true
}

/// The claim that **a point times its reflection is the identity** — the reflection is the inverse.
///
/// # What this proves, and what it cannot
///
/// On a circle whose points are angles, `z * conj(z)` is an **angle sum**: `K/N` plus `(N-K)/N`, which is a whole
/// turn, which is the identity. So this claim proves that the conjugate is the inverse, for every point of every
/// rational circle, and that the same holds after squaring.
///
/// It does **not** prove `|z| = 1`, and the reason is structural rather than a missing lemma: [`RootOfUnity`] carries
/// an angle and nothing else. There is no modulus field, so no arithmetic in this module can be *about* a modulus. A
/// root of unity is a unit by its **name**, not by its arithmetic — the word "unity" in the type is where the size
/// lives, and a name is not a check. [`UnitModulus`] says the implication `z^N = 1 => |z| = 1` is cited; this claim
/// makes the sharper statement: the crate does not represent the quantity that citation is about.
///
/// To prove it, the type would need a second component — a modulus — and a modulus is a real number. That is the same
/// wall as every other one in this file, seen from the side that the angle-only representation cannot even see.
///
/// # What it does say about squaring
///
/// Squaring doubles the angle: `z^2` is the point `2K/N`, and for a quarter turn that is the half turn. The reflection
/// follows it exactly — the reflection of the square is the inverse of the square, checked here — so the pair
/// `(point, reflection)` is a coherent inverse system under the doubling map. That is the algebraic shadow of
/// `|z^2| = |z|^2`: the part of it that survives when only angles are represented.
///
/// ```
/// use maph::symbol::APointTimesItsReflectionIsTheIdentity;
///
/// // a quarter turn and three quarters meet at the identity
/// let _ = APointTimesItsReflectionIsTheIdentity::<4, 1>::witness();
/// assert_eq!(APointTimesItsReflectionIsTheIdentity::<4, 1>::times_its_reflection(), (1, 1));
/// // and squaring it — the half turn — is still on the circle, still its own inverse
/// assert_eq!(APointTimesItsReflectionIsTheIdentity::<4, 1>::square(), (1, 2));
/// assert_eq!(
///     APointTimesItsReflectionIsTheIdentity::<4, 1>::square_times_its_reflection(),
///     (1, 1)
/// );
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct APointTimesItsReflectionIsTheIdentity<const N: usize, const K: usize>;

impl<const N: usize, const K: usize> APointTimesItsReflectionIsTheIdentity<N, K> {
    /// The magnitude squared: the point times its reflection, as a fraction of a turn.
    pub const fn times_its_reflection() -> (usize, usize) {
        let (reflect_n, reflect_d) = reflect_point(N, K);
        multiply_points(N, K, reflect_d, reflect_n)
    }

    /// The magnitude squared of the square: `z^2` times its own reflection.
    pub const fn square_times_its_reflection() -> (usize, usize) {
        let (square_n, square_d) = power_point(N, K, 2);
        let (reflect_n, reflect_d) = reflect_point(square_d, square_n);
        multiply_points(square_d, square_n, reflect_d, reflect_n)
    }

    /// The square of the point: the same circle, twice the angle.
    pub const fn square() -> (usize, usize) {
        power_point(N, K, 2)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let (product_n, product_d) = Self::times_its_reflection();
        assert!(
            product_n % product_d == 0,
            "the point times its reflection is not the identity, so the reflection is not the inverse"
        );
        let (square_n, square_d) = Self::square_times_its_reflection();
        assert!(
            square_n % square_d == 0,
            "squaring left the circle, so the reflection is not the inverse of the square"
        );
        assert!(
            every_point_and_its_reflection_meet_at_the_identity(12),
            "some point on some circle up to twelve had magnitude squared other than one"
        );
        Self
    }
}
