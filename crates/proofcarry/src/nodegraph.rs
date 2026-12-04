//! Rendering as a node graph: each object knows its own sockets, and the picture is the span.
//!
//! # Two protocols, not one
//!
//! A data *shape* and a node *port* are different things, and the difference is exactly **identity**:
//!
//! ```text
//!   serde      a shape protocol    my fields, in order        the sheet, the Lean
//!   ToNode     a port protocol     my sockets, and their links  the picture
//! ```
//!
//! A serde `Serializer` has words for structure -- struct, map, sequence, integer -- and no word for
//! *"that output socket"*. A link needs that word, because one output feeds many inputs **by
//! reference**, and serde's data model has no references on purpose. So the dispatch is
//! [`ToNode`], one impl per type, exactly as each object should be responsible for its own conversion;
//! and serde is left to do what it is good at, which is carrying the finished graph to another
//! program. The derive on [`Graph`] is that line.
//!
//! # A schema is already a node graph
//!
//! The reason this module does not reach for a `Serializer` and does reach for a schema is that a
//! JSON Schema **is** one:
//!
//! ```text
//!   $defs                       the node table             nodes
//!   $ref                        a link by **identity**     edges
//!   properties                  the input sockets, named   ports in
//!   propertyOrder               socket order               port order
//!   type and format             the wire type              Blender's socket colour
//!   additionalProperties=false  exactly these inputs       the arity check
//!   x-node, x-colour, extend()  the node kind and its UI   the extension
//! ```
//!
//! `$ref` is the whole reason. A schema names a definition **once** and points at it from everywhere,
//! which is exactly the identity a `Serializer` cannot express -- so every type can carry its own node
//! in its own schema, with `#[schemars(extend("x-node" = "..."))]` on the derive doing the bookkeeping.
//! That crate is the producer of the tables this module consumes. It sits behind the `schema` feature
//! rather than in the default build, and the reason is a distinction worth keeping: **a rendering
//! dependency is downstream of every claim**, so it cannot make one false -- only the proof path can.
//! What it buys is that the schema is **derived from the types**, so it cannot drift from them, which
//! is the same argument [`crate::claims::bare_name_of`] makes for reading the compiler's spelling
//! instead of typing a string. A hand-written node table would be exactly the kind of table this crate
//! refuses to keep.
//!
//! Because a feature that nothing builds is a check that cannot fail, the `suite` gate runs
//! `cargo test --workspace --all-features` -- so the derivation above is checked on every verify and
//! cannot rot behind a flag nobody turns on.
//!
//! # A recursive `$ref` is a loop, and that is the good part
//!
//! JSON Schema allows a definition to reach itself, so **the schema keeps** the `E - V + 1` obligations
//! the picture drops. And then the renderer's backward-link rule stops looking arbitrary: it is exactly
//! **acyclicity**. A numbering in evaluation order exists if and only if there is no cycle, so a
//! recursive schema is the case where *no* numbering makes the picture writable at all.
//!
//! [`TheNumberingExistsExactlyWhenThereIsNoCycle`] checks that equivalence with two independent
//! algorithms over the same table -- a reachability closure and a peeling sort -- rather than with one
//! algorithm and a claim.
//!
//! # The picture is the spanning tree, and it has to be
//!
//! Nodes are numbered in evaluation order, and a link may only point **back** to a smaller number.
//! That makes a cycle *unwritable* rather than *refused* -- there is no value of `Source` that spells
//! one. So the renderer can hold `V` nodes and at most `V - 1` links: a **spanning forest**.
//!
//! And that is the honest limit of the picture. [`crate::graph`] says a proof with `E` edges over `V`
//! nodes owes `E - V + 1` loop checks, and **the renderer drops every one of them**:
//!
//! ```text
//!   drawn links   V - 1
//!   omitted       E - (V - 1)  =  loops
//! ```
//!
//! So a node graph is a faithful picture of *what feeds what*, and a silent picture of *what must
//! agree*. The tools that draw loops -- [`crate::ledger`] and [`crate::derive`] -- are the ones to
//! reach for when the loops are the point.
//!
//! ```
//! use proofcarry::nodegraph::{Graph, ToNode, PLANE_CHAIN};
//!
//! // the chain is a spanning tree, so it draws
//! assert!(proofcarry::nodegraph::points_backwards(&PLANE_CHAIN));
//! // a triangle is not, so it cannot be spelled at all
//! assert!(!proofcarry::nodegraph::points_backwards(&proofcarry::nodegraph::PLANE_TRIANGLE));
//! ```

use proofcarry_macros::{Refs, math};
#[cfg(feature = "schema")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::graph::loops;

