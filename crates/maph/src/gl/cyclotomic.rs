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

use super::{cos, fract, sin, vec2, V2};
use maph_macros::{glsl, wgsl};

/// `zeta_q^k` as a point on the unit circle, anticlockwise from one.
#[glsl(domain = "the q-th roots of unity")]
#[wgsl(domain = "the q-th roots of unity")]
pub fn root_point(k: f32, q: f32) -> V2 {
    let turn: f32 = 6.283185307179586 * (k / q);
    vec2(cos(turn), sin(turn))
}

/// `sigma_a(zeta^k) = zeta^(a k)`, reduced modulo `q`: the automorphism, drawn.
///
/// A single closed star needs `a` coprime to `q`. The domain says so, because a figure that closes early looks like
/// a shape rather than like a mistake.
#[glsl(domain = "zeta -> zeta^a on the unit circle; a coprime to q is what makes one cycle")]
#[wgsl(domain = "zeta -> zeta^a on the unit circle; a coprime to q is what makes one cycle")]
pub fn galois_point(k: f32, a: f32, q: f32) -> V2 {
    root_point(q * fract((a * k) / q), q)
}
