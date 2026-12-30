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

pub use crate::ir::{
    CudaFn, CudaNode, Field, GlslFn, MetalFn, MetalNode, Port, ShaderNode, Signature, ToCudaNode,
    ToMetalNode, ToShaderNode, ToWgslNode, WgslFn, WgslNode,
};
#[cfg(feature = "registry")]
pub use crate::ir::{cuda_nodes, metal_nodes, shader_nodes, wgsl_nodes};
pub use maph_macros::{cuda, glsl, metal, wgsl};

pub mod bonnet;
pub mod cyclotomic;
pub mod projective;
pub mod quaternion;
pub mod vector;
pub mod volume;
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

impl GlslFn {
    /// The definition, preceded by every definition it depends on, each appearing once.
    pub fn with_dependencies(&self) -> String {
        with_dependencies(&[self])
    }
}

impl WgslFn {
    /// The definition, preceded by every definition it depends on, each appearing once.
    pub fn with_dependencies(&self) -> String {
        wgsl_with_dependencies(&[self])
    }
}

/// Several WGSL roots, walked with one visited set: shared dependencies appear once.
pub fn wgsl_with_dependencies(roots: &[&WgslFn]) -> String {
    fn walk<'a>(function: &'a WgslFn, seen: &mut Vec<&'a str>, out: &mut String) {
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

/// Every WGSL root, in name order, with dependencies first.
#[cfg(feature = "registry")]
pub fn wgsl_roots() -> String {
    let mut roots: Vec<&WgslFn> = crate::ir::wgsl_nodes().map(|node| node.root).collect();
    roots.sort_by_key(|root| root.name);
    wgsl_with_dependencies(&roots)
}

/// Without the registry there is no population to walk.
#[cfg(not(feature = "registry"))]
pub fn wgsl_roots() -> String {
    String::new()
}

/// Fill a `{{NAME}}` template from a function's const generic parameters: attribute defaults
/// first, then explicit bindings. Every parameter must receive an integer literal, and every
/// binding must name a parameter; leftover placeholders are an error rather than broken source.
pub fn render_const_template(
    template: &str,
    params: &[&str],
    defaults: &[(&str, &str)],
    bindings: &[(String, String)],
) -> Result<String, String> {
    for (name, value) in bindings {
        if !params.contains(&name.as_str()) {
            continue;
        }
        if value.is_empty() || !value.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!("`{name}={value}` is not an integer literal"));
        }
    }
    let mut resolved: Vec<(String, String)> = defaults
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    for (name, value) in bindings {
        if !params.contains(&name.as_str()) {
            continue;
        }
        if let Some(slot) = resolved.iter_mut().find(|(key, _)| key == name) {
            slot.1 = value.clone();
        } else {
            resolved.push((name.clone(), value.clone()));
        }
    }
    let mut out = template.to_string();
    for param in params {
        let Some((_, value)) = resolved.iter().find(|(key, _)| key == param) else {
            return Err(format!(
                "missing value for const parameter `{param}`: pass `--const {param}=<int>`"
            ));
        };
        out = out.replace(&format!("{{{{{param}}}}}"), value);
    }
    if out.contains("{{") {
        return Err("unresolved template placeholder in emitted source".to_string());
    }
    Ok(out)
}

/// Several CUDA roots under one set of const generic bindings: shared dependencies appear once,
/// each instantiated at the same values.
pub fn cuda_with_dependencies_bound(
    roots: &[&CudaFn],
    bindings: &[(String, String)],
) -> Result<String, String> {
    fn walk<'a>(
        function: &'a CudaFn,
        seen: &mut Vec<&'a str>,
        out: &mut String,
        bindings: &[(String, String)],
    ) -> Result<(), String> {
        if seen.contains(&function.name) {
            return Ok(());
        }
        seen.push(function.name);
        for dependency in function.dependencies {
            walk(dependency, seen, out, bindings)?;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&function.render(bindings)?);
        Ok(())
    }
    let mut seen = Vec::new();
    let mut out = String::new();
    for root in roots {
        walk(root, &mut seen, &mut out, bindings)?;
    }
    Ok(out)
}

/// Several CUDA roots with attribute defaults only; a parameterized template with no defaults
/// falls back to its raw (placeholder) definition, which callers that need a concrete source
/// should render through [`cuda_with_dependencies_bound`].
pub fn cuda_with_dependencies(roots: &[&CudaFn]) -> String {
    cuda_with_dependencies_bound(roots, &[]).unwrap_or_else(|_| {
        fn walk<'a>(function: &'a CudaFn, seen: &mut Vec<&'a str>, out: &mut String) {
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
    })
}

impl CudaFn {
    /// Render the template at `bindings` over the attribute defaults.
    pub fn render(&self, bindings: &[(String, String)]) -> Result<String, String> {
        render_const_template(self.template, self.params, self.defaults, bindings)
    }

