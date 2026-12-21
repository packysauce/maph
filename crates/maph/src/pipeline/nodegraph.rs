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
//! # The graph and the schema are the same shape, and only one is worth keeping
//!
//! This module used to carry a second half: a JSON Schema was also a node graph, so every type was mined
//! out of `#[schemars(extend("x-node" = "..."))]` behind a `schema` feature, and `maph nodes` printed that
//! plus `maph` walked the definitions. It read well and it measured well. It was also **two registries for
//! one question** -- `Refs` answers *"what is a real number made of"* by reading a Rust field type, and the
//! schema answered the same thing by elaborating a type, from a crate that could not make a claim false.
//!
//! ```text
//!   $defs          the node table     the type graph     nodes
//!   $ref           a link by identity the type graph     edges
//!   properties     the input sockets  a struct's fields  ports in
//! ```
//!
//! The correspondence is real, and it is exactly why the second copy was not needed: the shape is
//! interesting once. [`Refs`] reads the fields the compiler already has, so a table can no more drift from
//! the types than `$ref` could. Deleting the schema took `schemars` and a whole feature flag with it, and
//! `maph nodes` now prints one graph instead of two that agreed.
//!
//! Because a feature that nothing builds is a check that cannot fail, the `suite` gate runs
//! `cargo test --workspace --all-features` -- so what is left here is checked on every verify.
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
//! use maph::nodegraph::{Graph, ToNode, PLANE_CHAIN};
//!
//! // the chain is a spanning tree, so it draws
//! assert!(maph::nodegraph::points_backwards(&PLANE_CHAIN));
//! // a triangle is not, so it cannot be spelled at all
//! assert!(!maph::nodegraph::points_backwards(&maph::nodegraph::PLANE_TRIANGLE));
//! ```

use maph_macros::{Refs, maph};
use serde::{Deserialize, Serialize};

use crate::graph::loops;

/// Where an input's value comes from.
#[derive(Refs, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The output socket of another node, which must be **earlier** in evaluation order.
    Back {
        /// Which node.
        node: u32,
        /// Which of its outputs.
        port: u8,
    },
    /// An integer constant, carried with the picture because it has no node to come from.
    Fixed(i64),
    /// A floating-point constant stored as IEEE-754 `f32` bits so `Source` stays `Eq`.
    FixedFloat(u32),
    /// A named group input parameter, wired from `NodeGroupInput` when building a Blender node group.
    Parameter {
        /// Parameter index in declaration order.
        index: u8,
        /// Socket name on the group interface.
        name: String,
    },
}

impl Source {
    /// Construct a floating-point constant source (`f32` stored as exact IEEE-754 bits).
    pub const fn fixed_f32(value: f32) -> Self {
        Self::FixedFloat(value.to_bits())
    }
}

/// One input socket: a name, and where its value comes from.
#[derive(Refs, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {
    /// The socket's name, as the target program expects it.
    pub name: String,
    /// Its source.
    pub source: Source,
}

/// One node: a kind, an optional `.operation` mode (e.g. `ShaderNodeMath` -> `"EXPONENT"`),
/// and its input sockets in order.
#[derive(Refs, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    /// The kind, which the target program interprets.
    pub kind: String,
    /// Optional Blender `.operation` enum setting (`MULTIPLY`, `EXPONENT`, `ABSOLUTE`, `SCALE`, ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    /// Its inputs.
    pub inputs: Vec<Input>,
}

/// One declared group input parameter on a [`Graph`], so open graphs lower cleanly into Blender node groups.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupParam {
    /// Parameter socket name (e.g. `"pos"`, `"sigma"`, `"t"`).
    pub name: String,
    /// Algebraic type (`"Real"`, `"Vec3"`, `"Complex2"`, `"Quaternion"`).
    pub algebra: String,
}

