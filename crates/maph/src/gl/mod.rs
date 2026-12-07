//! The mathematics, rendered for a GPU.
//!
//! A shader is a second reading of the same functions. [`crate::gl::zeta`] writes ζ's states as ordinary Rust
//! functions; the [`glsl`] attribute compiles each body to a GLSL definition, and [`GlslFn::with_dependencies`] walks
//! the calls to emit them in dependency order. Nothing in the shader is typed twice: if a body changes, so does the
//! picture.
//!
//! The vector types and the scalar helpers below exist so the bodies are **valid Rust**. `V2` is `vec2`; `sqrt` is
//! GLSL's `sqrt`. The attribute maps one spelling onto the other.
//!
//! ```
//! use maph::gl::{vec2, V2};
//!
//! let z = vec2(3.0, 4.0);
//! assert_eq!(z.x, 3.0);
//! assert_eq!(z.y, 4.0);
//! let _ = V2 { x: 1.0, y: 2.0 };
//! ```

use core::ops::{Add, Div, Mul, Neg, Sub};

pub use maph_macros::glsl;

pub mod arithmetic;
pub mod quaternion;
pub mod zeta;

/// A two-vector, spelled `vec2` in GLSL.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V2 {
    /// The first component.
    pub x: f32,
    /// The second component.
    pub y: f32,
}

/// A three-vector, spelled `vec3` in GLSL.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3 {
    /// The first component.
    pub x: f32,
    /// The second component.
    pub y: f32,
    /// The third component.
    pub z: f32,
}

/// A four-vector: a quaternion's scalar and vector parts, spelled `vec4` in GLSL.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V4 {
    /// The scalar part.
    pub x: f32,
    /// The `i` coefficient.
    pub y: f32,
    /// The `j` coefficient.
    pub z: f32,
    /// The `k` coefficient.
    pub w: f32,
}

/// Construct a `V2`.
pub const fn vec2(x: f32, y: f32) -> V2 {
    V2 { x, y }
}

/// Construct a `V3`.
pub const fn vec3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

/// Construct a `V4`.
pub const fn vec4(x: f32, y: f32, z: f32, w: f32) -> V4 {
    V4 { x, y, z, w }
}

macro_rules! componentwise {
    ($t:ident { $($field:ident),+ }) => {
        impl Add for $t {
            type Output = $t;
            fn add(self, other: $t) -> $t {
                $t { $($field: self.$field + other.$field),+ }
            }
        }

        impl Sub for $t {
            type Output = $t;
            fn sub(self, other: $t) -> $t {
                $t { $($field: self.$field - other.$field),+ }
            }
        }

        impl Mul for $t {
            type Output = $t;
            fn mul(self, other: $t) -> $t {
                $t { $($field: self.$field * other.$field),+ }
            }
        }

        impl Div for $t {
            type Output = $t;
            fn div(self, other: $t) -> $t {
                $t { $($field: self.$field / other.$field),+ }
            }
        }

        impl Mul<f32> for $t {
            type Output = $t;
            fn mul(self, scalar: f32) -> $t {
                $t { $($field: self.$field * scalar),+ }
            }
        }

        impl Div<f32> for $t {
            type Output = $t;
            fn div(self, scalar: f32) -> $t {
                $t { $($field: self.$field / scalar),+ }
            }
        }

        impl Neg for $t {
            type Output = $t;
            fn neg(self) -> $t {
                $t { $($field: -self.$field),+ }
            }
        }
    };
}

componentwise!(V2 { x, y });
componentwise!(V3 { x, y, z });
componentwise!(V4 { x, y, z, w });

impl Mul<V2> for f32 {
    type Output = V2;
    fn mul(self, vector: V2) -> V2 {
        V2 {
            x: self * vector.x,
            y: self * vector.y,
        }
    }
}

impl Mul<V3> for f32 {
    type Output = V3;
    fn mul(self, vector: V3) -> V3 {
        V3 {
            x: self * vector.x,
            y: self * vector.y,
            z: self * vector.z,
        }
    }
}

impl Mul<V4> for f32 {
    type Output = V4;
    fn mul(self, vector: V4) -> V4 {
        V4 {
            x: self * vector.x,
            y: self * vector.y,
            z: self * vector.z,
            w: self * vector.w,
        }
    }
}

// The scalar helpers are GLSL's builtins, given a Rust body so the same source can run as a test and as a shader.

/// GLSL `sqrt`.
pub fn sqrt(x: f32) -> f32 {
    x.sqrt()
}

