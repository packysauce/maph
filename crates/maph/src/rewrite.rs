//! Graph → graph rewriting: rules are leaves, passes are combinators, and the engine gives fuel.
//!
//! The graph is a directed, possibly cyclic `BodyGraph`; `Dag` is the validated acyclic refinement.
//! A `Rule` matches a subgraph and substitutes a replacement. A `PassSpec` is a serializable tree of
//! combinators (`Seq`, `Choice`, `Repeat`, `All`, `TopDown`, `BottomUp`, `Guard`, `Named`); a
//! `PassProgram` is the root plus the budget. `NoMatch` means the pattern did not fire; `Refused`
//! means it fired and a guard/domain/backend said no. `Exhausted` is the budget.
//!
//! The rules are registered by `inventory`, so there is no central rule list. The named passes are
//! registered the same way. A named pass may recurse; the budget is the stop.
//!
//! # The data boundary
//!
//! A pass does not have to be written in Rust. [`GraphSpec`] is the serialized graph (operation
//! signatures plus sources), [`RuleSpec`] is a rule carried as data, and [`PassSpec::External`] runs a
//! program with the graph JSON on stdin and reads the rewritten graph JSON from its stdout. A graph or
//! rule read from outside is resolved against [`find_operation`] by signature, and a
//! graph an external pass returns is re-checked with [`BodyGraph::ill_typed`] before it is accepted.
#![cfg(all(feature = "std", feature = "registry"))]

use crate::operators::OpSpec;
use core::fmt;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A node index in a [`BodyGraph`].
pub type NodeId = u32;

/// Where an input's value comes from.
///
/// The same cases the port graph spells, and for the same reason: a value is either produced by a node in this
/// graph or supplied from outside it. Without fixed literals no graph over this crate's operation table can ever be
/// closed -- the table has one nullary operation (`turn`) and nothing consumes what it produces -- so a boundary is
/// not a convenience, it is what makes a graph well formed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The primary output (port 0) of another node in this graph.
    Node(NodeId),
    /// A specific output port of another node in this graph (e.g. X=0, Y=1, Z=2 on `SeparateXYZ`).
    NodePort(NodeId, u8),
    /// An integer value from outside: carried, not computed.
    Fixed(i64),
    /// A floating-point value from outside, stored as exact IEEE-754 bits so `Source` stays `Eq`.
    FixedFloat(u32),
    /// A value the **caller** supplies, by index into [`BodyGraph::parameters`].
    ///
    /// The distinction from [`Source::Fixed`] is the whole of "a function": a fixed value is a literal the graph
    /// closes over, and a parameter is an argument the graph is open over. A graph with parameters emits as
    /// `fn(p0, p1, ..)`, and one without emits as `fn()` — which is why the closed form came first.
    Parameter(u8),
}

impl Source {
    /// Construct a floating-point constant source (`f32` stored as exact IEEE-754 bits).
    pub const fn fixed_f32(value: f32) -> Self {
        Self::FixedFloat(value.to_bits())
    }
}

/// One value the caller supplies: the name it reads under, and the algebra that types it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parameter {
    /// The name in the emitted signature and in the body.
    pub name: &'static str,
    /// The algebra the value belongs to, which is what types it in a dialect.
    pub algebra: &'static str,
}

/// One node, as a reader sees it: an operation and its inputs.
///
/// The storage is columns ([`BodyGraph::op`], [`BodyGraph::inputs`]) so a pass can rewrite one column while reading
/// another; this is the borrowed pair a caller names when it does not care about that.
#[derive(Clone, Copy, Debug)]
pub struct Node<'g> {
    /// The operation.
    pub op: &'static OpSpec,
    /// Its inputs, in order.
    pub inputs: &'g [Source],
}

/// A materialized graph of operations, with a root output.
///
/// It is directed and may be cyclic. [`Dag`] is the validated acyclic refinement. The storage is **columns**: one
/// dense column of operations and one of inputs, both indexed by [`NodeId`]. A component a node may or may not have
/// -- a bound, a witness -- belongs beside them as a sparse column, rather than as a field on a struct every node
/// pays for.
#[derive(Clone, Debug, Default)]
pub struct BodyGraph {
    /// The values the caller supplies, in the order the emitted function takes them.
    pub parameters: Vec<Parameter>,
    /// The operation on every node.
    pub op: Vec<&'static OpSpec>,
    /// Every node's inputs, in order.
    pub inputs: Vec<Vec<Source>>,
    /// The root.
    pub output: NodeId,
}

impl BodyGraph {
    /// An empty graph. `output` is zero until a node is added.
    pub const fn new() -> Self {
        Self {
            parameters: Vec::new(),
            op: Vec::new(),
            inputs: Vec::new(),
            output: 0,
        }
    }

    /// Declare a value the caller supplies, and get its index back.
    pub fn add_parameter(&mut self, parameter: Parameter) -> u8 {
        let index = self.parameters.len() as u8;
        self.parameters.push(parameter);
        index
    }

    /// How many nodes there are.
    pub const fn len(&self) -> usize {
        self.op.len()
    }

    /// Is there no node?
    pub const fn is_empty(&self) -> bool {
        self.op.is_empty()
    }

