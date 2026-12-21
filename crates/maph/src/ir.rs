//! The shader node contract: the emitted function, the node-side trait, and the inventory.
//!
//! `#[glsl]` emits a `GlslFn` from a Rust body, and `#[wgsl]` emits the same body as a `WgslFn`. A `ShaderNode` is
//! the GLSL-side row: the name `maph glsl --node` takes, the `FunctionSpec` it binds to (if any), the emitted root, and
//! the numeric contract. `ToShaderNode` is the trait the node implements; a generic renderer is bounded by it. The rows
//! are collected by `inventory`, so there is no central shader list. `WgslNode` is the same row for the WGSL backend.
//!
//! # Instantiations
//!
//! A shader row is **monomorphic by construction**: the attribute refuses generics, and the body takes its parameters
//! at run time. So there is one row per body, and an instantiation (`gamma at 1/2`, `sine at a quarter turn`) is a
//! value passed to [`Field::at`] or a uniform, not a second registry entry. The compile-time `At` types remain the
//! proof-side spelling of the same family; the two are not two registries, they are two readings of one body.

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

/// A shader body's **CPU evaluator**: the same body, callable as a field.
///
/// A renderer binds by name and cannot know the signature at the call site, so the ABI is one flat slice in
/// and four floats out. The packing is the body's own types, in order: `f32` is one slot, `V2` is two, `V3`
/// three, `V4` four. [`Field::inputs`] says how many floats [`Field::at`] reads; [`Field::outputs`] says how
/// many of the four returned floats are written, so a caller can ignore the padding without guessing.
///
/// This is the binding a Bevy material, a Blender driver or a texture bake needs: the shader text and the
/// CPU body are two renderings of the same `fn`, and neither is typed twice.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// The body, as a function of a flat argument slice.
    pub at: fn(&[f32]) -> [f32; 4],
    /// How many floats the function reads.
    pub inputs: u8,
    /// How many of the four returned floats are written.
    pub outputs: u8,
}

impl Field {
    /// The number of floats in and out, as `(inputs, outputs)`.
    ///
    /// A field is a function, not a checked claim: a caller that passes fewer floats than [`Field::inputs`]
    /// gets a panic from the body's own indexing rather than a quiet zero.
    pub const fn arity(&self) -> (usize, usize) {
        (self.inputs as usize, self.outputs as usize)
    }
}

/// One input socket of a shader body.
///
/// The shape is the Rust spelling (`f32`, `V2`, `V3`, `V4`) rather than the target's, because a renderer binds
/// the body before it knows whether it is compiling GLSL or WGSL. [`Port::slots`] is the flat-ABI width.
#[derive(Clone, Copy, Debug)]
pub struct Port {
    /// The parameter's name.
    pub name: &'static str,
    /// The Rust shape it takes.
    pub shape: &'static str,
    /// How many floats the shape occupies.
    pub slots: u8,
}

/// A shader body's signature, as a renderer binds it.
#[derive(Clone, Copy, Debug)]
pub struct Signature {
    /// The input sockets, in order.
    pub inputs: &'static [Port],
    /// The Rust shape the body returns.
    pub output: &'static str,
    /// How many floats the return occupies.
    pub slots: u8,
}

impl Signature {
    /// How many input sockets the body takes.
    pub const fn arity(&self) -> usize {
        self.inputs.len()
    }
}

/// One node's shader row.
#[derive(Clone, Copy, Debug)]
pub struct ShaderNode {
    /// The name `maph glsl --node` takes.
    pub name: &'static str,
    /// The registry function this body belongs to, when there is one.
    pub node: Option<&'static str>,
    /// The emitted function.
    pub root: &'static GlslFn,
    /// Where the numeric body is the definition.
    pub domain: Option<&'static str>,
    /// The approximation bound, when the body is numeric.
    pub error: Option<&'static str>,
    /// The CPU evaluator, when the signature is inside the field ABI.
    pub field: Option<Field>,
    /// The input sockets and the return shape, when both are inside the ABI.
    pub signature: Option<Signature>,
}

/// One WGSL definition, and the definitions it calls.
#[derive(Debug)]
pub struct WgslFn {
    /// The WGSL name.
    pub name: &'static str,
    /// The definition, already rendered.
    pub definition: &'static str,
    /// The definitions this one calls.
    pub dependencies: &'static [&'static WgslFn],
}

/// The operation a marker names: the algebra and the operation inside it.
///
/// This is the key lowering uses: the target traits live on the marker, never on the algebraic type, so two
/// operations on `V4` do not collide.
pub trait Operation {
    /// The algebra, as `OpSpec` spells it.
    const ALGEBRA: &'static str;
    /// The operation, as the trait method spells it.
    const NAME: &'static str;
}

