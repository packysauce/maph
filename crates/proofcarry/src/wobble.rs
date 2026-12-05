//! The wobble, `S(T)`, as a **shape**.
//!
//! `N(T)` is not smooth and `S(T)` is the part of it that is not. Riemann and von Mangoldt split the count into a main
//! term and this:
//!
//! ```text
//! N(T) = (T / 2pi) log(T / 2pi) - T / 2pi + 7/8 + S(T)
//! ```
//!
//! so `S(T) = N(T)` minus the smooth part. It is also, and more usefully, the argument of zeta on the critical line
//! divided by `pi` -- the continuous branch that starts at zero -- which is why it appears wherever a phase does:
//! `Z(t) = e^(i theta(t)) zeta(1/2 + it)` is real exactly when the phase and the wobble cancel.
//!
//! # Why the body is `todo!()`
//!
//! `S(T)` counts where the zeros actually are, so evaluating it is the hypothesis again. The definition lives in
//! [`Wobble::RULES`], and the node's one **edge** points at [`zero_count`](crate::count::zero_count) -- a function
//! resting on a function, which is the shape this node was written to exercise.

use crate::ratio::Ratio;
use proofcarry_macros::function;

/// `S(T)`: the argument of zeta on the critical line, in units of `pi` -- the count's non-smooth part.
#[function(
    tex = r"S(T)",
    typst = "S(T)",
    subject = crate::subject::NumberTheory,
    definition = r"S(T) = \frac{1}{\pi} \arg \zeta\left(\tfrac{1}{2} + iT\right)",
    definition_typst = "S(T) = 1/pi arg zeta(1/2 + i T)",
    rule(
        "N(T) is the smooth main term plus S(T)",
        "Riemann (1859); von Mangoldt (1895): the count minus (T/2pi) log(T/2pi) - T/2pi + 7/8",
        ""
    ),
    rule(
        "S(T) is the argument of zeta at 1/2 + iT, divided by pi",
        "the continuous branch of the argument, normalised to zero at the bottom",
        ""
    ),
    rule(
        "S(T) grows, but only logarithmically, on average",
        "Selberg (1946): the mean square of S is of order log log T",
        ""
    ),
    rule(
        "a large value of S means many zeros off the smoothed count",
        "which is a fluctuation of the count, and the count is bounded by a second moment",
        "ASecondMomentBoundsACount"
    )
)]
pub const fn wobble<const P: usize, const Q: usize>(t: Ratio<P, Q>) -> WobbleAt<P, Q>
where
    // S is the count minus its smooth part, and that is a statement about the shape
    crate::count::ZeroCountAt<P, Q>: crate::defined::Defined,
{
    let _ = t;
    WobbleAt
}

impl<const P: usize, const Q: usize> crate::defined::Defined for WobbleAt<P, Q> {}

/// The wobble at a height, with the same domain question its parent has: a height at or below zero is not one.
impl<const P: usize, const Q: usize> WobbleAt<P, Q> {
    /// Is `T` a height `S(T)` is defined at: strictly positive?
    pub const fn in_domain() -> bool {
        P > 0
    }
}