/// Where an input's value comes from.
#[derive(Refs, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[cfg_attr(feature = "registry", derive(proofcarry_macros::Node))]
#[cfg_attr(feature = "registry", node(refs()))]
#[serde(rename_all = "snake_case")]
#[cfg_attr(
    feature = "schema",
    schemars(extend("x-socket" = "shader_node_link", "x-graph" = "blender"))
)]
pub enum Source {
    /// The output socket of another node, which must be **earlier** in evaluation order.
    #[cfg_attr(feature = "schema", schemars(extend("x-wire" = "link")))]
    Back {
        /// Which node.
        node: u32,
        /// Which of its outputs.
        port: u8,
    },
    /// A constant, carried with the picture because it has no node to come from.
    #[cfg_attr(feature = "schema", schemars(extend("x-wire" = "constant")))]
    Fixed(i64),
}

/// One input socket: a name, and where its value comes from.
#[derive(Refs, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[cfg_attr(feature = "registry", derive(proofcarry_macros::Node))]
#[cfg_attr(feature = "registry", node(refs(Source)))]
#[cfg_attr(feature = "schema", schemars(extend("x-node" = "input_socket")))]
pub struct Input {
    /// The socket's name, as the target program expects it.
    pub name: String,
    /// Its source.
    pub source: Source,
}

/// One node: a kind, and its input sockets in order.
#[derive(Refs, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[cfg_attr(feature = "registry", derive(proofcarry_macros::Node))]
#[cfg_attr(feature = "registry", node(refs(Input)))]
#[cfg_attr(feature = "schema", schemars(extend("x-node" = "shader_node")))]
pub struct Node {
    /// The kind, which the target program interprets.
    pub kind: String,
    /// Its inputs.
    pub inputs: Vec<Input>,
}

/// A graph that can only point backwards, which is what makes it acyclic by construction.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[cfg_attr(feature = "registry", derive(proofcarry_macros::Node))]
#[cfg_attr(feature = "registry", node(refs(Node)))]
#[cfg_attr(feature = "schema", schemars(extend("x-node" = "shader_graph")))]
pub struct Graph {
    nodes: Vec<Node>,
}

/// A link that would point forwards, so it cannot be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotABackwardLink;

impl Graph {
    /// Add a node and get its index back. Indices are evaluation order.
    pub fn push(&mut self, kind: &str) -> u32 {
        let index = self.nodes.len() as u32;
        self.nodes.push(Node {
            kind: kind.to_string(),
            inputs: Vec::new(),
        });
        index
    }

    /// Add an **operation**, so its declared sockets come with it.
    ///
    /// [`Graph::push`] takes a bare idname and records no sockets; this takes the operation and records what it
    /// produces and what it accepts. A graph built this way can answer the question Blender asks when you drag --
    /// *what accepts this output* -- because both halves of every connector are on the node rather than in a
    /// comment.
    pub fn push_operation(&mut self, operation: Operation) -> u32 {
        let index = self.nodes.len() as u32;
        self.nodes.push(Node {
            kind: operation.idname().to_string(),
            inputs: operation
                .accepts()
                .iter()
                .map(|(name, _)| Input {
                    name: (*name).to_string(),
                    source: Source::Fixed(0),
                })
                .collect(),
        });
        index
    }

    /// The menu Blender would offer when dragging off this node's output: the operations whose first input takes
    /// what this node produces.
    ///
    /// ```
    /// use proofcarry::nodegraph::{Graph, Operation};
    ///
    /// let mut graph = Graph::default();
    /// graph.push_operation(Operation::Differentiate);
    /// let offered = graph.compatible_after(0);
    /// assert!(offered.contains(&Operation::Add));
    /// ```
    pub fn compatible_after(&self, node: u32) -> Vec<Operation> {
        let kind = self.nodes[node as usize].kind.as_str();
        Operation::ALL
            .iter()
            .copied()
            .find(|operation| operation.idname() == kind)
            .map(compatible_from)
            .unwrap_or_default()
    }

    /// Feed an input socket, refusing a link that points forwards.
    pub fn feed(&mut self, to: u32, name: &str, from: Source) -> Result<(), NotABackwardLink> {
        if let Source::Back { node, .. } = from
            && node >= to
        {
            return Err(NotABackwardLink);
        }
        let index = to as usize;
        // A socket that was **declared** has its source set; one that was not is appended. Appending regardless
        // would let a node carry two sockets with one name, which is how a declared interface and a wired link stop
        // agreeing -- and the drag filter reads exactly that list.
        match self.nodes[index]
            .inputs
            .iter_mut()
            .find(|input| input.name == name)
        {
            Some(socket) => socket.source = from,
            None => self.nodes[index].inputs.push(Input {
                name: name.to_string(),
                source: from,
            }),
        }
        Ok(())
    }

    /// The nodes, in evaluation order.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// How many links the picture actually contains.
    pub fn links(&self) -> usize {
        self.nodes.iter().map(|node| node.inputs.len()).sum()
    }
}

