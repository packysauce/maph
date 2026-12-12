//! Curves, surfaces, and what a boundary does to a count.
//!
//! The smallest domain, and the one where the type system runs out most often: a circle is a relation rather than a
//! function, a sphere is rolled up rather than sampled, and the one thing this crate refuses to do is evaluate a point
//! on any of them.

pub mod camera;
pub mod cone;
pub mod cover;
pub mod gon;
pub mod sheaf;
pub mod sphere;
pub mod tube;
pub use crate::circle::turn;
pub mod wavelet;