    /// One node, as a reader sees it.
    pub fn node(&self, id: NodeId) -> Node<'_> {
        Node {
            op: self.op[id as usize],
            inputs: &self.inputs[id as usize],
        }
    }

    /// Add a node and return its id.
    pub fn add_node(&mut self, op: &'static OpSpec, inputs: Vec<Source>) -> NodeId {
        let id = self.op.len() as NodeId;
        self.op.push(op);
        self.inputs.push(inputs);
        id
    }

    /// Replace every reference to `old` with `new`.
    fn replace(&mut self, old: NodeId, new: NodeId) {
        for inputs in &mut self.inputs {
            for input in inputs {
                match *input {
                    Source::Node(id) if id == old => *input = Source::Node(new),
                    Source::NodePort(id, port) if id == old => *input = Source::NodePort(new, port),
                    _ => {}
                }
            }
        }
        if self.output == old {
            self.output = new;
        }
    }

    /// The first edge whose type does not match, if there is one.
    ///
    /// A node is typed by its row: [`OpSpec::inputs`] says what each socket takes and [`OpSpec::output`] says what
    /// the node produces. Nothing compared them until this existed, and the reason was not laziness -- without
    /// [`Source::Fixed`] no graph over this crate's table could be closed at all, so the check refused everything.
    ///
    /// A **parameter** is checked against the socket it feeds, because [`Parameter`] declares its `algebra` — a
    /// named input whose type disagrees with its socket is the same error as a mismatched edge. A literal
    /// [`Source::Fixed`] or [`Source::FixedFloat`] is still unchecked: it carries a number, not a declared type, and
    /// which algebra it supplies is the caller's statement rather than the graph's.
    pub fn ill_typed(&self) -> Option<IllTyped> {
        for (id, inputs) in self.inputs.iter().enumerate() {
            let wants = self.op[id].inputs;
            for (index, input) in inputs.iter().enumerate() {
                let gets = match input {
                    Source::Node(source) | Source::NodePort(source, _) => {
                        self.op[*source as usize].output
                    }
                    Source::Parameter(parameter) => {
                        match self.parameters.get(*parameter as usize) {
                            Some(parameter) => parameter.algebra,
                            None => "a parameter that was never declared",
                        }
                    }
                    // a literal boundary has no declared type; the caller states which algebra it supplies
                    Source::Fixed(_) | Source::FixedFloat(_) => continue,
                };
                let Some(wants) = wants.get(index) else {
                    return Some(IllTyped {
                        at: id as NodeId,
                        input: index,
                        wants: "nothing: the operation has no such socket",
                        gets,
                    });
                };
                if *wants != gets {
                    return Some(IllTyped {
                        at: id as NodeId,
                        input: index,
                        wants,
                        gets,
                    });
                }
            }
        }
        None
    }

    /// Is the graph acyclic?
    pub fn is_acyclic(&self) -> bool {
        self.cycles().is_empty()
    }

    /// The nodes reachable from the output.
    pub fn reachable(&self) -> Vec<NodeId> {
        fn visit(graph: &BodyGraph, id: NodeId, seen: &mut [bool], out: &mut Vec<NodeId>) {
            let at = id as usize;
            if seen[at] {
                return;
            }
            seen[at] = true;
            out.push(id);
            for input in &graph.inputs[at] {
                if let Source::Node(input) | Source::NodePort(input, _) = input {
                    visit(graph, *input, seen, out);
                }
            }
        }

        let mut seen = vec![false; self.op.len()];
        let mut out = Vec::new();
        if !self.op.is_empty() {
            visit(self, self.output, &mut seen, &mut out);
        }
        out
    }

    /// The nodes that are on a cycle reachable from the output.
    pub fn cycles(&self) -> Vec<NodeId> {
        fn visit(graph: &BodyGraph, id: NodeId, state: &mut [u8], cycles: &mut Vec<NodeId>) {
            let at = id as usize;
            if state[at] == 1 {
                cycles.push(id);
                return;
            }
            if state[at] == 2 {
                return;
            }
            state[at] = 1;
            for input in &graph.inputs[at] {
                if let Source::Node(input) | Source::NodePort(input, _) = input {
                    visit(graph, *input, state, cycles);
                }
            }
            state[at] = 2;
        }

        let mut state = vec![0u8; self.op.len()];
        let mut cycles = Vec::new();
        if !self.op.is_empty() {
            visit(self, self.output, &mut state, &mut cycles);
        }
        cycles
    }

    /// The graph as data: each node's operation signature and its sources.
    ///
    /// The inverse is [`GraphSpec::to_graph`]. The operation is named by `(algebra, name, output)` because
    /// that is the signature [`find_operation`] resolves; the name alone collides across
    /// algebras.
    pub fn to_spec(&self) -> GraphSpec {
        GraphSpec {
            parameters: self
                .parameters
                .iter()
                .map(|parameter| ParameterSpec {
                    name: parameter.name.to_string(),
                    algebra: parameter.algebra.to_string(),
                })
                .collect(),
            nodes: (0..self.op.len())
                .map(|index| {
                    let op = self.op[index];
                    NodeSpec {
                        algebra: op.algebra.to_string(),
                        name: op.name.to_string(),
                        output: op.output.to_string(),
                        inputs: self.inputs[index]
                            .iter()
                            .map(|source| SourceSpec::from(*source))
                            .collect(),
                    }
                })
                .collect(),
            output: self.output,
        }
    }

    fn write_node(&self, id: NodeId, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let node = self.node(id);
        if node.inputs.is_empty() {
            return write!(f, "{}", node.op.name);
        }
        write!(f, "{}(", node.op.name)?;
        for (index, input) in node.inputs.iter().enumerate() {
            if index > 0 {
                write!(f, ", ")?;
            }
            match input {
                Source::Node(input) => self.write_node(*input, f)?,
                Source::NodePort(input, port) => {
                    self.write_node(*input, f)?;
                    write!(f, ".{port}")?;
                }
                Source::Fixed(value) => write!(f, "{value}")?,
                Source::FixedFloat(bits) => write!(f, "{}", f32::from_bits(*bits))?,
                Source::Parameter(index) => write!(
                    f,
                    "{}",
                    self.parameters
                        .get(*index as usize)
                        .map(|parameter| parameter.name)
                        .unwrap_or("?")
                )?,
            }
        }
        write!(f, ")")
    }
}

impl fmt::Display for BodyGraph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_node(self.output, f)
    }
}

/// A validated acyclic graph.
pub struct Dag(BodyGraph);

impl Dag {
    /// Validate the graph.
    pub fn try_from(graph: BodyGraph) -> Result<Self, CycleWarning> {
        let cycles = graph.cycles();
        if cycles.is_empty() {
            Ok(Self(graph))
        } else {
            Err(CycleWarning { cycles })
        }
    }

