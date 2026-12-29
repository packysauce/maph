//! The analytic half: shapes, limits, and the error terms that come out of them.
//!
//! Nothing here evaluates. A transcendental is a **shape** with rules that name the claims checking them, a limit is a
//! nested family of brackets, and an error term is a bracket on a bit length. The modules that do compute — `euler`,
//! `spectrum`, `moment` — compute in exact integers, which is why they can be evaluated by the compiler at all.

#[cfg(feature = "std")]
pub mod argument;
pub mod bonnet;
pub mod bound;
pub mod calculus;
pub mod circulation;
pub mod contour;
pub mod converge;
pub mod count;
pub mod cut;
pub mod derivative;
pub mod distance;
pub mod eighth;
pub mod error;
pub mod euler;
pub mod redheffer;
// the Weil positivity cone: the f64 float machinery (the cos/sin/exp
// transcendental core) — the std-locked module, per the pebble digest's
// honest note ("WeilCone is Double").
#[cfg(feature = "std")]
pub mod weil;
pub use crate::circle::exp;
pub mod explicit;
pub mod fourier;
pub mod gamma;
pub mod gamma_half;
pub mod gradient;
pub mod gram;
pub mod interval;
pub mod ladder;
pub mod laplacian_claims;
pub mod leibniz;
pub mod lemniscate;
pub mod limit;
pub mod logarithm;
pub mod lseries;
pub mod moment;
pub mod period;
pub mod phase;
pub mod poisson;
pub mod rate;
pub mod region;
pub mod relog;
pub mod rh_map;
pub mod seesaw;
pub mod sheaf;
pub mod spectrum;
pub use crate::circle::symbol;
pub mod wobble;
pub mod zeta;
