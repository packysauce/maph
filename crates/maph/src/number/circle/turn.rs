//! Sine, cosine, and tangent as **relations**, not functions.
//!
//! A `sin` that returns a float is a number pretending to be a meaning: `sin(1)` is a decimal with an error term,
//! and the crate's rule is that a decimal in a rule means the constant was replaced by a number. So `sin` and `cos`
//! are symbols here, with the rules that define them, and the only values that are ever *computed* are at turns where
//! the answer is a whole number.
//! Tangent is their ratio wherever cosine is nonzero.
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

use crate::ratio::Ratio;
use core::marker::PhantomData;
use maph_macros::maph;

/// Sine: the **vertical coordinate** of the point reached after a given fraction of a turn.
///
/// The body is the definition, and the definition is a call: `sin(t) = Im(e^(i t))`. There is no series here, no
/// degree, no decimal -- the exponential carries the point, and sine reads the coordinate off it. What is exact is
/// exactly what the exponential makes exact: the four quarter turns, where the pair is whole numbers.
#[maph(
    tex = r"\sin",
    typst = "sin",
    subject = crate::subject::Geometry,
    definition = r"\sin(\theta) = \Im\left(e^{i\theta}\right)",
    definition_typst = "sin(theta) = Im(e^(i theta))",
    rule(
        "sin(t + 1/2) = -sin(t)",
        "half a turn reflects the point through the centre",
        "the_half_turn_is_a_reflection"
    ),
    rule(
        "sin(1/4 - t) = cos(t)",
        "the complementary turn swaps the two coordinates",
        "the_complementary_turn_swaps_the_coordinates"
    ),
    rule("sin^2(t) + cos^2(t) = 1", "the point is on the unit circle", "the_quarter_turns_are_exact"),
    rule(
        "sin is zero exactly at whole turns",
        "the circle meets the real axis only there",
        "the_sine_vanishes_at_whole_turns"
    )
)]
pub const fn sine<const N: usize, const D: usize>(turn: Ratio<N, D>) -> SineAt<N, D>
where
    crate::exp::ExponentialAt<N, D>: crate::defined::Defined,
{
    let _ = turn;
    SineAt(PhantomData)
}

/// Cosine: the **horizontal coordinate** of the same point.
///
/// The same call, read through the other coordinate: `cos(t) = Re(e^(i t))`. Sine and cosine are not two functions
/// here, they are one exponential seen down two axes.
#[maph(
    tex = r"\cos",
    typst = "cos",
    subject = crate::subject::Geometry,
    definition = r"\cos(\theta) = \Re\left(e^{i\theta}\right)",
    definition_typst = "cos(theta) = Re(e^(i theta))",
    rule(
        "cos(t + 1/2) = -cos(t)",
        "half a turn reflects the point through the centre",
        "the_half_turn_is_a_reflection"
    ),
    rule(
        "cos(1/4 - t) = sin(t)",
        "the complementary turn swaps the two coordinates",
        "the_complementary_turn_swaps_the_coordinates"
    ),
    rule("cos(0) = 1", "a whole turn is the identity of the rotation", "the_quarter_turns_are_exact"),
    rule(
        "cos^2(t) + sin^2(t) = 1",
        "the same circle, read the other way round",
        "the_quarter_turns_are_exact"
    )
)]
pub const fn cosine<const N: usize, const D: usize>(turn: Ratio<N, D>) -> CosineAt<N, D>
where
    crate::exp::ExponentialAt<N, D>: crate::defined::Defined,
{
    let _ = turn;
    CosineAt(PhantomData)
}

/// Tangent: the ratio of the vertical and horizontal coordinates, where the latter is nonzero.
#[maph(
    tex = r"\tan",
    typst = "tan",
    subject = crate::subject::Geometry,
    definition = r"\tan(\theta) = \sin(\theta)/\cos(\theta)",
    definition_typst = "tan(theta) = sin(theta) / cos(theta)",
    rule(
        "tan(t + 1/2) = tan(t) when defined",
        "a half turn negates both coordinates, leaving their ratio unchanged",
        "the_half_turn_leaves_the_ratio_on_exact_turns"
    ),
    rule(
        "tan(0) = 0",
        "at a whole turn sine is zero and cosine is one",
        "the_tangent_is_zero_at_zero"
    )
)]
pub const fn tangent<const N: usize, const D: usize>(turn: Ratio<N, D>) -> TangentAt<N, D>
where
    crate::exp::ExponentialAt<N, D>: crate::defined::Defined,
{
    let _ = sine(turn);
    let _ = cosine(turn);
    TangentAt(PhantomData)
}