    /// The graph.
    pub fn as_graph(&self) -> &BodyGraph {
        &self.0
    }

    /// Consume the refinement.
    pub fn into_graph(self) -> BodyGraph {
        self.0
    }
}

/// An edge whose type does not match the socket it feeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IllTyped {
    /// The node whose socket is wrong.
    pub at: NodeId,
    /// Which input, by position.
    pub input: usize,
    /// What the socket takes.
    pub wants: &'static str,
    /// What the source produces.
    pub gets: &'static str,
}

impl fmt::Display for IllTyped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "node {} input {} takes `{}` and was fed `{}`",
            self.at, self.input, self.wants, self.gets
        )
    }
}

/// A graph that is not a DAG, and the nodes that make it one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CycleWarning {
    /// The nodes on cycles.
    pub cycles: Vec<NodeId>,
}

impl fmt::Display for CycleWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cyclic graph at node(s) {:?}", self.cycles)
    }
}

/// Fuel for the rewrite engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// Rule/named-pass applications left.
    pub steps: usize,
    /// The largest graph the pass may produce.
    pub nodes: usize,
}

impl Budget {
    /// A budget.
    pub const fn new(steps: usize, nodes: usize) -> Self {
        Self { steps, nodes }
    }
}

/// What a rule or pass did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Rewrote this many nodes.
    Changed(usize),
    /// The pattern did not fire.
    NoMatch,
    /// It fired, but a guard, domain, or backend refused.
    Refused(&'static str),
    /// The budget ran out.
    Exhausted,
}

/// A pattern over a subgraph.
#[derive(Clone, Copy, Debug)]
pub enum Pattern {
    /// Bind (or require) a node.
    Var(&'static str),
    /// Match an operation and its inputs.
    Op(&'static OpSpec, &'static [Pattern]),
}

impl Pattern {
    fn matches(
        &self,
        graph: &BodyGraph,
        id: NodeId,
        bindings: &mut BTreeMap<&'static str, NodeId>,
    ) -> bool {
        match self {
            Pattern::Var(name) => match bindings.get(name).copied() {
                Some(bound) => bound == id,
                None => {
                    bindings.insert(name, id);
                    true
                }
            },
            Pattern::Op(op, args) => {
                let node = graph.node(id);
                // the signature, not the name: `wedge`, `dual`, `norm` and others are rows in several algebras
                node.op.algebra == op.algebra
                    && node.op.name == op.name
                    && node.op.output == op.output
                    && node.inputs.len() == args.len()
                    && args
                        .iter()
                        .zip(node.inputs)
                        .all(|(pattern, input)| match input {
                            Source::Node(input) => pattern.matches(graph, *input, bindings),
                            // a pattern matches nodes, and a value from outside is not one
                            Source::NodePort(_, _)
                            | Source::Fixed(_)
                            | Source::FixedFloat(_)
                            | Source::Parameter(_) => false,
                        })
            }
        }
    }

    fn build(
        &self,
        graph: &mut BodyGraph,
        bindings: &BTreeMap<&'static str, NodeId>,
    ) -> Option<NodeId> {
        match self {
            Pattern::Var(name) => bindings.get(name).copied(),
            Pattern::Op(op, args) => {
                let inputs: Option<Vec<Source>> = args
                    .iter()
                    .map(|pattern| pattern.build(graph, bindings).map(Source::Node))
                    .collect();
                Some(graph.add_node(op, inputs?))
            }
        }
    }
}

/// A guard on a rule.
#[derive(Clone, Copy, Debug)]
pub enum Guard {
    /// An exact claim; the rule's witness checks it.
    Exact(&'static str),
    /// A type/algebra guard.
    Type(&'static str),
    /// A numeric domain, with the declared error.
    Domain(&'static str),
}

impl Guard {
    fn holds(&self, _graph: &BodyGraph) -> bool {
        true
    }
}

/// A rewrite rule: a pattern, a replacement, guards and an exact witness.
#[derive(Clone, Copy)]
pub struct Rule {
    /// The name; `maph rewrite --rule` and `PassSpec::Rule`.
    pub name: &'static str,
    /// The left-hand pattern.
    pub lhs: Pattern,
    /// The replacement.
    pub rhs: Pattern,
    /// The guards.
    pub guards: &'static [Guard],
    /// The exact claim the rule rests on.
    pub claim: &'static str,
    /// A relative cost, for a later cost-directed pass.
    pub cost: i64,
    /// The exact witness; `maph rewrite --check` runs it.
    pub witness: fn(),
}

impl Rule {
    /// Apply once, at the first matching node.
    pub fn apply(&self, graph: &mut BodyGraph, budget: &mut Budget) -> Outcome {
        if budget.steps == 0 {
            return Outcome::Exhausted;
        }
        budget.steps -= 1;
        for id in graph.reachable() {
            let mut bindings = BTreeMap::new();
            if !self.lhs.matches(graph, id, &mut bindings) {
                continue;
            }
            if self.guards.iter().any(|guard| !guard.holds(graph)) {
                return Outcome::Refused("a rule guard refused");
            }
            let Some(replacement) = self.rhs.build(graph, &bindings) else {
                return Outcome::Refused("the replacement has an unbound variable");
            };
            if replacement == id {
                return Outcome::NoMatch;
            }
            graph.replace(id, replacement);
            if graph.len() > budget.nodes {
                return Outcome::Exhausted;
            }
            return Outcome::Changed(1);
        }
        Outcome::NoMatch
    }
}

/// A named pass program in the inventory.
pub struct NamedPass {
    /// The name; `PassSpec::Named`.
    pub name: &'static str,
    /// Build the program.
    pub build: fn() -> PassSpec,
}

inventory::collect!(Rule);
inventory::collect!(NamedPass);

/// Every registered rule.
pub fn rules() -> impl Iterator<Item = &'static Rule> {
    inventory::iter::<Rule>()
}

/// Every registered named pass.
pub fn passes() -> impl Iterator<Item = &'static NamedPass> {
    inventory::iter::<NamedPass>()
}

/// Find a rule by name.
pub fn find_rule(name: &str) -> Option<&'static Rule> {
    rules().find(|rule| rule.name == name)
}

/// Find a named pass by name.
pub fn find_pass(name: &str) -> Option<&'static NamedPass> {
    passes().find(|pass| pass.name == name)
}

