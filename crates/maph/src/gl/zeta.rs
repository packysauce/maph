//! ζ, as the states its own rules name, rendered to GLSL.
//!
//! [`crate::zeta`] records ζ as a signature and five rules. The two rules that compute are the Dirichlet series (for
//! `Re s > 1`) and the functional equation (`s -> 1 - s`). Those are the **states** below, and the shader's branch is
//! the same comparison the type-level predicate makes.
//!
//! ```
//! use maph::gl::zeta::{state, State};
//!
//! // the series is the definition past one, and the reflection is the definition short of it
//! assert_eq!(state(2, 1), State::Series);
//! assert_eq!(state(1, 1), State::Reflected);
//! ```

// The constants are the full-precision values a shader should carry, and `PI` is deliberately written as a literal so
// the attribute can render it; a rounded `f32` would change the emitted GLSL.
#![allow(clippy::approx_constant, clippy::excessive_precision)]

use maph_macros::{cuda, glsl, metal, wgsl};

use crate::ir::{
    BlenderNode, CudaNode, MetalNode, Operation, ShaderNode, ToBlenderNode, ToCudaNode,
    ToMetalNode, ToShaderNode, ToWgslNode, WgslNode,
};

use super::{
    V2, V3, abs, atan, clamp, cos, dot, exp, floor, fract, length, log, mix_vec, pow, sin,
    smoothstep, sqrt, vec2, vec3,
};

/// π, to the precision a `float` can carry.
#[glsl(node = "pi", domain = "a float constant")]
#[cuda(node = "pi", domain = "a float constant")]
#[wgsl(node = "pi", domain = "a float constant")]
#[metal(node = "pi", domain = "a float constant")]
pub const PI: f32 = 3.141592653589793;

/// Where the Dirichlet series stops being the definition in force: `Re s = 1`.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub const SERIES_BOUNDARY: f32 = 1.0;

/// The critical line: `Re s = 1/2`.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub const CRITICAL_LINE: f32 = 0.5;

/// The palette's fixed turn, so the hue at `s = 1/2` is not a special direction.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub const DOMAIN_HUE: f32 = 0.32;

/// The term count [`zeta_series`] starts at, and the floor of the ramp in `|t|`.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub const SERIES_TERMS: f32 = 48.0;

/// How many extra terms each unit of `|t|` buys.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub const SERIES_SLOPE: f32 = 3.0;

/// The ceiling the `float` loop can afford, as the loop bound itself.
///
/// A `for` range has to be a constant, and this is that constant. Past `|t| = (LIMIT - TERMS) / SLOPE` the count
/// stops growing with the distance from the real axis, so the truncation stops tracking the tail. That ratio is the
/// **budget radius**, and a page that wants to admit where its picture stops being ζ asks for it instead of typing a
/// number.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub const SERIES_TERM_CEILING: i32 = 200;

/// The same ceiling as a `float`, for the clamp. Two spellings of one budget; the assertion below is the identity
/// between them, because a GLSL constant must be a literal and cannot be derived.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub const SERIES_TERM_LIMIT: f32 = 200.0;

const _: () = assert!(
    SERIES_TERM_CEILING as f32 == SERIES_TERM_LIMIT,
    "the loop bound and the clamp are two spellings of one ceiling"
);

/// Where the reflected branch stops being computable in `float`.
///
/// The term budget above is not the binding constraint. [`chi`] divides by `cgamma(s / 2)`, and the `float`
/// Lanczos underflows there long before the series does: the quotient is `0 / 0`, and the answer is a `NaN`
/// rather than a wrong number — which is the good failure, but it is still a failure. Measured on the generated
/// block, sweeping the circle `|s - 1/2| = R` in 720 directions: `R = 30.0` is clean, `R = 30.5` is 8.9% `NaN`,
/// and `R = 34` is 28%. The reach below is that measurement, not a guess, and a chart that wants a rim asks for
/// the minimum of the two budgets rather than either one alone.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub const REFLECTION_REACH: f32 = 30.0;

/// Which half of the plane the definition is in.
///
/// The distinction is not a numerical convenience: [`crate::zeta::ZetaAt::series_converges`] decides it from the
/// rational real part, and [`state`] is that predicate on two whole numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// `Re s > 1`, where `sum n^-s` converges and is the definition.
    Series,
    /// `Re s <= 1`, where the functional equation is the definition; the strip blends the two renderings.
    Reflected,
}

/// The crate's convergence predicate, asked of a rational real part `n / d`.
pub const fn state(real_numerator: usize, real_denominator: usize) -> State {
    if crate::zeta::series_converges(real_numerator, real_denominator) {
        State::Series
    } else {
        State::Reflected
    }
}

/// The same state with the real part in the **type**, so the compiler selects it.
///
/// `ZetaAt::<N, D, 0, 1>::series_converges()` is `N > D`; this is that predicate with nothing left at run time. The
/// assertions below are `const`, so a wrong boundary fails the build.
pub const fn state_of<const N: usize, const D: usize>() -> State {
    if crate::zeta::ZetaAt::<N, D, 0, 1>::series_converges() {
        State::Series
    } else {
        State::Reflected
    }
}

