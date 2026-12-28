//! The arrow the rewrite engine was missing: a [`BodyGraph`] into a port [`Graph`], one dialect at a time.
//!
//! The two graphs disagree about exactly one thing. A `BodyGraph` is directed and may be **cyclic**, because a
//! rewrite rule may bring a cycle with it and the budget is what stops it; a port `Graph` numbers its nodes in
//! evaluation order and may only link **backwards**, so a cycle cannot be spelled at all. Lowering is therefore the
//! place where a cycle stops being a warning and becomes a refusal with a name.
//!
//! The second disagreement is vocabulary. A `BodyGraph` node is a `&'static OpSpec`; a target can spell some of
//! those and not others. [`crate::operators::targets_of`] is the key-to-target table (by row signature), and an
//! operation with
//! an empty column is refused by **both** halves -- `op` and `target` -- because either alone is not a finding a
//! reader can act on.
//!
//! # What this does not decide
//!
//! Types. `OpSpec` carries input and output *names*, and they are not compared here: the table has exactly one
//! nullary operation (`turn`) and nothing consumes what it produces, so a strict type check would refuse every
//! graph that can be built today. The arrow moves shapes; whether one shape may feed another is a claim about the
//! table, and it is not this module's.
//!
//! Socket names are positional (`in0`, `in1`) for the same reason: the target's own socket names are not in the
//! table yet. The day an `OpSpec` names its sockets, this is the function that stops inventing them.
//!
//! # Why this is in `pipeline`
//!
//! It was a top-level file, and it reached into `nodegraph` to build a picture — the one `lower -> pipeline` edge the
//! layers gate counted. Lowering *is* what leaves the crate: `BodyGraph` in, a port graph or a shader out. So it
//! lives with the rest of the backends, and `crate::lower::…` still resolves through the re-export.
use core::fmt;

use maph_macros::maph;

use crate::nodegraph::{Graph, Source as Port};
use crate::operators::OpSpec;
use crate::rewrite::{BodyGraph, IllTyped, NodeId, Source};

/// Every operation the shader can spell, a node tree can spell too.
///
/// The two target columns are filled together: 21 of 22 rows carry both a GLSL and a Blender spelling, and `wedge`
/// carries neither. A row that filled one and not the other would make the Blender target quietly narrower than the
/// shader target -- a dialect refusing an operation the picture could have drawn -- and this is the check that would
/// notice. WGSL is a separate spelling (see [`Wgsl`]), and every target reads the resolver rather than a fallback.
/// A row with no target entry is also a failure: the spelling table, not an empty fallback, is what a target reads.
///
/// The walk is a slice pattern and not a `for`, because `for` over a slice is not const and this has to be: `#[maph]`
/// on a `fn()` emits `const _: () = name();`, so the body runs at compile time or it does not run at all. `while let
/// [head, tail @ ..]` is the shape that lets a `const fn` walk a table.
#[maph(subject = crate::subject::Picture)]
const fn the_two_columns_are_filled_together() {
    let mut rest: &[OpSpec] = crate::operators::OPS;
    while let [head, tail @ ..] = rest {
        let targets = match crate::operators::targets_of(head) {
            Some(targets) => targets,
            None => panic!("an operation has no target row"),
        };
        assert!(
            targets.glsl.is_some() == targets.blender.is_some(),
            "an operation is spelled in one target and not the other"
        );
        rest = tail;
    }
}

/// A target that the operator table can spell.
///
/// A backend is a **spelling table**, not a branch in `lower`: adding one is an impl here and a column on
/// [`OpSpec`], and the refusal path (`Uncovered`) already names both halves of a missing row. The trait is
/// open on purpose; the three dialects below — GLSL, Blender, and WGSL — are the ones the repository ships,
/// not the ones it permits.
pub trait Dialect {
    /// The name a refusal prints.
    fn name(&self) -> &'static str;

    /// The target's spelling for this operation, when the table declares one.
    fn spell(&self, operation: &OpSpec) -> Option<&'static str>;

    /// Optional `.operation` mode on the emitted node (used by Blender for `ShaderNodeMath` / `ShaderNodeVectorMath`).
    fn operation(&self, _operation: &OpSpec) -> Option<&'static str> {
        None
    }
}

/// The shader spelling: a named function per operation.
pub struct Glsl;

/// The Blender spelling: the idname or node group a node tree shows.
pub struct Blender;

impl Dialect for Glsl {
    fn name(&self) -> &'static str {
        "glsl"
    }

    fn spell(&self, operation: &OpSpec) -> Option<&'static str> {
        crate::operators::targets_of(operation).and_then(|targets| targets.glsl)
    }
}

impl Dialect for Blender {
    fn name(&self) -> &'static str {
        "blender"
    }

    fn spell(&self, operation: &OpSpec) -> Option<&'static str> {
        crate::operators::targets_of(operation).and_then(|targets| targets.blender_name())
    }

    fn operation(&self, operation: &OpSpec) -> Option<&'static str> {
        crate::operators::targets_of(operation).and_then(|targets| targets.blender_operation())
    }
}

/// The WGSL spelling.
///
/// WGSL shares the helper names with GLSL (`cmul`, `qmul`, `length`) and spells its scalar type `f32` where GLSL
/// says `float`. The resolver carries the WGSL spelling explicitly: generated bodies keep their row name, and a
/// built-in such as `float` is written as WGSL's `f32`. The day an operation needs a different function — an
/// `atan2` where GLSL says `atan`, say — it gets its own row and this stops being a translation.
pub struct Wgsl;

impl Dialect for Wgsl {
    fn name(&self) -> &'static str {
        "wgsl"
    }

    fn spell(&self, operation: &OpSpec) -> Option<&'static str> {
        crate::operators::targets_of(operation).and_then(|targets| targets.wgsl)
    }
}

/// The WESL spelling: WGSL's function body, before Bevy's module imports and bindings.
///
/// WESL adds module syntax around a WGSL body; the operations and types are the WGSL ones. The runtime emitter
/// emits the body; a host that needs Bevy's `VertexOutput` and material bind group wraps it, as `Volume` does.
pub struct Wesl;

impl Dialect for Wesl {
    fn name(&self) -> &'static str {
        "wesl"
    }

    fn spell(&self, operation: &OpSpec) -> Option<&'static str> {
        crate::operators::targets_of(operation).and_then(|targets| targets.wgsl)
    }
}

/// The CUDA spelling.
///
/// CUDA C is C-like: typed locals (not WGSL's `let x: f32`), `float2`/`float4` vector types, and the CUDA
/// table in `maph-macros/src/cuda.rs` adds the bitwise operators and 64-bit integer types the GLSL/WGSL
/// tables refuse. What it does not add is threads, pointers or a reduction: `Emit` produces one function, as
/// it does for every other target, and the `__global__` wrapper stays with the host.
pub struct Cuda;

impl Dialect for Cuda {
    fn name(&self) -> &'static str {
        "cuda"
    }

    fn spell(&self, operation: &OpSpec) -> Option<&'static str> {
        crate::operators::targets_of(operation).and_then(|targets| targets.cuda)
    }
}