/// GLSL `abs`.
pub const fn abs(x: f32) -> f32 {
    x.abs()
}

/// GLSL `log`.
pub fn log(x: f32) -> f32 {
    x.ln()
}

/// GLSL `exp`.
pub fn exp(x: f32) -> f32 {
    x.exp()
}

/// GLSL `sin`.
pub fn sin(x: f32) -> f32 {
    x.sin()
}

/// GLSL `cos`.
pub fn cos(x: f32) -> f32 {
    x.cos()
}

/// GLSL `atan(y, x)`.
pub fn atan(y: f32, x: f32) -> f32 {
    y.atan2(x)
}

/// GLSL `floor`.
pub const fn floor(x: f32) -> f32 {
    x.floor()
}

/// GLSL `fract`.
pub fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// GLSL `pow`.
pub fn pow(x: f32, y: f32) -> f32 {
    x.powf(y)
}

/// GLSL `clamp`.
pub fn clamp(x: f32, low: f32, high: f32) -> f32 {
    if x < low {
        low
    } else if x > high {
        high
    } else {
        x
    }
}

/// GLSL `mix` for scalars.
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// GLSL `smoothstep`.
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// GLSL `dot`.
pub fn dot(a: V2, b: V2) -> f32 {
    a.x * b.x + a.y * b.y
}

/// GLSL `length`.
pub fn length(v: V2) -> f32 {
    sqrt(dot(v, v))
}

/// GLSL `mix` for vectors. The attribute renders the name back to `mix`.
pub fn mix_vec(a: V2, b: V2, t: f32) -> V2 {
    V2 {
        x: mix(a.x, b.x, t),
        y: mix(a.y, b.y, t),
    }
}

/// GLSL `mix` for colours. The attribute renders the name back to `mix`.
pub fn mix_col(a: V3, b: V3, t: f32) -> V3 {
    V3 {
        x: mix(a.x, b.x, t),
        y: mix(a.y, b.y, t),
        z: mix(a.z, b.z, t),
    }
}

/// One GLSL definition, and the definitions it calls.
///
/// The shape is `rs2glsl`'s `GlslItem`, reduced to what a `const` can hold. Dependencies are **derived** from the
/// body's calls by the attribute, not listed by hand, so a call added later is an edge and a call removed is a
/// smaller file.
pub struct GlslFn {
    /// The GLSL name.
    pub name: &'static str,
    /// The definition, already rendered.
    pub definition: &'static str,
    /// The definitions this one calls.
    pub dependencies: &'static [&'static GlslFn],
}

impl GlslFn {
    /// The definition, preceded by every definition it depends on, each appearing once.
    pub fn with_dependencies(&self) -> String {
        with_dependencies(&[self])
    }
}

/// Several roots, walked with one visited set: shared dependencies appear once.
pub fn with_dependencies(roots: &[&GlslFn]) -> String {
    fn walk<'a>(function: &'a GlslFn, seen: &mut Vec<&'a str>, out: &mut String) {
        if seen.contains(&function.name) {
            return;
        }
        seen.push(function.name);
        for dependency in function.dependencies {
            walk(dependency, seen, out);
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(function.definition);
    }

    let mut seen = Vec::new();
    let mut out = String::new();
    for root in roots {
        walk(root, &mut seen, &mut out);
    }
    out
}

/// One node's shader: the function name it binds to, the emitted root, and the numeric contract.
///
/// The `node` is the [`FunctionSpec`](crate::registry::FunctionSpec) name, when the shader has one. A
/// helper has no node; the render helpers and the quaternion kernel are helpers until a node is written
/// for them. The `root` is the `GlslFn` the `#[glsl]` macro emitted; its dependencies are the body's
/// calls, so the shader is the function's own body, not a hand-kept copy.
pub struct ShaderNode {
    /// The name `carry glsl --node` takes.
    pub name: &'static str,
    /// The registry function this body belongs to, when there is one.
    pub node: Option<&'static str>,
    /// The emitted function.
    pub root: &'static GlslFn,
    /// Where the numeric body is the definition.
    pub domain: Option<&'static str>,
    /// The approximation bound, when the body is numeric.
    pub error: Option<&'static str>,
}