const _: () = assert!(matches!(state_of::<2, 1>(), State::Series));
const _: () = assert!(matches!(state_of::<1, 1>(), State::Reflected));
const _: () = assert!(matches!(state_of::<1, 2>(), State::Reflected));

/// Complex multiplication.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn cmul(a: V2, b: V2) -> V2 {
    vec2(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x)
}

/// Complex division.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn cdiv(a: V2, b: V2) -> V2 {
    let d: f32 = dot(b, b);
    vec2((a.x * b.x + a.y * b.y) / d, (a.y * b.x - a.x * b.y) / d)
}

/// Complex exponential.
#[glsl(node = "exponential", domain = "the complex exponential")]
#[cuda(node = "exponential", domain = "the complex exponential")]
#[wgsl(node = "exponential", domain = "the complex exponential")]
#[metal(node = "exponential", domain = "the complex exponential")]
pub fn cexp(z: V2) -> V2 {
    let e: f32 = exp(z.x);
    vec2(e * cos(z.y), e * sin(z.y))
}

/// The principal complex logarithm.
#[glsl(
    node = "logarithm",
    domain = "the principal branch of the complex logarithm"
)]
#[cuda(
    node = "logarithm",
    domain = "the principal branch of the complex logarithm"
)]
#[wgsl(
    node = "logarithm",
    domain = "the principal branch of the complex logarithm"
)]
#[metal(
    node = "logarithm",
    domain = "the principal branch of the complex logarithm"
)]
pub fn clog(z: V2) -> V2 {
    vec2(log(length(z)), atan(z.y, z.x))
}

/// A real base to a complex power.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn cpowr(base: f32, z: V2) -> V2 {
    cexp(cmul(vec2(log(base), 0.0), z))
}

/// The complex sine, without recursion.
#[glsl(node = "sine", domain = "the complex sine")]
#[cuda(node = "sine", domain = "the complex sine")]
#[wgsl(node = "sine", domain = "the complex sine")]
#[metal(node = "sine", domain = "the complex sine")]
pub fn csin(z: V2) -> V2 {
    let eb: f32 = exp(z.y);
    let ch: f32 = 0.5 * (eb + 1.0 / eb);
    let sh: f32 = 0.5 * (eb - 1.0 / eb);
    vec2(sin(z.x) * ch, cos(z.x) * sh)
}

/// The Lanczos gamma, `g = 7`, coefficients unrolled because GLSL has no recursion.
#[glsl(deps(PI))]
#[cuda(deps(PI))]
#[wgsl(deps(PI))]
#[metal(deps(PI))]
pub fn cgamma_lanczos(z: V2) -> V2 {
    let zz: V2 = vec2(z.x - 1.0, z.y);
    let mut x: V2 = vec2(0.99999999999980993, 0.0);
    x = x + cdiv(vec2(676.5203681218851, 0.0), vec2(zz.x + 1.0, zz.y));
    x = x + cdiv(vec2(-1259.1392167224028, 0.0), vec2(zz.x + 2.0, zz.y));
    x = x + cdiv(vec2(771.32342877765313, 0.0), vec2(zz.x + 3.0, zz.y));
    x = x + cdiv(vec2(-176.61502916214059, 0.0), vec2(zz.x + 4.0, zz.y));
    x = x + cdiv(vec2(12.507343278686905, 0.0), vec2(zz.x + 5.0, zz.y));
    x = x + cdiv(vec2(-0.13857109526572012, 0.0), vec2(zz.x + 6.0, zz.y));
    x = x + cdiv(vec2(9.9843695780195716e-6, 0.0), vec2(zz.x + 7.0, zz.y));
    x = x + cdiv(vec2(1.5056327351493116e-7, 0.0), vec2(zz.x + 8.0, zz.y));
    let t: V2 = vec2(zz.x + 7.5, zz.y);
    let halfway: V2 = vec2(zz.x + 0.5, zz.y);
    let w: V2 = cexp(cmul(halfway, clog(t)) - t);
    cmul(vec2(sqrt(2.0 * PI), 0.0), cmul(w, x))
}

/// The gamma, with the reflection written out so the shader never recurses.
#[glsl(
    deps(PI),
    node = "gamma",
    domain = "Lanczos with the reflection branch for Re z < 0.5",
    error = "Lanczos is a float approximation"
)]
#[cuda(
    deps(PI),
    node = "gamma",
    domain = "Lanczos with the reflection branch for Re z < 0.5",
    error = "Lanczos is a float approximation"
)]
#[wgsl(
    deps(PI),
    node = "gamma",
    domain = "Lanczos with the reflection branch for Re z < 0.5",
    error = "Lanczos is a float approximation"
)]
#[metal(
    deps(PI),
    node = "gamma",
    domain = "Lanczos with the reflection branch for Re z < 0.5",
    error = "Lanczos is a float approximation"
)]
pub fn cgamma(z: V2) -> V2 {
    if z.x < 0.5 {
        let s: V2 = csin(cmul(vec2(PI, 0.0), z));
        return cdiv(
            vec2(PI, 0.0),
            cmul(s, cgamma_lanczos(vec2(1.0 - z.x, -z.y))),
        );
    }
    cgamma_lanczos(z)
}

