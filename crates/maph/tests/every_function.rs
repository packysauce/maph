//! Functions that nothing used to call.
//!
//! `cargo build` says nothing about a function body: `todo!()` is a *runtime* panic, and a `const fn` that nothing
//! evaluates is checked for its shape and for nothing else. That is how this crate carried eight pure `todo!()`
//! functions without a single warning — and why `tests/every_claim.rs` exists for claims.
//!
//! So this file calls every node once. No source scanning, no flag that mirrors what a grep could find: the node either
//! returns or it panics, and the panic is the failure report.
//!
//! # What a call proves, and what it does not
//!
//! That the body returns. Not that it returns a *value* — these are markers, and the number they stand for is in their
//! rules. A transcendental returning `at` is the correct answer here; a transcendental panicking is a stub.

use maph::character::ModFour;
use maph::complex::Complex;
use maph::ratio::Ratio;

/// The constants: a turn, a group, a point.
#[test]
fn the_constant_nodes_return() {
    let _ = (maph::symbol::pi(), maph::su3::su3());
}

/// Sine and cosine at a quarter turn, and the exponential they are projections of.
#[test]
fn the_circle_nodes_return() {
    let _ = maph::turn::sine(Ratio::<1, 4>::new());
    let _ = maph::turn::cosine(Ratio::<1, 4>::new());
    let _ = maph::exp::exponential(Ratio::<1, 4>::new());
}

/// The logarithm inverts the exponential, and the gamma factor meets pi.
#[test]
fn the_analytic_nodes_return() {
    let _ = maph::logarithm::logarithm(Ratio::<2, 1>::new());
    let _ = maph::gamma::gamma(Ratio::<1, 1>::new());
}

/// The number-theoretic nodes: zeta at a point, its L-series, and the count of zeros up to a height.
#[test]
fn the_zeta_nodes_return() {
    let _ = maph::zeta::zeta(Complex::<2, 1, 0, 1>::new());
    let _ = maph::lseries::l_series(Complex::<2, 1, 0, 1>::new(), ModFour::new());
    let _ = maph::count::zero_count(Ratio::<10, 1>::new());
    let _ = maph::wobble::wobble(Ratio::<10, 1>::new());
}
