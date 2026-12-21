//! The phase field, rendered: the potential, its gradient, the fall along it, and the bonnet's frill.
//!
//! Every body here is ordinary Rust that the GPU also runs. The two gradients are `conj F` and `i conj F`, so the
//! claim that they are perpendicular and of equal length is not asserted, it is what the arithmetic does -- and the
//! test module below checks it against an independent finite difference rather than against itself.

use maph_macros::{cuda, glsl, metal, wgsl};

use super::zeta::{
    CUDA_CDIV, CUDA_CLOG, CUDA_PI, CUDA_ZETA, CUDA_ZETA_PRIME, GLSL_CDIV, GLSL_CLOG, GLSL_PI,
    GLSL_ZETA, GLSL_ZETA_PRIME, METAL_CDIV, METAL_CLOG, METAL_PI, METAL_ZETA, METAL_ZETA_PRIME, PI,
    WGSL_CDIV, WGSL_CLOG, WGSL_PI, WGSL_ZETA, WGSL_ZETA_PRIME, cdiv, clog, zeta, zeta_prime,
};
use super::{V2, abs, atan, dot, sin, smoothstep, vec2};

/// The potential `log zeta`: one complex number that carries both readings. Its real part is the brightness and its
/// imaginary part is the direction.
#[glsl(
    node = "log_potential",
    domain = "the principal branch of the complex logarithm of zeta",
    error = "the branch cut of the argument, and the float zeta underneath it"
)]
#[cuda(
    node = "log_potential",
    domain = "the principal branch of the complex logarithm of zeta",
    error = "the branch cut of the argument, and the float zeta underneath it"
)]
#[wgsl(
    node = "log_potential",
    domain = "the principal branch of the complex logarithm of zeta",
    error = "the branch cut of the argument, and the float zeta underneath it"
)]
#[metal(
    node = "log_potential",
    domain = "the principal branch of the complex logarithm of zeta",
    error = "the branch cut of the argument, and the float zeta underneath it"
)]
pub fn clog_zeta(s: V2) -> V2 {
    clog(zeta(s))
}

/// The field `zeta'/zeta`: at every zero it points away with strength `1/distance`, and at the pole it points in.
#[glsl(
    node = "log_derivative",
    domain = "the logarithmic derivative of zeta",
    error = "the derivative is a central difference with step 0.01"
)]
#[cuda(
    node = "log_derivative",
    domain = "the logarithmic derivative of zeta",
    error = "the derivative is a central difference with step 0.01"
)]
#[wgsl(
    node = "log_derivative",
    domain = "the logarithmic derivative of zeta",
    error = "the derivative is a central difference with step 0.01"
)]
#[metal(
    node = "log_derivative",
    domain = "the logarithmic derivative of zeta",
    error = "the derivative is a central difference with step 0.01"
)]
pub fn log_derivative(s: V2) -> V2 {
    cdiv(zeta_prime(s), zeta(s))
}

/// The direction, in radians: what a compass reads at this point, on `(-pi, pi]`.
#[glsl(
    node = "phase",
    domain = "the argument of zeta",
    error = "the branch cut is a seam in the picture, not in the function"
)]
#[cuda(
    node = "phase",
    domain = "the argument of zeta",
    error = "the branch cut is a seam in the picture, not in the function"
)]
#[wgsl(
    node = "phase",
    domain = "the argument of zeta",
    error = "the branch cut is a seam in the picture, not in the function"
)]
#[metal(
    node = "phase",
    domain = "the argument of zeta",
    error = "the branch cut is a seam in the picture, not in the function"
)]
pub fn arg_zeta(s: V2) -> f32 {
    let z: V2 = zeta(s);
    atan(z.y, z.x)
}

/// The way a particle falls: keep the direction, shrink the brightness. Every path of this field is one frill.
#[glsl(
    node = "newton_flow",
    domain = "the direction a particle falls when it is carried by the value",
    error = "undefined at a critical point, where zeta' vanishes"
)]
#[cuda(
    node = "newton_flow",
    domain = "the direction a particle falls when it is carried by the value",
    error = "undefined at a critical point, where zeta' vanishes"
)]
#[wgsl(
    node = "newton_flow",
    domain = "the direction a particle falls when it is carried by the value",
    error = "undefined at a critical point, where zeta' vanishes"
)]
#[metal(
    node = "newton_flow",
    domain = "the direction a particle falls when it is carried by the value",
    error = "undefined at a critical point, where zeta' vanishes"
)]
pub fn newton_flow(s: V2) -> V2 {
    -cdiv(zeta(s), zeta_prime(s))
}

/// The squared length of the field. Near a zero it falls off like `1/r^2`, as lamplight does, which is why a zero
/// reads as a light rather than as a hole.
#[glsl(
    node = "energy_density",
    domain = "the squared modulus of the field",
    error = "unbounded at a zero and at the pole, so a render must clamp it"
)]
#[cuda(
    node = "energy_density",
    domain = "the squared modulus of the field",
    error = "unbounded at a zero and at the pole, so a render must clamp it"
)]
#[wgsl(
    node = "energy_density",
    domain = "the squared modulus of the field",
    error = "unbounded at a zero and at the pole, so a render must clamp it"
)]
#[metal(
    node = "energy_density",
    domain = "the squared modulus of the field",
    error = "unbounded at a zero and at the pole, so a render must clamp it"
)]
pub fn energy_density(s: V2) -> f32 {
    let f: V2 = log_derivative(s);
    dot(f, f)
}