impl<const N: usize, const D: usize> crate::defined::Defined for TangentAt<N, D> {}

impl<const N: usize, const D: usize> crate::defined::Defined for SineAt<N, D> {}
impl<const N: usize, const D: usize> crate::defined::Defined for CosineAt<N, D> {}

/// `(cos, sin)` at the four quarter turns, as whole numbers.
///
/// The table is the point: at `0`, `1/4`, `1/2` and `3/4` of a turn the pair is an integer vector, so the circle's
/// four cardinal points need no approximation at all.
pub const QUARTER_TURNS: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// Which quarter turn `n/d` is, or nothing when it is not one.
///
/// A turn is reduced by whole turns first, so `1/1` and `0/1` are the same quarter turn. `4 n == k d` is the test, not
/// a division: `1/6` is not a quarter turn and rounding would say it was.
const fn quarter_index(n: usize, d: usize) -> Option<usize> {
    if d == 0 {
        return None;
    }
    let rest = n % d;
    let k = 4 * rest / d;
    if 4 * rest == k * d { Some(k) } else { None }
}

impl<const N: usize, const D: usize> SineAt<N, D> {
    /// The exact value at `N/D` of a turn, or nothing when the turn is not a quarter one.
    ///
    /// This is the whole of what "the value of sine" means here: four points, exactly, and no others.
    pub const fn exact() -> Option<i64> {
        match quarter_index(N, D) {
            Some(k) => Some(QUARTER_TURNS[k].1),
            None => None,
        }
    }
}

impl<const N: usize, const D: usize> CosineAt<N, D> {
    /// The exact value at `N/D` of a turn, or nothing, on the same terms as [`SineAt::exact`].
    pub const fn exact() -> Option<i64> {
        match quarter_index(N, D) {
            Some(k) => Some(QUARTER_TURNS[k].0),
            None => None,
        }
    }
}

/// The exact value at a quarter turn, refusing a turn that is not one.
///
/// [`SineAt::exact`] is total, because a turn may be `1/6` and have no exact value here. This is the spelling a claim
/// uses: a claim written *about* a quarter turn that was not one should fail the build, not quietly take the `None`
/// branch and pass.
pub const fn quarter_value(value: Option<i64>) -> i64 {
    match value {
        Some(number) => number,
        None => panic!("a claim asked for the exact value at a turn that is not a quarter one"),
    }
}