/// The Metal Shading Language spelling.
///
/// MSL is C++14: typed locals, `float2`/`float4` vectors, and the `#[metal]` table adds the bitwise operators
/// and 64-bit integers (`ulong`, `long`) the GLSL and WGSL tables refuse. `Emit` produces one function, as it
/// does for every other target; kernels are the host's wrapper.
pub struct Metal;

impl Dialect for Metal {
    fn name(&self) -> &'static str {
        "metal"
    }

    fn spell(&self, operation: &OpSpec) -> Option<&'static str> {
        crate::operators::targets_of(operation).and_then(|targets| targets.metal)
    }
}

/// An operation the target has no spelling for.
///
/// Both halves are carried on purpose: `wedge` alone is a missing row, `blender` alone is a missing target, and
/// only the pair says which of the two has to grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Uncovered {
    /// The operation's name, as the table spells it.
    pub op: &'static str,
    /// The dialect that could not spell it.
    pub target: &'static str,
}

impl fmt::Display for Uncovered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` has no {} spelling", self.op, self.target)
    }
}

/// Why a body graph could not become a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotLowerable {
    /// An operation with no spelling in the target.
    Uncovered(Uncovered),
    /// A node on a cycle. A picture numbers its nodes in evaluation order, and a cycle has no such numbering --
    /// so this is not a limit of effort, it is the absence of the thing the target requires.
    Cyclic(NodeId),
    /// An edge whose type does not match the socket. The graph is the wrong shape before any dialect is chosen, so
    /// this is checked first.
    IllTyped(IllTyped),
    /// A graph with a free parameter. A picture is closed — every socket is wired or a constant — and a *function*
    /// takes arguments, which a node tree cannot hold. Emit it instead (`Step::wgsl`).
    Open(NodeId),
}

impl From<Uncovered> for NotLowerable {
    fn from(covered: Uncovered) -> Self {
        Self::Uncovered(covered)
    }
}

impl fmt::Display for NotLowerable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Uncovered(why) => write!(f, "{why}"),
            Self::Cyclic(node) => write!(f, "node {node} closes a cycle, and no numbering exists"),
            Self::IllTyped(why) => write!(f, "{why}"),
            Self::Open(node) => write!(
                f,
                "node {node} reads a parameter: a picture is closed, and a step with arguments is a function"
            ),
        }
    }
}

/// The socket name for an input, by position.
///
/// Positional because the table does not name its sockets yet; see the module note.
fn socket(index: usize) -> String {
    let mut name = String::from("in");
    name.push_str(&index.to_string());
    name
}

impl BodyGraph {
    /// The reachable nodes, each after the nodes it takes, or the node that closes a cycle.
    ///
    /// [`BodyGraph::reachable`] is a pre-order walk, which is parent-first; a picture needs the other order, so this
    /// is a separate traversal rather than a reverse of that one.
    pub fn evaluation_order(&self) -> Result<Vec<NodeId>, NodeId> {
        fn visit(
            graph: &BodyGraph,
            id: NodeId,
            state: &mut [u8],
            out: &mut Vec<NodeId>,
        ) -> Result<(), NodeId> {
            match state[id as usize] {
                // on the stack: the walk came back to itself
                1 => return Err(id),
                2 => return Ok(()),
                _ => {}
            }
            state[id as usize] = 1;
            for input in graph.node(id).inputs {
                if let Source::Node(input) | Source::NodePort(input, _) = input {
                    visit(graph, *input, state, out)?;
                }
            }
            state[id as usize] = 2;
            out.push(id);
            Ok(())
        }

        let mut state = vec![0u8; self.len()];
        let mut out = Vec::new();
        if !self.is_empty() {
            visit(self, self.output, &mut state, &mut out)?;
        }
        Ok(out)
    }

    /// Lower into the port graph, in evaluation order, refusing the node it cannot spell.
    ///
    /// A closed picture refuses open parameters (`NotLowerable::Open`); use [`BodyGraph::lower_group`]
    /// when lowering an open shader/geometry node group with named `NodeGroupInput` parameters.
    pub fn lower<D: Dialect>(&self, dialect: D) -> Result<Graph, NotLowerable> {
        self.lower_inner(dialect, false)
    }

    /// Lower an open or closed [`BodyGraph`] into a [`Graph`] node group, preserving declared
    /// parameters (for `NodeGroupInput` sockets), `.operation` modes (`ShaderNodeMath`/`ShaderNodeVectorMath`),
    /// output ports (`Source::NodePort`), and float constants (`Source::FixedFloat`).
    pub fn lower_group<D: Dialect>(&self, dialect: D) -> Result<Graph, NotLowerable> {
        self.lower_inner(dialect, true)
    }

    fn lower_inner<D: Dialect>(
        &self,
        dialect: D,
        allow_parameters: bool,
    ) -> Result<Graph, NotLowerable> {
        if let Some(why) = self.ill_typed() {
            return Err(NotLowerable::IllTyped(why));
        }
        let order = self.evaluation_order().map_err(NotLowerable::Cyclic)?;
        let mut graph = Graph::default();
        if allow_parameters {
            graph.parameters = self
                .parameters
                .iter()
                .map(|p| crate::nodegraph::GroupParam {
                    name: p.name.to_string(),
                    algebra: p.algebra.to_string(),
                })
                .collect();
        }
        // body node -> port node, for the nodes already placed
        let mut placed = vec![crate::rewrite::NodeId::MAX; self.len()];
        for id in order {
            let node = self.node(id);
            let kind = dialect.spell(node.op).ok_or(Uncovered {
                op: node.op.name,
                target: dialect.name(),
            })?;
            let at = graph.push_with_op(kind, dialect.operation(node.op));
            placed[id as usize] = at;
            for (index, input) in node.inputs.iter().enumerate() {
                let source = match *input {
                    Source::Node(input) => {
                        // SeparateXYZ channel ops select port 0/1/2 on the Blender node automatically
                        let port = match (self.node(input).op.algebra, self.node(input).op.name) {
                            ("Vec3", "y") => 1,
                            ("Vec3", "z") => 2,
                            _ => 0,
                        };
                        Port::Back {
                            node: placed[input as usize],
                            port,
                        }
                    }
                    Source::NodePort(input, port) => Port::Back {
                        node: placed[input as usize],
                        port,
                    },
                    // a boundary value needs no placement, which is why it is the one case a graph can be closed
                    // with today: the operation table has no constant that any operation consumes
                    Source::Fixed(value) => Port::Fixed(value),
                    Source::FixedFloat(bits) => Port::FixedFloat(bits),
                    // a parameter is an argument: refused for closed pictures, wired to GroupInput for node groups
                    Source::Parameter(pidx) => {
                        if !allow_parameters {
                            return Err(NotLowerable::Open(id));
                        }
                        let name = self
                            .parameters
                            .get(pidx as usize)
                            .map(|p| p.name.to_string())
                            .unwrap_or_else(|| format!("p{pidx}"));
                        Port::Parameter { index: pidx, name }
                    }
                };
                graph
                    .feed(at, &socket(index), source)
                    // the order was computed from these same edges, so a refusal here is a bug in the ordering
                    .map_err(|_| {
                        NotLowerable::Cyclic(match *input {
                            Source::Node(input) | Source::NodePort(input, _) => input,
                            Source::Fixed(_) | Source::FixedFloat(_) | Source::Parameter(_) => at,
                        })
                    })?;
            }
        }
        Ok(graph)
    }
}

/// A graph built from two spellable operations, for the claims below.
#[cfg(test)]
fn pair() -> BodyGraph {
    let compose = crate::operators::OPS
        .iter()
        .find(|op| op.name == "compose" && op.algebra == "Complex2")
        .expect("the product");
    let norm = crate::operators::OPS
        .iter()
        .find(|op| op.name == "norm" && op.algebra == "Complex2")
        .expect("the modulus");
    let mut graph = BodyGraph::new();
    // two boundary values, because the table has no nullary operation producing a `Complex2`: a graph over it is
    // closed by its boundary or it is not closed at all
    let product = graph.add_node(compose, vec![Source::Fixed(1), Source::Fixed(0)]);
    graph.output = graph.add_node(norm, vec![Source::Node(product)]);
    graph
}

#[cfg(feature = "std")]
mod emit {
    use super::{BodyGraph, Cuda, Dialect, Glsl, Metal, Uncovered, Wesl, Wgsl};
    use crate::rewrite::{NodeId, Source};
    use core::fmt;

    /// Emit a runtime [`BodyGraph`] as one function, with the helper definitions the graph calls.
    ///
    /// This is the runtime counterpart of the `#[glsl]` / `#[wgsl]` macros: the graph is data, the dialect is a
    /// marker, the output is source. It is deliberately a **function**, not a complete shader: the entry point,
    /// uniforms, and render-target wrapper still belong to the host.
    pub trait Emit {
        /// Emit one function for the graph, or say why the graph cannot be written.
        fn emit(&self, graph: &BodyGraph) -> Result<String, EmitError>;
    }

    /// Why a graph could not be emitted.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum EmitError {
        /// There is no node to write.
        Empty,
        /// The graph contains a cycle, so no evaluation order exists.
        Cyclic(NodeId),
        /// The target has no spelling for an operation.
        Uncovered(Uncovered),
        /// The graph uses an algebra the target's type table does not name.
        Unsupported {
            /// The algebra name on the operation.
            algebra: &'static str,
            /// The target that could not name it.
            target: &'static str,
        },
        /// A nullary operation is a type token (`turn`), not a call this emitter can make.
        Nullary {
            /// The operation's name.
            operation: &'static str,
        },
        /// A node reads parameter `index`, and the graph declares no such parameter.
        UnboundParameter(u8),
        /// A const-generic template parameter could not be instantiated for the target.
        Template(String),
    }

    impl fmt::Display for EmitError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::Empty => write!(f, "the graph has no output"),
                Self::Cyclic(node) => write!(f, "node {node} closes a cycle"),
                Self::Uncovered(why) => write!(f, "{why}"),
                Self::Unsupported { algebra, target } => {
                    write!(f, "`{algebra}` has no {target} type")
                }
                Self::Nullary { operation } => {
                    write!(f, "`{operation}` is a type token, not a runtime call")
                }
                Self::UnboundParameter(index) => {
                    write!(f, "parameter {index} is read but never declared")
                }
                Self::Template(why) => write!(f, "{why}"),
            }
        }
    }

    impl From<Uncovered> for EmitError {
        fn from(why: Uncovered) -> Self {
            Self::Uncovered(why)
        }
    }

    struct Spellings {
        scalar: &'static str,
        vec2: &'static str,
        vec3: &'static str,
        vec4: &'static str,
        int32: Option<&'static str>,
        uint32: Option<&'static str>,
        uint64: Option<&'static str>,
        mask_buf: Option<&'static str>,
    }

    fn type_name<'a>(algebra: &str, spellings: &'a Spellings) -> Option<&'a str> {
        match algebra {
            "Real" | "Turn" => Some(spellings.scalar),
            "Complex2" | "Complex" => Some(spellings.vec2),
            "Vec3" | "Color" => Some(spellings.vec3),
            "Cyclotomic8" => Some(spellings.vec4),
            "Quaternion" | "Rotor" | "Vector3/Quaternion" => Some(spellings.vec4),
            // PGA3: a plane `(a,b,c,d)` and a point `(x,y,z,w)` are four floats; the side and the inner product
            // are scalars. Lines have six coefficients and have no spelling yet.
            "PGA3:v" | "PGA3:t" => Some(spellings.vec4),
            "PGA3:s" | "PGA3:ss" => Some(spellings.scalar),
            // Compute-only integer and buffer types (CUDA / Metal).
            "I32" => spellings.int32,
            "U32" => spellings.uint32,
            "U64" | "Usize" => spellings.uint64,
            "MaskBuf" => spellings.mask_buf,
            _ => None,
        }
    }

    /// A spelling that is an operator or field swizzle is written infix/postfix; anything else is a call.
    ///
    /// `operation_targets` spells the expression vocabulary `+`, `*`, `-` and component accessors `.x`/`.y`/`.z`,
    /// because those are what a reader of the generated source should see.
    fn call_or_infix(spelling: &str, arguments: &[String]) -> String {
        match (spelling, arguments) {
            ("+", [left, right]) => format!("({left} + {right})"),
            ("-", [left, right]) => format!("({left} - {right})"),
            ("*", [left, right]) => format!("({left} * {right})"),
            ("/", [left, right]) => format!("({left} / {right})"),
            ("-", [only]) => format!("(-{only})"),
            (".x" | ".y" | ".z" | ".w", [only]) => format!("({only}{spelling})"),
            _ => format!("{spelling}({})", arguments.join(", ")),
        }
    }

    fn format_f32(value: f32) -> String {
        let s = format!("{value}");
        if s.contains('.') || s.contains('e') || s.contains('E') {
            s
        } else {
            format!("{s}.0")
        }
    }

    fn float_literal(value: f32, algebra: &str, spellings: &Spellings) -> Option<String> {
        let real = format_f32(value);
        match algebra {
            "Real" | "Turn" | "PGA3:s" | "PGA3:ss" => Some(real),
            "Complex2" | "Complex" => Some(format!("{}({real}, 0.0)", spellings.vec2)),
            "Vec3" | "Color" => Some(format!("{}({real}, {real}, {real})", spellings.vec3)),
            "Quaternion" | "Rotor" | "Vector3/Quaternion" => {
                Some(format!("{}({real}, 0.0, 0.0, 0.0)", spellings.vec4))
            }
            _ => None,
        }
    }

    fn literal(value: i64, algebra: &str, spellings: &Spellings) -> Option<String> {
        let real = format!("{value}.0");
        match algebra {
            "Real" | "Turn" | "PGA3:s" | "PGA3:ss" => Some(real),
            // A boundary integer in a complex socket is on the real axis; in a quaternion socket it is the scalar.
            "Complex2" | "Complex" => Some(format!("{}({real}, 0.0)", spellings.vec2)),
            "Vec3" | "Color" => Some(format!("{}({real}, {real}, {real})", spellings.vec3)),
            "Cyclotomic8" => Some(format!("{}({real}, 0.0, 0.0, 0.0)", spellings.vec4)),
            "Quaternion" | "Rotor" | "Vector3/Quaternion" => {
                Some(format!("{}({real}, 0.0, 0.0, 0.0)", spellings.vec4))
            }
            "I32" if spellings.int32.is_some() => Some(value.to_string()),
            "U32" if spellings.uint32.is_some() => Some(format!("{value}u")),
            "U64" | "Usize" if spellings.uint64.is_some() => Some(value.to_string()),
            _ => None,
        }
    }

    fn emit_graph<D: Dialect, F>(
        dialect: &D,
        graph: &BodyGraph,
        spellings: &Spellings,
        gpu_header: bool,
        definitions: F,
    ) -> Result<String, EmitError>
    where
        F: Fn(&[&str]) -> Result<String, EmitError>,
    {
        if graph.is_empty() {
            return Err(EmitError::Empty);
        }
        let order = graph.evaluation_order().map_err(EmitError::Cyclic)?;
        let mut lines = Vec::new();
        let mut names = Vec::new();
        for id in order {
            let node = graph.node(id);
            let node_type = type_name(node.op.output, spellings).ok_or(EmitError::Unsupported {
                algebra: node.op.output,
                target: dialect.name(),
            })?;
            // The expression vocabulary's leaves are not calls: a `var` is an argument, and the constants are
            // literals. Everything else below is a call or an infix operator.
            let leaf = match node.op.name {
                "var" => match node.inputs.first() {
                    Some(Source::Parameter(index)) => Some(
                        graph
                            .parameters
                            .get(*index as usize)
                            .map(|parameter| parameter.name.to_string())
                            .ok_or(EmitError::UnboundParameter(*index))?,
                    ),
                    _ => None,
                },
                "zero" | "one" => {
                    let value = i64::from(node.op.name == "one");
                    Some(literal(value, node.op.output, spellings).ok_or(
                        EmitError::Unsupported {
                            algebra: node.op.output,
                            target: dialect.name(),
                        },
                    )?)
                }
                _ => None,
            };
            if let Some(leaf) = leaf {
                if node.op.name == "var" && node.inputs.is_empty() {
                    return Err(EmitError::Nullary {
                        operation: node.op.name,
                    });
                }
                if gpu_header {
                    lines.push(format!("    let n{id} = {leaf};"));
                } else {
                    lines.push(format!("    {node_type} n{id} = {leaf};"));
                }
                continue;
            }
            if node.inputs.is_empty() {
                return Err(EmitError::Nullary {
                    operation: node.op.name,
                });
            }
            let spelling = dialect.spell(node.op).ok_or(Uncovered {
                op: node.op.name,
                target: dialect.name(),
            })?;
            names.push(spelling);
            let mut arguments = Vec::with_capacity(node.inputs.len());
            for (index, input) in node.inputs.iter().enumerate() {
                let argument =
                    match input {
                        Source::Node(input) => format!("n{input}"),
                        Source::NodePort(input, port) => match port {
                            0 => format!("(n{input}.x)"),
                            1 => format!("(n{input}.y)"),
                            2 => format!("(n{input}.z)"),
                            _ => format!("(n{input}.w)"),
                        },
                        Source::Fixed(value) => {
                            let algebra = node.op.inputs.get(index).copied().ok_or(
                                EmitError::Unsupported {
                                    algebra: node.op.name,
                                    target: dialect.name(),
                                },
                            )?;
                            literal(*value, algebra, spellings).ok_or(EmitError::Unsupported {
                                algebra,
                                target: dialect.name(),
                            })?
                        }
                        Source::FixedFloat(bits) => {
                            let algebra = node.op.inputs.get(index).copied().ok_or(
                                EmitError::Unsupported {
                                    algebra: node.op.name,
                                    target: dialect.name(),
                                },
                            )?;
                            float_literal(f32::from_bits(*bits), algebra, spellings).ok_or(
                                EmitError::Unsupported {
                                    algebra,
                                    target: dialect.name(),
                                },
                            )?
                        }
                        Source::Parameter(index) => graph
                            .parameters
                            .get(*index as usize)
                            .map(|parameter| parameter.name.to_string())
                            .ok_or(EmitError::UnboundParameter(*index))?,
                    };
                arguments.push(argument);
            }
            let expression = call_or_infix(spelling, &arguments);
            if gpu_header {
                lines.push(format!("    let n{id} = {expression};"));
            } else {
                lines.push(format!("    {node_type} n{id} = {expression};"));
            }
        }

        let algebra = graph.node(graph.output).op.output;
        let return_type = type_name(algebra, spellings).ok_or(EmitError::Unsupported {
            algebra,
            target: dialect.name(),
        })?;
        let definitions = definitions(&names)?;
        let mut text = String::new();
        if !definitions.is_empty() {
            text.push_str(&definitions);
            text.push('\n');
        }
        let signature: Vec<String> = graph
            .parameters
            .iter()
            .map(|parameter| {
                let ty = type_name(parameter.algebra, spellings).ok_or(EmitError::Unsupported {
                    algebra: parameter.algebra,
                    target: dialect.name(),
                })?;
                Ok(if gpu_header {
                    format!("{}: {ty}", parameter.name)
                } else {
                    format!("{ty} {}", parameter.name)
                })
            })
            .collect::<Result<Vec<_>, EmitError>>()?;
        let arguments = signature.join(", ");
        if gpu_header {
            text.push_str(&format!("fn emitted({arguments}) -> {return_type} {{\n"));
        } else {
            text.push_str(&format!("{return_type} emitted({arguments}) {{\n"));
        }
        for line in lines {
            text.push_str(&line);
            text.push('\n');
        }
        text.push_str(&format!("    return n{};\n}}\n", graph.output));
        Ok(text)
    }

    #[cfg(feature = "registry")]
    fn wgsl_definitions(names: &[&str]) -> Result<String, EmitError> {
        let mut roots: Vec<&crate::ir::WgslFn> = Vec::new();
        for name in names {
            if let Some(node) = crate::ir::wgsl_nodes().find(|node| node.root.name == *name) {
                roots.push(node.root);
            }
        }
        Ok(crate::gl::wgsl_with_dependencies(&roots))
    }

    #[cfg(feature = "registry")]
    fn glsl_definitions(names: &[&str]) -> Result<String, EmitError> {
        let mut roots: Vec<&crate::ir::GlslFn> = Vec::new();
        for name in names {
            if let Some(node) = crate::ir::shader_nodes().find(|node| node.root.name == *name) {
                roots.push(node.root);
            }
        }
        Ok(crate::gl::with_dependencies(&roots))
    }

    const GRAPHICS_WGSL: Spellings = Spellings {
        scalar: "f32",
        vec2: "vec2<f32>",
        vec3: "vec3<f32>",
        vec4: "vec4<f32>",
        int32: None,
        uint32: None,
        uint64: None,
        mask_buf: None,
    };

    const GRAPHICS_GLSL: Spellings = Spellings {
        scalar: "float",
        vec2: "vec2",
        vec3: "vec3",
        vec4: "vec4",
        int32: None,
        uint32: None,
        uint64: None,
        mask_buf: None,
    };

    const COMPUTE_CUDA: Spellings = Spellings {
        scalar: "float",
        vec2: "float2",
        vec3: "float3",
        vec4: "float4",
        int32: Some("int"),
        uint32: Some("unsigned int"),
        uint64: Some("unsigned long long"),
        mask_buf: Some("unsigned long long*"),
    };

    const COMPUTE_METAL: Spellings = Spellings {
        scalar: "float",
        vec2: "float2",
        vec3: "float3",
        vec4: "float4",
        int32: Some("int"),
        uint32: Some("uint"),
        uint64: Some("ulong"),
        mask_buf: Some("device ulong*"),
    };

    #[cfg(feature = "registry")]
    impl Emit for Wgsl {
        fn emit(&self, graph: &BodyGraph) -> Result<String, EmitError> {
            emit_graph(self, graph, &GRAPHICS_WGSL, true, wgsl_definitions)
        }
    }

    #[cfg(feature = "registry")]
    impl Emit for Wesl {
        fn emit(&self, graph: &BodyGraph) -> Result<String, EmitError> {
            emit_graph(self, graph, &GRAPHICS_WGSL, true, wgsl_definitions)
        }
    }

    #[cfg(feature = "registry")]
    impl Emit for Glsl {
        fn emit(&self, graph: &BodyGraph) -> Result<String, EmitError> {
            emit_graph(self, graph, &GRAPHICS_GLSL, false, glsl_definitions)
        }
    }

    #[cfg(feature = "registry")]
    fn cuda_definitions_bound(
        names: &[&str],
        bindings: &[(String, String)],
    ) -> Result<String, EmitError> {
        let mut roots: Vec<&crate::ir::CudaFn> = Vec::new();
        for name in names {
            if let Some(node) = crate::ir::cuda_nodes().find(|node| node.root.name == *name) {
                roots.push(node.root);
            }
        }
        crate::gl::cuda_with_dependencies_bound(&roots, bindings).map_err(EmitError::Template)
    }

    #[cfg(feature = "registry")]
    impl Cuda {
        /// Emit a [`BodyGraph`] as a CUDA function with explicit const-generic bindings
        /// (e.g. `&[("WORDS", "8"), ("HOLO", "1")]`), instantiating every called `#[cuda]` template.
        pub fn emit_bound(
            &self,
            graph: &BodyGraph,
            bindings: &[(&str, usize)],
        ) -> Result<String, EmitError> {
            let owned: Vec<(String, String)> = bindings
                .iter()
                .map(|(k, v)| ((*k).to_string(), v.to_string()))
                .collect();
            emit_graph(self, graph, &COMPUTE_CUDA, false, |names| {
                cuda_definitions_bound(names, &owned)
            })
        }
    }

    #[cfg(feature = "registry")]
    impl Emit for Cuda {
        fn emit(&self, graph: &BodyGraph) -> Result<String, EmitError> {
            self.emit_bound(graph, &[])
        }
    }

    #[cfg(feature = "registry")]
    fn metal_definitions_bound(
        names: &[&str],
        bindings: &[(String, String)],
    ) -> Result<String, EmitError> {
        let mut roots: Vec<&crate::ir::MetalFn> = Vec::new();
        for name in names {
            if let Some(node) = crate::ir::metal_nodes().find(|node| node.root.name == *name) {
                roots.push(node.root);
            }
        }
        crate::gl::metal_with_dependencies_bound(&roots, bindings).map_err(EmitError::Template)
    }

    #[cfg(feature = "registry")]
    impl Metal {
        /// Emit a [`BodyGraph`] as a Metal Shading Language function with explicit const-generic
        /// bindings (e.g. `&[("WORDS", "8"), ("HOLO", "1")]`), instantiating every called `#[metal]`
        /// template.
        pub fn emit_bound(
            &self,
            graph: &BodyGraph,
            bindings: &[(&str, usize)],
        ) -> Result<String, EmitError> {
            let owned: Vec<(String, String)> = bindings
                .iter()
                .map(|(k, v)| ((*k).to_string(), v.to_string()))
                .collect();
            emit_graph(self, graph, &COMPUTE_METAL, false, |names| {
                metal_definitions_bound(names, &owned)
            })
        }
    }

    #[cfg(feature = "registry")]
    impl Emit for Metal {
        fn emit(&self, graph: &BodyGraph) -> Result<String, EmitError> {
            self.emit_bound(graph, &[])
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::operators::OPS;

        fn pair() -> BodyGraph {
            let compose = OPS
                .iter()
                .find(|op| op.name == "compose" && op.algebra == "Complex2")
                .expect("the complex product");
            let norm = OPS
                .iter()
                .find(|op| op.name == "norm" && op.algebra == "Complex2")
                .expect("the complex norm");
            let mut graph = BodyGraph::new();
            let product = graph.add_node(compose, vec![Source::Fixed(1), Source::Fixed(0)]);
            graph.output = graph.add_node(norm, vec![Source::Node(product)]);
            graph
        }

        #[test]
        fn a_graph_emits_wgsl_with_its_helpers() {
            let text = Wgsl.emit(&pair()).expect("the pair is writable");
            for required in [
                "fn emitted() -> f32",
                "let n0 = cmul(vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 0.0));",
                "let n1 = length(n0);",
                "return n1;",
                "fn cmul(",
            ] {
                assert!(text.contains(required), "missing `{required}`:\n{text}");
            }
        }

        #[test]
        fn a_graph_emits_glsl_with_its_helpers() {
            let text = Glsl.emit(&pair()).expect("the pair is writable");
            for required in [
                "float emitted()",
                "vec2 n0 = cmul(vec2(1.0, 0.0), vec2(0.0, 0.0));",
                "float n1 = length(n0);",
                "vec2 cmul(vec2 a, vec2 b)",
            ] {
                assert!(text.contains(required), "missing `{required}`:\n{text}");
            }
        }

        #[test]
        fn wesl_uses_the_wgsl_body() {
            let text = Wesl.emit(&pair()).expect("the pair is writable");
            assert!(text.contains("fn emitted() -> f32"), "{text}");
            assert!(text.contains("cmul(vec2<f32>(1.0, 0.0)"), "{text}");
        }

        #[test]
        fn operation_keys_resolve_to_their_target_rows() {
            let compose = OPS
                .iter()
                .find(|op| op.name == "compose" && op.algebra == "Quaternion")
                .expect("the quaternion product");
            let act = OPS
                .iter()
                .find(|op| op.name == "act" && op.algebra == "Quaternion")
                .expect("the quaternion action");
            assert_eq!(Glsl.spell(compose), Some("qmul"));
            assert_eq!(Wgsl.spell(compose), Some("qmul"));
            assert_eq!(Wesl.spell(compose), Some("qmul"));
            assert_eq!(crate::lower::Blender.spell(compose), Some("maph.qmul"));
            assert_eq!(
                crate::lower::Blender.spell(act),
                Some("ShaderNodeVectorRotate")
            );
        }

        #[test]
        fn a_zeta_graph_emits_the_registered_zeta() {
            let zeta = OPS
                .iter()
                .find(|op| op.name == "zeta" && op.algebra == "Complex2")
                .expect("the zeta value");
            let mut graph = BodyGraph::new();
            graph.output = graph.add_node(zeta, vec![Source::Fixed(1)]);
            let text = Wgsl.emit(&graph).expect("the zeta value is writable");
            for required in [
                "fn zeta(",
                "fn zeta_series(",
                "fn chi(",
                "let n0 = zeta(vec2<f32>(1.0, 0.0));",
            ] {
                assert!(text.contains(required), "missing `{required}`:\n{text}");
            }
            let text = Glsl.emit(&graph).expect("the zeta value is writable");
            assert!(text.contains("vec2 n0 = zeta(vec2(1.0, 0.0));"), "{text}");
        }

        #[test]
        fn a_quaternion_graph_emits_the_registered_qmul() {
            let compose = OPS
                .iter()
                .find(|op| op.name == "compose" && op.algebra == "Quaternion")
                .expect("the quaternion product");
            let norm = OPS
                .iter()
                .find(|op| op.name == "norm" && op.algebra == "Quaternion")
                .expect("the quaternion norm");
            let mut graph = BodyGraph::new();
            let product = graph.add_node(compose, vec![Source::Fixed(1), Source::Fixed(0)]);
            graph.output = graph.add_node(norm, vec![Source::Node(product)]);
            let text = Wgsl.emit(&graph).expect("the quaternion pair is writable");
            assert!(text.contains("fn qmul("), "{text}");
            assert!(
                text.contains("qmul(vec4<f32>(1.0, 0.0, 0.0, 0.0), vec4<f32>(0.0, 0.0, 0.0, 0.0))"),
                "{text}"
            );
            assert!(text.contains("length(n0)"), "{text}");
        }

        #[test]
        fn an_unspellable_operation_is_refused() {
            let wedge = OPS
                .iter()
                .find(|op| op.name == "wedge")
                .expect("the unsellable operation");
            let mut graph = BodyGraph::new();
            graph.output = graph.add_node(wedge, vec![Source::Fixed(0), Source::Fixed(1)]);
            assert!(matches!(Wgsl.emit(&graph), Err(EmitError::Uncovered(_))));
        }

        #[test]
        fn pow2_mask_opspec_lowers_to_metal_and_cuda_with_const_holo() {
            use crate::rewrite::Parameter;
            let adj = OPS
                .iter()
                .find(|op| op.algebra == "Pow2Mask" && op.name == "gale_adjacent")
                .expect("Pow2Mask/gale_adjacent OpSpec");
            let mut graph = BodyGraph::new();
            let masks = graph.add_parameter(Parameter {
                name: "masks",
                algebra: "MaskBuf",
            });
            let live = graph.add_parameter(Parameter {
                name: "live",
                algebra: "Usize",
            });
            let p = graph.add_parameter(Parameter {
                name: "p",
                algebra: "Usize",
            });
            let q = graph.add_parameter(Parameter {
                name: "q",
                algebra: "Usize",
            });
            let max_u = graph.add_parameter(Parameter {
                name: "max_union",
                algebra: "U32",
            });
            graph.output = graph.add_node(
                adj,
                vec![
                    Source::Parameter(masks),
                    Source::Parameter(live),
                    Source::Parameter(p),
                    Source::Parameter(q),
                    Source::Parameter(max_u),
                ],
            );

            // Graphics dialects refuse compute-only Pow2Mask ops cleanly
            assert!(matches!(
                Glsl.emit(&graph),
                Err(EmitError::Unsupported { .. })
            ));
            assert!(matches!(
                Wgsl.emit(&graph),
                Err(EmitError::Unsupported { .. })
            ));

            // Metal lowering with explicit const bindings: Mask512 (WORDS=8) with hologram ON (HOLO=1)
            let msl_on = Metal
                .emit_bound(&graph, &[("WORDS", 8), ("HOLO", 1)])
                .expect("Metal emits Pow2Mask/gale_adjacent with WORDS=8, HOLO=1");
            assert!(msl_on.contains("ulong u_mask[8]"), "{msl_on}");
            assert!(msl_on.contains("ulong real_words = (8 - 1);"), "{msl_on}");
            assert!(msl_on.contains("if ((1 != 0))"), "{msl_on}");
            assert!(msl_on.contains("popcount(v)"), "{msl_on}");
            assert!(
                msl_on.contains(
                    "int emitted(device ulong* masks, ulong live, ulong p, ulong q, uint max_union)"
                ),
                "{msl_on}"
            );

            // Metal lowering with Mask128 (WORDS=2) and hologram OFF (HOLO=0)
            let msl_off = Metal
                .emit_bound(&graph, &[("WORDS", 2), ("HOLO", 0)])
                .expect("Metal emits Pow2Mask/gale_adjacent with WORDS=2, HOLO=0");
            assert!(msl_off.contains("ulong u_mask[2]"), "{msl_off}");
            assert!(msl_off.contains("ulong real_words = (2 - 0);"), "{msl_off}");
            assert!(msl_off.contains("if ((0 != 0))"), "{msl_off}");

            // CUDA lowering with the exact same OpSpec graph and const bindings
            let cuda_on = Cuda
                .emit_bound(&graph, &[("WORDS", 8), ("HOLO", 1)])
                .expect("CUDA emits Pow2Mask/gale_adjacent with WORDS=8, HOLO=1");
            assert!(
                cuda_on.contains("unsigned long long u_mask[8]"),
                "{cuda_on}"
            );
            assert!(cuda_on.contains("__popcll(v)"), "{cuda_on}");
            assert!(cuda_on.contains("if ((1 != 0))"), "{cuda_on}");
        }

        /// Build the exact `riemann.blend` two-layer volumetric borealis transfer graph from OpSpec rows:
        /// `density(d) = 1.2 * (exp(-42.0 * |d|) + 0.004 * exp(-3.5 * |d|))`
        /// and verify the EXACT same `BodyGraph` lowers to GLSL, WGSL, and a Blender `ShaderNodeTree`
        /// with native `ShaderNodeMath` `.operation` modes, `FixedFloat` defaults, and `NodeGroupInput`!
        #[test]
        fn borealis_transfer_graph_lowers_to_glsl_wgsl_and_blender() {
            use crate::lower::Blender;
            use crate::rewrite::Parameter;

            let op = |algebra: &str, name: &str| {
                OPS.iter()
                    .find(|o| o.algebra == algebra && o.name == name)
                    .unwrap_or_else(|| panic!("missing OpSpec {algebra}/{name}"))
            };

            let mut g = BodyGraph::new();
            let p_d = g.add_parameter(Parameter {
                name: "d",
                algebra: "Real",
            });
            let ad = g.add_node(op("Real", "abs"), vec![Source::Parameter(p_d)]);
            let core_arg = g.add_node(
                op("Real", "mul"),
                vec![Source::Node(ad), Source::fixed_f32(-42.0)],
            );
            let core = g.add_node(op("Real", "exp"), vec![Source::Node(core_arg)]);
            let mist_arg = g.add_node(
                op("Real", "mul"),
                vec![Source::Node(ad), Source::fixed_f32(-3.5)],
            );
            let mist_e = g.add_node(op("Real", "exp"), vec![Source::Node(mist_arg)]);
            let mist = g.add_node(
                op("Real", "mul"),
                vec![Source::Node(mist_e), Source::fixed_f32(0.004)],
            );
            let sum = g.add_node(
                op("Real", "add"),
                vec![Source::Node(core), Source::Node(mist)],
            );
            g.output = g.add_node(
                op("Real", "mul"),
                vec![Source::Node(sum), Source::fixed_f32(1.2)],
            );

            // 1. GLSL lowering
            let glsl = Glsl.emit(&g).expect("GLSL emits borealis transfer graph");
            assert!(glsl.contains("float emitted(float d)"), "{glsl}");
            assert!(glsl.contains("abs(d)"), "{glsl}");
            assert!(glsl.contains("-42.0"), "{glsl}");
            assert!(glsl.contains("0.004"), "{glsl}");
            assert!(glsl.contains("1.2"), "{glsl}");

            // 2. WGSL lowering
            let wgsl = Wgsl.emit(&g).expect("WGSL emits borealis transfer graph");
            assert!(wgsl.contains("fn emitted(d: f32) -> f32"), "{wgsl}");
            assert!(wgsl.contains("exp("), "{wgsl}");

            // 3. Blender ShaderNodeTree lowering via lower_group (preserves .operation + FixedFloat + GroupInput)
            let bgraph = g
                .lower_group(Blender)
                .expect("Blender lowers borealis transfer group");
            assert_eq!(bgraph.parameters.len(), 1);
            assert_eq!(bgraph.parameters[0].name, "d");
            assert_eq!(bgraph.nodes().len(), 8);
            assert_eq!(bgraph.nodes()[0].kind, "ShaderNodeMath");
            assert_eq!(bgraph.nodes()[0].operation.as_deref(), Some("ABSOLUTE"));
            assert_eq!(bgraph.nodes()[1].operation.as_deref(), Some("MULTIPLY"));
            assert_eq!(bgraph.nodes()[2].operation.as_deref(), Some("EXPONENT"));
            assert_eq!(bgraph.nodes()[6].operation.as_deref(), Some("ADD"));
            assert_eq!(bgraph.nodes()[7].operation.as_deref(), Some("MULTIPLY"));
            assert!(matches!(
                bgraph.nodes()[7].inputs[1].source,
                crate::nodegraph::Source::FixedFloat(bits) if (f32::from_bits(bits) - 1.2).abs() < 1e-6
            ));
        }

        /// Stack a full 3D volumetric zeta pipeline in one `BodyGraph`:
        /// `pos: Vec3 -> Chart/torus -> Complex2/zeta -> Complex2/norm -> Real/log -> Zeta/borealis_density`
        /// and confirm GLSL, WGSL, and Blender all lower the exact same graph without hand glue!
        #[test]
        fn volumetric_zeta_torus_borealis_pipeline_lowers_across_dialects() {
            use crate::lower::Blender;
            use crate::rewrite::Parameter;

            let op = |algebra: &str, name: &str| {
                OPS.iter()
                    .find(|o| o.algebra == algebra && o.name == name)
                    .unwrap_or_else(|| panic!("missing OpSpec {algebra}/{name}"))
            };

            let mut g = BodyGraph::new();
            let pos = g.add_parameter(Parameter {
                name: "pos",
                algebra: "Vec3",
            });
            let s = g.add_node(
                op("Chart", "torus"),
                vec![
                    Source::Parameter(pos),
                    Source::fixed_f32(2.0),
                    Source::fixed_f32(4.5),
                ],
            );
            let z = g.add_node(op("Complex2", "zeta"), vec![Source::Node(s)]);
            let mag = g.add_node(op("Complex2", "norm"), vec![Source::Node(z)]);
            let lmag = g.add_node(op("Real", "log"), vec![Source::Node(mag)]);
            let py = g.add_node(op("Vec3", "y"), vec![Source::Parameter(pos)]);
            let dist = g.add_node(
                op("Real", "sub"),
                vec![Source::Node(py), Source::Node(lmag)],
            );
            g.output = g.add_node(op("Zeta", "borealis_density"), vec![Source::Node(dist)]);

            let glsl = Glsl
                .emit(&g)
                .expect("GLSL emits full volumetric torus borealis");
            for required in [
                "vec2 chart_torus(",
                "vec2 zeta(",
                "float borealis_density(",
                "float emitted(vec3 pos)",
                "chart_torus(pos, 2.0, 4.5)",
                "borealis_density(",
            ] {
                assert!(
                    glsl.contains(required),
                    "missing `{required}` in GLSL:\n{glsl}"
                );
            }

            let wgsl = Wgsl
                .emit(&g)
                .expect("WGSL emits full volumetric torus borealis");
            assert!(wgsl.contains("fn emitted(pos: vec3<f32>) -> f32"), "{wgsl}");
            assert!(wgsl.contains("fn chart_torus("), "{wgsl}");
            assert!(wgsl.contains("fn borealis_density("), "{wgsl}");

            let bgraph = g
                .lower_group(Blender)
                .expect("Blender lowers full volumetric torus borealis group");
            assert_eq!(bgraph.parameters[0].algebra, "Vec3");
            // Post-order DFS evaluates `py` (input 0 of SUBTRACT) first, then the torus->zeta->norm->log chain!
            assert_eq!(bgraph.nodes()[0].kind, "ShaderNodeSeparateXYZ");
            assert_eq!(bgraph.nodes()[1].kind, "maph.chart_torus");
            assert_eq!(bgraph.nodes()[2].kind, "maph.zeta");
            // Input 0 of the SUBTRACT node must read port 1 (Y) of SeparateXYZ!
            assert!(matches!(
                bgraph.nodes()[5].inputs[0].source,
                crate::nodegraph::Source::Back { node: 0, port: 1 }
            ));
            assert_eq!(bgraph.nodes()[5].operation.as_deref(), Some("SUBTRACT"));
            assert_eq!(bgraph.nodes()[6].kind, "maph.borealis_density");
        }
    }
}