/// The Dirichlet series with Euler–Maclaurin corrections, in one state.
///
/// The term count grows with `|t|` because the corrections are asymptotic: far from the real axis the tail is larger,
/// so the sum has to be cut later. [`SERIES_TERM_CEILING`] is the ceiling the `float` loop can afford, and it is the
/// loop bound as well as the clamp, so the two cannot disagree.
#[glsl(deps(SERIES_TERMS, SERIES_SLOPE, SERIES_TERM_LIMIT, SERIES_TERM_CEILING))]
#[cuda(deps(SERIES_TERMS, SERIES_SLOPE, SERIES_TERM_LIMIT, SERIES_TERM_CEILING))]
#[wgsl(deps(SERIES_TERMS, SERIES_SLOPE, SERIES_TERM_LIMIT, SERIES_TERM_CEILING))]
#[metal(deps(SERIES_TERMS, SERIES_SLOPE, SERIES_TERM_LIMIT, SERIES_TERM_CEILING))]
pub fn zeta_series(s: V2) -> V2 {
    let terms: i32 = clamp(
        SERIES_TERMS + SERIES_SLOPE * abs(s.y),
        SERIES_TERMS,
        SERIES_TERM_LIMIT,
    ) as i32;
    let mut sum: V2 = vec2(0.0, 0.0);
    // GLSL ES 1.00 only allows counted `for` loops, so the ceiling is the loop bound and `terms` is the early exit.
    for n in 1..SERIES_TERM_CEILING {
        if n >= terms {
            break;
        }
        let ln: f32 = log(n as f32);
        let mag: f32 = exp(-s.x * ln);
        sum = sum + mag * vec2(cos(-s.y * ln), sin(-s.y * ln));
    }
    let nf: f32 = terms as f32;
    let nms: V2 = cexp(cmul(vec2(-log(nf), 0.0), s));
    let n1ms: V2 = nms * nf;
    let t1: V2 = cdiv(n1ms, vec2(s.x - 1.0, s.y));
    let t2: V2 = 0.5 * nms;
    let nms1: V2 = nms / nf;
    let t3: V2 = cmul(s * (1.0 / 12.0), nms1);
    let p: V2 = cmul(cmul(s, vec2(s.x + 1.0, s.y)), vec2(s.x + 2.0, s.y));
    let t4: V2 = cmul(vec2(-p.x / 720.0, -p.y / 720.0), nms1 / (nf * nf));
    let q: V2 = cmul(p, cmul(vec2(s.x + 3.0, s.y), vec2(s.x + 4.0, s.y)));
    let t5: V2 = cmul(
        vec2(q.x / 30240.0, q.y / 30240.0),
        nms1 / (nf * nf * nf * nf),
    );
    sum + t1 + t2 + t3 + t4 + t5
}

/// The completed factor `chi(s) = pi^(s - 1/2) Gamma((1 - s)/2) / Gamma(s/2)`: the functional equation's rotor.
#[glsl(
    deps(PI),
    node = "archimedean_factor",
    domain = "the completed zeta factor chi",
    error = "composed from the float gamma"
)]
#[cuda(
    deps(PI),
    node = "archimedean_factor",
    domain = "the completed zeta factor chi",
    error = "composed from the float gamma"
)]
#[wgsl(
    deps(PI),
    node = "archimedean_factor",
    domain = "the completed zeta factor chi",
    error = "composed from the float gamma"
)]
#[metal(
    deps(PI),
    node = "archimedean_factor",
    domain = "the completed zeta factor chi",
    error = "composed from the float gamma"
)]
pub fn chi(s: V2) -> V2 {
    let one: V2 = vec2(1.0, 0.0);
    let halfway: V2 = vec2(0.5, 0.0);
    cmul(
        cpowr(PI, s - halfway),
        cdiv(cgamma((one - s) * 0.5), cgamma(s * 0.5)),
    )
}