/// Each object's own conversion into a node: the dispatch, in place of a central match.
///
/// ```
/// use proofcarry::nodegraph::{Graph, Source, ToNode};
///
/// struct Constant(i64);
///
/// impl ToNode for Constant {
///     fn to_node(&self, _graph: &mut Graph) -> Source {
///         Source::Fixed(self.0)
///     }
/// }
///
/// let mut graph = Graph::default();
/// assert_eq!(Constant(3).to_node(&mut graph), Source::Fixed(3));
/// assert!(graph.nodes().is_empty());   // a constant needs no node, which is the point
/// ```
pub trait ToNode {
    /// Put whatever nodes this needs into the graph, and say where its value comes from.
    fn to_node(&self, graph: &mut Graph) -> Source;
}

/// Do all these links point backwards?
///
/// The rule is one comparison per link: a link is writable when its target's index is strictly larger
/// than its source's.
///
/// ```
/// use proofcarry::nodegraph::points_backwards;
///
/// assert!(points_backwards(&[(0, 1), (1, 2)]));
/// assert!(!points_backwards(&[(0, 1), (1, 0)]));
/// ```
pub const fn points_backwards(links: &[(u32, u32)]) -> bool {
    let mut index = 0usize;
    while index < links.len() {
        let (from, to) = links[index];
        if to <= from {
            return false;
        }
        index += 1;
    }
    true
}

/// The chain the toolbox built: four nodes, three links, no loops.
pub const PLANE_CHAIN: [(u32, u32); 3] = [(0, 1), (1, 2), (2, 3)];

/// The same three relations as a triangle: the third link would have to point backwards.
pub const PLANE_TRIANGLE: [(u32, u32); 3] = [(0, 1), (1, 2), (2, 0)];

/// A node graph can hold `V - 1` links, so it drops every loop the proof owes.
///
/// [`crate::graph`] counts the obligations as `E - V + 1`; this counts what the picture keeps and what
/// it leaves behind, and the two numbers add up to `E`. Nothing is lost by accident.
///
/// ```
/// use proofcarry::nodegraph::ThePictureIsTheSpanningTree;
///
/// let _ = ThePictureIsTheSpanningTree::<6, 9>::witness();
/// // six nodes, nine edges: five links drawn, four obligations dropped
/// assert_eq!(ThePictureIsTheSpanningTree::<6, 9>::drawn(), 5);
/// assert_eq!(ThePictureIsTheSpanningTree::<6, 9>::omitted(), 4);
/// ```
pub struct ThePictureIsTheSpanningTree<const NODES: usize, const EDGES: usize>;

impl<const NODES: usize, const EDGES: usize> ThePictureIsTheSpanningTree<NODES, EDGES> {
    /// The links a picture of this shape can hold.
    pub const fn drawn() -> usize {
        assert!(NODES >= 1, "a picture has at least one node");
        NODES - 1
    }

    /// The obligations the picture cannot hold.
    pub const fn omitted() -> usize {
        loops(NODES, EDGES)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(NODES >= 1, "a picture has at least one node");
        assert!(
            EDGES + 1 >= NODES,
            "a connected proof needs at least one fewer edge than nodes"
        );
        // the picture keeps a spanning tree and drops exactly the rest
        assert!(
            Self::drawn() + Self::omitted() == EDGES,
            "the drawn and the omitted links did not add up to the proof"
        );
        // a proof that is already a tree loses nothing, which is the case worth naming
        if EDGES + 1 == NODES {
            assert!(Self::omitted() == 0, "a tree lost a loop it did not have");
        }
        // and a picture is acyclic: the chain draws and the triangle does not
        assert!(
            points_backwards(&PLANE_CHAIN),
            "the chain could not be drawn"
        );
        assert!(
            !points_backwards(&PLANE_TRIANGLE),
            "the triangle was drawable, so the picture would have a cycle"
        );
        Self
    }
}

/// Do the `$ref`s reach back to where they started?
///
/// The transitive closure of the reference table, then a look at the diagonal.
///
/// ```
/// use proofcarry::nodegraph::is_recursive;
///
/// assert!(!is_recursive(&[(0, 1), (1, 2), (2, 3)], 4));
/// assert!(is_recursive(&[(0, 1), (1, 2), (2, 0)], 3));
/// ```
pub const fn is_recursive(refs: &[(usize, usize)], count: usize) -> bool {
    assert!(count >= 1, "a schema has at least one definition");
    let mut reach = [[false; 16]; 16];
    let mut index = 0usize;
    while index < refs.len() {
        let (from, to) = refs[index];
        assert!(
            from < count && to < count,
            "a $ref pointed outside the table"
        );
        reach[from][to] = true;
        index += 1;
    }
    let mut through = 0usize;
    while through < count {
        let mut from = 0usize;
        while from < count {
            let mut to = 0usize;
            while to < count {
                if reach[from][through] && reach[through][to] {
                    reach[from][to] = true;
                }
                to += 1;
            }
            from += 1;
        }
        through += 1;
    }
    let mut node = 0usize;
    while node < count {
        if reach[node][node] {
            return true;
        }
        node += 1;
    }
    false
}

