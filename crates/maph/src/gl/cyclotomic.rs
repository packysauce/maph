//! The `q`-th roots of unity as points, and the Galois action as a permutation of them.
//!
//! This is the one picture in which the automorphism group of a cyclotomic field is *visible*. `sigma_a` sends
//! `zeta^k` to `zeta^(a k)`, so on the regular `q`-gon it multiplies the vertex index -- and coprime `a` walks a
//! single closed star through every vertex.
//!
//! `a` sharing a factor with `q` closes early and draws a different figure, which is exactly why
//! [`crate::gauss::Elem::galois`] refuses that exponent rather than answering it: the refusal and the star closing
//! are the same condition, and [`crate::gauss::the_star_closes_exactly_when_the_exponent_is_coprime`] is that
//! sentence with a build behind it.

// The constant is the full-precision value a shader should carry, and it is deliberately written as a literal so the
// attribute can render it; a rounded `f32` would change the emitted GLSL.
#![allow(clippy::approx_constant, clippy::excessive_precision)]

use super::{V2, cos, fract, sin, vec2};
use maph_macros::{cuda, glsl, metal, wgsl};

/// **τ**, to the precision a `float` can carry: the whole turn the roots are counted in.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub const TAU: f32 = 6.283185307179586;

/// `zeta_q^k` as a point on the unit circle, anticlockwise from one.
#[glsl(domain = "the q-th roots of unity")]
#[cuda(domain = "the q-th roots of unity")]
#[wgsl(domain = "the q-th roots of unity")]
#[metal(domain = "the q-th roots of unity")]
pub fn root_point(k: f32, q: f32) -> V2 {
    let turn: f32 = TAU * (k / q);
    vec2(cos(turn), sin(turn))
}

/// `sigma_a(zeta^k) = zeta^(a k)`, reduced modulo `q`: the automorphism, drawn.
///
/// A single closed star needs `a` coprime to `q`. The domain says so, because a figure that closes early looks like
/// a shape rather than like a mistake.
#[glsl(domain = "zeta -> zeta^a on the unit circle; a coprime to q is what makes one cycle")]
#[cuda(domain = "zeta -> zeta^a on the unit circle; a coprime to q is what makes one cycle")]
#[wgsl(domain = "zeta -> zeta^a on the unit circle; a coprime to q is what makes one cycle")]
#[metal(domain = "zeta -> zeta^a on the unit circle; a coprime to q is what makes one cycle")]
pub fn galois_point(k: f32, a: f32, q: f32) -> V2 {
    root_point(q * fract((a * k) / q), q)
}