/// The complex conjugate: the mirror that writing the two gradients through `F` needs.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn cconj(z: V2) -> V2 {
    vec2(z.x, -z.y)
}

/// Multiplication by `i`, which is a quarter turn. This is what puts the two gradients at a right angle.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn i_times(z: V2) -> V2 {
    vec2(-z.y, z.x)
}

/// Which way the brightness climbs fastest, and how fast: `conj(zeta'/zeta)`.
#[glsl(domain = "the steepest ascent of the brightness")]
#[cuda(domain = "the steepest ascent of the brightness")]
#[wgsl(domain = "the steepest ascent of the brightness")]
#[metal(domain = "the steepest ascent of the brightness")]
pub fn log_gradient(s: V2) -> V2 {
    cconj(log_derivative(s))
}

/// Which way the direction changes fastest, and how fast. The same length as the brightness gradient, at a right
/// angle to it.
#[glsl(domain = "the direction the phase changes fastest")]
#[cuda(domain = "the direction the phase changes fastest")]
#[wgsl(domain = "the direction the phase changes fastest")]
#[metal(domain = "the direction the phase changes fastest")]
pub fn phase_gradient(s: V2) -> V2 {
    i_times(cconj(log_derivative(s)))
}

/// A frill surface: `1` on the phase's level sets spaced `spacing` apart, falling to `0` within `width` radians.
///
/// `|sin(pi phase / spacing)|` is the distance to the nearest multiple of `spacing`, so the bands are the phase's own
/// level sets rather than a pattern laid over them. `spacing = 2 pi` is the single level set `phase = 0`; a smaller
/// spacing is the family, and the number of bands through a loop around a zero is `2 pi / spacing` times the count
/// of zeros inside.
#[glsl(
    deps(PI),
    domain = "the render helper: a frill is a level set of the phase"
)]
#[cuda(
    deps(PI),
    domain = "the render helper: a frill is a level set of the phase"
)]
#[wgsl(
    deps(PI),
    domain = "the render helper: a frill is a level set of the phase"
)]
#[metal(
    deps(PI),
    domain = "the render helper: a frill is a level set of the phase"
)]
pub fn frill(phase: f32, spacing: f32, width: f32) -> f32 {
    let d: f32 = abs(sin(PI * phase / spacing));
    1.0 - smoothstep(0.0, width, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gl::zeta::zeta as zeta_rs;
    use crate::gl::{length, log, vec2};

    fn close(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() <= tolerance * (1.0 + a.abs() + b.abs())
    }

    /// The two gradients are perpendicular and of equal length, checked against a finite difference of the two
    /// scalar fields rather than against the field they are built from.
    #[test]
    fn the_two_gradients_are_the_conjugate_pair() {
        for s in [vec2(2.0, 3.0), vec2(1.6, -2.4), vec2(3.0, 0.5)] {
            let e = log_gradient(s);
            let b = phase_gradient(s);
            assert!(
                close(length(e), length(b), 1.0e-6),
                "lengths differ at {s:?}"
            );
            assert!(
                close(dot(e, b), 0.0, 1.0e-6),
                "the pair is not perpendicular"
            );

            // the same two quantities from a central difference of zeta itself
            let h = 1.0e-3;
            let lx = (log(length(zeta_rs(vec2(s.x + h, s.y))))
                - log(length(zeta_rs(vec2(s.x - h, s.y)))))
                / (2.0 * h);
            let ly = (log(length(zeta_rs(vec2(s.x, s.y + h))))
                - log(length(zeta_rs(vec2(s.x, s.y - h)))))
                / (2.0 * h);
            assert!(close(lx, e.x, 5.0e-2), "Re grad log|zeta| disagrees");
            assert!(close(ly, e.y, 5.0e-2), "Im grad log|zeta| disagrees");
        }
    }

    /// The fall is tangent to the isophase curve and points downhill in brightness.
    #[test]
    fn the_fall_follows_the_phase_and_descends_the_brightness() {
        let s = vec2(2.0, 3.0);
        let f = newton_flow(s);
        assert!(
            close(dot(f, phase_gradient(s)), 0.0, 1.0e-4),
            "the fall leaves the isophase curve"
        );
        assert!(
            dot(f, log_gradient(s)) < 0.0,
            "the fall climbs the brightness"
        );
    }

    /// The energy is the field against itself, and a frill peaks on a level set.
    #[test]
    fn the_energy_and_the_frill_are_what_they_say() {
        let s = vec2(2.0, 3.0);
        let g = log_derivative(s);
        assert!(close(energy_density(s), dot(g, g), 1.0e-6));
        let two_pi = 2.0 * core::f32::consts::PI;
        assert!(close(frill(0.0, two_pi, 0.3), 1.0, 1.0e-6));
        assert!(frill(core::f32::consts::PI, two_pi, 0.3) < 1.0e-6);
        // a narrower spacing is a family: the half-turn is a level set too
        assert!(close(
            frill(core::f32::consts::PI, core::f32::consts::PI, 0.1),
            1.0,
            1.0e-6
        ));
    }
}