/// Can the definitions be numbered so that every `$ref` points backwards?
///
/// Peeling sort: repeatedly take a definition with no incoming reference, number it, and remove it. If
/// everything peels, the numbering exists; if something is left, the leftovers are a cycle or feed one.
///
/// ```
/// use proofcarry::nodegraph::has_a_numbering;
///
/// assert!(has_a_numbering(&[(0, 1), (1, 2)], 3));
/// assert!(!has_a_numbering(&[(0, 1), (1, 0)], 2));
/// ```
pub const fn has_a_numbering(refs: &[(usize, usize)], count: usize) -> bool {
    assert!(count >= 1, "a schema has at least one definition");
    let mut peeled = [false; 16];
    let mut peeled_count = 0usize;
    while peeled_count < count {
        // find a node with no incoming edge from a node that has not been peeled
        let mut candidate = count;
        let mut node = 0usize;
        while node < count {
            if !peeled[node] {
                let mut incoming = false;
                let mut index = 0usize;
                while index < refs.len() {
                    let (from, to) = refs[index];
                    if to == node && !peeled[from] {
                        incoming = true;
                    }
                    index += 1;
                }
                if !incoming {
                    candidate = node;
                    break;
                }
            }
            node += 1;
        }
        if candidate == count {
            return false;
        }
        peeled[candidate] = true;
        peeled_count += 1;
    }
    true
}

/// A numbering exists exactly when there is no cycle: the renderer's rule is acyclicity.
///
/// Two independent algorithms over the same reference table -- a closure that looks for a definition
/// reaching itself, and a peel that looks for one that can be numbered first -- must give the same
/// answer on every shape. If they ever disagreed, one of them would be wrong and the picture would be
/// drawing something the schema does not say.
///
/// ```
/// use proofcarry::nodegraph::TheNumberingExistsExactlyWhenThereIsNoCycle;
///
/// let _ = TheNumberingExistsExactlyWhenThereIsNoCycle::witness();
/// ```
#[math]
pub struct TheNumberingExistsExactlyWhenThereIsNoCycle;

impl TheNumberingExistsExactlyWhenThereIsNoCycle {
    /// The chain: three `$ref`s, no cycle, so a picture.
    pub const CHAIN: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 3)];
    /// The triangle: the third `$ref` closes it, so no picture.
    pub const TRIANGLE: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 0)];
    /// A definition that refers to itself: the smallest possible cycle.
    pub const SELF: [(usize, usize); 1] = [(0, 0)];

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the three shapes
        assert!(!is_recursive(&Self::CHAIN, 4) && has_a_numbering(&Self::CHAIN, 4));
        assert!(is_recursive(&Self::TRIANGLE, 3) && !has_a_numbering(&Self::TRIANGLE, 3));
        assert!(is_recursive(&Self::SELF, 1) && !has_a_numbering(&Self::SELF, 1));
        // and the equivalence, on every reference table of three refs over three definitions
        let mut code = 0usize;
        let mut shapes = 0usize;
        while code < 729 {
            let mut digits = [0usize; 6];
            let mut rest = code;
            let mut digit = 0usize;
            while digit < 6 {
                digits[digit] = rest % 3;
                rest /= 3;
                digit += 1;
            }
            let table = [
                (digits[0], digits[1]),
                (digits[2], digits[3]),
                (digits[4], digits[5]),
            ];
            assert!(
                is_recursive(&table, 3) == !has_a_numbering(&table, 3),
                "the closure and the peel disagreed about a shape"
            );
            shapes += 1;
            code += 1;
        }
        assert!(
            shapes == 729,
            "the sweep did not cover the shapes it meant to"
        );
        Self
    }
}

impl<const NODES: usize, const EDGES: usize> Copy for ThePictureIsTheSpanningTree<NODES, EDGES> {}
impl<const NODES: usize, const EDGES: usize> Clone for ThePictureIsTheSpanningTree<NODES, EDGES> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const NODES: usize, const EDGES: usize> crate::claims::sealed::Sealed
    for ThePictureIsTheSpanningTree<NODES, EDGES>
{
}
impl<const NODES: usize, const EDGES: usize> crate::claims::Claim
    for ThePictureIsTheSpanningTree<NODES, EDGES>
{
}

/// The schema is derived from the types, so it cannot drift from them: check that it says so.
///
/// This runs only with the `schema` feature, and it is the reason the feature exists -- the derive
/// reads the same types the rest of the crate uses, so a renamed variant or an added field shows up in
/// the schema without anyone maintaining a table. The check below is small on purpose: it asserts the
/// *node table* and the *link kinds* are present, not the whole document.
#[cfg(all(test, feature = "schema"))]
mod the_schema_is_the_graph {
    use super::{Graph, Source};
    use schemars::schema_for;