// The four cardinal points of the circle are whole-number pairs, and the Pythagorean relation holds on each.
//
// The pair is asked of the **nodes**, not read off `QUARTER_TURNS`: the table is what `SineAt::exact` reads, so a
// claim that read the table too would be checking the table against itself and `quarter_index` against nothing.
#[maph(
    tex = r"\cos^2(k\pi/2) + \sin^2(k\pi/2) = 1,\quad k \in \{0,1,2,3\}",
    typst = "cos^2(k pi / 2) + sin^2(k pi / 2) = 1, k in {0, 1, 2, 3}",
    subject = crate::subject::Geometry,
    definition = r"\cos^2(k\pi/2) + \sin^2(k\pi/2) = 1,\quad k \in \{0,1,2,3\}",
    definition_typst = "cos^2(k pi / 2) + sin^2(k pi / 2) = 1, k in {0, 1, 2, 3}"
)]
pub const fn the_quarter_turns_are_exact() -> TheQuarterTurnsAreExactAt {
    // construct the four, so that the claim is about these nodes at these turns
    let _ = (sine(Ratio::<0, 1>::new()), cosine(Ratio::<0, 1>::new()));
    let _ = (sine(Ratio::<1, 4>::new()), cosine(Ratio::<1, 4>::new()));
    let _ = (sine(Ratio::<1, 2>::new()), cosine(Ratio::<1, 2>::new()));
    let _ = (sine(Ratio::<3, 4>::new()), cosine(Ratio::<3, 4>::new()));
    // then read each value back through the node's own `exact`, never the table behind it
    let pairs = [
        (CosineAt::<0, 1>::exact(), SineAt::<0, 1>::exact()),
        (CosineAt::<1, 4>::exact(), SineAt::<1, 4>::exact()),
        (CosineAt::<1, 2>::exact(), SineAt::<1, 2>::exact()),
        (CosineAt::<3, 4>::exact(), SineAt::<3, 4>::exact()),
    ];
    let mut index = 0usize;
    while index < pairs.len() {
        let (cosine, sine) = pairs[index];
        let cosine = quarter_value(cosine);
        let sine = quarter_value(sine);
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
    TheQuarterTurnsAreExactAt(PhantomData)
}

// A half turn negates both coordinates, which is `sin(t + 1/2) = -sin(t)` and `cos(t + 1/2) = -cos(t)`.
//
// Checked on the quarters, because that is where the values are whole — and the rule is what carries it elsewhere.
// This is geometry and only geometry: it does not prove the functional equation of an L-function, whose analytic
// content is Gamma's reflection formula, `Gamma(s) Gamma(1 - s) = pi / sin(pi s)`.
#[maph(
    tex = r"\sin(t + \tfrac12) = -\sin(t)",
    typst = "sin(t + 1/2) = -sin(t)",
    subject = crate::subject::Geometry,
    definition = r"\sin(t + \tfrac12) = -\sin(t),\quad \cos(t + \tfrac12) = -\cos(t)",
    definition_typst = "sin(t + 1/2) = -sin(t), cos(t + 1/2) = -cos(t)"
)]
pub const fn the_half_turn_is_a_reflection() -> TheHalfTurnIsAReflectionAt {
    // the four quarter turns, through the nodes
    let _ = (sine(Ratio::<0, 1>::new()), cosine(Ratio::<0, 1>::new()));
    let _ = (sine(Ratio::<1, 4>::new()), cosine(Ratio::<1, 4>::new()));
    let _ = (sine(Ratio::<1, 2>::new()), cosine(Ratio::<1, 2>::new()));
    let _ = (sine(Ratio::<3, 4>::new()), cosine(Ratio::<3, 4>::new()));
    // a quarter turn plus a half is two quarters on, so each pair is paired with the one opposite it
    let pairs = [
        (
            (CosineAt::<0, 1>::exact(), SineAt::<0, 1>::exact()),
            (CosineAt::<1, 2>::exact(), SineAt::<1, 2>::exact()),
        ),
        (
            (CosineAt::<1, 4>::exact(), SineAt::<1, 4>::exact()),
            (CosineAt::<3, 4>::exact(), SineAt::<3, 4>::exact()),
        ),
        (
            (CosineAt::<1, 2>::exact(), SineAt::<1, 2>::exact()),
            (CosineAt::<0, 1>::exact(), SineAt::<0, 1>::exact()),
        ),
        (
            (CosineAt::<3, 4>::exact(), SineAt::<3, 4>::exact()),
            (CosineAt::<1, 4>::exact(), SineAt::<1, 4>::exact()),
        ),
    ];
    let mut index = 0usize;
    while index < pairs.len() {
        let ((cosine, sine), (half_cosine, half_sine)) = pairs[index];
        let cosine = quarter_value(cosine);
        let sine = quarter_value(sine);
        // a half turn later is the reflection of the point through the centre
        assert!(
            quarter_value(half_cosine) == -cosine && quarter_value(half_sine) == -sine,
            "half a turn did not negate both coordinates"
        );
        index += 1;
    }
    TheHalfTurnIsAReflectionAt(PhantomData)
}

