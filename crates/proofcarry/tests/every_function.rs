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

use proofcarry::character::ModFour;
use proofcarry::complex::Complex;
use proofcarry::ratio::Ratio;

/// The constants: a turn, a group, a point.
#[test]
fn the_constant_nodes_return() {
    let _ = (proofcarry::symbol::pi(), proofcarry::su3::su3());
}

/// Sine and cosine at a quarter turn, and the exponential they are projections of.
#[test]
fn the_circle_nodes_return() {
    let _ = proofcarry::turn::sine(Ratio::<1, 4>::new());
    let _ = proofcarry::turn::cosine(Ratio::<1, 4>::new());
    let _ = proofcarry::exp::exponential(Ratio::<1, 4>::new());
}

/// The logarithm inverts the exponential, and the gamma factor meets pi.
#[test]
fn the_analytic_nodes_return() {
    let _ = proofcarry::logarithm::logarithm(Ratio::<2, 1>::new());
    let _ = proofcarry::gamma::gamma(Ratio::<1, 1>::new());
}

/// The number-theoretic nodes: zeta at a point, its L-series, and the count of zeros up to a height.
#[test]
fn the_zeta_nodes_return() {
    let _ = proofcarry::zeta::zeta(Complex::<2, 1, 0, 1>::new());
    let _ = proofcarry::lseries::l_series(Complex::<2, 1, 0, 1>::new(), ModFour::new());
    let _ = proofcarry::count::zero_count(Ratio::<10, 1>::new());
    let _ = proofcarry::wobble::wobble(Ratio::<10, 1>::new());
}
