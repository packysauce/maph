//! The gamma function, as a **shape**.
//!
//! `Gamma` is what the exponential and `pi` were missing to state the functional equation: the completed zeta
//! function is `pi^(-s/2) Gamma(s/2) zeta(s)`, and so is its twin for every Dirichlet L-function. Without `Gamma` the
//! equation cannot even be written down.
//!
//! # The body is `todo!()`
//!
//! `Gamma` is not a finite expression of anything the tower holds: at a whole number it is a factorial, and everywhere
//! else it is an integral. So the shape carries the signature and the table carries the definition.
//!
//! # Two of the three rules are checkable
//!
//! The factorial rule is not taken on faith: [`GammaAtWhole`](crate::symbol::GammaAtWhole) runs the recurrence from
//! `Gamma(1) = 1` and compares it against the tower's own factorial, two loops multiplying in opposite orders. The
//! half-integer value is `sqrt(pi)`, which is where `Gamma` and [`Pi`](crate::symbol::Pi) meet -- it names the rule
//! and cites the Gaussian integral, because neither side has a decimal here.

use crate::ratio::Ratio;
use crate::symbol::pi;
use core::marker::PhantomData;
use maph_macros::maph;

/// The gamma function, as a shape: a point on the line in, its gamma as a node.
#[maph(
    tex = r"\Gamma",
    typst = "Gamma",
    subject = crate::subject::NumberTheory,
    definition = r"\Gamma(s) = \int_0^\infty t^{s-1} e^{-t}\,dt",
    definition_typst = "Gamma(s) = integral_0^infinity t^(s-1) e^(-t) dif t",
    rule(
        "Gamma(s + 1) = s Gamma(s)",
        "the defining recurrence, from integration by parts",
        ""
    ),
    rule(
        "Gamma(n + 1) = n factorial for a whole n",
        "the recurrence started at Gamma(1) = 1 -- checked against the tower's factorial, not assumed. The check is \
         `the_whole_point_gamma_is_the_factorial` and the node that calls it is `the_recurrence_shifts_gamma`; this \
         node is about every `s`, so it carries the sentence and not the name"
    ),
    rule(
        "Gamma(1/2) = the square root of pi",
        "the Gaussian integral; this is where Gamma meets pi"
    )
)]
pub const fn gamma<const N: usize, const D: usize>(s: Ratio<N, D>) -> GammaAt<N, D> {
    // the archimedean factor is where gamma meets pi, so it is defined by it
    let _ = (s, pi());
    GammaAt(PhantomData)
}

/// The gamma node at a point, with the one value the crate can compute: a whole number.
impl<const N: usize, const D: usize> GammaAt<N, D> {
    /// Is this a whole number, so that `Gamma` is a factorial?
    ///
    /// `N/D` is whole exactly when `D` divides `N`. That is the domain of the one rule the crate discharges rather
    /// than cites, and it is arithmetic on whole numbers.
    pub const fn is_whole() -> bool {
        D != 0 && N % D == 0
    }
}

impl<const N: usize, const D: usize> crate::defined::Defined for GammaAt<N, D> {}

/// The recurrence and the factorial agree at a whole point, and the dependency is a **bound**.
///
/// `where GammaAtWhole<N>: WholeGammaAt` is the premise: the compiler refuses the call when no impl exists, which is
/// what the string `needs = "GammaAtWhole"` could never do. The arithmetic is the trait's `VALUE` against the tower's
/// `factorial`, so a wrong `from_recurrence` fails here as well as at the claim's own witness.
///
/// Generic, because a sentence about *every* `N` is a `const fn` and its instance is a `const _`. `6` is the window
/// that reaches both loops of the tower's factorial.
#[maph(plain = true, subject = crate::subject::NumberTheory)]
pub const fn the_whole_point_gamma_is_the_factorial<const N: usize>()
where
    crate::symbol::GammaAtWhole<N>: crate::symbol::WholeGammaAt,
{
    assert!(
        <crate::symbol::GammaAtWhole<N> as crate::symbol::WholeGammaAt>::VALUE
            == crate::binary::factorial(N),
        "the recurrence and the factorial disagree at a whole point"
    );
}

const _: () = the_whole_point_gamma_is_the_factorial::<6>();