    /// The definition, preceded by every definition it depends on, each appearing once (defaults only).
    pub fn with_dependencies(&self) -> String {
        cuda_with_dependencies(&[self])
    }

    /// The same, with const generic bindings supplied by the caller.
    pub fn with_dependencies_bound(&self, bindings: &[(String, String)]) -> Result<String, String> {
        cuda_with_dependencies_bound(&[self], bindings)
    }
}

/// Every CUDA root, in name order, with dependencies first.
#[cfg(feature = "registry")]
pub fn cuda_roots() -> String {
    let mut roots: Vec<&CudaFn> = crate::ir::cuda_nodes()
        .map(|node| node.root)
        .filter(|root| {
            root.params
                .iter()
                .all(|param| root.defaults.iter().any(|(name, _)| name == param))
        })
        .collect();
    roots.sort_by_key(|root| root.name);
    cuda_with_dependencies(&roots)
}

/// Without the registry there is no population to walk.
#[cfg(not(feature = "registry"))]
pub fn cuda_roots() -> String {
    String::new()
}

/// Several MSL roots under one set of const generic bindings: shared dependencies appear once,
/// each instantiated at the same values.
pub fn metal_with_dependencies_bound(
    roots: &[&MetalFn],
    bindings: &[(String, String)],
) -> Result<String, String> {
    fn walk<'a>(
        function: &'a MetalFn,
        seen: &mut Vec<&'a str>,
        out: &mut String,
        bindings: &[(String, String)],
    ) -> Result<(), String> {
        if seen.contains(&function.name) {
            return Ok(());
        }
        seen.push(function.name);
        for dependency in function.dependencies {
            walk(dependency, seen, out, bindings)?;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&function.render(bindings)?);
        Ok(())
    }
    let mut seen = Vec::new();
    let mut out = String::new();
    for root in roots {
        walk(root, &mut seen, &mut out, bindings)?;
    }
    Ok(out)
}

/// Several MSL roots with attribute defaults only; a parameterized template with no defaults
/// falls back to its raw (placeholder) definition.
pub fn metal_with_dependencies(roots: &[&MetalFn]) -> String {
    metal_with_dependencies_bound(roots, &[]).unwrap_or_else(|_| {
        fn walk<'a>(function: &'a MetalFn, seen: &mut Vec<&'a str>, out: &mut String) {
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
    })
}

impl MetalFn {
    /// Render the template at `bindings` over the attribute defaults.
    pub fn render(&self, bindings: &[(String, String)]) -> Result<String, String> {
        render_const_template(self.template, self.params, self.defaults, bindings)
    }

    /// The definition, preceded by every definition it depends on, each appearing once (defaults only).
    pub fn with_dependencies(&self) -> String {
        metal_with_dependencies(&[self])
    }

    /// The same, with const generic bindings supplied by the caller.
    pub fn with_dependencies_bound(&self, bindings: &[(String, String)]) -> Result<String, String> {
        metal_with_dependencies_bound(&[self], bindings)
    }
}

/// Every MSL root, in name order, with dependencies first.
#[cfg(feature = "registry")]
pub fn metal_roots() -> String {
    let mut roots: Vec<&MetalFn> = crate::ir::metal_nodes()
        .map(|node| node.root)
        .filter(|root| {
            root.params
                .iter()
                .all(|param| root.defaults.iter().any(|(name, _)| name == param))
        })
        .collect();
    roots.sort_by_key(|root| root.name);
    metal_with_dependencies(&roots)
}

