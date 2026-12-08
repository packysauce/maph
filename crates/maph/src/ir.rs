//! The shader node contract: the emitted function, the node-side trait, and the inventory.
//!
//! `#[glsl]` emits a `GlslFn` from a Rust body. The `ShaderNode` is the node-side row: the name
//! `carry glsl --node` takes, the `FunctionSpec` it binds to (if any), the emitted root, and the
//! numeric contract. `ToShaderNode` is the trait the node implements; a generic renderer is bounded
//! by it. The rows are collected by `inventory`, so there is no central shader list.

/// One GLSL definition, and the definitions it calls.
#[derive(Debug)]
pub struct GlslFn {
    /// The GLSL name.
    pub name: &'static str,
    /// The definition, already rendered.
    pub definition: &'static str,
    /// The definitions this one calls.
    pub dependencies: &'static [&'static GlslFn],
}

/// One node's shader row.
#[derive(Clone, Copy, Debug)]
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

/// The node-side shader contract.
pub trait ToShaderNode {
    /// The row.
    const NODE: ShaderNode;
}

#[cfg(feature = "registry")]
pub use inventory;

#[cfg(feature = "registry")]
inventory::collect!(ShaderNode);

/// Every shader row, in the order the linker collected them.
#[cfg(feature = "registry")]
pub fn shader_nodes() -> impl Iterator<Item = &'static ShaderNode> {
    inventory::iter::<ShaderNode>()
}