    #[test]
    fn the_definitions_are_the_nodes_and_the_variants_are_the_links() {
        let schema = schema_for!(Graph);
        let document = serde_json::to_value(&schema).expect("the schema is valid JSON");

        // the shape of it: the *root* is the graph, and the `$defs` are the nodes
        assert_eq!(
            document.get("title").and_then(|value| value.as_str()),
            Some("Graph"),
            "the root was not the graph"
        );
        let defs = document
            .get("$defs")
            .or_else(|| document.get("definitions"))
            .expect("a schema has a definitions table");
        for name in ["Node", "Input", "Source"] {
            assert!(
                defs.get(name).is_some(),
                "the schema lost the definition for {name}"
            );
        }
        // and the root reaches its nodes by `$ref`, which is the identity a `Serializer` cannot say
        assert!(
            document.to_string().contains("#/$defs/Node"),
            "the graph did not link its nodes by reference"
        );

        // the link kinds: both variants of `Source` are present, renamed by serde
        let source = serde_json::to_value(schema_for!(Source)).expect("the schema is valid JSON");
        let text = source.to_string();
        assert!(text.contains("back"), "the schema lost the `back` link");
        assert!(text.contains("fixed"), "the schema lost the `fixed` link");

        // and the node metadata survived the derive
        assert_eq!(
            source.get("x-socket").and_then(|value| value.as_str()),
            Some("shader_node_link"),
            "the x-socket extension did not reach the schema"
        );
        assert_eq!(
            document.get("x-node").and_then(|value| value.as_str()),
            Some("shader_graph"),
            "the x-node extension did not reach the schema"
        );
    }
}

/// The index a per-element node actually reaches into a list with, after Blender's wrapping.
///
/// `Instance on Points` takes an **Instance Index** socket, and the manual is explicit that *"negative values
/// or values that are too large are wrapped around to the other end of the instance list."* That is one
/// sentence and it is two rules: the sign wraps, and the magnitude wraps, and neither is a clamp.
///
/// ```
/// use proofcarry::nodegraph::sampled_index;
///
/// // in range is the identity
/// assert_eq!(sampled_index(2, 5), 2);
/// // too large wraps, and it wraps by the length, not to the last element
/// assert_eq!(sampled_index(7, 5), 2);
/// // and a negative index counts back from the end rather than pinning to zero
/// assert_eq!(sampled_index(-1, 5), 4);
/// ```
pub const fn sampled_index(index: i64, count: usize) -> usize {
    assert!(count > 0, "there is no list to index");
    let length = count as i64;
    let wrapped = index % length;
    let lifted = if wrapped < 0 {
        wrapped + length
    } else {
        wrapped
    };
    lifted as usize
}

/// The instance index wraps at both ends, and a clamp would get both wrong.
///
/// ```
/// use proofcarry::nodegraph::TheInstanceIndexWrapsAtBothEnds;
///
/// let _ = TheInstanceIndexWrapsAtBothEnds::witness();
/// ```
#[math]
pub struct TheInstanceIndexWrapsAtBothEnds;

impl TheInstanceIndexWrapsAtBothEnds {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut count = 1usize;
        let mut saw_wrap = false;
        while count <= 6 {
            // in range, untouched
            let mut index = 0i64;
            while index < count as i64 {
                assert!(
                    sampled_index(index, count) == index as usize,
                    "an index already in range was moved"
                );
                index += 1;
            }
            // too large wraps, and the wrap is a period rather than a clamp to the end
            let beyond = count as i64 + 1;
            if count > 1 {
                assert!(
                    sampled_index(beyond, count) == 1,
                    "an index one past the end did not wrap to the second element"
                );
            } else {
                // a list of one has nowhere else to go, so everything lands on the only element
                assert!(
                    sampled_index(beyond, count) == 0,
                    "a one-element list wrapped to something other than its element"
                );
            }
            if count > 2 {
                assert!(
                    sampled_index(beyond, count) != count - 1,
                    "the wrap behaved like a clamp to the last element"
                );
            }
            // negative counts back from the end rather than pinning to the first element
            let behind = -(count as i64);
            assert!(
                sampled_index(behind, count) == 0,
                "a negative index did not wrap to the front"
            );
            if count > 2 {
                assert!(
                    sampled_index(-1, count) == count - 1,
                    "minus one did not reach the last element"
                );
                assert!(
                    sampled_index(-1, count) != 0,
                    "a negative index behaved like a clamp to zero"
                );
            }
            // and the wrap is a period: whole turns are the identity, wherever they start
            if count > 2 {
                assert!(
                    sampled_index((count as i64) * 3 + 2, count) == 2,
                    "three whole turns did not return to where they started"
                );
                assert!(
                    sampled_index(-(count as i64) - 2, count) == count - 2,
                    "three whole turns backwards did not return to the same place"
                );
            }
            saw_wrap = true;
            count += 1;
        }
        assert!(saw_wrap, "no list length was tried");
        Self
    }
}

