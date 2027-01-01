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
//!
//! # The exactness boundary
//!
//! Shift-shaped ops (the phase move and conjugation) only permute and sign the four coordinates, so
//! `f32` vec4 stays exact forever. A general `Q(ζ₈)` product is not shift-shaped: coordinates grow
//! with every multiply and `f32` loses exactness at 2^24. When the product op arrives it wants
//! integer lanes (the walkers already emit 64-bit integer lanes) or modulus normalization.
//!
//! The bounded family is complete by measurement: over all `u, x ∈ [-2, 2]^4` only `0` and the
//! eight roots of unity leave every coordinate bounded — Kronecker's finite shadow. Growth is
//! bracketed too: squaring doubles bit-length (`f32` exact through 4 chained squarings, the `i128`
//! lane through 6), while the slowest non-torsion lane (powers of `1 + sqrt 2`) dies at 19 for
//! `f32` and 89 for `i128`. So the product picks one fixed lane width above the depth its graph
//! actually needs — the mace lesson — not a universal width.

// The constant is the full-precision value a shader should carry, and it is deliberately written as a literal so the
// attribute can render it; a rounded `f32` would change the emitted GLSL.
#![allow(clippy::approx_constant, clippy::excessive_precision)]

use super::{V2, V4, cos, fract, sin, vec2, vec4};
use crate::ir::{
    BlenderNode, CudaNode, MetalNode, Operation, ShaderNode, ToBlenderNode, ToCudaNode,
    ToMetalNode, ToShaderNode, ToWgslNode, WgslNode,
};
use maph_macros::{cuda, cyclotomic, glsl, metal, wgsl};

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

/// The phase move on the ζ₈ basis `1, ζ, ζ², ζ³`: `x ↦ x·ζ = (−a3, a0, a1, a2)`.
///
/// One coordinate shift and one sign — no coordinate is multiplied, so the values stay exact
/// integers and the eight-step orbit closes on the input. `Q(ζ₈)` is the Clifford+T ring, and
/// this is the first pipeline step whose carrier is that ring rather than `f32`.
#[glsl(domain = "the Z[zeta_8] basis 1, z, z^2, z^3; x * zeta_8 = (-a3, a0, a1, a2)")]
#[cuda(domain = "the Z[zeta_8] basis 1, z, z^2, z^3; x * zeta_8 = (-a3, a0, a1, a2)")]
#[wgsl(domain = "the Z[zeta_8] basis 1, z, z^2, z^3; x * zeta_8 = (-a3, a0, a1, a2)")]
#[metal(domain = "the Z[zeta_8] basis 1, z, z^2, z^3; x * zeta_8 = (-a3, a0, a1, a2)")]
pub fn zeta8_phase(a: V4) -> V4 {
    vec4(-a.w, a.x, a.y, a.z)
}

/// The phase move on `Z[ζ_N]`, **generated** from `Φ_N` by `#[cyclotomic]`:
/// the same map as the hand body `zeta8_phase` above when `N = 8`, and the
/// rung-12 map from `Φ_12 = x⁴ − x² + 1` (`(a0, a1, a2, a3) ↦ (−a3, a0, a1 + a3, a2)`).
#[cyclotomic(8)]
pub fn cyclotomic_phase_8(a: V4) -> V4 {
    unreachable!()
}

/// The Galois flip `ζ ↦ ζ⁻¹` on `Z[ζ_N]`, generated from the same `Φ_N`:
/// for `N = 8` this is the hand `zeta8_conjugate` body (`(a0, −a3, −a2, −a1)`).
#[cyclotomic(8)]
pub fn cyclotomic_conjugate_8(a: V4) -> V4 {
    unreachable!()
}

/// The rung-12 phase move from `Φ_12 = x⁴ − x² + 1`.
#[cyclotomic(12)]
pub fn cyclotomic_phase_12(a: V4) -> V4 {
    unreachable!()
}

