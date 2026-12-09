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
#![cfg(all(feature = "std", feature = "registry"))]

use crate::operators::{ALGEBRAS, OpSpec};
use core::fmt;
use maph_macros::maph;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A node index in a [`BodyGraph`].
pub type NodeId = u32;

/// Where an input's value comes from.
///
/// The same two cases the port graph spells, and for the same reason: a value is either produced by a node in this
/// graph or supplied from outside it. Without the second case no graph over this crate's operation table can ever be
/// closed -- the table has one nullary operation (`turn`) and nothing consumes what it produces -- so a boundary is
/// not a convenience, it is what makes a graph well formed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The output of another node in this graph.
    Node(NodeId),
    /// A value from outside: carried, not computed.
    Fixed(i64),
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
            op: Vec::new(),
            inputs: Vec::new(),
            output: 0,
        }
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
                if *input == Source::Node(old) {
                    *input = Source::Node(new);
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
    /// A boundary value is **not** checked: it has no declared type here, and which type it supplies is the caller's
    /// statement rather than the graph's. That is the one place this function can be satisfied vacuously.
    pub fn ill_typed(&self) -> Option<IllTyped> {
        for (id, inputs) in self.inputs.iter().enumerate() {
            let wants = self.op[id].inputs;
            for (index, input) in inputs.iter().enumerate() {
                let Source::Node(source) = input else {
                    continue;
                };
                let Some(wants) = wants.get(index) else {
                    return Some(IllTyped {
                        at: id as NodeId,
                        input: index,
                        wants: "nothing: the operation has no such socket",
                        gets: self.op[*source as usize].output,
                    });
                };
                let gets = self.op[*source as usize].output;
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
                if let Source::Node(input) = input {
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
                if let Source::Node(input) = input {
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
                Source::Fixed(value) => write!(f, "{value}")?,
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
    /// It fired, but a guard, domain, or backend refused. The string names the guard that refused.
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
                // The operation is the `(algebra, name)` pair, not the name alone: `compose`, `inner`,
                // `inverse`, `norm`, `normalize`, `reverse` and `act` each exist in more than one algebra, so
                // matching on the name let a Rotor pattern fire on a Matrix node.
                node.op.name == op.name
                    && node.op.algebra == op.algebra
                    && node.inputs.len() == args.len()
                    && args
                        .iter()
                        .zip(node.inputs)
                        .all(|(pattern, input)| match input {
                            Source::Node(input) => pattern.matches(graph, *input, bindings),
                            // a pattern matches nodes, and a boundary value is not one
                            Source::Fixed(_) => false,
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
///
/// A guard is the *precondition*: whether this rule may fire at this site. The rule's
/// [`witness`](Rule::witness) is the other half -- why the rewrite is sound at all -- and it takes no graph, so
/// anything that depends on the site has to be a guard.
///
/// Each variant resolves a name, and a name that resolves to nothing **refuses the rule**. Before this, every
/// variant returned `true` and the four rules rested on sentences that were registered nowhere.
#[derive(Clone, Copy, Debug)]
pub enum Guard {
    /// A registered claim (or sentence, or function node) the rewrite is exact for.
    ///
    /// Refuses when no register holds that name: a rule resting on a sentence nobody registered is a dangling
    /// edge, and firing on it is how a compiler becomes quietly unsound.
    Exact(&'static str),
    /// A registered algebra the rewrite stays inside.
    Type(&'static str),
    /// A predicate over the site, named so a report can say which guard refused.
    ///
    /// This is the variant a width or domain precondition uses -- "the accumulator fits" is a fact about the
    /// graph, not about the rewrite.
    Domain(&'static str, fn(&BodyGraph) -> bool),
}

impl Guard {
    /// Does this guard hold here? `Err` names the guard that refused.
    fn holds(&self, graph: &BodyGraph) -> Result<(), &'static str> {
        match self {
            // `is_checked` consults the claim, sentence and function registers, because a lemma may be written
            // in any of the three shapes and a rule that names it has to find it in whichever one was chosen.
            Guard::Exact(claim) => {
                if crate::registry::is_checked(claim) {
                    Ok(())
                } else {
                    Err(claim)
                }
            }
            Guard::Type(algebra) => {
                if ALGEBRAS.iter().any(|known| known.name == *algebra) {
                    Ok(())
                } else {
                    Err(algebra)
                }
            }
            Guard::Domain(name, holds) => {
                if holds(graph) {
                    Ok(())
                } else {
                    Err(name)
                }
            }
        }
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
    ///
    /// It takes no graph, so it can only say why the rewrite is sound **in general**. Whether it may fire
    /// *here* is the [`guards`](Rule::guards), which do see the graph.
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
            for guard in self.guards {
                if let Err(refused) = guard.holds(graph) {
                    return Outcome::Refused(refused);
                }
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

/// The serializable pass program.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum PassSpec {
    /// A rule by name.
    Rule(String),
    /// A named pass.
    Named(String),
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

const VAR: OpSpec = OpSpec {
    algebra: "Graph",
    name: "var",
    inputs: &[],
    output: "Real",
    glsl: None,
    blender: None,
    witness: noop,
};
const ZERO: OpSpec = OpSpec {
    algebra: "Graph",
    name: "zero",
    inputs: &[],
    output: "Real",
    glsl: None,
    blender: None,
    witness: noop,
};
const ONE: OpSpec = OpSpec {
    algebra: "Graph",
    name: "one",
    inputs: &[],
    output: "Real",
    glsl: None,
    blender: None,
    witness: noop,
};
const ADD: OpSpec = OpSpec {
    algebra: "Graph",
    name: "add",
    inputs: &["Real", "Real"],
    output: "Real",
    glsl: Some("+"),
    blender: None,
    witness: noop,
};
const MUL: OpSpec = OpSpec {
    algebra: "Graph",
    name: "mul",
    inputs: &["Real", "Real"],
    output: "Real",
    glsl: Some("*"),
    blender: None,
    witness: noop,
};
const NEG: OpSpec = OpSpec {
    algebra: "Graph",
    name: "neg",
    inputs: &["Real"],
    output: "Real",
    glsl: Some("-"),
    blender: None,
    witness: noop,
};

/// The claim that **the four rewrite rules preserve the value on integers**.
///
/// `x + 0`, `x * 1`, `x * 0` and `-(-x)` all leave an integer unchanged, which is what lets a rule replace the
/// shape with the value. They are **not** value-preserving in IEEE arithmetic, which is why these rules belong
/// to an integer graph: `NaN * 0.0` is `NaN` and `-0.0 + 0.0` is `+0.0`. The type guard that would say "this
/// site is an integer" does not exist yet -- `Real` admits both `f32` and `i64` -- so it is named here as the
/// gap rather than pretended away.
#[maph]
fn the_integer_rewrites_preserve_the_value() {
    let mut x = -9i64;
    while x <= 9 {
        assert!(x + 0 == x, "x + 0 changed an integer");
        assert!(x * 1 == x, "x * 1 changed an integer");
        assert!(x * 0 == 0, "x * 0 did not collapse to zero");
        assert!(-(-x) == x, "double negation changed an integer");
        x += 1;
    }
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
        guards: &[Guard::Exact("the_integer_rewrites_preserve_the_value")],
        claim: "the_integer_rewrites_preserve_the_value",
        cost: 1,
        witness: add_zero_witness,
    }
}

inventory::submit! {
    Rule {
        name: "mul_one",
        lhs: MUL_ONE_LHS,
        rhs: VAR_X,
        guards: &[Guard::Exact("the_integer_rewrites_preserve_the_value")],
        claim: "the_integer_rewrites_preserve_the_value",
        cost: 1,
        witness: mul_one_witness,
    }
}

inventory::submit! {
    Rule {
        name: "mul_zero",
        lhs: MUL_ZERO_LHS,
        rhs: ZERO_PAT,
        guards: &[Guard::Exact("the_integer_rewrites_preserve_the_value")],
        claim: "the_integer_rewrites_preserve_the_value",
        cost: 1,
        witness: mul_zero_witness,
    }
}

inventory::submit! {
    Rule {
        name: "double_neg",
        lhs: DOUBLE_NEG_LHS,
        rhs: VAR_X,
        guards: &[Guard::Exact("the_integer_rewrites_preserve_the_value")],
        claim: "the_integer_rewrites_preserve_the_value",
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

    #[test]
    fn a_guard_naming_no_claim_refuses_the_rule() {
        let graph = demo();
        // the four rules name this one, and the build evaluated it
        assert_eq!(
            Guard::Exact("the_integer_rewrites_preserve_the_value").holds(&graph),
            Ok(())
        );
        // a rule resting on a sentence nobody registered is a dangling edge, and the engine says so
        assert_eq!(
            Guard::Exact("x + 0 == x").holds(&graph),
            Err("x + 0 == x"),
            "a prose sentence that no register holds was accepted as a claim"
        );
    }

    #[test]
    fn a_type_guard_names_a_registered_algebra() {
        let graph = demo();
        assert_eq!(Guard::Type("Rotor").holds(&graph), Ok(()));
        assert_eq!(Guard::Type("Graph").holds(&graph), Err("Graph"));
    }

    #[test]
    fn a_domain_guard_runs_its_predicate() {
        let graph = demo();
        assert_eq!(Guard::Domain("always", |_| true).holds(&graph), Ok(()));
        assert_eq!(
            Guard::Domain("never", |_| false).holds(&graph),
            Err("never")
        );
    }

    #[test]
    fn a_pattern_does_not_cross_an_algebra_boundary() {
        // `add` is not a unique name in the operator table; the pattern has to match the pair
        const MATRIX_ADD: OpSpec = OpSpec {
            algebra: "Matrix",
            name: "add",
            inputs: &["Matrix", "Matrix"],
            output: "Matrix",
            glsl: Some("+"),
            blender: None,
            witness: noop,
        };
        let mut graph = BodyGraph::new();
        let x = graph.add_node(&VAR, Vec::new());
        let y = graph.add_node(&VAR, Vec::new());
        let sum = graph.add_node(&MATRIX_ADD, vec![Source::Node(x), Source::Node(y)]);
        graph.output = sum;

        let pattern = Pattern::Op(&ADD, &[Pattern::Var("a"), Pattern::Var("b")]);
        let mut bindings = BTreeMap::new();
        assert!(
            !pattern.matches(&graph, sum, &mut bindings),
            "a Graph `add` pattern matched a Matrix `add` node"
        );

        // and it still matches the algebra it was written for
        let mut bindings = BTreeMap::new();
        assert!(pattern.matches(&demo(), 2, &mut bindings));
    }
}