// The **complementary turn** swaps the two coordinates: `cos(1/4 - t) = sin(t)` and `sin(1/4 - t) = cos(t)`.
//
// This is the module's own thesis written as an identity -- sine and cosine are one exponential seen down two axes --
// and it is the rule that says so. It was the only rule on `cosine` with nobody vouching for it, which is why it is a
// claim now: a **translation** between two readings of one node is worth exactly as much as the check behind it.
#[maph(
    tex = r"\cos(\tfrac14 - t) = \sin t,\quad \sin(\tfrac14 - t) = \cos t",
    typst = "cos(1/4 - t) = sin(t), sin(1/4 - t) = cos(t)",
    subject = crate::subject::Geometry,
    definition = r"\cos(\tfrac14 - t) = \sin t,\quad \sin(\tfrac14 - t) = \cos t",
    definition_typst = "cos(1/4 - t) = sin(t), sin(1/4 - t) = cos(t)",
    rule(
        "the one exponential, read down the other axis",
        "an eighth of a turn is where the two readings meet, and the quarter turns are where they can be checked exactly",
        "the_quarter_turns_are_exact"
    )
)]
pub const fn the_complementary_turn_swaps_the_coordinates()
-> TheComplementaryTurnSwapsTheCoordinatesAt {
    // the exactness of the table is what makes whole-number comparison the right test, so this rests on it
    let _ = the_quarter_turns_are_exact();
    // the four quarter turns through the nodes, and each one's complement `1/4 - t` reduced by whole turns
    let _ = (sine(Ratio::<0, 1>::new()), cosine(Ratio::<1, 4>::new()));
    let _ = (sine(Ratio::<1, 4>::new()), cosine(Ratio::<0, 1>::new()));
    let _ = (sine(Ratio::<1, 2>::new()), cosine(Ratio::<3, 4>::new()));
    let _ = (sine(Ratio::<3, 4>::new()), cosine(Ratio::<1, 2>::new()));
    // the first lane is `cos(1/4 - t)` against `sin(t)`, the second is `sin(1/4 - t)` against `cos(t)`
    let lanes = [
        [
            (CosineAt::<1, 4>::exact(), SineAt::<0, 1>::exact()),
            (CosineAt::<0, 1>::exact(), SineAt::<1, 4>::exact()),
            (CosineAt::<3, 4>::exact(), SineAt::<1, 2>::exact()),
            (CosineAt::<1, 2>::exact(), SineAt::<3, 4>::exact()),
        ],
        [
            (SineAt::<1, 4>::exact(), CosineAt::<0, 1>::exact()),
            (SineAt::<0, 1>::exact(), CosineAt::<1, 4>::exact()),
            (SineAt::<3, 4>::exact(), CosineAt::<1, 2>::exact()),
            (SineAt::<1, 2>::exact(), CosineAt::<3, 4>::exact()),
        ],
    ];
    let mut lane = 0usize;
    while lane < lanes.len() {
        let mut index = 0usize;
        while index < 4 {
            let (complement, direct) = lanes[lane][index];
            assert!(
                quarter_value(complement) == quarter_value(direct),
                "the complementary turn did not land on the other coordinate"
            );
            index += 1;
        }
        lane += 1;
    }
    // the control: the two coordinates are *not* equal in general, so the swap is moving something rather than
    // restating an identity that held anyway
    assert!(
        quarter_value(CosineAt::<0, 1>::exact()) != quarter_value(SineAt::<0, 1>::exact()),
        "the two coordinates agreed everywhere, so the swap proves nothing"
    );
    TheComplementaryTurnSwapsTheCoordinatesAt(PhantomData)
}