#[cfg(feature = "std")]
pub use emit::{Emit, EmitError};

#[cfg(test)]
mod tests {
    use super::*;

    /// The picture has one fewer **back** link than it has nodes, because a port graph is a spanning tree.
    ///
    /// This is the property [`crate::nodegraph`] states about pictures in general, checked on a graph that came from
    /// the rewrite side. A boundary value is a constant, not a link: it comes from outside the picture, so it is
    /// counted separately and the spanning-tree arithmetic is over the edges the picture actually draws.
    #[test]
    fn lowering_drops_the_links_that_close_a_loop() {
        let port = pair().lower(Blender).expect("both operations spell");
        let back = port
            .nodes()
            .iter()
            .flat_map(|node| &node.inputs)
            .filter(|input| matches!(input.source, Port::Back { .. }))
            .count();
        assert!(
            back == port.nodes().len() - 1,
            "the picture drew {back} back links over {} nodes",
            port.nodes().len()
        );
        assert!(
            port.links() > back,
            "the boundary values were not carried as constants"
        );
    }

    /// Every link in a lowered picture points backwards, and the dialects agree on the shape they produce.
    #[test]
    fn a_lowered_link_never_points_forwards() {
        let graph = pair();
        let blender = graph.lower(Blender).expect("both operations spell");
        let glsl = graph.lower(Glsl).expect("both operations spell");
        let wgsl = graph.lower(Wgsl).expect("both operations spell");
        assert!(
            blender.nodes().len() == glsl.nodes().len() && glsl.nodes().len() == wgsl.nodes().len(),
            "the dialects disagreed about how many nodes the graph has"
        );
        for (index, node) in blender.nodes().iter().enumerate() {
            for input in &node.inputs {
                match input.source {
                    Port::Back { node, .. } => assert!(
                        (node as usize) < index,
                        "a link pointed forwards, which a picture cannot spell"
                    ),
                    // a boundary value or group input is carried, so it has no position to point from
                    Port::Fixed(_) | Port::FixedFloat(_) | Port::Parameter { .. } => {}
                }
            }
        }
    }