/// Every shader root, including the helpers the math nodes call.
///
/// This is the single list `carry glsl` roots at. The node rows are the ones the registry can question;
/// a helper row has no `FunctionSpec`, and says so.
pub const SHADERS: &[ShaderNode] = &[
    ShaderNode {
        name: "zeta",
        node: Some("zeta"),
        root: &zeta::GLSL_ZETA,
        domain: Some("the Dirichlet series for Re s > 1; the reflection below it"),
        error: Some("the series is truncated and the strip is blended on the render scale"),
    },
    ShaderNode {
        name: "gamma",
        node: Some("gamma"),
        root: &zeta::GLSL_CGAMMA,
        domain: Some("Lanczos with the reflection branch for Re z < 0.5"),
        error: Some("Lanczos is a float approximation"),
    },
    ShaderNode {
        name: "sine",
        node: Some("sine"),
        root: &zeta::GLSL_CSIN,
        domain: Some("the complex sine"),
        error: None,
    },
    ShaderNode {
        name: "exponential",
        node: Some("exponential"),
        root: &zeta::GLSL_CEXP,
        domain: Some("the complex exponential"),
        error: None,
    },
    ShaderNode {
        name: "logarithm",
        node: Some("logarithm"),
        root: &zeta::GLSL_CLOG,
        domain: Some("the principal branch of the complex logarithm"),
        error: None,
    },
    ShaderNode {
        name: "archimedean_factor",
        node: Some("archimedean_factor"),
        root: &zeta::GLSL_CHI,
        domain: Some("the completed zeta factor chi"),
        error: Some("composed from the float gamma"),
    },
    ShaderNode {
        name: "pi",
        node: Some("pi"),
        root: &zeta::GLSL_PI,
        domain: Some("a float constant"),
        error: None,
    },
    ShaderNode {
        name: "is_prime",
        node: Some("is_prime"),
        root: &arithmetic::GLSL_IS_PRIME,
        domain: Some("trial division over the 32-bit int range"),
        error: None,
    },
    ShaderNode {
        name: "zeta_prime",
        node: None,
        root: &zeta::GLSL_ZETA_PRIME,
        domain: Some("a finite difference of zeta"),
        error: Some("the finite-difference step is 0.01 in the real direction"),
    },
    ShaderNode {
        name: "quaternion",
        node: None,
        root: &quaternion::GLSL_QROT,
        domain: Some("unit quaternions; q v q* is the sandwich"),
        error: None,
    },
    ShaderNode {
        name: "domain_colour",
        node: None,
        root: &zeta::GLSL_DOMAIN_COLOUR,
        domain: Some("the palette, not the mathematics"),
        error: None,
    },
    ShaderNode {
        name: "rosette",
        node: None,
        root: &zeta::GLSL_ROSETTE,
        domain: Some("the render helper"),
        error: None,
    },
    ShaderNode {
        name: "emission",
        node: None,
        root: &zeta::GLSL_EMISSION,
        domain: Some("the render helper"),
        error: None,
    },
];

/// The shader prelude: every [`SHADERS`] root, each definition once, dependencies first.
pub fn shader_roots() -> String {
    let roots: Vec<&GlslFn> = SHADERS.iter().map(|node| node.root).collect();
    with_dependencies(&roots)
}

/// The old name for [`shader_roots`], kept for callers that already say "prelude".
pub fn prelude() -> String {
    shader_roots()
}

#[cfg(all(test, feature = "registry"))]
mod shader_tests {
    use super::*;

    #[test]
    fn a_bound_shader_names_a_registered_function() {
        for node in SHADERS {
            if let Some(name) = node.node {
                assert!(
                    crate::registry::functions().any(|function| function.name == name),
                    "shader `{}` binds to function `{name}`, which is not registered",
                    node.name
                );
            }
        }
    }

    #[test]
    fn shader_node_names_are_unique() {
        let mut names = Vec::new();
        for node in SHADERS {
            assert!(
                !names.contains(&node.name),
                "duplicate shader node `{}`",
                node.name
            );
            names.push(node.name);
        }
    }

    #[test]
    fn a_function_finds_its_shader_body() {
        for name in [
            "zeta",
            "gamma",
            "sine",
            "exponential",
            "logarithm",
            "archimedean_factor",
            "pi",
            "is_prime",
        ] {
            let function = crate::registry::functions()
                .find(|function| function.name == name)
                .unwrap_or_else(|| panic!("function `{name}` is not registered"));
            let shader = function
                .shader()
                .unwrap_or_else(|| panic!("function `{name}` has no shader body"));
            assert_eq!(shader.name, name);
        }
    }

    #[test]
    fn every_root_has_its_definition() {
        for node in SHADERS {
            assert!(
                node.root.with_dependencies().contains(node.root.name),
                "shader `{}` did not emit `{}`",
                node.name,
                node.root.name
            );
        }
    }
}
