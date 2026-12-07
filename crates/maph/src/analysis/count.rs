//! The zero-counting function, `N(T)`, as a **shape**.
//!
//! The toolbox has named `N(T)` since the graph was built — it is a tool, `part`, waiting on `re log` and the
//! argument principle — but nothing in the crate *was* `N(T)`. This is the node: what it takes (a height), what it
//! gives back (a count), and the rules that define it.
//!
//! # Why the body is `todo!()`
//!
//! Counting the zeros of zeta up to a height is not arithmetic the tower can do: the count depends on where the zeros
//! are, and where the zeros are is the hypothesis. A body that returned a number would be asserting an evaluation that
//! does not exist, so it is `todo!()` and the definition lives in [`ZeroCount::RULES`].
//!
//! # What the shape buys
//!
//! Two of its rules name claims the crate already has. A count is bounded by a second moment (`Markov's inequality,
//! exactly`, in [`crate::moment`]), and a count of zeros inside a contour is a winding number (the argument principle,
//! in [`crate::argument`]). Those are the two places the crate can already say something true about `N`, and naming
//! them from the node is what makes the tool's `part` an honest word rather than a hope.

use crate::ratio::Ratio;
use core::marker::PhantomData;
use maph_macros::maph;

/// `N(T)`: the number of zeros of zeta with positive imaginary part up to `T`.
#[maph(
    tex = r"N(T)",
    typst = "N(T)",
    subject = crate::subject::NumberTheory,
    definition = r"N(T) = \#\{\rho : \zeta(\rho) = 0,\ 0 < \Im\rho \le T\}",
    definition_typst = "N(T) = # {rho : zeta(rho) = 0, 0 < Im rho <= T}",
    rule(
        "N(T) counts the zeros of zeta with 0 < Im rho <= T",
        "the definition: a count, not an integral",
        ""
    ),
    rule(
        "N(T) never decreases as T grows",
        "a taller cut can only include more zeros, never fewer",
        ""
    ),
    rule(
        "a count is bounded by the second moment over the family",
        "Markov's inequality, exactly: count(t) t t <= sum of squares",
        "a_second_moment_bounds_a_count"
    ),
    rule(
        "inside a contour, N is a winding number",
        "the argument principle -- a tool in this crate, not a claim, so this rule is prose",
        ""
    ),
    rule(
        "N(T) is a half of the Riemann-von Mangoldt main term plus the wobble",
        "Riemann (1859); von Mangoldt (1895): N = (T/2pi) log(T/2pi) - T/2pi + 7/8 + S(T)",
        ""
    )
)]
pub const fn zero_count<const P: usize, const Q: usize>(t: Ratio<P, Q>) -> ZeroCountAt<P, Q>
where
    // N = main term + S, so the count is defined by the wobble it contains -- as a bound, not a call
    crate::wobble::WobbleAt<P, Q>: crate::defined::Defined,
{
    let _ = t;
    // a count is bounded by the second moment over the family: that bound is part of what a count is
    let _ = crate::moment::a_second_moment_bounds_a_count();
    ZeroCountAt(PhantomData)
}

impl<const P: usize, const Q: usize> crate::defined::Defined for ZeroCountAt<P, Q> {}

/// The count at a height, with the one thing the crate decides exactly: whether the height is in the domain.
impl<const P: usize, const Q: usize> ZeroCountAt<P, Q> {
    /// Is `T` a height `N(T)` is defined at?
    ///
    /// The count runs over the zeros with `0 < Im rho <= T`, so a height at or below zero counts nothing and is not
    /// a height. `P/Q` is positive exactly when `P > 0`.
    pub const fn in_domain() -> bool {
        P > 0
    }
}