    /// WGSL shares the shader helper names and translates the one type token; the table stays the source.
    #[test]
    fn the_wgsl_dialect_translates_the_type_token() {
        let turn = crate::operators::OPS
            .iter()
            .find(|op| op.name == "turn")
            .expect("the nullary operation");
        let compose = crate::operators::OPS
            .iter()
            .find(|op| op.name == "compose" && op.algebra == "Complex2")
            .expect("the complex product");
        let wedge = crate::operators::OPS
            .iter()
            .find(|op| op.name == "wedge")
            .expect("the unsellable operation");
        assert_eq!(Wgsl.spell(turn), Some("f32"));
        assert_eq!(Wgsl.spell(compose), Some("cmul"));
        assert_eq!(Wgsl.spell(wedge), None);
    }

    #[test]
    fn the_wgsl_dialect_refuses_with_its_own_name() {
        let wedge = crate::operators::OPS
            .iter()
            .find(|op| op.name == "wedge")
            .expect("the unsellable operation");
        let mut graph = BodyGraph::new();
        graph.output = graph.add_node(wedge, Vec::new());
        let refused = graph.lower(Wgsl).unwrap_err();
        let NotLowerable::Uncovered(why) = refused else {
            panic!("a missing spelling was not reported as one: {refused}");
        };
        assert_eq!(why.op, "wedge");
        assert_eq!(why.target, "wgsl");
    }