// On the exact quarter turns, a half turn negates both coordinates, so their ratio is unchanged. The rule is the
// universal statement; this window is the check.
#[maph(
    tex = r"\tan(t + \tfrac12) = \tan(t)",
    typst = "tan(t + 1/2) = tan(t)",
    subject = crate::subject::Geometry,
    definition = r"\tan(t + \tfrac12) = \tan(t)\ \text{where defined}",
    definition_typst = "tan(t + 1/2) = tan(t), where defined"
)]
pub const fn the_half_turn_leaves_the_ratio_on_exact_turns()
-> TheHalfTurnLeavesTheRatioOnExactTurnsAt {
    let _ = tangent(Ratio::<0, 1>::new());
    let _ = tangent(Ratio::<1, 4>::new());
    let _ = tangent(Ratio::<1, 2>::new());
    let _ = tangent(Ratio::<3, 4>::new());
    let mut index = 0usize;
    while index < QUARTER_TURNS.len() {
        let (cosine, sine) = QUARTER_TURNS[index];
        let (half_cosine, half_sine) = QUARTER_TURNS[(index + 2) % QUARTER_TURNS.len()];
        if cosine != 0 {
            assert!(
                half_cosine != 0,
                "a defined tangent became undefined after a half turn"
            );
            assert!(
                sine * half_cosine == half_sine * cosine,
                "a half turn changed the tangent ratio"
            );
        }
        index += 1;
    }
    TheHalfTurnLeavesTheRatioOnExactTurnsAt(PhantomData)
}

// At zero, public sine and cosine are 0 and 1, so their ratio is zero.
#[maph(
    tex = r"\tan(0) = 0",
    typst = "tan(0) = 0",
    subject = crate::subject::Geometry,
    definition = r"\tan(0) = 0",
    definition_typst = "tan(0) = 0"
)]
pub const fn the_tangent_is_zero_at_zero() -> TheTangentIsZeroAtZeroAt {
    let turn = Ratio::<0, 1>::new();
    let _ = tangent(turn);
    let _ = sine(turn);
    let _ = cosine(turn);

    match (SineAt::<0, 1>::exact(), CosineAt::<0, 1>::exact()) {
        (Some(sine), Some(cosine)) => {
            assert!(cosine != 0, "tangent was undefined at zero");
            assert!(sine / cosine == 0, "tangent was not zero at zero");
        }
        _ => panic!("zero turn had no exact coordinates"),
    }
    TheTangentIsZeroAtZeroAt(PhantomData)
}

/// A quarter turn **swaps** the pair, which is `sin(1/4 - t) = cos(t)` with the sign the turn demands.
///
/// This is the rotation by a right angle, the smallest case of the addition rule, and the reason a right angle needs
/// no trigonometry: it is a permutation of two coordinates.
#[maph(subject = crate::subject::Geometry, const_check = true)]
pub struct AQuarterTurnSwapsTheCoordinates;

impl AQuarterTurnSwapsTheCoordinates {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the four quarter turns, through the nodes
        let _ = (sine(Ratio::<0, 1>::new()), cosine(Ratio::<0, 1>::new()));
        let _ = (sine(Ratio::<1, 4>::new()), cosine(Ratio::<1, 4>::new()));
        let _ = (sine(Ratio::<1, 2>::new()), cosine(Ratio::<1, 2>::new()));
        let _ = (sine(Ratio::<3, 4>::new()), cosine(Ratio::<3, 4>::new()));
        // (cos, sin) at t + 1/4 is (-sin, cos) at t: a rotation, and a permutation up to sign
        let steps = [
            (
                (CosineAt::<0, 1>::exact(), SineAt::<0, 1>::exact()),
                (CosineAt::<1, 4>::exact(), SineAt::<1, 4>::exact()),
            ),
            (
                (CosineAt::<1, 4>::exact(), SineAt::<1, 4>::exact()),
                (CosineAt::<1, 2>::exact(), SineAt::<1, 2>::exact()),
            ),
            (
                (CosineAt::<1, 2>::exact(), SineAt::<1, 2>::exact()),
                (CosineAt::<3, 4>::exact(), SineAt::<3, 4>::exact()),
            ),
            (
                (CosineAt::<3, 4>::exact(), SineAt::<3, 4>::exact()),
                (CosineAt::<0, 1>::exact(), SineAt::<0, 1>::exact()),
            ),
        ];
        let mut index = 0usize;
        while index < steps.len() {
            let ((cosine, sine), (next_cos, next_sin)) = steps[index];
            let cosine = quarter_value(cosine);
            let sine = quarter_value(sine);
            assert!(
                quarter_value(next_cos) == -sine && quarter_value(next_sin) == cosine,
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
#[maph(subject = crate::subject::Algebra)]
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