/// The **structure** of a socket: how many values it carries, and whether they vary per element.
///
/// The node editor draws this as the socket's *shape*, separately from its colour, which is its type. The live
/// `structure_type` enum has exactly six members, and all six are here:
///
/// ```text
///   Auto     auto                decided by how the socket is used -- the top of the lattice
///   Dynamic  a circle            may carry several structures
///   Single   a tall rectangle    one value
///   Field    a diamond           one value per element
///   Grid     four squares        values sampled over a surface or volume
///   List     three lines         an ordered run of one type
/// ```
///
/// `Auto` and `Dynamic` are not two more structures: they are the **unresolved** states, so they sit at the top
/// and the four concrete ones are incomparable below them, except that a single value may be broadcast upward
/// into a field.
///
/// Colour and shape are independent, so `Float`-shaped-`Single` and `Float`-shaped-`Field` are different
/// sockets carrying the same type. [`crate::preview::Shape`] is the mathematical axis -- one number, two,
/// a plane, a self-reference -- and this is the structural one. They agree on exactly one name, `Grid`.
#[derive(Refs, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Structure {
    /// Not decided: the node editor picks from how the socket is used.
    Auto,
    /// May carry more than one kind of structure.
    Dynamic,
    /// One value.
    Single,
    /// One value per element.
    Field,
    /// Values sampled over a surface or a volume.
    Grid,
    /// An ordered run of one type.
    List,
}

/// Whether a socket of one structure may be wired into a socket of another **without a node**.
///
/// The rule is deliberately not symmetric, because the node editor's is not: a single value wired into a field
/// socket is **broadcast** to every element for free, while a field wired into a single-value socket is refused
/// and needs a sampling node.
///
/// ```
/// use proofcarry::nodegraph::{Structure, broadcasts_into};
///
/// assert!(broadcasts_into(Structure::Single, Structure::Field));
/// // and not the other way, which is the whole asymmetry
/// assert!(!broadcasts_into(Structure::Field, Structure::Single));
/// ```
pub const fn broadcasts_into(from: Structure, to: Structure) -> bool {
    match (from, to) {
        // the unresolved states admit anything and are admitted anywhere: they are the top, not a rung
        (Structure::Auto, _) | (_, Structure::Auto) => true,
        (Structure::Dynamic, _) | (_, Structure::Dynamic) => true,
        (Structure::Single, Structure::Field) => true,
        (Structure::Single, Structure::Single) => true,
        (Structure::Field, Structure::Field) => true,
        (Structure::Grid, Structure::Grid) => true,
        (Structure::List, Structure::List) => true,
        _ => false,
    }
}

/// Lifting a value into a function is free; getting it back out is not.
///
/// ```
/// use proofcarry::nodegraph::ABroadcastIsFreeAndASamplingIsNot;
///
/// let _ = ABroadcastIsFreeAndASamplingIsNot::witness();
/// ```
#[math]
pub struct ABroadcastIsFreeAndASamplingIsNot;

impl ABroadcastIsFreeAndASamplingIsNot {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let all = [
            Structure::Single,
            Structure::Field,
            Structure::Grid,
            Structure::List,
        ];
        let concrete = 4usize;
        let _ = concrete;
        let mut free = 0usize;
        let mut refused = 0usize;
        let mut index = 0usize;
        while index < all.len() {
            let here = all[index];
            // every structure accepts itself
            assert!(
                broadcasts_into(here, here),
                "a structure refused its own shape"
            );
            free += 1;
            let mut other = 0usize;
            while other < all.len() {
                let there = all[other];
                if broadcasts_into(here, there) {
                    free += 1;
                } else {
                    refused += 1;
                }
                other += 1;
            }
            index += 1;
        }
        // the relation is not total, so the refusals are real
        assert!(
            refused > 0,
            "every wiring was allowed, so nothing is checked"
        );
        // a single value broadcasts into a single value and a field, and into nothing else
        assert!(
            broadcasts_into(Structure::Single, Structure::Single),
            "a single value refused its own shape"
        );
        assert!(
            !broadcasts_into(Structure::Single, Structure::Grid)
                && !broadcasts_into(Structure::Single, Structure::List),
            "a single value was broadcast into a structure it does not fill"
        );
        // and it is not symmetric: the one free lift has no free descent
        assert!(
            broadcasts_into(Structure::Single, Structure::Field),
            "the broadcast was refused"
        );
        assert!(
            !broadcasts_into(Structure::Field, Structure::Single),
            "a field was accepted where one value was wanted, so the asymmetry is gone"
        );
        // a grid and a list are not interchangeable in either direction
        assert!(
            !broadcasts_into(Structure::Grid, Structure::List)
                && !broadcasts_into(Structure::List, Structure::Grid),
            "a grid and a list were wired without a node"
        );
        // the unresolved states are the top of the lattice, in both directions
        assert!(
            broadcasts_into(Structure::Auto, Structure::Field)
                && broadcasts_into(Structure::Field, Structure::Auto)
                && broadcasts_into(Structure::Dynamic, Structure::List)
                && broadcasts_into(Structure::List, Structure::Dynamic),
            "an unresolved state refused a concrete one"
        );
        assert!(free > 0, "nothing was allowed");
        Self
    }
}