/// A graph that can only point backwards, which is what makes it acyclic by construction.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Graph {
    nodes: Vec<Node>,
    /// Optional named group parameters when lowered from an open [`crate::rewrite::BodyGraph`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<GroupParam>,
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
            operation: None,
            inputs: Vec::new(),
        });
        index
    }

    /// Add a node with an explicit `.operation` mode (such as `ShaderNodeMath` + `"EXPONENT"`).
    pub fn push_with_op(&mut self, kind: &str, operation: Option<&str>) -> u32 {
        let index = self.nodes.len() as u32;
        self.nodes.push(Node {
            kind: kind.to_string(),
            operation: operation.map(str::to_string),
            inputs: Vec::new(),
        });
        index
    }

    /// Add a node of `kind`, so its declared sockets come with it.
    ///
    /// [`Graph::push`] takes a bare name and records no sockets; this takes the kind and records what it produces
    /// and what it accepts. A graph built this way can answer the question a drag filter asks -- *what accepts this
    /// output* -- because both halves of every connector are on the node rather than in a comment.
    pub fn push_kind(&mut self, kind: NodeKind) -> u32 {
        let index = self.nodes.len() as u32;
        self.nodes.push(Node {
            kind: kind.name.to_string(),
            operation: None,
            inputs: kind
                .inputs
                .iter()
                .map(|socket| Input {
                    name: socket.name.to_string(),
                    source: Source::Fixed(0),
                })
                .collect(),
        });
        index
    }

    /// The menu a target would offer when dragging off this node's output: the kinds whose first input takes what
    /// this node produces.
    ///
    /// ```
    /// use maph::nodegraph::{Add, Differentiate, Graph, ToNodeKind};
    ///
    /// let mut graph = Graph::default();
    /// graph.push_kind(Differentiate::KIND);
    /// let offered = graph.compatible_after(0);
    /// assert!(offered.contains(&Add::KIND));
    /// ```
    pub fn compatible_after(&self, node: u32) -> Vec<NodeKind> {
        let name = self.nodes[node as usize].kind.as_str();
        kind(name).map(compatible_from).unwrap_or_default()
    }

    /// A copy whose kinds are spelled by `spelling`, or the first kind it cannot spell.
    ///
    /// This is where a **target** is applied: the graph stores protocol names, and a builder that speaks one
    /// dialect asks for the graph in that dialect rather than the graph knowing the dialect's strings.
    pub fn spelled(
        &self,
        spelling: impl Fn(&NodeKind) -> Option<&'static str>,
    ) -> Result<Graph, String> {
        let mut spelled = Graph::default();
        for node in &self.nodes {
            let row = kind(&node.kind)
                .ok_or_else(|| format!("`{}` is not a kind this crate declares", node.kind))?;
            let name =
                spelling(&row).ok_or_else(|| format!("the target cannot build `{}`", node.kind))?;
            let index = spelled.push(name);
            for input in &node.inputs {
                // the same nodes in the same order, so a link that pointed backwards in the source points
                // backwards here; the refusal cannot fire
                let _ = spelled.feed(index, &input.name, input.source.clone());
            }
        }
        Ok(spelled)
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
/// use maph::nodegraph::{Graph, Source, ToNode};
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
/// use maph::nodegraph::points_backwards;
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
/// use maph::nodegraph::ThePictureIsTheSpanningTree;
///
/// let _ = ThePictureIsTheSpanningTree::<6, 9>::witness();
/// // six nodes, nine edges: five links drawn, four obligations dropped
/// assert_eq!(ThePictureIsTheSpanningTree::<6, 9>::drawn(), 5);
/// assert_eq!(ThePictureIsTheSpanningTree::<6, 9>::omitted(), 4);
/// ```
#[maph(subject = crate::subject::Picture)]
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
/// use maph::nodegraph::is_recursive;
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
/// use maph::nodegraph::has_a_numbering;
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
/// use maph::nodegraph::TheNumberingExistsExactlyWhenThereIsNoCycle;
///
/// let _ = TheNumberingExistsExactlyWhenThereIsNoCycle::witness();
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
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

/// The index a per-element node actually reaches into a list with, after Blender's wrapping.
///
/// `Instance on Points` takes an **Instance Index** socket, and the manual is explicit that *"negative values
/// or values that are too large are wrapped around to the other end of the instance list."* That is one
/// sentence and it is two rules: the sign wraps, and the magnitude wraps, and neither is a clamp.
///
/// ```
/// use maph::nodegraph::sampled_index;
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

// The instance index wraps at both ends, and a clamp would get both wrong.
//
// ```
// use maph::nodegraph::TheInstanceIndexWrapsAtBothEnds;
//
// let _ = TheInstanceIndexWrapsAtBothEnds::witness();
// ```
#[maph]
fn the_instance_index_wraps_at_both_ends() {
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
/// use maph::nodegraph::{Structure, broadcasts_into};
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
/// use maph::nodegraph::ABroadcastIsFreeAndASamplingIsNot;
///
/// let _ = ABroadcastIsFreeAndASamplingIsNot::witness();
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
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
// ---------------------------------------------------------------------------
// The protocol: kinds and sockets, and one target that spells them
// ---------------------------------------------------------------------------
//
// A node kind is a **protocol** fact — a name, the sockets it takes, the sockets it produces — and a target is a
// spelling of that fact. This section used to carry Blender's idname as the kind's *identity* and Blender's socket
// strings on the connector, which made the model a Blender document rather than a graph. The split is the one
// `OpSpec` and the shader markers already use: the row is protocol, the target is a column.

/// What flows through a socket, as a closed set.
///
/// An enum rather than a string because a misspelled socket class is a node a target cannot instantiate, and this
/// crate would only find out at import. `blender::socket` is what turns one of these into `NodeSocketFloat`, so the
/// family is ours and the spelling is the target's.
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

/// One socket of a kind: the name the target's socket carries, and what it carries.
///
/// The pair is what the drag filter reads, and it is neutral: [`Connector`] names a family of values, not one
/// program's socket class.
#[derive(Refs, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Socket {
    /// The socket's name, as the target program expects it.
    pub name: &'static str,
    /// What it presents.
    pub connector: Connector,
}

impl Socket {
    /// A socket.
    pub const fn new(name: &'static str, connector: Connector) -> Self {
        Self { name, connector }
    }
}

/// A node kind the picture can draw: a protocol name and its sockets. Nothing about a target.
///
/// [`NodeKind::name`] is what a [`Graph`] stores, `inputs`/`outputs` are what a drop and a drag read. What Blender
/// builds for a kind is a fact about the **marker** — `impl ToBlenderNode for Add` — and [`blender::idname`] is the
/// visitor that reads it, the same split `ir::ToBlenderNode` gives the operation markers.
#[derive(Refs, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeKind {
    /// The protocol name, which is what a graph stores as a node's kind.
    pub name: &'static str,
    /// The sockets a drop can land on.
    pub inputs: &'static [Socket],
    /// The sockets a drag can leave from.
    pub outputs: &'static [Socket],
}

