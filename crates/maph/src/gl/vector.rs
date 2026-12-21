//! Vector fields: the mathematics a glyph plot samples.
//!
//! A vector field takes a point in space and returns three components. [`abc_flow`] is the ABC flow, a steady
//! solution of Euler's equations whose streamlines are chaotic; it is a good test for a glyph renderer because its
//! direction and speed both vary across the box.

use super::{V3, cos, cuda, metal, sin, vec3, wgsl};

/// The ABC flow with `A = B = C = 1`: `v = (sin z + cos y, sin x + cos z, sin y + cos x)`.
///
/// Arnold–Beltrami–Childress flow. The arrows are the field itself; the magnitude is the speed.
#[wgsl]
#[metal]
#[cuda]
pub fn abc_flow(s: V3) -> V3 {
    vec3(
        sin(s.z) + cos(s.y),
        sin(s.x) + cos(s.z),
        sin(s.y) + cos(s.x),
    )
}
