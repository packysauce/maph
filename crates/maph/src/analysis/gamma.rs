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
        "the recurrence started at Gamma(1) = 1 -- checked against the tower's factorial, not assumed",
        "GammaAtWhole"
    ),
    rule(
        "Gamma(1/2) = the square root of pi",
        "the Gaussian integral; this is where Gamma meets pi",
        "GammaAtHalf"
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