impl NodeKind {
    /// Whether this kind's output feeds that kind's first input — the question a drag filter asks.
    pub const fn feeds(self, other: NodeKind) -> bool {
        if self.outputs.is_empty() || other.inputs.is_empty() {
            return false;
        }
        let produced = self.outputs[0].connector;
        let wanted = other.inputs[0].connector;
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
}

/// A type that carries a node kind, the way [`crate::ir::ToBlenderNode`] carries a target.
pub trait ToNodeKind {
    /// The row.
    const KIND: NodeKind;
}

/// Check a row **while the crate compiles**: both sides have sockets, and every socket is named.
///
/// `#[maph]` evaluates this under every kind's declaration, so a kind that produces nothing —
/// and therefore has nothing to drag from — fails the build rather than the drag.
pub const fn check_kind(kind: NodeKind) {
    assert!(!kind.name.is_empty(), "a node kind has no name");
    assert!(
        !kind.outputs.is_empty(),
        "a node kind produces nothing, so there is nothing to drag from"
    );
    assert!(
        !kind.inputs.is_empty(),
        "a node kind accepts nothing, so nothing can be dropped on it"
    );
    let mut index = 0usize;
    while index < kind.inputs.len() {
        assert!(
            !kind.inputs[index].name.is_empty(),
            "an input socket has no name"
        );
        index += 1;
    }
    let mut index = 0usize;
    while index < kind.outputs.len() {
        assert!(
            !kind.outputs[index].name.is_empty(),
            "an output socket has no name"
        );
        index += 1;
    }
}

/// The Blender spelling of the protocol: idnames, socket classes, subtypes.
///
/// Everything in this module is a fact about Blender. Nothing outside it needs one: a graph stores protocol names,
/// and [`Graph::spelled`] applies this module at the boundary.
pub mod blender {
    use super::{Add, Connector, Differentiate, Multiply, NodeKind};
    use crate::ir::{BlenderNode, ToBlenderNode};

    /// Differentiate has no Rust body, so its target is named here, at the marker, like every other target.
    impl ToBlenderNode for Differentiate {
        const NODE: BlenderNode = BlenderNode::Native("FunctionNodeDifferentiate");
    }

    // The two arithmetic kinds are the same Blender node with a different operation setting; that the idname cannot
    // tell them apart is why the graph stores the protocol name instead.
    impl ToBlenderNode for Add {
        const NODE: BlenderNode = BlenderNode::Native("ShaderNodeMath");
    }

    impl ToBlenderNode for Multiply {
        const NODE: BlenderNode = BlenderNode::Native("ShaderNodeMath");
    }