/// A Blender target: a native node, a native node with an explicit `.operation` mode
/// (e.g. `ShaderNodeMath` with `EXPONENT`, `ShaderNodeVectorMath` with `SCALE`), or a named
/// node group this crate defines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlenderNode {
    /// A native Blender node idname.
    Native(&'static str),
    /// A native Blender node idname paired with its `.operation` enum setting.
    NativeOp {
        /// The Blender `bl_idname` (e.g. `"ShaderNodeMath"` or `"ShaderNodeVectorMath"`).
        idname: &'static str,
        /// The Blender node's `operation` enum value (e.g. `"MULTIPLY"`, `"EXPONENT"`, `"ABSOLUTE"`).
        operation: &'static str,
    },
    /// A node group this crate defines.
    Group(&'static str),
}

/// The Blender rendering of an operation, attached to its operation marker.
pub trait ToBlenderNode {
    /// The structured node or group.
    const NODE: BlenderNode;
}

/// One node's WGSL row.
#[derive(Clone, Copy, Debug)]
pub struct WgslNode {
    /// The name `maph wgsl --node` takes.
    pub name: &'static str,
    /// The registry function this body belongs to, when there is one.
    pub node: Option<&'static str>,
    /// The emitted function.
    pub root: &'static WgslFn,
    /// Where the numeric body is the definition.
    pub domain: Option<&'static str>,
    /// The approximation bound, when the body is numeric.
    pub error: Option<&'static str>,
    /// The CPU evaluator, when the signature is inside the field ABI.
    pub field: Option<Field>,
    /// The input sockets and the return shape, when both are inside the ABI.
    pub signature: Option<Signature>,
}

/// The node-side WGSL contract.
pub trait ToWgslNode {
    /// The row.
    const NODE: WgslNode;
}

#[cfg(feature = "registry")]
inventory::collect!(WgslNode);

/// Every WGSL row, in the order the linker collected them.
#[cfg(feature = "registry")]
pub fn wgsl_nodes() -> impl Iterator<Item = &'static WgslNode> {
    inventory::iter::<WgslNode>()
}

/// One CUDA definition, and the definitions it calls.
#[derive(Debug)]
pub struct CudaFn {
    /// The CUDA name.
    pub name: &'static str,
    /// The definition, already rendered (attribute defaults folded; a generic with no attribute
    /// keeps `{{NAME}}` placeholders and is rendered through [`CudaFn::render`]).
    pub definition: &'static str,
    /// The definition with every const generic parameter as a `{{NAME}}` placeholder.
    pub template: &'static str,
    /// The const generic parameters, in declaration order.
    pub params: &'static [&'static str],
    /// The attribute-supplied defaults for parameters (`DIM = 49`), if any.
    pub defaults: &'static [(&'static str, &'static str)],
    /// The definitions this one calls.
    pub dependencies: &'static [&'static CudaFn],
}

/// One node's CUDA row.
#[derive(Clone, Copy, Debug)]
pub struct CudaNode {
    /// The name `maph cuda --node` takes.
    pub name: &'static str,
    /// The registry function this body belongs to, when there is one.
    pub node: Option<&'static str>,
    /// The emitted function.
    pub root: &'static CudaFn,
    /// Where the numeric body is the definition.
    pub domain: Option<&'static str>,
    /// The approximation bound, when the body is numeric.
    pub error: Option<&'static str>,
    /// The CPU evaluator, when the signature is inside the field ABI.
    pub field: Option<Field>,
    /// The input sockets and the return shape, when both are inside the ABI.
    pub signature: Option<Signature>,
}

/// The node-side CUDA contract.
pub trait ToCudaNode {
    /// The row.
    const NODE: CudaNode;
}

#[cfg(feature = "registry")]
inventory::collect!(CudaNode);

/// Every CUDA row, in the order the linker collected them.
#[cfg(feature = "registry")]
pub fn cuda_nodes() -> impl Iterator<Item = &'static CudaNode> {
    inventory::iter::<CudaNode>()
}

/// One MSL definition, and the definitions it calls.
#[derive(Debug)]
pub struct MetalFn {
    /// The MSL name.
    pub name: &'static str,
    /// The definition, already rendered (attribute defaults folded; a generic with no attribute
    /// keeps `{{NAME}}` placeholders and is rendered through [`MetalFn::render`]).
    pub definition: &'static str,
    /// The definition with every const generic parameter as a `{{NAME}}` placeholder.
    pub template: &'static str,
    /// The const generic parameters, in declaration order.
    pub params: &'static [&'static str],
    /// The attribute-supplied defaults for parameters (`DIM = 49`), if any.
    pub defaults: &'static [(&'static str, &'static str)],
    /// The definitions this one calls.
    pub dependencies: &'static [&'static MetalFn],
}

/// One node's MSL row.
#[derive(Clone, Copy, Debug)]
pub struct MetalNode {
    /// The name the CLI takes.
    pub name: &'static str,
    /// The registry function this body belongs to, when there is one.
    pub node: Option<&'static str>,
    /// The emitted function.
    pub root: &'static MetalFn,
    /// Where the numeric body is the definition.
    pub domain: Option<&'static str>,
    /// The approximation bound, when the body is numeric.
    pub error: Option<&'static str>,
    /// The CPU evaluator, when the signature is inside the field ABI.
    pub field: Option<Field>,
    /// The input sockets and the return shape, when both are inside the ABI.
    pub signature: Option<Signature>,
}

/// The node-side MSL contract.
pub trait ToMetalNode {
    /// The row.
    const NODE: MetalNode;
}

#[cfg(feature = "registry")]
inventory::collect!(MetalNode);

/// Every MSL row, in the order the linker collected them.
#[cfg(feature = "registry")]
pub fn metal_nodes() -> impl Iterator<Item = &'static MetalNode> {
    inventory::iter::<MetalNode>()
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