/// The rung-12 conjugate: `ζ ↦ ζ¹¹ = −ζ⁵ = −ζ·ζ⁴ = ζ·(ζ² − 1)`. Generated.
#[cyclotomic(12)]
pub fn cyclotomic_conjugate_12(a: V4) -> V4 {
    unreachable!()
}

/// The `Cyclotomic8/phase` marker: the shader body above, named for lowering.
pub struct Cyclotomic8Phase;

impl Operation for Cyclotomic8Phase {
    const ALGEBRA: &'static str = "Cyclotomic8";
    const NAME: &'static str = "phase";
}

impl ToShaderNode for Cyclotomic8Phase {
    const NODE: ShaderNode = ShaderNode {
        name: "zeta8_phase",
        node: None,
        root: &GLSL_ZETA8_PHASE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for Cyclotomic8Phase {
    const NODE: WgslNode = WgslNode {
        name: "zeta8_phase",
        node: None,
        root: &WGSL_ZETA8_PHASE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for Cyclotomic8Phase {
    const NODE: BlenderNode = BlenderNode::Group("maph.zeta8_phase");
}

impl ToCudaNode for Cyclotomic8Phase {
    const NODE: CudaNode = CudaNode {
        name: "zeta8_phase",
        node: None,
        root: &CUDA_ZETA8_PHASE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for Cyclotomic8Phase {
    const NODE: MetalNode = MetalNode {
        name: "zeta8_phase",
        node: None,
        root: &METAL_ZETA8_PHASE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

/// Complex conjugation `sigma_7` on the ζ₈ basis: `(a0, −a3, −a2, −a1)`.
///
/// One coordinate permutation with signs — like the phase move, no coordinate is multiplied,
/// so `f32` stays exact forever. It is an involution, and `x * conjugate(x)` lands in
/// `Q(sqrt 2)` with coordinate shape `(c0, c1, 0, −c1)`.
#[glsl(domain = "the Z[zeta_8] basis 1, z, z^2, z^3; sigma_7(x) = (a0, -a3, -a2, -a1)")]
#[cuda(domain = "the Z[zeta_8] basis 1, z, z^2, z^3; sigma_7(x) = (a0, -a3, -a2, -a1)")]
#[wgsl(domain = "the Z[zeta_8] basis 1, z, z^2, z^3; sigma_7(x) = (a0, -a3, -a2, -a1)")]
#[metal(domain = "the Z[zeta_8] basis 1, z, z^2, z^3; sigma_7(x) = (a0, -a3, -a2, -a1)")]
pub fn zeta8_conjugate(a: V4) -> V4 {
    vec4(a.x, -a.w, -a.z, -a.y)
}

/// The `Cyclotomic8/conjugate` marker: complex conjugation, the sigma_7 automorphism.
pub struct Cyclotomic8Conjugate;

impl Operation for Cyclotomic8Conjugate {
    const ALGEBRA: &'static str = "Cyclotomic8";
    const NAME: &'static str = "conjugate";
}

impl ToShaderNode for Cyclotomic8Conjugate {
    const NODE: ShaderNode = ShaderNode {
        name: "zeta8_conjugate",
        node: None,
        root: &GLSL_ZETA8_CONJUGATE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for Cyclotomic8Conjugate {
    const NODE: WgslNode = WgslNode {
        name: "zeta8_conjugate",
        node: None,
        root: &WGSL_ZETA8_CONJUGATE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for Cyclotomic8Conjugate {
    const NODE: BlenderNode = BlenderNode::Group("maph.zeta8_conjugate");
}

impl ToCudaNode for Cyclotomic8Conjugate {
    const NODE: CudaNode = CudaNode {
        name: "zeta8_conjugate",
        node: None,
        root: &CUDA_ZETA8_CONJUGATE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for Cyclotomic8Conjugate {
    const NODE: MetalNode = MetalNode {
        name: "zeta8_conjugate",
        node: None,
        root: &METAL_ZETA8_CONJUGATE,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}