    /// The node a marker says Blender builds for it: an idname or a group's name.
    pub const fn name_of(node: BlenderNode) -> &'static str {
        match node {
            BlenderNode::Native(idname) => idname,
            BlenderNode::NativeOp { idname, .. } => idname,
            BlenderNode::Group(group) => group,
        }
    }

    /// **The visitor**: a protocol kind to the node Blender builds for it.
    ///
    /// The row carries no target — the marker does — so this is the one place the two meet. A kind with no arm here
    /// is a kind Blender cannot build, and `AnOperationDeclaresWhatItProduces` fails the build rather than letting
    /// the export drop it.
    ///
    /// ```
    /// use maph::nodegraph::{Differentiate, ToNodeKind, blender};
    ///
    /// assert_eq!(
    ///     blender::idname(&Differentiate::KIND),
    ///     Some("FunctionNodeDifferentiate")
    /// );
    /// ```
    pub const fn idname(kind: &NodeKind) -> Option<&'static str> {
        if super::same_text(kind.name, "differentiate") {
            Some(name_of(<Differentiate as ToBlenderNode>::NODE))
        } else if super::same_text(kind.name, "add") {
            Some(name_of(<Add as ToBlenderNode>::NODE))
        } else if super::same_text(kind.name, "multiply") {
            Some(name_of(<Multiply as ToBlenderNode>::NODE))
        } else {
            None
        }
    }

    /// The `socket_type` a connector names.
    ///
    /// ```
    /// use maph::nodegraph::{Connector, blender};
    ///
    /// assert_eq!(blender::socket(Connector::Float), "NodeSocketFloat");
    /// assert_eq!(blender::socket(Connector::Geometry), "NodeSocketGeometry");
    /// ```
    pub const fn socket(connector: Connector) -> &'static str {
        match connector {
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
    /// use maph::nodegraph::{Connector, blender};
    ///
    /// // a direction and a plain triple are the same three floats and different widgets
    /// assert_eq!(blender::subtype(Connector::Vector), "NONE");
    /// assert_eq!(blender::subtype(Connector::Float), "NONE");
    /// ```
    pub const fn subtype(_connector: Connector) -> &'static str {
        "NONE"
    }
}

/// The kinds this crate can draw, in the order the picture numbers them.
///
/// Rows, not an enum: each one is generated by `#[maph]` from one declaration, so the sockets, the name
/// and the target exist once. Adding a kind is adding a `pub struct`, not editing this list — and a list of
/// *generated rows* is what keeps the const claim below able to walk every kind at compile time.
pub const KINDS: [NodeKind; 3] = [Differentiate::KIND, Add::KIND, Multiply::KIND];

/// Every kind, in evaluation order. A value, not a reference: a row is `Copy`, and a `const` array has no
/// `'static` address to hand out — which is also what lets the claim below read the list while the crate compiles.
pub fn kinds() -> impl Iterator<Item = NodeKind> {
    KINDS.into_iter()
}

/// The kind named `name`, when this crate declares it.
pub fn kind(name: &str) -> Option<NodeKind> {
    KINDS.into_iter().find(|kind| kind.name == name)
}

/// Differentiate with respect to the circuit's own time.
///
/// There is no Rust definition of a derivative here: Blender's node **is** the definition, so the row is written out
/// rather than derived. That is the reason to prefer the definition form — a body cannot disagree with itself.
#[maph(inputs = "value:Float", outputs = "value:Float")]
pub struct Differentiate;

/// Addition, the canvas's own math node: two numbers in, one out.
///
/// The body **is** the definition, and the row is derived from it — the name is the kind, the parameters are the
/// input sockets (names and types), and the return is the output. The attribute carries nothing at all.
#[maph]
pub fn add(a: f32, b: f32) -> f32 {
    a + b
}

/// Multiplication, the canvas's own math node.
#[maph]
pub fn multiply(a: f32, b: f32) -> f32 {
    a * b
}