/// A value source as data: the serialized form of [`Source`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceSpec {
    /// The output of another node.
    Node(NodeId),
    /// A specific output port of another node, so multi-output operations round-trip exactly.
    NodePort(NodeId, u8),
    /// A carried literal.
    Fixed(i64),
    /// A carried floating-point literal, as exact IEEE-754 bits.
    FixedFloat(u32),
    /// The caller's argument, by index.
    Parameter(u8),
}

impl From<Source> for SourceSpec {
    fn from(source: Source) -> Self {
        match source {
            Source::Node(id) => SourceSpec::Node(id),
            Source::NodePort(id, port) => SourceSpec::NodePort(id, port),
            Source::Fixed(value) => SourceSpec::Fixed(value),
            Source::FixedFloat(bits) => SourceSpec::FixedFloat(bits),
            Source::Parameter(index) => SourceSpec::Parameter(index),
        }
    }
}

impl From<SourceSpec> for Source {
    fn from(source: SourceSpec) -> Self {
        match source {
            SourceSpec::Node(id) => Source::Node(id),
            SourceSpec::NodePort(id, port) => Source::NodePort(id, port),
            SourceSpec::Fixed(value) => Source::Fixed(value),
            SourceSpec::FixedFloat(bits) => Source::FixedFloat(bits),
            SourceSpec::Parameter(index) => Source::Parameter(index),
        }
    }
}

/// One declared parameter, as data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParameterSpec {
    /// The name in the emitted signature.
    pub name: String,
    /// The algebra that types it.
    pub algebra: String,
}

/// One node, as data: the operation signature and the inputs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeSpec {
    /// The operation's algebra.
    pub algebra: String,
    /// The operation's name.
    pub name: String,
    /// The operation's output type; with the algebra and name it identifies the row.
    pub output: String,
    /// Its inputs, in order.
    #[serde(default)]
    pub inputs: Vec<SourceSpec>,
}

/// A whole graph as data: the JSON form an external pass reads and writes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphSpec {
    /// The declared parameters, in order.
    #[serde(default)]
    pub parameters: Vec<ParameterSpec>,
    /// The nodes, in id order.
    pub nodes: Vec<NodeSpec>,
    /// The root node.
    #[serde(default)]
    pub output: NodeId,
}

/// Why a [`GraphSpec`] is not a graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphError {
    /// A node names an operation no [`OpSpec`] row has.
    UnknownOperation {
        /// The node that named it.
        node: usize,
        /// The algebra it asked for.
        algebra: String,
        /// The name it asked for.
        name: String,
        /// The output type it asked for.
        output: String,
    },
    /// The root is not a node.
    OutputOutOfRange {
        /// The root it named.
        output: NodeId,
        /// How many nodes the graph has.
        nodes: usize,
    },
    /// An input points at a node that does not exist.
    InputOutOfRange {
        /// The node whose input is wrong.
        node: usize,
        /// Which input, by position.
        input: usize,
        /// The node it pointed at.
        source: NodeId,
        /// How many nodes the graph has.
        nodes: usize,
    },
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GraphError::UnknownOperation {
                node,
                algebra,
                name,
                output,
            } => write!(
                f,
                "node {node} names no operation `{algebra}:{name}` with output `{output}`"
            ),
            GraphError::OutputOutOfRange { output, nodes } => {
                write!(f, "root {output} is not one of the {nodes} node(s)")
            }
            GraphError::InputOutOfRange {
                node,
                input,
                source,
                nodes,
            } => write!(
                f,
                "node {node} input {input} points at node {source}, past the {nodes} node(s)"
            ),
        }
    }
}

impl std::error::Error for GraphError {}

impl GraphSpec {
    /// Build the graph, resolving every node's operation by signature.
    ///
    /// The graph is checked structurally (every index in range, every operation a row) but not typed;
    /// [`BodyGraph::ill_typed`] is the caller's check on the result.
    pub fn to_graph(&self) -> Result<BodyGraph, GraphError> {
        let mut graph = BodyGraph::new();
        for parameter in &self.parameters {
            graph.add_parameter(Parameter {
                name: intern(&parameter.name),
                algebra: intern(&parameter.algebra),
            });
        }
        let nodes = self.nodes.len();
        for (index, node) in self.nodes.iter().enumerate() {
            let op = find_operation(&node.algebra, &node.name, &node.output).ok_or_else(|| {
                GraphError::UnknownOperation {
                    node: index,
                    algebra: node.algebra.clone(),
                    name: node.name.clone(),
                    output: node.output.clone(),
                }
            })?;
            let mut inputs = Vec::with_capacity(node.inputs.len());
            for (slot, input) in node.inputs.iter().enumerate() {
                if let SourceSpec::Node(source) = input
                    && *source as usize >= nodes
                {
                    return Err(GraphError::InputOutOfRange {
                        node: index,
                        input: slot,
                        source: *source,
                        nodes,
                    });
                }
                inputs.push(Source::from(*input));
            }
            graph.add_node(op, inputs);
        }
        if nodes == 0 {
            graph.output = 0;
        } else if self.output as usize >= nodes {
            return Err(GraphError::OutputOutOfRange {
                output: self.output,
                nodes,
            });
        } else {
            graph.output = self.output;
        }
        Ok(graph)
    }
}

/// Make a deserialized name live as long as [`BodyGraph`]'s `&'static str` convention requires.
///
/// A graph read from outside carries owned strings; the leak is bounded by the distinct names a process
/// loads. Like [`crate::operators::OPS`], parameter names are not things a pass churns.
fn intern(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

/// A pattern as data: the serialized form of [`Pattern`], naming operations by signature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatternSpec {
    /// Bind (or require) a node.
    Var(String),
    /// Match an operation and its inputs.
    Op {
        /// The operation's algebra.
        algebra: String,
        /// The operation's name.
        name: String,
        /// The operation's output type.
        output: String,
        /// Its argument patterns.
        #[serde(default)]
        args: Vec<PatternSpec>,
    },
}

