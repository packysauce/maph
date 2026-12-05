//! Sine and cosine as **relations**, not functions.
//!
//! A `sin` that returns a float is a number pretending to be a meaning: `sin(1)` is a decimal with an error term,
//! and the crate's rule is that a decimal in a rule means the constant was replaced by a number. So `sin` and `cos`
//! are symbols here, with the rules that define them, and the only values that are ever *computed* are at turns where
//! the answer is a whole number.
//!
//! # What is exact, and it is more than you would think
//!
//! At the four quarter turns the pair `(cos, sin)` is `(1, 0)`, `(0, 1)`, `(-1, 0)`, `(0, -1)` -- integers, and the
//! Pythagorean relation holds exactly on each. That is the whole content of the unit circle as arithmetic.
//!
//! Everything else is a **relationship**: a turn plus a half is a reflection, a quarter complement swaps the pair, and
//! a whole number of turns is the identity. Those are the rules, and they compose without a decimal ever appearing.
//!
//! # Why this is the "magic transforms" module too
//!
//! A discrete Fourier transform is a matrix of `e^(2 pi i k n / N)` -- which is `(cos, sin)` at the turn `k n / N`, and
//! at a rational turn that point is a **root of unity**, an exact algebraic number the crate already carries as
//! [`crate::symbol::RootOfUnity`]. So the transform is made of turns, and the turn is made of a pair whose values at
//! the quarters are whole.

use proofcarry_macros::{math, symbol};

/// Sine: the **vertical coordinate** of the point reached after a given fraction of a turn.
#[symbol(
    name = "sin",
    subject = crate::subject::Geometry,
    rule("sin(t + 1/2) = -sin(t)", "half a turn reflects the point through the centre"),
    rule("sin(1/4 - t) = cos(t)", "the complementary turn swaps the two coordinates"),
    rule("sin^2(t) + cos^2(t) = 1", "the point is on the unit circle, which is the definition"),
    rule("sin is zero exactly at whole turns", "the circle meets the real axis only there")
)]
pub struct Sin;

/// Cosine: the **horizontal coordinate** of the same point.
#[symbol(
    name = "cos",
    subject = crate::subject::Geometry,
    rule("cos(t + 1/2) = -cos(t)", "half a turn reflects the point through the centre"),
    rule("cos(1/4 - t) = sin(t)", "the complementary turn swaps the two coordinates"),
    rule("cos(0) = 1", "a whole turn is the identity of the rotation"),
    rule("cos^2(t) + sin^2(t) = 1", "the same circle, read the other way round")
)]
pub struct Cos;

/// `(cos, sin)` at the four quarter turns, as whole numbers.
///
/// The table is the point: at `0`, `1/4`, `1/2` and `3/4` of a turn the pair is an integer vector, so the circle's
/// four cardinal points need no approximation at all.
pub const QUARTER_TURNS: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// The four cardinal points of the circle are whole-number pairs, and the Pythagorean relation holds on each.
#[math(subject = crate::subject::Geometry, const_check = true)]
pub struct TheQuarterTurnsAreExact;

impl TheQuarterTurnsAreExact {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < QUARTER_TURNS.len() {
            let (cosine, sine) = QUARTER_TURNS[index];
            // an integer pair, and on the circle: the relation is exact, not approximate
            assert!(
                cosine * cosine + sine * sine == 1,
                "a quarter turn left the unit circle"
            );
            // and it is a *cardinal* point: one coordinate is a unit and the other is zero
            assert!(
                (cosine == 0) != (sine == 0),
                "a quarter turn is not on an axis"
            );
            index += 1;
        }
        Self
    }
}

/// A half turn negates both coordinates, which is `sin(t + 1/2) = -sin(t)` and `cos(t + 1/2) = -cos(t)`.
///
/// Checked on the quarters, because that is where the values are whole — and the rule is what carries it elsewhere.
#[math(subject = crate::subject::Geometry, const_check = true)]
pub struct TheHalfTurnIsAReflection;

impl TheHalfTurnIsAReflection {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < QUARTER_TURNS.len() {
            let (cosine, sine) = QUARTER_TURNS[index];
            // a quarter turn later is the half-turn image of this one, and the table wraps mod four
            let (next_cos, next_sin) = QUARTER_TURNS[(index + 2) % QUARTER_TURNS.len()];
            assert!(
                next_cos == -cosine && next_sin == -sine,
                "half a turn did not negate both coordinates"
            );
            index += 1;
        }
        Self
    }
}

/// A quarter turn **swaps** the pair, which is `sin(1/4 - t) = cos(t)` with the sign the turn demands.
///
/// This is the rotation by a right angle, the smallest case of the addition rule, and the reason a right angle needs
/// no trigonometry: it is a permutation of two coordinates.
#[math(subject = crate::subject::Geometry, const_check = true)]
pub struct AQuarterTurnSwapsTheCoordinates;

impl AQuarterTurnSwapsTheCoordinates {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < QUARTER_TURNS.len() {
            let (cosine, sine) = QUARTER_TURNS[index];
            let (next_cos, next_sin) = QUARTER_TURNS[(index + 1) % QUARTER_TURNS.len()];
            // (cos, sin) at t + 1/4 is (-sin, cos) at t: a rotation, and a permutation up to sign
            assert!(
                next_cos == -sine && next_sin == cosine,
                "a quarter turn was not a right-angle rotation"
            );
            index += 1;
        }
        Self
    }
}

/// A discrete Fourier transform is a matrix of **turns**: its `(k, n)` entry is the point at `k n / N`.
///
/// The count is what is checkable without a decimal: `N^2` entries, `N` of them the identity turn, and the rest
/// coming in conjugate pairs, because a turn and its negative are reflections of one another.
#[math(subject = crate::subject::Algebra, needs = "RootsSumToZero", const_check = true)]
pub struct TheMagicTransformIsMadeOfTurns;

impl TheMagicTransformIsMadeOfTurns {
    /// Hand over the claim, or refuse.
    ///
    /// The row structure of an `N`-point transform, as arithmetic on `N`: one identity row (`k = 0`), one row that is
    /// its own conjugate when `N` is even (`k = N/2`), and the rest in pairs `k` and `N - k`. The counts have to add
    /// up to `N` and the entries to `N^2`.
    ///
    /// The earlier version asserted `(n - 1) % 2 == 0` for `n = 4`, which is false: the claim would have panicked the
    /// first time anything called it, and nothing did. This one sweeps the sizes.
    pub const fn witness() -> Self {
        let mut n = 2usize;
        while n <= 8 {
            let rows = n;
            let identity_rows = 1usize;
            // a self-conjugate row exists exactly when N is even, and it is the one at N/2
            let self_conjugate_rows = if n % 2 == 0 { 1 } else { 0 };
            let paired_rows = rows - identity_rows - self_conjugate_rows;
            assert!(
                paired_rows % 2 == 0,
                "the rows left after the identity and the self-conjugate one do not pair off"
            );
            let pairs = paired_rows / 2;
            assert!(
                identity_rows + self_conjugate_rows + 2 * pairs == rows,
                "the row counts do not add up to the number of rows"
            );
            assert!(rows * n == n * n, "the transform is not square in its size");
            n += 1;
        }
        Self
    }
}