/// Without the registry there is no population to walk.
#[cfg(not(feature = "registry"))]
pub fn metal_roots() -> String {
    String::new()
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

/// Every shader root, including the helpers the math nodes call.
///
/// The shader prelude: every inventory root, each definition once, dependencies first.
pub fn shader_roots() -> String {
    #[cfg(feature = "registry")]
    {
        let mut roots: Vec<&GlslFn> = crate::ir::shader_nodes().map(|node| node.root).collect();
        // The inventory order is linker-dependent; the generated page must not be.
        roots.sort_by_key(|root| root.name);
        with_dependencies(&roots)
    }
    #[cfg(not(feature = "registry"))]
    {
        String::new()
    }
}

/// The old name for [`shader_roots`], kept for callers that already say "prelude".
pub fn prelude() -> String {
    shader_roots()
}

#[cfg(all(test, feature = "registry"))]
mod wgsl_tests {
    #[test]
    fn a_wgsl_row_is_emitted_from_the_same_body() {
        let node = crate::ir::wgsl_nodes()
            .find(|node| node.name == "cmul")
            .expect("cmul has a WGSL row");
        assert!(
            node.root
                .definition
                .starts_with("fn cmul(a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {"),
            "{}",
            node.root.definition
        );
        assert!(
            node.root.definition.contains("vec2<f32>("),
            "{}",
            node.root.definition
        );
        assert_eq!(node.field.map(|field| field.arity()), Some((4, 2)));
        let signature = node.signature.expect("cmul has a signature");
        assert_eq!(signature.arity(), 2);
        assert_eq!(signature.inputs[0].name, "a");
        assert_eq!(signature.inputs[0].shape, "V2");
        assert_eq!(signature.inputs[0].slots, 2);
        assert_eq!(signature.inputs[1].name, "b");
        assert_eq!(signature.output, "V2");
        assert_eq!(signature.slots, 2);
    }

    #[test]
    fn a_wgsl_body_spells_the_loop_the_way_wgsl_does() {
        let node = crate::ir::wgsl_nodes()
            .find(|node| node.name == "zeta_series")
            .expect("zeta_series has a WGSL row");
        let text = node.root.definition;
        assert!(text.contains("var sum: vec2<f32>"), "{text}");
        assert!(
            text.contains("for (var n: i32 = 1; n < SERIES_TERM_CEILING; n = n + 1)"),
            "{text}"
        );
        assert!(text.contains("i32(clamp("), "{text}");
    }

    #[test]
    fn wgsl_dependencies_come_before_the_root() {
        let node = crate::ir::wgsl_nodes()
            .find(|node| node.name == "zeta")
            .expect("zeta has a WGSL row");
        let text = node.root.with_dependencies();
        for required in [
            "const PI: f32",
            "fn cmul(",
            "fn cgamma(",
            "fn zeta_series(",
            "fn zeta(",
        ] {
            assert!(text.contains(required), "missing `{required}`:\n{text}");
        }
        let root = text.find("fn zeta(").expect("zeta");
        for dependency in ["fn cgamma(", "fn zeta_series(", "const PI: f32"] {
            let at = text.find(dependency).expect(dependency);
            assert!(at < root, "`{dependency}` came after its user");
        }
    }

    #[test]
    fn every_wgsl_row_bound_to_a_function_names_a_registered_function() {
        for node in crate::ir::wgsl_nodes() {
            if let Some(name) = node.node {
                assert!(
                    crate::registry::functions().any(|function| function.name == name),
                    "WGSL `{}` binds to function `{name}`, which is not registered",
                    node.name
                );
            }
        }
    }
}

#[cfg(all(test, feature = "registry"))]
mod shader_tests {
    #[test]
    fn a_bound_shader_names_a_registered_function() {
        for node in crate::ir::shader_nodes() {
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
        for node in crate::ir::shader_nodes() {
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
            "log_potential",
            "log_derivative",
            "phase",
            "newton_flow",
            "energy_density",
        ] {
            let _function = crate::registry::functions()
                .find(|function| function.name == name)
                .unwrap_or_else(|| panic!("function `{name}` is not registered"));
            let shader = crate::ir::shader_nodes()
                .find(|node| node.node == Some(name))
                .unwrap_or_else(|| panic!("function `{name}` has no shader body"));
            assert_eq!(shader.name, name);
        }
    }

    #[test]
    fn every_root_has_its_definition() {
        for node in crate::ir::shader_nodes() {
            assert!(
                node.root.with_dependencies().contains(node.root.name),
                "shader `{}` did not emit `{}`",
                node.name,
                node.root.name
            );
        }
    }

    #[test]
    fn a_field_samples_the_body_it_was_rendered_from() {
        let node = crate::ir::shader_nodes()
            .find(|node| node.name == "zeta")
            .expect("zeta has a shader row");
        let field = node.field.expect("zeta is inside the field ABI");
        assert_eq!(field.arity(), (2, 2));
        let point = crate::gl::V2 { x: 0.5, y: 2.0 };
        let sampled = (field.at)(&[point.x, point.y]);
        let direct = crate::gl::zeta::zeta(point);
        assert!((sampled[0] - direct.x).abs() < 1.0e-6);
        assert!((sampled[1] - direct.y).abs() < 1.0e-6);
    }

    #[test]
    fn a_glsl_signature_names_every_socket() {
        let node = crate::ir::shader_nodes()
            .find(|node| node.name == "cmul")
            .expect("cmul has a shader row");
        let signature = node.signature.expect("cmul has a signature");
        assert_eq!(signature.arity(), 2);
        assert_eq!(signature.inputs[0].name, "a");
        assert_eq!(signature.inputs[0].shape, "V2");
        assert_eq!(signature.inputs[1].name, "b");
        assert_eq!(signature.output, "V2");
        assert_eq!(signature.slots, 2);
    }

    #[test]
    fn a_scalar_field_writes_one_slot_and_pads_the_rest() {
        let node = crate::ir::shader_nodes()
            .find(|node| node.name == "phase")
            .expect("phase has a shader row");
        let field = node.field.expect("phase is inside the field ABI");
        assert_eq!(field.arity(), (2, 1));
        let point = crate::gl::V2 { x: 0.5, y: 2.0 };
        let sampled = (field.at)(&[point.x, point.y]);
        assert!((sampled[0] - crate::gl::bonnet::arg_zeta(point)).abs() < 1.0e-6);
        assert_eq!(sampled[1..], [0.0, 0.0, 0.0]);
    }
}