/// The three states, in one body.
///
/// - past [`SERIES_BOUNDARY`] the series is the definition;
/// - short of [`CRITICAL_LINE`] the reflection is;
/// - between them both are valid approximations, and the blend is the transition between two definitions of the same
///   function.
#[glsl(
    deps(SERIES_BOUNDARY, CRITICAL_LINE),
    node = "zeta",
    domain = "the Dirichlet series for Re s > 1; the reflection below it",
    error = "the series is truncated and the strip is blended on the render scale"
)]
#[cuda(
    deps(SERIES_BOUNDARY, CRITICAL_LINE),
    node = "zeta",
    domain = "the Dirichlet series for Re s > 1; the reflection below it",
    error = "the series is truncated and the strip is blended on the render scale"
)]
#[wgsl(
    deps(SERIES_BOUNDARY, CRITICAL_LINE),
    node = "zeta",
    domain = "the Dirichlet series for Re s > 1; the reflection below it",
    error = "the series is truncated and the strip is blended on the render scale"
)]
#[metal(
    deps(SERIES_BOUNDARY, CRITICAL_LINE),
    node = "zeta",
    domain = "the Dirichlet series for Re s > 1; the reflection below it",
    error = "the series is truncated and the strip is blended on the render scale"
)]
pub fn zeta(s: V2) -> V2 {
    if s.x >= SERIES_BOUNDARY {
        return zeta_series(s);
    }
    let reflected: V2 = cmul(chi(s), zeta_series(vec2(1.0 - s.x, -s.y)));
    if s.x < CRITICAL_LINE {
        return reflected;
    }
    let w: f32 = smoothstep(CRITICAL_LINE, SERIES_BOUNDARY, s.x);
    mix_vec(reflected, zeta_series(s), w)
}

/// The HSV-to-RGB conversion the palette uses.
#[glsl]
#[cuda]
#[wgsl]
#[metal]
pub fn hsv(h: f32, s: f32, v: f32) -> V3 {
    let i: f32 = floor(h * 6.0);
    let f: f32 = h * 6.0 - i;
    let p: f32 = v * (1.0 - s);
    let q: f32 = v * (1.0 - f * s);
    let u: f32 = v * (1.0 - (1.0 - f) * s);
    let k: i32 = i as i32;
    if k == 0 {
        return vec3(v, q, p);
    }
    if k == 1 {
        return vec3(u, v, p);
    }
    if k == 2 {
        return vec3(p, v, u);
    }
    if k == 3 {
        return vec3(p, q, v);
    }
    if k == 4 {
        return vec3(u, p, v);
    }
    vec3(v, p, q)
}

/// The complex derivative, by a central difference: the local rotation and dilation the flow texture shows.
#[glsl(
    domain = "a finite difference of zeta",
    error = "the finite-difference step is 0.01 in the real direction"
)]
#[cuda(
    domain = "a finite difference of zeta",
    error = "the finite-difference step is 0.01 in the real direction"
)]
#[wgsl(
    domain = "a finite difference of zeta",
    error = "the finite-difference step is 0.01 in the real direction"
)]
#[metal(
    domain = "a finite difference of zeta",
    error = "the finite-difference step is 0.01 in the real direction"
)]
pub fn zeta_prime(s: V2) -> V2 {
    let e: f32 = 0.01;
    let right: V2 = zeta(vec2(s.x + e, s.y));
    let left: V2 = zeta(vec2(s.x - e, s.y));
    cdiv(right - left, vec2(2.0 * e, 0.0))
}

/// The domain colouring: hue is the argument, brightness is the magnitude, and the drift keeps the phase turning.
#[glsl(deps(PI, DOMAIN_HUE), domain = "the palette, not the mathematics")]
#[cuda(deps(PI, DOMAIN_HUE), domain = "the palette, not the mathematics")]
#[wgsl(deps(PI, DOMAIN_HUE), domain = "the palette, not the mathematics")]
#[metal(deps(PI, DOMAIN_HUE), domain = "the palette, not the mathematics")]
pub fn domain_colour(s: V2, t: f32) -> V3 {
    let z: V2 = zeta(s);
    let mag: f32 = length(z);
    let phase: f32 = atan(z.y, z.x);
    let hue: f32 = fract(phase / (2.0 * PI) + 0.5 + 0.02 * t + DOMAIN_HUE);
    let ring: f32 = 0.82 + 0.18 * cos(2.0 * PI * log(mag + 1.0e-12) * 1.5);
    hsv(hue, 0.86, ring)
}

/// An `order`-spoked rosette at `centre`: the eye counts the spokes, so the order of a zero is a thing you can see.
#[glsl(domain = "the render helper")]
#[cuda(domain = "the render helper")]
#[wgsl(domain = "the render helper")]
#[metal(domain = "the render helper")]
pub fn rosette(order: f32, p: V2, centre: V2) -> f32 {
    let d: V2 = p - centre;
    let r: f32 = length(d);
    let angle: f32 = atan(d.y, d.x);
    let spokes: f32 = 0.5 + 0.5 * cos(order * angle);
    let ring: f32 = clamp(1.0 - r / 0.14, 0.0, 1.0);
    pow(spokes, 6.0) * ring
}

/// The cross-section of an emitter of half-width `delta`: a Gaussian in the distance from the critical line.
#[glsl(domain = "the render helper")]
#[cuda(domain = "the render helper")]
#[wgsl(domain = "the render helper")]
#[metal(domain = "the render helper")]
pub fn emission(distance: f32, delta: f32) -> f32 {
    let x: f32 = distance / delta;
    exp(-x * x)
}