/// The menu a target would offer, given what you are dragging from.
///
/// This is the whole point of declaring connectors: drag off a `Float` output and the canvas offers the kinds whose
/// first input is a `Float`, so a mathematician browses by type instead of by memory.
///
/// ```
/// use maph::nodegraph::{Differentiate, ToNodeKind, compatible_from};
///
/// let offered = compatible_from(Differentiate::KIND);
/// assert_eq!(offered.len(), 3, "a number feeds every kind here");
/// ```
pub fn compatible_from(from: NodeKind) -> Vec<NodeKind> {
    KINDS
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
/// use maph::nodegraph::AnOperationDeclaresWhatItProduces;
///
/// let _ = AnOperationDeclaresWhatItProduces::witness();
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
pub struct AnOperationDeclaresWhatItProduces;

impl AnOperationDeclaresWhatItProduces {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            KINDS.len() >= 1,
            "no kind is declared, so the drag filter has nothing to offer"
        );
        let mut index = 0usize;
        let mut feeding = 0usize;
        while index < KINDS.len() {
            let kind = KINDS[index];
            // the row's own completeness is also checked at its declaration by `check_kind`; walking the list the
            // picture numbers is what catches a kind that never reached it
            assert!(
                !kind.outputs.is_empty(),
                "a kind produced nothing, so there is nothing to drag from"
            );
            assert!(
                !kind.inputs.is_empty(),
                "a kind accepted nothing, so nothing can be dropped on it"
            );
            // the Blender spelling is a fact about the **target**, and it is one this crate has checked; compared
            // rather than matched because `starts_with` is not const
            let idname = match blender::idname(&kind) {
                Some(idname) => idname,
                None => panic!("a kind has no Blender target, so the export would refuse it"),
            };
            assert!(
                same_text(idname, "FunctionNodeDifferentiate")
                    || same_text(idname, "ShaderNodeMath"),
                "a kind's Blender target is not a node this crate has checked"
            );
            // and it feeds at least itself, so the menu is never empty
            assert!(
                kind.feeds(kind),
                "a kind could not feed its own output back round"
            );
            feeding += 1;
            index += 1;
        }
        assert!(feeding == KINDS.len(), "a kind was skipped");
        // the filter is not constant: something accepts a number and something would not
        assert!(
            Differentiate::KIND.feeds(Add::KIND),
            "a number did not feed arithmetic"
        );
        // and the connector set is closed: every connector names a real Blender socket type
        let mut which = 0usize;
        while which < Connector::ALL.len() {
            let socket = blender::socket(Connector::ALL[which]);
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

// The ladder's picture lives here, not in `structure`: a differentiating node is a node, and a node is a picture.
// The unit algebra stays in `physics`; this is the half that needs a graph, which is why it is the half that moved.
//
// It is `Differentiating`, not `Differentiate`, because the kind marker above already owns that name.
#[cfg(feature = "std")]
use crate::units::{Dim, PerSecond, Unit};

/// One rung of the ladder, as a node: differentiating whatever it is fed.
///
/// The marker parameter is the **input** unit, so the output unit is whatever the multiplication table says.
#[cfg(feature = "std")]
#[derive(Clone, Copy, Debug)]
pub struct Differentiating<U: Unit> {
    /// The unit coming in.
    pub of: core::marker::PhantomData<U>,
}

#[cfg(feature = "std")]
impl<U: Unit> Differentiating<U> {
    /// A differentiating node for a unit.
    pub const fn of() -> Self {
        Self {
            of: core::marker::PhantomData,
        }
    }
}

#[cfg(feature = "std")]
impl<U> ToNode for Differentiating<U>
where
    U: crate::units::Multiply<PerSecond> + Unit,
    <U as crate::units::Multiply<PerSecond>>::Output: Unit,
{
    fn to_node(&self, graph: &mut Graph) -> Source {
        let index = graph.push("FunctionNodeDifferentiate");
        Source::Back {
            node: index,
            port: 0,
        }
    }
}

/// Wire one rung after another, and hand back the graph plus the unit that came out.
///
/// The wiring can only point backwards because the rungs are added in order, so the call is a check as well as a
/// construction.
#[cfg(feature = "std")]
pub fn ladder<U>(rungs: usize) -> (Graph, Dim)
where
    U: Unit,
{
    let mut graph = Graph::default();
    let mut dim = U::DIM;
    let mut previous: Option<u32> = None;
    let mut built = 0usize;
    while built < rungs {
        let differentiate = <Differentiate as ToNodeKind>::KIND;
        let index = graph.push_kind(differentiate);
        if let Some(from) = previous {
            let _: Result<(), NotABackwardLink> = graph.feed(
                index,
                "value",
                Source::Back {
                    node: from,
                    port: 0,
                },
            );
        } else {
            let _ = graph.feed(index, "value", Source::Fixed(0));
        }
        previous = Some(index);
        dim = crate::units::multiply(dim, PerSecond::DIM);
        built += 1;
    }
    (graph, dim)
}