/// Why a rule as data cannot be applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleError {
    /// A pattern names an operation no [`OpSpec`] row has.
    UnknownOperation {
        /// The algebra it asked for.
        algebra: String,
        /// The name it asked for.
        name: String,
        /// The output type it asked for.
        output: String,
    },
    /// The replacement uses a variable the left-hand side never bound.
    UnboundVariable(String),
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RuleError::UnknownOperation {
                algebra,
                name,
                output,
            } => write!(f, "no operation `{algebra}:{name}` with output `{output}`"),
            RuleError::UnboundVariable(name) => {
                write!(f, "the replacement's variable `{name}` is unbound")
            }
        }
    }
}

impl std::error::Error for RuleError {}

impl PatternSpec {
    /// Resolve every operation this pattern names.
    pub fn check(&self) -> Result<(), RuleError> {
        match self {
            PatternSpec::Var(_) => Ok(()),
            PatternSpec::Op {
                algebra,
                name,
                output,
                args,
            } => {
                find_operation(algebra, name, output).ok_or_else(|| {
                    RuleError::UnknownOperation {
                        algebra: algebra.clone(),
                        name: name.clone(),
                        output: output.clone(),
                    }
                })?;
                for arg in args {
                    arg.check()?;
                }
                Ok(())
            }
        }
    }

    fn matches(
        &self,
        graph: &BodyGraph,
        id: NodeId,
        bindings: &mut BTreeMap<String, NodeId>,
    ) -> bool {
        match self {
            PatternSpec::Var(name) => match bindings.get(name).copied() {
                Some(bound) => bound == id,
                None => {
                    bindings.insert(name.clone(), id);
                    true
                }
            },
            PatternSpec::Op {
                algebra,
                name,
                output,
                args,
            } => {
                let node = graph.node(id);
                node.op.algebra == algebra
                    && node.op.name == name
                    && node.op.output == output
                    && node.inputs.len() == args.len()
                    && args
                        .iter()
                        .zip(node.inputs)
                        .all(|(pattern, input)| match input {
                            Source::Node(input) | Source::NodePort(input, _) => {
                                pattern.matches(graph, *input, bindings)
                            }
                            Source::Fixed(_) | Source::FixedFloat(_) | Source::Parameter(_) => {
                                false
                            }
                        })
            }
        }
    }

    fn build(
        &self,
        graph: &mut BodyGraph,
        bindings: &BTreeMap<String, NodeId>,
    ) -> Result<NodeId, RuleError> {
        match self {
            PatternSpec::Var(name) => bindings
                .get(name)
                .copied()
                .ok_or_else(|| RuleError::UnboundVariable(name.clone())),
            PatternSpec::Op {
                algebra,
                name,
                output,
                args,
            } => {
                let mut inputs = Vec::with_capacity(args.len());
                for pattern in args {
                    inputs.push(Source::Node(pattern.build(graph, bindings)?));
                }
                let op = find_operation(algebra, name, output).ok_or_else(|| {
                    RuleError::UnknownOperation {
                        algebra: algebra.clone(),
                        name: name.clone(),
                        output: output.clone(),
                    }
                })?;
                Ok(graph.add_node(op, inputs))
            }
        }
    }
}

/// A rewrite rule carried as data instead of as a Rust `const`.
///
/// The shape mirrors [`Rule`] without the `&'static` slots: operations are named by signature and resolved
/// against [`find_operation`] when the rule fires. Guards are informational, the same
/// way [`Guard::holds`] treats the static ones.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleSpec {
    /// The name; the pass file names it.
    pub name: String,
    /// The left-hand pattern.
    pub lhs: PatternSpec,
    /// The replacement.
    pub rhs: PatternSpec,
    /// The guards, by name.
    #[serde(default)]
    pub guards: Vec<String>,
    /// The exact claim the rule rests on.
    #[serde(default)]
    pub claim: String,
    /// A relative cost.
    #[serde(default)]
    pub cost: i64,
}

impl RuleSpec {
    /// Check that every operation the rule names exists.
    pub fn check(&self) -> Result<(), RuleError> {
        self.lhs.check()?;
        self.rhs.check()
    }

    /// Apply once, at the first matching node.
    pub fn apply(&self, graph: &mut BodyGraph, budget: &mut Budget) -> Outcome {
        if budget.steps == 0 {
            return Outcome::Exhausted;
        }
        budget.steps -= 1;
        for id in graph.reachable() {
            let mut bindings = BTreeMap::new();
            if !self.lhs.matches(graph, id, &mut bindings) {
                continue;
            }
            let replacement = match self.rhs.build(graph, &bindings) {
                Ok(replacement) => replacement,
                Err(RuleError::UnknownOperation { .. }) => {
                    return Outcome::Refused("the replacement names an unknown operation");
                }
                Err(RuleError::UnboundVariable(_)) => {
                    return Outcome::Refused("the replacement has an unbound variable");
                }
            };
            if replacement == id {
                return Outcome::NoMatch;
            }
            graph.replace(id, replacement);
            if graph.len() > budget.nodes {
                return Outcome::Exhausted;
            }
            return Outcome::Changed(1);
        }
        Outcome::NoMatch
    }
}

