//! Three-dimensional fields: the mathematics a volume plot raymarches.
//!
//! A volume field takes a point in space and returns one scalar. [`gyroid`] is the trigonometric gyroid
//! approximation, shelled around its zero set and damped by a Gaussian envelope: cheap enough to evaluate at every
//! raymarch step, and structured enough that the density has sheets, tunnels, and holes rather than a single blob.

use super::{V3, cos, cuda, exp, metal, sin, wgsl};

/// The trigonometric gyroid approximation, as a scalar density.
///
/// `G = (sin 6x cos 6y + sin 6y cos 6z + sin 6z cos 6x) / 3`; `G = 0` is a Fourier approximation to Schoen's
/// gyroid minimal surface. The shell is `exp(-12 G²)`, and the envelope fades the box's corners so the camera sees
/// the membrane rather than the cube it is clipped to.
#[wgsl]
#[metal]
#[cuda]
pub fn gyroid(s: V3) -> f32 {
    let gx: f32 = sin(6.0 * s.x) * cos(6.0 * s.y);
    let gy: f32 = sin(6.0 * s.y) * cos(6.0 * s.z);
    let gz: f32 = sin(6.0 * s.z) * cos(6.0 * s.x);
    let g: f32 = (gx + gy + gz) * (1.0 / 3.0);
    let r2: f32 = s.x * s.x + s.y * s.y + s.z * s.z;
    let envelope: f32 = exp(-0.45 * r2);
    let shell: f32 = exp(-12.0 * g * g);
    shell * envelope
}