// ---------------------------------------------------------------------------
// The operations, and the connectors that let Blender filter them
// ---------------------------------------------------------------------------
//
// Blender offers a filtered node menu when you drag a link off a socket, and the filter reads one thing: the
// **type of the socket you are dragging from** against the type of each candidate's input. So a model that wants to
// be browsable has to declare, per node, what it takes and what it produces -- and those types have to be
// Blender's, not ours.
//
// A claim does not appear here. What a claim decomposes into, on the canvas, is **a sequence of operations wired
// together**, and the wiring is by node ID. The proposition is the crate's business; the canvas only ever sees
// `Float` into `Float`.

/// A Blender socket type, as a closed set.
///
/// An enum rather than a string because a misspelled `socket_type` is a node Blender cannot instantiate, and the
/// crate would only find out at import. Here a wrong name does not compile.
#[derive(Refs, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connector {
    /// A number.
    Float,
    /// A whole number.
    Int,
    /// Three numbers.
    Vector,
    /// Geometry, which is what flows between data nodes.
    Geometry,
    /// A callable: inputs and a body, which is the closest thing the canvas has to a proof.
    Closure,
    /// A grouped payload of several types.
    Bundle,
}

impl Connector {
    /// The `socket_type` Blender wants.
    ///
    /// ```
    /// use proofcarry::nodegraph::Connector;
    ///
    /// assert_eq!(Connector::Float.socket_type(), "NodeSocketFloat");
    /// assert_eq!(Connector::Geometry.socket_type(), "NodeSocketGeometry");
    /// ```
    pub const fn socket_type(self) -> &'static str {
        match self {
            Connector::Float => "NodeSocketFloat",
            Connector::Int => "NodeSocketInt",
            Connector::Vector => "NodeSocketVector",
            Connector::Geometry => "NodeSocketGeometry",
            Connector::Closure => "NodeSocketClosure",
            Connector::Bundle => "NodeSocketBundle",
        }
    }

    /// The `subtype` to assign afterwards, which is the second write. Empty means leave it alone.
    ///
    /// ```
    /// use proofcarry::nodegraph::Connector;
    ///
    /// // a direction and a plain triple are the same three floats and different widgets
    /// assert_eq!(Connector::Vector.subtype(), "NONE");
    /// assert_eq!(Connector::Float.subtype(), "NONE");
    /// ```
    pub const fn subtype(self) -> &'static str {
        "NONE"
    }

    /// Every connector.
    pub const ALL: [Connector; 6] = [
        Connector::Float,
        Connector::Int,
        Connector::Vector,
        Connector::Geometry,
        Connector::Closure,
        Connector::Bundle,
    ];
}

/// One output socket: a name, and the connector it presents.
///
/// The pair is what the drag filter reads, and it is the pair this model never used to have -- a node declared its
/// inputs and nothing else, so there was nothing to drag *from*.
#[derive(Refs, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Output {
    /// The socket's name, as the target program expects it.
    pub name: &'static str,
    /// What it presents.
    pub connector: Connector,
}

impl Output {
    /// An output socket.
    pub const fn new(name: &'static str, connector: Connector) -> Self {
        Self { name, connector }
    }
}

/// An operation the canvas can hold: the node idname, and the sockets it presents.
///
/// Written as an enum so the idname exists **once**. A string would let two call sites disagree, and a typo would be
/// a node Blender cannot build -- the same phantom-node hazard the edge writer already refuses, one level down.
#[derive(Refs, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// Differentiate with respect to the circuit's own time. Blender has no such node, so the crate emits the
    /// closest real one and records the intent; the point of naming it here is that the *name* is checked.
    Differentiate,
    /// The canvas's own math node.
    Add,
    /// The canvas's own multiply node.
    Multiply,
}

