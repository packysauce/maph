//! Constants known by their rules, never by their decimals.
//!
//! `pi` enters this subject as an **angle**, not as a number: `e^(2 pi i k/n)`, the
//! vanishing of `sin(pi s / 2)`, and the spacing `2 pi / log p` of each Euler
//! factor's lattice. None of those needs 3.14159 — they need the fact that a full
//! turn is one full turn.
//!
//! So `pi` is a marker with rules, and the work is done by exact fractions.

use crate::claims::Claim;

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
pub struct Pi;

impl Pi {
    /// The name, for printing.
    pub const NAME: &'static str = "pi";

    /// What the symbol is allowed to do, and who says so.
    pub const RULES: [Rule; 3] = [
        Rule {
            says: "e^(2 pi i k/n) has exactly n distinct values",
            status: "Euler's formula, applied to the n-th roots of x^n - 1",
        },
        Rule {
            says: "the sum of all n of them is zero, for n > 1",
            status: "the geometric sum: (1 - r^n)/(1 - r) with r^n = 1, r != 1",
        },
        Rule {
            says: "sin(pi k) is zero exactly when k is a whole number",
            status: "the zeros of sine, which are pi times the integers",
        },
    ];
}

/// The `K`-th `N`-th root of unity: `e^(2 pi i K / N)`.
///
/// ```
/// use proofcarry::symbol::RootOfUnity;
///
/// // a quarter turn twice is a half turn, the same as two eighths four times
/// let quarter_twice = RootOfUnity::<4, 2>::new();
/// let eighth_four = RootOfUnity::<8, 4>::new();
/// assert!(quarter_twice.same_as::<8, 4>());
/// assert_eq!(quarter_twice.conjugate(), (2, 4));
/// ```
///
/// ```compile_fail
/// use proofcarry::symbol::RootOfUnity;
/// // there is no zero-th root of unity
/// const NONE: RootOfUnity<0, 0> = RootOfUnity::<0, 0>::new();
/// ```
pub struct RootOfUnity<const N: usize, const K: usize>;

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

    /// The reflection of this root, as a fraction: `(N - K)/N`.
    ///
    /// Conjugation is reflection in the real axis, and on roots of unity it is
    /// just `K -> N - K`.
    pub const fn conjugate(&self) -> (usize, usize) {
        (N - K, N)
    }

    /// The denominator: how many distinct roots there are.
    pub const fn order(&self) -> usize {
        N
    }
}

impl<const N: usize, const K: usize> Copy for RootOfUnity<N, K> {}
impl<const N: usize, const K: usize> Clone for RootOfUnity<N, K> {
    fn clone(&self) -> Self {
        *self
    }
}

/// The claim that the `N`-th roots of unity sum to zero.
///
/// The one non-trivial rule in the table, and the reason characters are
/// orthogonal — the engine behind every `sum over chi` in the theory.
///
/// ```
/// use proofcarry::symbol::RootsSumToZero;
///
/// // the fourth roots cancel pairwise
/// let cancel = RootsSumToZero::<4>::witness();
/// # let _ = cancel;
/// ```
///
/// ```compile_fail
/// use proofcarry::symbol::RootsSumToZero;
/// // there is only one first root, and it is 1, which is not zero
/// const ONE: RootsSumToZero<1> = RootsSumToZero::<1>::witness();
/// ```
pub struct RootsSumToZero<const N: usize>;

impl<const N: usize> RootsSumToZero<N> {
    /// Hand over the cancellation, or refuse.
    pub const fn witness() -> Self {
        assert!(N >= 2, "one root is just 1, which does not sum to zero");
        Self
    }
}

impl<const N: usize> Copy for RootsSumToZero<N> {}
impl<const N: usize> Clone for RootsSumToZero<N> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const N: usize> crate::claims::sealed::Sealed for RootsSumToZero<N> {}
impl<const N: usize> Claim for RootsSumToZero<N> {}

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
/// use proofcarry::symbol::TrivialZero;
///
/// // -2 is the first trivial zero, -4 the next, and so on
/// let first = TrivialZero::<1>::witness();
/// let second = TrivialZero::<2>::witness();
/// # let _ = (first, second);
/// ```
///
/// ```compile_fail
/// use proofcarry::symbol::TrivialZero;
/// // K = 0 would claim zeta(0) is a trivial zero, and it is not: zeta(0) = -1/2
/// const NONE: TrivialZero<0> = TrivialZero::<0>::witness();
/// ```
pub struct TrivialZero<const K: usize>;

impl<const K: usize> TrivialZero<K> {
    /// Hand over the half-turns, or refuse.
    pub const fn witness() -> Self {
        assert!(K >= 1, "the trivial zeros start at -2");
        Self
    }

    /// Which trivial zero this is: `s = -2K`.
    pub const fn height(&self) -> usize {
        2 * K
    }
}

impl<const K: usize> Copy for TrivialZero<K> {}
impl<const K: usize> Clone for TrivialZero<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const K: usize> crate::claims::sealed::Sealed for TrivialZero<K> {}
impl<const K: usize> Claim for TrivialZero<K> {}

/// The logarithm, as a symbol.
///
/// The last transcendental we were avoiding, and the one the Euler product needs:
/// each factor is `p^-s = e^(-s log p)`, so the factor returns to one exactly when
/// `s` has moved by one turn **divided by `log p`** — `2 pi i / log p`.
///
/// Like [`Pi`], it has no value, and the rules are chosen by use.
///
/// # Where the rules come from
///
/// Theorems of the logarithm, assumed here: the homomorphism, the value at one,
/// and injectivity past one. Everything the crate does with `log` is arithmetic
/// that follows from those three sentences.
pub struct Log;

impl Log {
    /// The name, for printing.
    pub const NAME: &'static str = "log";

    /// What the symbol is allowed to do, and who says so.
    pub const RULES: [Rule; 3] = [
        Rule {
            says: "log(ab) = log a + log b",
            status: "the defining property of a logarithm",
        },
        Rule {
            says: "log 1 = 0",
            status: "the previous rule with b = 1, since a * 1 = a",
        },
        Rule {
            says: "log p is not zero once p is past one",
            status: "log is injective, and only 1 has logarithm zero",
        },
    ];
}

/// The claim that a prime's Euler factor returns to one after a single turn.
///
/// `p^-s = 1` exactly when `s` steps by `2 pi i / log p`, so the solutions of one
/// factor form a **vertical lattice** in the plane, spaced by that turn. This is
/// the shape of every local factor in the Euler product, and the reason the
/// Dirichlet series oscillates at pitch `log p`.
///
/// ```
/// use proofcarry::symbol::EulerTurn;
///
/// // the factor for p = 2 has a lattice; the one for p = 1 does not
/// let two = EulerTurn::<2>::witness();
/// assert_eq!(two.prime(), 2);
/// # let _ = two;
/// ```
///
/// ```compile_fail
/// use proofcarry::symbol::EulerTurn;
/// // there is no factor for 1: 1^-s is 1 for every s, so it never returns
/// const NONE: EulerTurn<1> = EulerTurn::<1>::witness();
/// ```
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

impl<const P: usize> Copy for EulerTurn<P> {}
impl<const P: usize> Clone for EulerTurn<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const P: usize> crate::claims::sealed::Sealed for EulerTurn<P> {}
impl<const P: usize> Claim for EulerTurn<P> {}
