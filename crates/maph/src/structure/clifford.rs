//! Clifford algebra library boundary.
//!
//! This module is the library surface: blades, grades, geometric/wedge/meet/dual products,
//! orientation/reverse and the exact coefficients. It knows nothing about finite permutation
//! groups, Bell scenarios or orbit algorithms. The concrete `Cl(3,0,1)` implementation lives in
//! [`super::pga`]; other Clifford algebras are additional implementations behind this facade.
//!
//! Application code (for example group theory in `search::group` or the bridge in
//! `search::clifford_action`) may depend on this library; this module never depends on it.

pub use super::pga::*;