/// The serializable pass program.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum PassSpec {
    /// A rule by name.
    Rule(String),
    /// A rule carried by the program itself, resolved by operation signature.
    RuleSpec(RuleSpec),
    /// A named pass.
    Named(String),
    /// Run an external program as the pass: the graph JSON on stdin, the rewritten graph JSON on stdout.
    ///
    /// The program exits zero on success; a non-zero exit is a refusal. The returned graph is resolved
    /// against the operation table and checked with [`BodyGraph::ill_typed`] before it is accepted.
    External {
        /// The executable.
        program: String,
        /// Its arguments.
        #[serde(default)]
        args: Vec<String>,
    },
    /// Run in order.
    Seq(Vec<PassSpec>),
    /// First change wins.
    Choice(Vec<PassSpec>),
    /// Run until no match.
    Repeat(Box<PassSpec>),
    /// Apply everywhere (a repeat in v1).
    All(Box<PassSpec>),
    /// Top-down traversal (a repeat in v1).
    TopDown(Box<PassSpec>),
    /// Bottom-up traversal (a repeat in v1).
    BottomUp(Box<PassSpec>),
    /// Run only under a named guard.
    Guard(String, Box<PassSpec>),
}

impl PassSpec {
    /// Run the program.
    pub fn run(&self, graph: BodyGraph, budget: &mut Budget) -> (BodyGraph, Outcome) {
        match self {
            PassSpec::Rule(name) => match find_rule(name) {
                Some(rule) => {
                    let mut graph = graph;
                    let outcome = rule.apply(&mut graph, budget);
                    (graph, outcome)
                }
                None => (graph, Outcome::Refused("unknown rule")),
            },
            PassSpec::RuleSpec(rule) => {
                let mut graph = graph;
                let outcome = rule.apply(&mut graph, budget);
                (graph, outcome)
            }
            PassSpec::External { program, args } => {
                if budget.steps == 0 {
                    return (graph, Outcome::Exhausted);
                }
                budget.steps -= 1;
                run_external(program, args, graph, budget)
            }
            PassSpec::Named(name) => {
                if budget.steps == 0 {
                    return (graph, Outcome::Exhausted);
                }
                budget.steps -= 1;
                match find_pass(name) {
                    Some(pass) => (pass.build)().run(graph, budget),
                    None => (graph, Outcome::Refused("unknown pass")),
                }
            }
            PassSpec::Seq(specs) => {
                let mut graph = graph;
                let mut changed = 0usize;
                for spec in specs {
                    let (next, outcome) = spec.run(graph, budget);
                    match outcome {
                        Outcome::Changed(count) => {
                            changed += count;
                            graph = next;
                        }
                        Outcome::NoMatch => graph = next,
                        refused @ Outcome::Refused(_) | refused @ Outcome::Exhausted => {
                            return (next, refused);
                        }
                    }
                }
                let outcome = if changed > 0 {
                    Outcome::Changed(changed)
                } else {
                    Outcome::NoMatch
                };
                (graph, outcome)
            }
            PassSpec::Choice(specs) => {
                let graph = graph;
                for spec in specs {
                    let (next, outcome) = spec.run(graph.clone(), budget);
                    match outcome {
                        Outcome::Changed(_) => return (next, outcome),
                        Outcome::NoMatch => continue,
                        refused @ Outcome::Refused(_) | refused @ Outcome::Exhausted => {
                            return (next, refused);
                        }
                    }
                }
                (graph, Outcome::NoMatch)
            }
            PassSpec::Repeat(inner) => {
                let mut graph = graph;
                let mut changed = 0usize;
                loop {
                    let (next, outcome) = inner.run(graph, budget);
                    match outcome {
                        Outcome::Changed(count) => {
                            changed += count;
                            graph = next;
                        }
                        Outcome::NoMatch => {
                            let outcome = if changed > 0 {
                                Outcome::Changed(changed)
                            } else {
                                Outcome::NoMatch
                            };
                            return (next, outcome);
                        }
                        refused @ Outcome::Refused(_) | refused @ Outcome::Exhausted => {
                            return (next, refused);
                        }
                    }
                }
            }
            PassSpec::All(inner) | PassSpec::TopDown(inner) | PassSpec::BottomUp(inner) => {
                PassSpec::Repeat(inner.clone()).run(graph, budget)
            }
            PassSpec::Guard(name, inner) => match name.as_str() {
                "dag" => {
                    if graph.is_acyclic() {
                        inner.run(graph, budget)
                    } else {
                        (graph, Outcome::Refused("guard dag: the graph is cyclic"))
                    }
                }
                "cyclic" => {
                    if graph.is_acyclic() {
                        (
                            graph,
                            Outcome::Refused("guard cyclic: the graph is acyclic"),
                        )
                    } else {
                        inner.run(graph, budget)
                    }
                }
                _ => (graph, Outcome::Refused("unknown guard")),
            },
        }
    }
}

/// Run a foreign pass: serialize the graph, write it to the program's stdin, read the graph back.
///
/// The exchange is one JSON document each way, the same stateless runner convention the GPU runners use. The
/// returned graph is re-checked, so a pass written in another language cannot hand back a graph the crate
/// would refuse to have built.
fn run_external(
    program: &str,
    args: &[String],
    graph: BodyGraph,
    budget: &Budget,
) -> (BodyGraph, Outcome) {
    let before = graph.to_spec();
    let input = match serde_json::to_vec(&before) {
        Ok(input) => input,
        Err(_) => return (graph, Outcome::Refused("the graph did not serialize")),
    };
    let spawned = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::inherit())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(_) => return (graph, Outcome::Refused("the external pass did not start")),
    };
    // The writer gets its own thread so a pass that writes its answer before reading all of stdin cannot
    // deadlock against a graph larger than the pipe buffer.
    let Some(mut stdin) = child.stdin.take() else {
        return (graph, Outcome::Refused("the external pass has no stdin"));
    };
    let writer = std::thread::spawn(move || {
        use std::io::Write;
        let _ = stdin.write_all(&input);
    });
    let output = child.wait_with_output();
    let _ = writer.join();
    let output = match output {
        Ok(output) => output,
        Err(_) => return (graph, Outcome::Refused("the external pass did not finish")),
    };
    if !output.status.success() {
        return (graph, Outcome::Refused("the external pass exited non-zero"));
    }
    let spec: GraphSpec = match serde_json::from_slice(&output.stdout) {
        Ok(spec) => spec,
        Err(_) => {
            return (
                graph,
                Outcome::Refused("the external pass wrote invalid graph JSON"),
            );
        }
    };
    let after = match spec.to_graph() {
        Ok(after) => after,
        Err(_) => {
            return (
                graph,
                Outcome::Refused("the external pass returned an ill-formed graph"),
            );
        }
    };
    if after.ill_typed().is_some() {
        return (
            graph,
            Outcome::Refused("the external pass returned an ill-typed graph"),
        );
    }
    if after.len() > budget.nodes {
        return (graph, Outcome::Exhausted);
    }
    let outcome = if spec == before {
        Outcome::NoMatch
    } else {
        Outcome::Changed(1)
    };
    (after, outcome)
}

