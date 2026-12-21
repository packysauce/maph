//! Curves, surfaces, and what a boundary does to a count.
//!
//! The smallest domain, and the one where the type system runs out most often: a circle is a relation rather than a
//! function, a sphere is rolled up rather than sampled, and the one thing this crate refuses to do is evaluate a point
//! on any of them.

pub mod camera;
pub mod cone;
pub mod cover;
pub mod curve;

/// Twice the signed area of the triangle `origin, left, right` in a plane.
///
/// This is the one determinant in the domain. The camera's "which side of the ray is a point on" and the
/// crossing counter's "do these two segments straddle each other" are the same arithmetic with different
/// arguments, so they are one function stated once.
pub const fn twice_area(origin: [i64; 2], left: [i64; 2], right: [i64; 2]) -> i64 {
    (left[0] - origin[0]) * (right[1] - origin[1]) - (left[1] - origin[1]) * (right[0] - origin[0])
}
pub mod gon;
pub mod link;
pub mod pencil;
pub mod ray;
pub mod sphere;
pub mod tube;
pub use crate::circle::turn;
pub mod wavelet;