    /// An edge that feeds the wrong type is refused before any dialect is chosen, and the refusal names the pair.
    ///
    /// `turn` produces a `Turn` and `compose` takes two `Complex2`, so the graph is the wrong shape on its own; which
    /// target it would have been lowered to is not the question.
    #[test]
    fn a_wrong_type_is_refused_and_names_the_pair() {
        let turn = crate::operators::OPS
            .iter()
            .find(|op| op.name == "turn")
            .expect("the nullary operation");
        let compose = crate::operators::OPS
            .iter()
            .find(|op| op.name == "compose" && op.algebra == "Complex2")
            .expect("the product");
        let mut graph = BodyGraph::new();
        let turn = graph.add_node(turn, Vec::new());
        graph.output = graph.add_node(compose, vec![Source::Node(turn), Source::Fixed(0)]);
        let refused = graph.lower(Glsl).unwrap_err();
        let NotLowerable::IllTyped(why) = refused else {
            panic!("a wrong type was not reported as one: {refused}");
        };
        assert_eq!(why.wants, "Complex2");
        assert_eq!(why.gets, "Turn");
        assert_eq!(why.input, 0);
        assert_eq!(
            why.to_string(),
            "node 1 input 0 takes `Complex2` and was fed `Turn`"
        );
    }

    #[test]
    fn the_refusal_names_both_halves() {
        let wedge = crate::operators::OPS
            .iter()
            .find(|op| op.name == "wedge")
            .expect("the operation with no spelling");
        let mut graph = BodyGraph::new();
        graph.output = graph.add_node(wedge, Vec::new());
        let refused = graph.lower(Blender).unwrap_err();
        let NotLowerable::Uncovered(why) = refused else {
            panic!("a missing spelling was not reported as one: {refused}");
        };
        assert_eq!(why.op, "wedge");
        assert_eq!(why.target, "blender");
        assert_eq!(why.to_string(), "`wedge` has no blender spelling");
    }