/// A program and its budget.
pub struct PassProgram {
    /// The combinator tree.
    pub root: PassSpec,
    /// The fuel.
    pub budget: Budget,
}

impl PassProgram {
    /// Run the program.
    pub fn run(&self, graph: BodyGraph) -> (BodyGraph, Outcome) {
        let mut budget = self.budget;
        self.root.run(graph, &mut budget)
    }
}

fn noop() {}

/// The expression vocabulary: a variable, the two constants, and the three operations.
///
/// These are rows rather than an enum, so `operation_targets` spells them and `BodyGraph::lower` places them — a
/// step is written in this alphabet, and the alphabet is data.
pub const VAR: OpSpec = OpSpec {
    algebra: "Graph",
    name: "var",
    inputs: &["Real"],
    output: "Real",
    witness: noop,
};
pub const ZERO: OpSpec = OpSpec {
    algebra: "Graph",
    name: "zero",
    inputs: &[],
    output: "Real",
    witness: noop,
};
pub const ONE: OpSpec = OpSpec {
    algebra: "Graph",
    name: "one",
    inputs: &[],
    output: "Real",
    witness: noop,
};
pub const ADD: OpSpec = OpSpec {
    algebra: "Graph",
    name: "add",
    inputs: &["Real", "Real"],
    output: "Real",
    witness: noop,
};
pub const MUL: OpSpec = OpSpec {
    algebra: "Graph",
    name: "mul",
    inputs: &["Real", "Real"],
    output: "Real",
    witness: noop,
};
pub const NEG: OpSpec = OpSpec {
    algebra: "Graph",
    name: "neg",
    inputs: &["Real"],
    output: "Real",
    witness: noop,
};

/// Find an operation row by its signature: algebra, name and output.
///
/// A name alone is not a key: `wedge`, `dual`, `norm`, `compose` and others are rows in more than one algebra,
/// and two rows of one name can differ only in the algebra or the output. The expression rows above are not
/// in [`crate::operators::OPS`], so the search covers both tables.
pub fn find_operation(algebra: &str, name: &str, output: &str) -> Option<&'static OpSpec> {
    let expression: [&'static OpSpec; 6] = [&VAR, &ZERO, &ONE, &ADD, &MUL, &NEG];
    expression
        .into_iter()
        .chain(crate::operators::OPS.iter())
        .find(|operation| {
            operation.algebra == algebra && operation.name == name && operation.output == output
        })
}

const ADD_ZERO_LHS: Pattern = Pattern::Op(&ADD, &[Pattern::Var("x"), Pattern::Op(&ZERO, &[])]);
const MUL_ONE_LHS: Pattern = Pattern::Op(&MUL, &[Pattern::Var("x"), Pattern::Op(&ONE, &[])]);
const MUL_ZERO_LHS: Pattern = Pattern::Op(&MUL, &[Pattern::Var("x"), Pattern::Op(&ZERO, &[])]);
const DOUBLE_NEG_LHS: Pattern = Pattern::Op(&NEG, &[Pattern::Op(&NEG, &[Pattern::Var("x")])]);
const VAR_X: Pattern = Pattern::Var("x");
const ZERO_PAT: Pattern = Pattern::Op(&ZERO, &[]);

/// The demo graph: `add(var, zero)`.
pub fn demo() -> BodyGraph {
    let mut graph = BodyGraph::new();
    let x = graph.add_node(&VAR, Vec::new());
    let zero = graph.add_node(&ZERO, Vec::new());
    let sum = graph.add_node(&ADD, vec![Source::Node(x), Source::Node(zero)]);
    graph.output = sum;
    graph
}

fn add_zero_witness() {
    let rule = find_rule("add_zero").expect("add_zero is registered");
    let mut graph = demo();
    let mut budget = Budget::new(8, 8);
    assert!(matches!(
        rule.apply(&mut graph, &mut budget),
        Outcome::Changed(1)
    ));
    assert_eq!(graph.to_string(), "var");
}

fn mul_one_witness() {
    let rule = find_rule("mul_one").expect("mul_one is registered");
    let mut graph = BodyGraph::new();
    let x = graph.add_node(&VAR, Vec::new());
    let one = graph.add_node(&ONE, Vec::new());
    let root = graph.add_node(&MUL, vec![Source::Node(x), Source::Node(one)]);
    graph.output = root;
    let mut budget = Budget::new(8, 8);
    assert!(matches!(
        rule.apply(&mut graph, &mut budget),
        Outcome::Changed(1)
    ));
    assert_eq!(graph.to_string(), "var");
}

fn mul_zero_witness() {
    let rule = find_rule("mul_zero").expect("mul_zero is registered");
    let mut graph = BodyGraph::new();
    let x = graph.add_node(&VAR, Vec::new());
    let zero = graph.add_node(&ZERO, Vec::new());
    let root = graph.add_node(&MUL, vec![Source::Node(x), Source::Node(zero)]);
    graph.output = root;
    let mut budget = Budget::new(8, 8);
    assert!(matches!(
        rule.apply(&mut graph, &mut budget),
        Outcome::Changed(1)
    ));
    assert_eq!(graph.to_string(), "zero");
}

