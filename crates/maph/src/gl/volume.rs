//! Three-dimensional fields: the mathematics a volume plot raymarches.
//!
//! A volume field takes a point in space and returns one scalar. [`gluon`] is a gyroid membrane, damped by a
//! Gaussian envelope: cheap enough to evaluate at every raymarch step, and structured enough that the density has
//! sheets, tunnels, and holes rather than a single blob.

use super::{V3, cos, exp, sin, wgsl};

/// A gyroid membrane in a box: a gluon condensate, as a scalar density.
///
/// The gyroid's isosurface is `sin x cos y + sin y cos z + sin z cos x = 0`; subtracting its absolute value turns the
/// surface into a shell with thickness. The envelope fades the box's corners, so the camera sees the membrane rather
/// than the cube it is clipped to.
#[wgsl]
pub fn gluon(s: V3) -> f32 {
    let gx: f32 = sin(6.0 * s.x) * cos(6.0 * s.y);
    let gy: f32 = sin(6.0 * s.y) * cos(6.0 * s.z);
    let gz: f32 = sin(6.0 * s.z) * cos(6.0 * s.x);
    let g: f32 = (gx + gy + gz) * (1.0 / 3.0);
    let r2: f32 = s.x * s.x + s.y * s.y + s.z * s.z;
    let envelope: f32 = exp(-0.45 * r2);
    let shell: f32 = exp(-12.0 * g * g);
    shell * envelope
}