// The operation markers. The bodies above are the target rows; these name the algebra operation each one is, so the
// lowering table can resolve a key to the same body in GLSL, WGSL, and Blender. The marker carries the row, not the
// carrier: `cmul` is `Complex2/compose`, `zeta` is a function on the complex carrier, and both lower the same way.

/// The complex product, `Complex2/compose`.
pub struct ComplexMul;

impl Operation for ComplexMul {
    const ALGEBRA: &'static str = "Complex2";
    const NAME: &'static str = "compose";
}

impl ToShaderNode for ComplexMul {
    const NODE: ShaderNode = ShaderNode {
        name: "cmul",
        node: None,
        root: &GLSL_CMUL,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ComplexMul {
    const NODE: WgslNode = WgslNode {
        name: "cmul",
        node: None,
        root: &WGSL_CMUL,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ComplexMul {
    const NODE: BlenderNode = BlenderNode::Group("maph.cmul");
}

/// The complex exponential, `Complex2/exp`.
pub struct ComplexExp;

impl Operation for ComplexExp {
    const ALGEBRA: &'static str = "Complex2";
    const NAME: &'static str = "exp";
}

impl ToShaderNode for ComplexExp {
    const NODE: ShaderNode = ShaderNode {
        name: "cexp",
        node: Some("exponential"),
        root: &GLSL_CEXP,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ComplexExp {
    const NODE: WgslNode = WgslNode {
        name: "cexp",
        node: Some("exponential"),
        root: &WGSL_CEXP,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ComplexExp {
    const NODE: BlenderNode = BlenderNode::Group("maph.cexp");
}

/// The principal complex logarithm, `Complex2/log`.
pub struct ComplexLog;

impl Operation for ComplexLog {
    const ALGEBRA: &'static str = "Complex2";
    const NAME: &'static str = "log";
}

impl ToShaderNode for ComplexLog {
    const NODE: ShaderNode = ShaderNode {
        name: "clog",
        node: Some("logarithm"),
        root: &GLSL_CLOG,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ComplexLog {
    const NODE: WgslNode = WgslNode {
        name: "clog",
        node: Some("logarithm"),
        root: &WGSL_CLOG,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ComplexLog {
    const NODE: BlenderNode = BlenderNode::Group("maph.clog");
}

/// The complex sine, `Complex2/sin`.
pub struct ComplexSin;

impl Operation for ComplexSin {
    const ALGEBRA: &'static str = "Complex2";
    const NAME: &'static str = "sin";
}

impl ToShaderNode for ComplexSin {
    const NODE: ShaderNode = ShaderNode {
        name: "csin",
        node: Some("sine"),
        root: &GLSL_CSIN,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ComplexSin {
    const NODE: WgslNode = WgslNode {
        name: "csin",
        node: Some("sine"),
        root: &WGSL_CSIN,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ComplexSin {
    const NODE: BlenderNode = BlenderNode::Group("maph.csin");
}

/// A real base to a complex power, `Complex2/powr`.
pub struct ComplexPowr;

impl Operation for ComplexPowr {
    const ALGEBRA: &'static str = "Complex2";
    const NAME: &'static str = "powr";
}

impl ToShaderNode for ComplexPowr {
    const NODE: ShaderNode = ShaderNode {
        name: "cpowr",
        node: None,
        root: &GLSL_CPOWR,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ComplexPowr {
    const NODE: WgslNode = WgslNode {
        name: "cpowr",
        node: None,
        root: &WGSL_CPOWR,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ComplexPowr {
    const NODE: BlenderNode = BlenderNode::Group("maph.cpowr");
}

/// The complex gamma, `Complex2/gamma`.
pub struct GammaValue;

impl Operation for GammaValue {
    const ALGEBRA: &'static str = "Complex2";
    const NAME: &'static str = "gamma";
}

impl ToShaderNode for GammaValue {
    const NODE: ShaderNode = ShaderNode {
        name: "cgamma",
        node: Some("gamma"),
        root: &GLSL_CGAMMA,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for GammaValue {
    const NODE: WgslNode = WgslNode {
        name: "cgamma",
        node: Some("gamma"),
        root: &WGSL_CGAMMA,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for GammaValue {
    const NODE: BlenderNode = BlenderNode::Group("maph.cgamma");
}

/// The Dirichlet series with Euler–Maclaurin corrections, `Complex2/zeta_series`.
pub struct ZetaSeries;

impl Operation for ZetaSeries {
    const ALGEBRA: &'static str = "Complex2";
    const NAME: &'static str = "zeta_series";
}

impl ToShaderNode for ZetaSeries {
    const NODE: ShaderNode = ShaderNode {
        name: "zeta_series",
        node: None,
        root: &GLSL_ZETA_SERIES,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ZetaSeries {
    const NODE: WgslNode = WgslNode {
        name: "zeta_series",
        node: None,
        root: &WGSL_ZETA_SERIES,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ZetaSeries {
    const NODE: BlenderNode = BlenderNode::Group("maph.zeta_series");
}

/// The completed zeta factor `chi(s)`, `Complex2/chi`.
pub struct ZetaChi;

impl Operation for ZetaChi {
    const ALGEBRA: &'static str = "Complex2";
    const NAME: &'static str = "chi";
}

impl ToShaderNode for ZetaChi {
    const NODE: ShaderNode = ShaderNode {
        name: "chi",
        node: Some("archimedean_factor"),
        root: &GLSL_CHI,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ZetaChi {
    const NODE: WgslNode = WgslNode {
        name: "chi",
        node: Some("archimedean_factor"),
        root: &WGSL_CHI,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ZetaChi {
    const NODE: BlenderNode = BlenderNode::Group("maph.chi");
}

/// The zeta value, `Complex2/zeta`.
pub struct ZetaValue;

impl Operation for ZetaValue {
    const ALGEBRA: &'static str = "Complex2";
    const NAME: &'static str = "zeta";
}

impl ToShaderNode for ZetaValue {
    const NODE: ShaderNode = ShaderNode {
        name: "zeta",
        node: Some("zeta"),
        root: &GLSL_ZETA,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ZetaValue {
    const NODE: WgslNode = WgslNode {
        name: "zeta",
        node: Some("zeta"),
        root: &WGSL_ZETA,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ZetaValue {
    const NODE: BlenderNode = BlenderNode::Group("maph.zeta");
}

/// The finite-difference derivative, `Complex2/zeta_prime`.
pub struct ZetaPrime;

impl Operation for ZetaPrime {
    const ALGEBRA: &'static str = "Complex2";
    const NAME: &'static str = "zeta_prime";
}

impl ToShaderNode for ZetaPrime {
    const NODE: ShaderNode = ShaderNode {
        name: "zeta_prime",
        node: None,
        root: &GLSL_ZETA_PRIME,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ZetaPrime {
    const NODE: WgslNode = WgslNode {
        name: "zeta_prime",
        node: None,
        root: &WGSL_ZETA_PRIME,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ZetaPrime {
    const NODE: BlenderNode = BlenderNode::Group("maph.zeta_prime");
}

impl ToCudaNode for ComplexMul {
    const NODE: CudaNode = CudaNode {
        name: "cmul",
        node: None,
        root: &CUDA_CMUL,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ComplexMul {
    const NODE: MetalNode = MetalNode {
        name: "cmul",
        node: None,
        root: &METAL_CMUL,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ComplexExp {
    const NODE: CudaNode = CudaNode {
        name: "cexp",
        node: Some("exponential"),
        root: &CUDA_CEXP,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ComplexExp {
    const NODE: MetalNode = MetalNode {
        name: "cexp",
        node: Some("exponential"),
        root: &METAL_CEXP,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ComplexLog {
    const NODE: CudaNode = CudaNode {
        name: "clog",
        node: Some("logarithm"),
        root: &CUDA_CLOG,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ComplexLog {
    const NODE: MetalNode = MetalNode {
        name: "clog",
        node: Some("logarithm"),
        root: &METAL_CLOG,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ComplexSin {
    const NODE: CudaNode = CudaNode {
        name: "csin",
        node: Some("sine"),
        root: &CUDA_CSIN,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ComplexSin {
    const NODE: MetalNode = MetalNode {
        name: "csin",
        node: Some("sine"),
        root: &METAL_CSIN,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ComplexPowr {
    const NODE: CudaNode = CudaNode {
        name: "cpowr",
        node: None,
        root: &CUDA_CPOWR,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ComplexPowr {
    const NODE: MetalNode = MetalNode {
        name: "cpowr",
        node: None,
        root: &METAL_CPOWR,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for GammaValue {
    const NODE: CudaNode = CudaNode {
        name: "cgamma",
        node: Some("gamma"),
        root: &CUDA_CGAMMA,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for GammaValue {
    const NODE: MetalNode = MetalNode {
        name: "cgamma",
        node: Some("gamma"),
        root: &METAL_CGAMMA,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ZetaSeries {
    const NODE: CudaNode = CudaNode {
        name: "zeta_series",
        node: None,
        root: &CUDA_ZETA_SERIES,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ZetaSeries {
    const NODE: MetalNode = MetalNode {
        name: "zeta_series",
        node: None,
        root: &METAL_ZETA_SERIES,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ZetaChi {
    const NODE: CudaNode = CudaNode {
        name: "chi",
        node: Some("archimedean_factor"),
        root: &CUDA_CHI,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ZetaChi {
    const NODE: MetalNode = MetalNode {
        name: "chi",
        node: Some("archimedean_factor"),
        root: &METAL_CHI,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ZetaValue {
    const NODE: CudaNode = CudaNode {
        name: "zeta",
        node: Some("zeta"),
        root: &CUDA_ZETA,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ZetaValue {
    const NODE: MetalNode = MetalNode {
        name: "zeta",
        node: Some("zeta"),
        root: &METAL_ZETA,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ZetaPrime {
    const NODE: CudaNode = CudaNode {
        name: "zeta_prime",
        node: None,
        root: &CUDA_ZETA_PRIME,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}

/// The domain colouring, `Zeta/domain_colour`: `(Complex2, Real) -> Vec3`.
pub struct ZetaDomainColour;

impl Operation for ZetaDomainColour {
    const ALGEBRA: &'static str = "Zeta";
    const NAME: &'static str = "domain_colour";
}

impl ToShaderNode for ZetaDomainColour {
    const NODE: ShaderNode = ShaderNode {
        name: "domain_colour",
        node: None,
        root: &GLSL_DOMAIN_COLOUR,
        domain: Some("the palette, not the mathematics"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ZetaDomainColour {
    const NODE: WgslNode = WgslNode {
        name: "domain_colour",
        node: None,
        root: &WGSL_DOMAIN_COLOUR,
        domain: Some("the palette, not the mathematics"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ZetaDomainColour {
    const NODE: CudaNode = CudaNode {
        name: "domain_colour",
        node: None,
        root: &CUDA_DOMAIN_COLOUR,
        domain: Some("the palette, not the mathematics"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ZetaDomainColour {
    const NODE: MetalNode = MetalNode {
        name: "domain_colour",
        node: None,
        root: &METAL_DOMAIN_COLOUR,
        domain: Some("the palette, not the mathematics"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ZetaDomainColour {
    const NODE: BlenderNode = BlenderNode::Group("maph.domain_colour");
}

/// The emission cross-section, `Zeta/emission`: `(Real, Real) -> Real`.
pub struct ZetaEmission;

impl Operation for ZetaEmission {
    const ALGEBRA: &'static str = "Zeta";
    const NAME: &'static str = "emission";
}

impl ToShaderNode for ZetaEmission {
    const NODE: ShaderNode = ShaderNode {
        name: "emission",
        node: None,
        root: &GLSL_EMISSION,
        domain: Some("the render helper"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ZetaEmission {
    const NODE: WgslNode = WgslNode {
        name: "emission",
        node: None,
        root: &WGSL_EMISSION,
        domain: Some("the render helper"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ZetaEmission {
    const NODE: CudaNode = CudaNode {
        name: "emission",
        node: None,
        root: &CUDA_EMISSION,
        domain: Some("the render helper"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ZetaEmission {
    const NODE: MetalNode = MetalNode {
        name: "emission",
        node: None,
        root: &METAL_EMISSION,
        domain: Some("the render helper"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ZetaEmission {
    const NODE: BlenderNode = BlenderNode::Group("maph.emission");
}

/// The volumetric borealis transfer function (matching `riemann.blend`'s `FieldMat`),
/// `Zeta/borealis_density`: `exp(-42 * |d|) + 0.004 * exp(-3.5 * |d|)`.
#[glsl(domain = "two-layer exponential borealis density around a signed distance d")]
#[cuda(domain = "two-layer exponential borealis density around a signed distance d")]
#[wgsl(domain = "two-layer exponential borealis density around a signed distance d")]
#[metal(domain = "two-layer exponential borealis density around a signed distance d")]
pub fn borealis_density(d: f32) -> f32 {
    let ad: f32 = abs(d);
    exp(-42.0 * ad) + 0.004 * exp(-3.5 * ad)
}

/// The borealis transfer marker, `Zeta/borealis_density`.
pub struct ZetaBorealisDensity;

impl Operation for ZetaBorealisDensity {
    const ALGEBRA: &'static str = "Zeta";
    const NAME: &'static str = "borealis_density";
}

impl ToShaderNode for ZetaBorealisDensity {
    const NODE: ShaderNode = ShaderNode {
        name: "borealis_density",
        node: None,
        root: &GLSL_BOREALIS_DENSITY,
        domain: Some("two-layer exponential borealis density around a signed distance d"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ZetaBorealisDensity {
    const NODE: WgslNode = WgslNode {
        name: "borealis_density",
        node: None,
        root: &WGSL_BOREALIS_DENSITY,
        domain: Some("two-layer exponential borealis density around a signed distance d"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ZetaBorealisDensity {
    const NODE: CudaNode = CudaNode {
        name: "borealis_density",
        node: None,
        root: &CUDA_BOREALIS_DENSITY,
        domain: Some("two-layer exponential borealis density around a signed distance d"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ZetaBorealisDensity {
    const NODE: MetalNode = MetalNode {
        name: "borealis_density",
        node: None,
        root: &METAL_BOREALIS_DENSITY,
        domain: Some("two-layer exponential borealis density around a signed distance d"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ZetaBorealisDensity {
    const NODE: BlenderNode = BlenderNode::Group("maph.borealis_density");
}

/// Cylindrical chart wrap from 3D world position `p = (x, y, z)` to complex `s = (sigma, t)`:
/// `sigma = 0.5 + (length(p.xy) - radius)`, `t = atan(p.y, p.x) * t_scale + p.z * axial_pitch`.
///
/// Wraps `+/- it` around the cylinder circumference while `sigma = 1/2` sits on the cylinder shell `r = radius`.
#[glsl(domain = "axial-cylindrical chart mapping R^3 -> C")]
#[cuda(domain = "axial-cylindrical chart mapping R^3 -> C")]
#[wgsl(domain = "axial-cylindrical chart mapping R^3 -> C")]
#[metal(domain = "axial-cylindrical chart mapping R^3 -> C")]
pub fn chart_cylinder(p: V3, radius: f32, t_scale: f32) -> V2 {
    let r: f32 = sqrt(p.x * p.x + p.y * p.y);
    let theta: f32 = atan(p.y, p.x);
    vec2(0.5 + (r - radius), theta * t_scale + p.z)
}

/// The cylindrical chart marker, `Chart/cylinder`.
pub struct ChartCylinder;

impl Operation for ChartCylinder {
    const ALGEBRA: &'static str = "Chart";
    const NAME: &'static str = "cylinder";
}

impl ToShaderNode for ChartCylinder {
    const NODE: ShaderNode = ShaderNode {
        name: "chart_cylinder",
        node: None,
        root: &GLSL_CHART_CYLINDER,
        domain: Some("axial-cylindrical chart mapping R^3 -> C"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ChartCylinder {
    const NODE: WgslNode = WgslNode {
        name: "chart_cylinder",
        node: None,
        root: &WGSL_CHART_CYLINDER,
        domain: Some("axial-cylindrical chart mapping R^3 -> C"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ChartCylinder {
    const NODE: CudaNode = CudaNode {
        name: "chart_cylinder",
        node: None,
        root: &CUDA_CHART_CYLINDER,
        domain: Some("axial-cylindrical chart mapping R^3 -> C"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ChartCylinder {
    const NODE: MetalNode = MetalNode {
        name: "chart_cylinder",
        node: None,
        root: &METAL_CHART_CYLINDER,
        domain: Some("axial-cylindrical chart mapping R^3 -> C"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ChartCylinder {
    const NODE: BlenderNode = BlenderNode::Group("maph.chart_cylinder");
}

/// Toroidal chart wrap from 3D world position `p = (x, y, z)` to complex `s = (sigma, t)`:
/// `+/- it` winds around the major torus ring (`theta = atan(p.z, p.x) * t_scale`, matching conjugate
/// symmetry `zeta(conj s) = conj(zeta(s))`), while `sigma` runs radially out from the tube core (`0.5 + (tube_r - r0)`).
#[glsl(domain = "toroidal chart mapping R^3 -> C with conjugate symmetry on the major ring")]
#[cuda(domain = "toroidal chart mapping R^3 -> C with conjugate symmetry on the major ring")]
#[wgsl(domain = "toroidal chart mapping R^3 -> C with conjugate symmetry on the major ring")]
#[metal(domain = "toroidal chart mapping R^3 -> C with conjugate symmetry on the major ring")]
pub fn chart_torus(p: V3, major_r: f32, t_scale: f32) -> V2 {
    let rho: f32 = sqrt(p.x * p.x + p.z * p.z);
    let theta: f32 = atan(p.z, p.x);
    let dx: f32 = rho - major_r;
    let tube_r: f32 = sqrt(dx * dx + p.y * p.y);
    vec2(0.5 + (tube_r - 0.55), theta * t_scale)
}

/// The toroidal chart marker, `Chart/torus`.
pub struct ChartTorus;

impl Operation for ChartTorus {
    const ALGEBRA: &'static str = "Chart";
    const NAME: &'static str = "torus";
}

impl ToShaderNode for ChartTorus {
    const NODE: ShaderNode = ShaderNode {
        name: "chart_torus",
        node: None,
        root: &GLSL_CHART_TORUS,
        domain: Some("toroidal chart mapping R^3 -> C with conjugate symmetry on the major ring"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToWgslNode for ChartTorus {
    const NODE: WgslNode = WgslNode {
        name: "chart_torus",
        node: None,
        root: &WGSL_CHART_TORUS,
        domain: Some("toroidal chart mapping R^3 -> C with conjugate symmetry on the major ring"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToCudaNode for ChartTorus {
    const NODE: CudaNode = CudaNode {
        name: "chart_torus",
        node: None,
        root: &CUDA_CHART_TORUS,
        domain: Some("toroidal chart mapping R^3 -> C with conjugate symmetry on the major ring"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToMetalNode for ChartTorus {
    const NODE: MetalNode = MetalNode {
        name: "chart_torus",
        node: None,
        root: &METAL_CHART_TORUS,
        domain: Some("toroidal chart mapping R^3 -> C with conjugate symmetry on the major ring"),
        error: None,
        field: None,
        signature: None,
    };
}

impl ToBlenderNode for ChartTorus {
    const NODE: BlenderNode = BlenderNode::Group("maph.chart_torus");
}

impl ToMetalNode for ZetaPrime {
    const NODE: MetalNode = MetalNode {
        name: "zeta_prime",
        node: None,
        root: &METAL_ZETA_PRIME,
        domain: None,
        error: None,
        field: None,
        signature: None,
    };
}