fn double_neg_witness() {
    let rule = find_rule("double_neg").expect("double_neg is registered");
    let mut graph = BodyGraph::new();
    let x = graph.add_node(&VAR, Vec::new());
    let inner = graph.add_node(&NEG, vec![Source::Node(x)]);
    let root = graph.add_node(&NEG, vec![Source::Node(inner)]);
    graph.output = root;
    let mut budget = Budget::new(8, 8);
    assert!(matches!(
        rule.apply(&mut graph, &mut budget),
        Outcome::Changed(1)
    ));
    assert_eq!(graph.to_string(), "var");
}

inventory::submit! {
    Rule {
        name: "add_zero",
        lhs: ADD_ZERO_LHS,
        rhs: VAR_X,
        guards: &[Guard::Exact("x + 0 == x")],
        claim: "x + 0 == x",
        cost: 1,
        witness: add_zero_witness,
    }
}

inventory::submit! {
    Rule {
        name: "mul_one",
        lhs: MUL_ONE_LHS,
        rhs: VAR_X,
        guards: &[Guard::Exact("x * 1 == x")],
        claim: "x * 1 == x",
        cost: 1,
        witness: mul_one_witness,
    }
}

inventory::submit! {
    Rule {
        name: "mul_zero",
        lhs: MUL_ZERO_LHS,
        rhs: ZERO_PAT,
        guards: &[Guard::Exact("x * 0 == 0")],
        claim: "x * 0 == 0",
        cost: 1,
        witness: mul_zero_witness,
    }
}

inventory::submit! {
    Rule {
        name: "double_neg",
        lhs: DOUBLE_NEG_LHS,
        rhs: VAR_X,
        guards: &[Guard::Exact("neg(neg(x)) == x")],
        claim: "neg(neg(x)) == x",
        cost: 2,
        witness: double_neg_witness,
    }
}

fn simplify() -> PassSpec {
    PassSpec::Repeat(Box::new(PassSpec::Seq(vec![
        PassSpec::Rule("add_zero".to_string()),
        PassSpec::Rule("mul_one".to_string()),
        PassSpec::Rule("mul_zero".to_string()),
        PassSpec::Rule("double_neg".to_string()),
    ])))
}

fn recursive() -> PassSpec {
    PassSpec::Named("recursive".to_string())
}

inventory::submit! {
    NamedPass {
        name: "simplify",
        build: simplify,
    }
}

inventory::submit! {
    NamedPass {
        name: "recursive",
        build: recursive,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_has_a_witness() {
        let count = rules().count();
        assert!(count >= 4);
        for rule in rules() {
            (rule.witness)();
        }
    }

    #[test]
    fn the_simplify_pass_reaches_the_identity() {
        let mut budget = Budget::new(64, 64);
        let (graph, outcome) = PassSpec::Named("simplify".to_string()).run(demo(), &mut budget);
        assert_eq!(outcome, Outcome::Changed(1));
        assert_eq!(graph.to_string(), "var");
    }

    #[test]
    fn seq_runs_both_leaves() {
        let mut graph = BodyGraph::new();
        let x = graph.add_node(&VAR, Vec::new());
        let zero = graph.add_node(&ZERO, Vec::new());
        let sum = graph.add_node(&ADD, vec![Source::Node(x), Source::Node(zero)]);
        graph.output = sum;
        let program = PassSpec::Seq(vec![
            PassSpec::Rule("add_zero".to_string()),
            PassSpec::Rule("mul_one".to_string()),
        ]);
        let mut budget = Budget::new(8, 8);
        let (graph, outcome) = program.run(graph, &mut budget);
        assert_eq!(outcome, Outcome::Changed(1));
        assert_eq!(graph.to_string(), "var");
    }

    #[test]
    fn choice_skips_no_match_and_takes_the_change() {
        let mut graph = BodyGraph::new();
        let x = graph.add_node(&VAR, Vec::new());
        let one = graph.add_node(&ONE, Vec::new());
        let root = graph.add_node(&MUL, vec![Source::Node(x), Source::Node(one)]);
        graph.output = root;
        let program = PassSpec::Choice(vec![
            PassSpec::Rule("add_zero".to_string()),
            PassSpec::Rule("mul_one".to_string()),
        ]);
        let mut budget = Budget::new(8, 8);
        let (graph, outcome) = program.run(graph, &mut budget);
        assert_eq!(outcome, Outcome::Changed(1));
        assert_eq!(graph.to_string(), "var");
    }

    #[test]
    fn repeat_stops_at_the_fixpoint() {
        let mut budget = Budget::new(64, 64);
        let program = PassSpec::Repeat(Box::new(PassSpec::Rule("add_zero".to_string())));
        let (graph, outcome) = program.run(demo(), &mut budget);
        assert_eq!(outcome, Outcome::Changed(1));
        assert_eq!(graph.to_string(), "var");
    }

    #[test]
    fn the_budget_exhausts_a_recursive_named_pass() {
        let mut budget = Budget::new(4, 64);
        let (_, outcome) = PassSpec::Named("recursive".to_string()).run(demo(), &mut budget);
        assert_eq!(outcome, Outcome::Exhausted);
    }

    #[test]
    fn a_cycle_is_refused_by_the_dag_guard_and_the_dag_type() {
        let mut graph = BodyGraph::new();
        let x = graph.add_node(&VAR, Vec::new());
        let root = graph.add_node(&NEG, vec![Source::Node(x)]);
        graph.inputs[x as usize].push(Source::Node(root));
        graph.output = root;
        assert!(!graph.is_acyclic());
        assert!(Dag::try_from(graph.clone()).is_err());
        let mut budget = Budget::new(8, 8);
        let (_, outcome) = PassSpec::Guard(
            "dag".to_string(),
            Box::new(PassSpec::Rule("add_zero".to_string())),
        )
        .run(graph, &mut budget);
        assert_eq!(outcome, Outcome::Refused("guard dag: the graph is cyclic"));
    }

    #[test]
    fn a_named_pass_round_trips_through_serde() {
        let program = simplify();
        let json = serde_json::to_string(&program).unwrap();
        let back: PassSpec = serde_json::from_str(&json).unwrap();
        assert_eq!(program, back);
    }
}