/// `Gamma(s) Gamma(1 - s) = pi / sin(pi s)`: the reflection formula, which is the half turn read on `Gamma`.
///
/// The symmetry is not new machinery. `Rotor::<1, 1>` is the half turn, the reflection `s -> 1 - s` is what it does,
/// and `the_half_turn_fixes_exactly_the_critical_line` already reads it on a real part. What this node adds is the
/// join: `Gamma`'s symmetry **is** that rotor, so the functional equation's `Lambda(s) = epsilon Lambda(1 - s)` is a
/// reflection rather than a restatement.
///
/// At `s = 1/2` the formula is `Gamma(1/2)^2 = pi / sin(pi/2) = pi`, which is [`GammaAtHalf`] -- so that claim stops
/// being an assertion and becomes one case of this node.
///
/// ```
/// use maph::gamma::the_reflection_formula;
///
/// let _ = the_reflection_formula::<1, 1>();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\Gamma(s)\Gamma(1-s)",
    definition = r"\Gamma(s)\,\Gamma(1-s) = \frac{\pi}{\sin(\pi s)}",
    definition_typst = "Gamma(s) Gamma(1 - s) = pi / sin(pi s)",
    rule(
        "Gamma(1/2) = the square root of pi",
        "the reflection formula at s = 1/2: Gamma(1/2)^2 = pi / sin(pi/2) = pi"
    ),
    rule(
        "the half turn is a reflection",
        "the reflection s -> 1 - s is the half turn, so Gamma's symmetry is the rotor's, not a second kind of mirror",
        "the_half_turn_is_a_reflection"
    ),
    rule(
        "the sine vanishes at whole turns",
        "the denominator sin(pi s): its zeros are Gamma's poles, so the formula carries its own domain",
        "the_sine_vanishes_at_whole_turns"
    ),
    rule(
        "Gamma(n + 1) = n factorial for a whole n",
        "at a whole turn the denominator vanishes and Gamma's value is the factorial's: one set of points, two nodes"
    )
)]
pub const fn the_reflection_formula<const N: usize, const D: usize>() -> TheReflectionFormulaAt<N, D>
where
    GammaAt<N, D>: crate::defined::Defined,
{
    // the reflection in `s -> 1 - s` is the half turn: the same rotor whose fixed set the critical line is
    let _ = crate::rotor::Rotor::<1, 1>::turn();
    // and the two things the formula is built from, asked for by name: the symmetry it is, and the denominator's
    // zeros, which are the poles it must carry
    let _ = crate::turn::the_half_turn_is_a_reflection();
    let _ = crate::symbol::the_sine_vanishes_at_whole_turns();
    TheReflectionFormulaAt(PhantomData)
}

/// `Gamma(s + 1) = s Gamma(s)`: the recurrence, at a point rather than at whole numbers.
///
/// [`GammaAtWhole`] discharges the integer case against the tower's `factorial`; this node is the *shift* itself, and
/// the shift is the only thing that moves a value off the integers and the half. The archimedean factor asks for
/// `Gamma((s + a) / 2)`, which no whole-number rule reaches.
///
/// ```
/// use maph::gamma::the_recurrence_shifts_gamma;
///
/// let _ = the_recurrence_shifts_gamma::<2, 1>();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\Gamma(s+1)",
    definition = r"\Gamma(s+1) = s\,\Gamma(s)",
    definition_typst = "Gamma(s + 1) = s Gamma(s)",
    rule(
        "Gamma(n + 1) = n factorial for a whole n",
        "the recurrence at a whole point: the shift and the factorial are the same step",
        "the_whole_point_gamma_is_the_factorial"
    )
)]
pub const fn the_recurrence_shifts_gamma<const N: usize, const D: usize>()
-> TheRecurrenceShiftsGammaAt<N, D>
where
    GammaAt<N, D>: crate::defined::Defined,
{
    // at a whole point the shift and the factorial are the same step, and this is the node that says so: the
    // recurrence is the claim's, not a second spelling of it
    let _ = crate::binary::factorial_of::<N>();
    the_whole_point_gamma_is_the_factorial::<N>();
    TheRecurrenceShiftsGammaAt(PhantomData)
}

/// The tower does the shift arithmetic that `{N + D}` cannot.
///
/// `Gamma(s + 1)` needs `N + D` in a type position, and `{N + D}` there is `E0658` -- which is why there is no
/// `GammaAt<{N + D}, D>` in this file. The tower is the route around it: `Plus` is a type operator the compiler
/// resolves, `count` reads the result back as a `usize`, and both run while the crate builds. This is the arithmetic
/// a tower-parameterised `GammaAt` would use to express the shift; what it is not is a shift of *this* `GammaAt`,
/// whose parameters are `usize` consts.
///
/// ```
/// use maph::gamma::the_tower_computes_the_shift;
///
/// the_tower_computes_the_shift();
/// ```
#[maph(subject = crate::subject::Numbers)]
fn the_tower_computes_the_shift() {
    use crate::binary::{Plus, count, number};
    // one step of the recurrence, at four points, computed by the tower rather than by `+`
    assert!(count::<<number!(2) as Plus<number!(1)>>::Output>() == 3);
    assert!(count::<<number!(17) as Plus<number!(5)>>::Output>() == 22);
    assert!(count::<<number!(0) as Plus<number!(1)>>::Output>() == 1);
    assert!(count::<<number!(60) as Plus<number!(4)>>::Output>() == 64);
    // and the same numbers read through `Shape`, so the value comes from the type and not from a literal
    assert!(count::<number!(64)>() == 60 + 4);
}