    /// A boundary value is the one way a graph can be closed.
    ///
    /// The operation table has a single nullary operation (`turn`, producing `Turn`) and no operation consumes
    /// `Turn`, so every internal edge of an acyclic graph bottoms out in something outside it. `Fixed` is that
    /// outside, and it lowers to the port graph's own constant rather than needing a node placed for it.
    #[test]
    fn a_boundary_value_needs_no_placement() {
        let compose = crate::operators::OPS
            .iter()
            .find(|op| op.name == "compose" && op.algebra == "Complex2")
            .expect("the product");
        let mut graph = BodyGraph::new();
        graph.output = graph.add_node(compose, vec![Source::Fixed(1), Source::Fixed(0)]);
        let port = graph.lower(Blender).expect("compose spells");
        assert_eq!(port.nodes().len(), 1, "a boundary value became a node");
        assert!(matches!(port.nodes()[0].inputs[0].source, Port::Fixed(1)));
        assert!(matches!(port.nodes()[0].inputs[1].source, Port::Fixed(0)));
    }

    #[test]
    fn a_cycle_has_no_numbering() {
        // two nodes, each taking the other
        let compose = crate::operators::OPS
            .iter()
            .find(|op| op.name == "compose" && op.algebra == "Complex2")
            .expect("the product");
        let mut graph = BodyGraph::new();
        graph.op.push(compose);
        graph.inputs.push(vec![Source::Node(1), Source::Node(1)]);
        graph.op.push(compose);
        graph.inputs.push(vec![Source::Node(0), Source::Node(0)]);
        graph.output = 1;
        assert!(!graph.is_acyclic(), "the test graph is not cyclic");
        assert!(matches!(graph.lower(Glsl), Err(NotLowerable::Cyclic(_))));
    }
}