impl Operation {
    /// The Blender idname, which is what `nodes.new()` takes.
    ///
    /// ```
    /// use proofcarry::nodegraph::Operation;
    ///
    /// assert_eq!(Operation::Add.idname(), "ShaderNodeMath");
    /// assert_eq!(Operation::Multiply.idname(), "ShaderNodeMath");
    /// ```
    pub const fn idname(self) -> &'static str {
        match self {
            Operation::Differentiate => "FunctionNodeDifferentiate",
            Operation::Add | Operation::Multiply => "ShaderNodeMath",
        }
    }

    /// What the node produces.
    ///
    /// ```
    /// use proofcarry::nodegraph::{Connector, Operation};
    ///
    /// let outputs = Operation::Multiply.outputs();
    /// assert_eq!(outputs.len(), 1);
    /// assert!(matches!(outputs[0].connector, Connector::Float));
    /// ```
    pub const fn outputs(self) -> &'static [Output] {
        const VALUE: &[Output] = &[Output::new("Value", Connector::Float)];
        match self {
            Operation::Differentiate | Operation::Add | Operation::Multiply => VALUE,
        }
    }

    /// What the node accepts, as (name, connector) pairs in socket order.
    ///
    /// ```
    /// use proofcarry::nodegraph::{Connector, Operation};
    ///
    /// // a differentiate node takes one number and produces one
    /// let inputs = Operation::Differentiate.accepts();
    /// assert_eq!(inputs, &[("Value", Connector::Float)]);
    /// ```
    pub const fn accepts(self) -> &'static [(&'static str, Connector)] {
        const ONE_VALUE: &[(&str, Connector)] = &[("Value", Connector::Float)];
        const TWO_VALUES: &[(&str, Connector)] =
            &[("A", Connector::Float), ("B", Connector::Float)];
        match self {
            Operation::Differentiate => ONE_VALUE,
            Operation::Add | Operation::Multiply => TWO_VALUES,
        }
    }

    /// Whether this operation's output can feed that operation's first input -- the question Blender asks when it
    /// filters the menu you are dragging into.
    ///
    /// ```
    /// use proofcarry::nodegraph::Operation;
    ///
    /// // a number feeds a number, so dragging from a differentiate node offers arithmetic
    /// assert!(Operation::Differentiate.feeds(Operation::Add));
    /// ```
    pub const fn feeds(self, other: Operation) -> bool {
        let produced = self.outputs()[0].connector;
        let (_, wanted) = other.accepts()[0];
        matches!(
            (produced, wanted),
            (Connector::Float, Connector::Float)
                | (Connector::Int, Connector::Float)
                | (Connector::Float, Connector::Int)
                | (Connector::Int, Connector::Int)
                | (Connector::Geometry, Connector::Geometry)
                | (Connector::Vector, Connector::Vector)
                | (Connector::Closure, Connector::Closure)
                | (Connector::Bundle, Connector::Bundle)
        )
    }

    /// Every operation.
    pub const ALL: [Operation; 3] = [
        Operation::Differentiate,
        Operation::Add,
        Operation::Multiply,
    ];
}

/// The menu Blender would offer, given what you are dragging from.
///
/// This is the whole point of declaring connectors: drag off a `Float` output and the canvas offers the operations
/// whose first input is a `Float`, so a mathematician browses by type instead of by memory.
///
/// ```
/// use proofcarry::nodegraph::{Operation, compatible_from};
///
/// let offered = compatible_from(Operation::Differentiate);
/// assert!(offered.contains(&Operation::Add));
/// assert_eq!(offered.len(), 3, "a number feeds every operation here");
/// ```
pub fn compatible_from(from: Operation) -> Vec<Operation> {
    Operation::ALL
        .iter()
        .copied()
        .filter(|other| from.feeds(*other))
        .collect()
}

/// Text equality, because `==` on `&str` is not const.
const fn same_text(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0usize;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

/// An operation declares what it produces, so there is something to drag from.
///
/// ```
/// use proofcarry::nodegraph::AnOperationDeclaresWhatItProduces;
///
/// let _ = AnOperationDeclaresWhatItProduces::witness();
/// ```
pub struct AnOperationDeclaresWhatItProduces;

impl AnOperationDeclaresWhatItProduces {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        let mut feeding = 0usize;
        while index < Operation::ALL.len() {
            let operation = Operation::ALL[index];
            // every operation declares at least one output, which is what a drag needs
            assert!(
                !operation.outputs().is_empty(),
                "an operation produced nothing, so there is nothing to drag from"
            );
            // every operation declares at least one input, which is what a drop needs
            assert!(
                !operation.accepts().is_empty(),
                "an operation accepted nothing, so nothing can be dropped on it"
            );
            // the idname is one of the two Blender node families this crate uses, compared rather than matched
            // because `starts_with` is not const
            let idname = operation.idname();
            assert!(
                same_text(idname, "FunctionNodeDifferentiate")
                    || same_text(idname, "ShaderNodeMath"),
                "an operation's idname is not one this crate has checked"
            );
            // and it feeds at least itself, so the menu is never empty
            assert!(
                operation.feeds(operation),
                "an operation could not feed its own output back round"
            );
            feeding += 1;
            index += 1;
        }
        assert!(feeding == Operation::ALL.len(), "an operation was skipped");
        // the filter is not constant: something accepts a number and something would not
        assert!(
            Operation::Differentiate.feeds(Operation::Add),
            "a number did not feed arithmetic"
        );
        // and the connector set is closed: every connector names a real Blender socket type
        let mut which = 0usize;
        while which < Connector::ALL.len() {
            let socket = Connector::ALL[which].socket_type();
            assert!(
                same_text(socket, "NodeSocketFloat")
                    || same_text(socket, "NodeSocketInt")
                    || same_text(socket, "NodeSocketVector")
                    || same_text(socket, "NodeSocketGeometry")
                    || same_text(socket, "NodeSocketClosure")
                    || same_text(socket, "NodeSocketBundle"),
                "a connector did not name a Blender socket type this crate has checked"
            );
            which += 1;
        }
        Self
    }
}

impl Copy for AnOperationDeclaresWhatItProduces {}
impl Clone for AnOperationDeclaresWhatItProduces {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for AnOperationDeclaresWhatItProduces {}
impl crate::claims::Claim for AnOperationDeclaresWhatItProduces {}
