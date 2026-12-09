//! The logarithm, as a **shape**: the other half of the exponential.
//!
//! `log` has no value here and never will -- it is transcendental, and the tower holds no reals. What it has is a
//! shape and a table of rules, and the rules are the ones the Euler product stands on: every factor is
//! `p^-s = e^(-s log p)`, so the factor returns to one exactly when `s` has moved by one turn divided by `log p`.
//!
//! # Why the body is `todo!()`
//!
//! `exp` is the map from turns to points, and its inverse lands on the line rather than on the circle: `log 2` is a
//! real number, and this crate does not have one. A body returning a rational would be about something else. So the
//! body is `todo!()` and the definition lives in [`Logarithm::RULES`], each rule naming the claim that checks it where
//! one does.
//!
//! # The rules that are checked, and the ones that are not
//!
//! Two of the five are arithmetic the crate already does: the homomorphism [`LogsAdd`](crate::log2::LogsAdd) and the
//! inversion [`LogsInvert`](crate::log2::LogsInvert), both exact on brackets over the fats. The value at one, injectivity
//! past one, and finiteness on the positive reals are theorems of analysis with no representation here -- they are
//! prose, and `maph rules` counts them so the assumption stays visible.

use crate::exp::exponential;
use crate::log2::{the_logs_add, the_logs_invert};
use crate::ratio::Ratio;
use core::marker::PhantomData;
use maph_macros::maph;

/// The logarithm, as a shape: a positive magnitude in, its logarithm as a node.
#[maph(
    tex = r"\log",
    typst = "log",
    subject = crate::subject::Analysis,
    definition = r"\log(ab) = \log a + \log b",
    definition_typst = "log(a b) = log(a) + log(b)",
    rule(
        "log(ab) = log a + log b",
        "the defining property of a logarithm: it turns multiplication into addition. Checked on the dyadics, which \
         is where this crate has a logarithm exactly",
        "the_logs_add"
    ),
    rule(
        "log(1/x) = -log x",
        "the first rule with b = 1/x, since the product is one. Checked on the dyadics, same as the first",
        "the_logs_invert"
    ),
    rule(
        "log 1 = 0",
        "the inversion rule with x = 1, since 1 is its own reciprocal",
        "the_logs_invert"
    ),
    rule(
        "log p is not zero once p is past one",
        "log is injective, and only 1 has logarithm zero",
        ""
    ),
    rule(
        "log(e^(i theta)) = i theta",
        "the logarithm inverts the exponential, so the turn comes back out",
        ""
    )
)]
pub const fn logarithm<const N: usize, const D: usize>(x: Ratio<N, D>) -> LogarithmAt<N, D> {
    // the logarithm is the exponential read backwards: the turn whose point is x
    let _ = exponential(x);
    // and the two laws that are arithmetic rather than analysis: on the dyadics the logarithm is an exponent, and
    // the laws are exponent arithmetic. The instances are one each; the rules are what carry the statement.
    the_logs_add::<1, 1>();
    the_logs_invert::<1>();
    LogarithmAt(PhantomData)
}

/// The magnitude has to be positive, and this is the shape saying so.
///
/// `log` of zero and `log` of a negative number are not values the logarithm has, so the shape refuses them rather
/// than the body: a node that can be built at `0` would be a node for something that is not a logarithm.
impl<const N: usize, const D: usize> LogarithmAt<N, D> {
    /// Is the argument in the logarithm's domain: strictly positive?
    pub const fn in_domain() -> bool {
        N > 0
    }
}
