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
        "the defining property of a logarithm: it turns multiplication into addition. Checked on the dyadics, where \
         the logarithm is an exponent and the law is exponent arithmetic",
        "the_dyadic_logarithm_is_the_exponent"
    ),
    rule(
        "log(1/x) = -log x",
        "the first rule with b = 1/x, since the product is one. Checked on the dyadics, same as the first",
        "the_dyadic_logarithm_is_the_exponent"
    ),
    rule(
        "log 1 = 0",
        "the inversion rule with x = 1, since 1 is its own reciprocal",
        "the_dyadic_logarithm_is_the_exponent"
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
    // and the node has a value where the logarithm is an exponent: on the dyadics, which is what the rules rest on
    the_dyadic_logarithm_is_the_exponent();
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

    /// The logarithm when it is a **whole number of doublings**: `(negative, magnitude, 1)` at a dyadic, `None`
    /// everywhere else.
    ///
    /// This is what makes the node a value rather than a name. `log` is transcendental and the tower holds no reals,
    /// so the crate cannot hand back a logarithm in general -- but at `N/D` with both sides a power of two the
    /// logarithm **is** an exponent, exactly, and that is arithmetic on whole numbers:
    ///
    /// ```text
    ///   log(2^k / 2^j) = k - j
    /// ```
    ///
    /// The same window [`SineAt::exact`](crate::turn::SineAt::exact) draws at the quarter turns, drawn where the
    /// logarithm has values instead. `1/3` is a point the node can name and cannot evaluate, and saying so is the
    /// honest answer rather than a decimal.
    ///
    /// ```
    /// use maph::logarithm::LogarithmAt;
    ///
    /// // a half is one doubling down
    /// assert_eq!(LogarithmAt::<1, 2>::exact(), Some((true, 1, 1)));
    /// // eight is three up
    /// assert_eq!(LogarithmAt::<8, 1>::exact(), Some((false, 3, 1)));
    /// // and a third is not a power of two, so it has no value here
    /// assert_eq!(LogarithmAt::<1, 3>::exact(), None);
    /// ```
    pub const fn exact() -> Option<(bool, usize, usize)> {
        let (numerator, denominator) = crate::ratio::reduce(N, D);
        if !numerator.is_power_of_two() || !denominator.is_power_of_two() {
            return None;
        }
        // counted by halving, not by doubling: `log2_of_power` takes an *exponent* and hands it back, so reading it
        // here would be choosing the answer rather than computing it
        let up = crate::binary::bit_length(numerator) - 1;
        let down = crate::binary::bit_length(denominator) - 1;
        if up >= down {
            Some((false, up - down, 1))
        } else {
            Some((true, down - up, 1))
        }
    }
}

/// Is this the logarithm the node claims it is? Field-free, because a tuple's `==` is not a `const fn`.
const fn same_logarithm(value: Option<(bool, usize, usize)>, wanted: (bool, usize, usize)) -> bool {
    match value {
        Some((negative, numerator, denominator)) => {
            negative == wanted.0 && numerator == wanted.1 && denominator == wanted.2
        }
        None => false,
    }
}

/// The logarithm **is** the exponent, exactly, wherever the argument is a power of two.
///
/// Every one of the node's three arithmetic rules is this one statement read differently: `log 1 = 0` is the exponent
/// at `1`, `log(ab) = log a + log b` is exponents adding, and `log(1/x) = -log x` is the sign turning over. Checked on
/// [`LogarithmAt::exact`] -- the node's own value, not a table behind it.
///
/// The control is the fourth assertion: `1/3` is not a power of two, so `exact` refuses it. A claim that only walked
/// the dyadics could not tell "the logarithm is the exponent" from "the logarithm is whatever I return".
#[maph(subject = crate::subject::Analysis)]
fn the_dyadic_logarithm_is_the_exponent() {
    // log 1 = 0, and zero is not negative
    assert!(
        same_logarithm(LogarithmAt::<1, 1>::exact(), (false, 0, 1)),
        "the logarithm of one was not zero"
    );
    // log 2 = 1, log 8 = 3, log(1/2) = -1, log(1/8) = -3
    assert!(
        same_logarithm(LogarithmAt::<2, 1>::exact(), (false, 1, 1)),
        "the logarithm of two was not one"
    );
    assert!(
        same_logarithm(LogarithmAt::<8, 1>::exact(), (false, 3, 1)),
        "the logarithm of eight was not three"
    );
    assert!(
        same_logarithm(LogarithmAt::<1, 2>::exact(), (true, 1, 1)),
        "the logarithm of a half was not minus one"
    );
    assert!(
        same_logarithm(LogarithmAt::<1, 8>::exact(), (true, 3, 1)),
        "the logarithm of an eighth was not minus three"
    );
    // `log(ab) = log a + log b`, as exponents adding: 4 and 8 make 32
    assert!(
        same_logarithm(LogarithmAt::<32, 1>::exact(), (false, 5, 1))
            && same_logarithm(LogarithmAt::<4, 1>::exact(), (false, 2, 1))
            && same_logarithm(LogarithmAt::<8, 1>::exact(), (false, 3, 1)),
        "the exponents did not add"
    );
    // `log(1/x) = -log x`, as the sign turning over: 2 and a half are one turn of the sign apart
    assert!(
        same_logarithm(LogarithmAt::<2, 1>::exact(), (false, 1, 1))
            && same_logarithm(LogarithmAt::<1, 2>::exact(), (true, 1, 1)),
        "inverting did not turn the sign over"
    );
    // the control: a third is not a power of two, so there is no exponent for it
    match LogarithmAt::<1, 3>::exact() {
        Some(_) => panic!("a third was given a logarithm it does not have"),
        None => {}
    }
}
