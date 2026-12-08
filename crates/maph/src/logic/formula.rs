//! One syntax graph for terms, relations, formulas, `Nat`, and `Shape`.
//!
//! The crate had four trees that said the same kinds of thing in four dialects: `expr`'s `Term`/`Rel`/`Formula`,
//! `sheet`'s `Nat`/`Shape`, the proof-step tree, and the `OpSpec` algebra table. The first two are the same
//! **meta-shape** — a term is a number, a relation is a proposition, a shape is a proposition — and they now lower
//! into one graph. The proof-step tree stays separate because a proof is evidence, not a formula; the algebra table
//! stays separate because its nodes are operations with shader spellings.
//!
//! # The split
//!
//! ```text
//!   Term / Rel / Formula ── lower ──┐
//!                                   ├──► Graph ── render ──► Lean | TeX | Typst | Canonical | Rust
//!   Nat / Shape ─────────── lower ──┘
//! ```
//!
//! The graph owns the traversal. A [`GraphRenderer`] owns the spelling. A dialect is a struct implementing that
//! trait, not a column in a table and not a second tree. The shape of the trait is the one `spelling.rs` already
//! argued for, one level up.
//!
//! # Const first
//!
//! [`Kind`], [`Node`] and [`Graph`] are `const`-constructible: a small formula can be written as a `const` without an
//! allocator. [`GraphBuf`] is the runtime lowering buffer, because a `Vec` is not `const`; that is the only part that
//! needs the runtime. The renderers produce `String`, so they are a runtime surface by nature.
//!
//! ```
//! use maph::formula::{Graph, Kind, Node, Ty, Lean};
//!
//! const ONE_PLUS_ONE: Graph<'static> = Graph::new(
//!     &[
//!         Node::new(Kind::Lit(1), Ty::Nat, &[]),
//!         Node::new(Kind::Lit(1), Ty::Nat, &[]),
//!         Node::new(Kind::Add, Ty::Nat, &[0, 1]),
//!     ],
//!     2,
//! );
//!
//! assert_eq!(ONE_PLUS_ONE.render(&mut Lean::term()).unwrap(), "(1 + 1)");
//! ```
//!
//! # Binders
//!
//! `forall n, ...` pushes `n` onto the renderer's scope before the body is walked, and a bound variable is a de Bruijn
//! index ([`Kind::Bound`]). The lowering resolves a source name to an index, so the renderer never has to decide what
//! a name means — it only has to look one up in the scope the traversal handed it.

use core::convert::Infallible;

/// The type of a node. The graph is intentionally small: these are the positions the existing trees use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ty {
    /// A natural number, or an expression over one.
    Nat,
    /// A boolean-valued term.
    Bool,
    /// A proposition.
    Prop,
}

/// One node's operation.
///
/// A payload is static or borrowed, so the node stays `Copy` and a graph can be built in a `const`. The two payload
/// variants that carry a list (`Nodup`, `Residues`) borrow the source list; the runtime lowering keeps it alive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind<'a> {
    /// A literal.
    Lit(i128),
    /// A free variable, by its source name.
    Free(&'a str),
    /// A bound variable, as a de Bruijn index: `0` is the innermost binder.
    Bound(u32),
    /// The successor of its child.
    Succ,
    /// A sum.
    Add,
    /// A product.
    Mul,
    /// A difference.
    Sub,
    /// A remainder.
    Mod,
    /// A power.
    Pow,
    /// A predicate applied to its child.
    Pred(&'a str),
    /// Equality.
    Eq,
    /// Less than.
    Lt,
    /// Less than or equal.
    Le,
    /// Greater than.
    Gt,
    /// Both sides.
    And,
    /// Either side.
    Or,
    /// The child is impossible.
    Not,
    /// The first child implies the second.
    Implies,
    /// A binder: the body is the only child, and the name is the binder's source spelling.
    Forall(&'a str),
    /// The boolean true.
    True,
    /// A finite list whose entries are pairwise distinct.
    Nodup(&'a [i64]),
    /// Every entry is congruent to one of the allowed residues.
    Residues {
        /// The integers the claim is about.
        values: &'a [i64],
        /// What the residues are taken modulo.
        modulus: i64,
        /// The residues allowed.
        allowed: &'a [i64],
    },
}

/// The largest number of children a node has. Binary operations need two; a binder body needs one.
pub const MAX_INPUTS: usize = 3;

/// One node: its operation, its children, and the type of the value it denotes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node<'a> {
    /// The operation.
    pub kind: Kind<'a>,
    /// The children, in source order. Only the first `arity` entries are meaningful.
    pub inputs: [u32; MAX_INPUTS],
    /// How many children there are.
    pub arity: u8,
    /// The type of the node's value.
    pub ty: Ty,
}

impl<'a> Node<'a> {
    /// A node, from its kind, type, and children.
    ///
    /// The children are copied into the fixed array, so the node owns its edge list and stays `Copy`.
    pub const fn new(kind: Kind<'a>, ty: Ty, inputs: &[u32]) -> Self {
        assert!(
            inputs.len() <= MAX_INPUTS,
            "a node has at most MAX_INPUTS children"
        );
        let mut array = [0u32; MAX_INPUTS];
        let mut index = 0usize;
        while index < inputs.len() {
            array[index] = inputs[index];
            index += 1;
        }
        Self {
            kind,
            inputs: array,
            arity: inputs.len() as u8,
            ty,
        }
    }
}

/// A graph with a root, borrowing its nodes.
///
/// This is the const form. A graph built at runtime is a [`GraphBuf`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Graph<'a> {
    /// The nodes.
    pub nodes: &'a [Node<'a>],
    /// The node the graph denotes.
    pub root: u32,
}

impl<'a> Graph<'a> {
    /// A graph from its nodes and root.
    pub const fn new(nodes: &'a [Node<'a>], root: u32) -> Self {
        Self { nodes, root }
    }

    /// Render the graph with a dialect.
    pub fn render<R: GraphRenderer>(&self, writer: &mut R) -> Result<R::Output, R::Error> {
        render(self, writer)
    }
}

/// A graph built at runtime, borrowing the strings and lists it was lowered from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphBuf<'a> {
    /// The nodes.
    pub nodes: Vec<Node<'a>>,
    /// The node the graph denotes.
    pub root: u32,
}

impl<'a> GraphBuf<'a> {
    /// An empty graph.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            root: 0,
        }
    }

    /// Add a node and return its id.
    pub fn push(&mut self, kind: Kind<'a>, ty: Ty, inputs: &[u32]) -> u32 {
        let id = self.nodes.len() as u32;
        self.nodes.push(Node::new(kind, ty, inputs));
        id
    }

    /// Set the root.
    pub fn finish(mut self, root: u32) -> Self {
        self.root = root;
        self
    }

    /// Render the graph with a dialect.
    pub fn render<R: GraphRenderer>(&self, writer: &mut R) -> Result<R::Output, R::Error> {
        render(self, writer)
    }
}

impl Default for GraphBuf<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// What a graph exposes to the traversal.
pub trait GraphView<'a> {
    /// The nodes.
    fn nodes(&self) -> &[Node<'a>];
    /// The root.
    fn root(&self) -> u32;
}

impl<'a> GraphView<'a> for Graph<'a> {
    fn nodes(&self) -> &[Node<'a>] {
        self.nodes
    }
    fn root(&self) -> u32 {
        self.root
    }
}

impl<'a> GraphView<'a> for GraphBuf<'a> {
    fn nodes(&self) -> &[Node<'a>] {
        &self.nodes
    }
    fn root(&self) -> u32 {
        self.root
    }
}

/// Where a node sits, which is the one thing a spelling needs beyond the node itself.
///
/// A natural number in a `SameNumber<..>` const generic and the same number inside an arithmetic expression are
/// spelled differently in Rust. Lean, TeX and Typst ignore this; the Rust dialect does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    /// A proposition.
    Claim,
    /// A const-generic position.
    Number,
    /// An arithmetic expression.
    Expression,
}

/// A destination for a graph: the visitor of this module.
///
/// The graph owns the traversal. A dialect matches on [`Kind`] and decides the spelling. `children` is already
/// rendered, in source order; `scope` is the binder stack at this node, outermost first.
pub trait GraphRenderer {
    /// What one rendered node is.
    type Output;
    /// How the dialect refuses a node it has no spelling for.
    type Error;

    /// Check the root before walking. The default accepts every type.
    fn begin(&mut self, root: Ty) -> Result<(), Self::Error> {
        let _ = root;
        Ok(())
    }

    /// One node, with its children already rendered.
    fn node(
        &mut self,
        kind: &Kind<'_>,
        ty: Ty,
        position: Position,
        scope: &[&str],
        children: &[Self::Output],
    ) -> Result<Self::Output, Self::Error>;
}

/// A refusal from a dialect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// What could not be written.
    pub what: String,
    /// Why not.
    pub why: String,
}

impl Refusal {
    /// A refusal.
    pub fn new(what: impl Into<String>, why: impl Into<String>) -> Self {
        Self {
            what: what.into(),
            why: why.into(),
        }
    }
}

impl core::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.what, self.why)
    }
}

/// The child position a node imposes.
const fn child_position(kind: &Kind<'_>) -> Position {
    match kind {
        Kind::Eq => Position::Number,
        Kind::Succ | Kind::Add | Kind::Mul | Kind::Sub | Kind::Mod | Kind::Pow | Kind::Pred(_) => {
            Position::Expression
        }
        Kind::And | Kind::Or | Kind::Not | Kind::Implies => Position::Claim,
        _ => Position::Claim,
    }
}

/// Render a graph with a dialect.
pub fn render<'a, G, R>(graph: &G, writer: &mut R) -> Result<R::Output, R::Error>
where
    G: GraphView<'a>,
    R: GraphRenderer,
{
    let root = graph.root();
    let root_ty = graph.nodes()[root as usize].ty;
    writer.begin(root_ty)?;
    let mut scope = Vec::new();
    go(graph, root, Position::Claim, &mut scope, writer)
}

fn go<'a, G, R>(
    graph: &G,
    id: u32,
    position: Position,
    scope: &mut Vec<&'a str>,
    writer: &mut R,
) -> Result<R::Output, R::Error>
where
    G: GraphView<'a>,
    R: GraphRenderer,
{
    let node = &graph.nodes()[id as usize];
    let mut children = Vec::new();
    if let Kind::Forall(name) = &node.kind {
        scope.push(name);
        children.push(go(graph, node.inputs[0], Position::Claim, scope, writer)?);
        scope.pop();
    } else {
        let child_position = child_position(&node.kind);
        let mut index = 0usize;
        while index < node.arity as usize {
            children.push(go(
                graph,
                node.inputs[index],
                child_position,
                scope,
                writer,
            )?);
            index += 1;
        }
    }
    writer.node(&node.kind, node.ty, position, scope, &children)
}

/// The Lean dialect.
///
/// `claim` makes the root a proposition: a bare `Nat` is a value, not a claim. `term` accepts a term's own type.
pub struct Lean {
    claim: bool,
}

impl Lean {
    /// A dialect that expects a proposition.
    pub const fn claim() -> Self {
        Self { claim: true }
    }

    /// A dialect that accepts a term.
    pub const fn term() -> Self {
        Self { claim: false }
    }
}

impl GraphRenderer for Lean {
    type Output = String;
    type Error = Refusal;

    fn begin(&mut self, root: Ty) -> Result<(), Self::Error> {
        if self.claim && root != Ty::Prop {
            return Err(Refusal::new(
                "a bare number",
                "a bare number is a value, not a claim",
            ));
        }
        Ok(())
    }

    fn node(
        &mut self,
        kind: &Kind<'_>,
        _ty: Ty,
        _position: Position,
        scope: &[&str],
        children: &[String],
    ) -> Result<String, Self::Error> {
        Ok(match kind {
            Kind::Lit(value) => value.to_string(),
            Kind::Free(name) => (*name).to_string(),
            Kind::Bound(index) => {
                let at = scope
                    .len()
                    .checked_sub(1 + *index as usize)
                    .ok_or_else(|| {
                        Refusal::new("a bound variable", "the binder is not in scope")
                    })?;
                scope[at].to_string()
            }
            Kind::Succ => format!("(Nat.succ {})", children[0]),
            Kind::Add => format!("({} + {})", children[0], children[1]),
            Kind::Mul => format!("({} * {})", children[0], children[1]),
            Kind::Sub => format!("({} - {})", children[0], children[1]),
            Kind::Mod => format!("({} % {})", children[0], children[1]),
            Kind::Pow => format!("({} ^ {})", children[0], children[1]),
            Kind::Pred(name) => format!("{name} {}", children[0]),
            Kind::Eq => format!("{} = {}", children[0], children[1]),
            Kind::Lt => format!("{} < {}", children[0], children[1]),
            Kind::Le => format!("{} ≤ {}", children[0], children[1]),
            Kind::Gt => format!("{} > {}", children[0], children[1]),
            Kind::And => format!("({} ∧ {})", children[0], children[1]),
            Kind::Or => format!("({} ∨ {})", children[0], children[1]),
            Kind::Not => format!("({} → False)", children[0]),
            Kind::Implies => format!("({} → {})", children[0], children[1]),
            Kind::Forall(name) => format!("∀ {name} : Nat, {}", children[0]),
            Kind::True => "true".to_string(),
            Kind::Nodup(values) => {
                if values.is_empty() {
                    return Err(Refusal::new(
                        "an empty list",
                        "the empty list is trivially distinct, so it would be a tautology wearing a proof",
                    ));
                }
                let entries: Vec<String> = values.iter().map(i64::to_string).collect();
                format!("([{}] : List Int).Nodup", entries.join(", "))
            }
            Kind::Residues {
                values,
                modulus,
                allowed,
            } => {
                if values.is_empty() || allowed.is_empty() || *modulus == 0 {
                    return Err(Refusal::new(
                        "a degenerate residue claim",
                        "an empty list, an empty set of residues, or a zero modulus would be true for no reason",
                    ));
                }
                let entries: Vec<String> = values.iter().map(i64::to_string).collect();
                let tests: Vec<String> = allowed
                    .iter()
                    .map(|residue| format!("d % {modulus} == {residue}"))
                    .collect();
                format!(
                    "([{}] : List Int).all (fun d => {}) = true",
                    entries.join(", "),
                    tests.join(" || ")
                )
            }
        })
    }
}

/// The TeX dialect.
pub struct Tex;

impl GraphRenderer for Tex {
    type Output = String;
    type Error = Infallible;

    fn node(
        &mut self,
        kind: &Kind<'_>,
        _ty: Ty,
        _position: Position,
        scope: &[&str],
        children: &[String],
    ) -> Result<String, Self::Error> {
        Ok(match kind {
            Kind::Lit(value) => value.to_string(),
            Kind::Free(name) => (*name).to_string(),
            Kind::Bound(index) => scope
                .get(scope.len().wrapping_sub(1 + *index as usize))
                .copied()
                .unwrap_or("?")
                .to_string(),
            Kind::Succ => format!("({} + 1)", children[0]),
            Kind::Add => format!("({} + {})", children[0], children[1]),
            Kind::Mul => format!("({} \\cdot {})", children[0], children[1]),
            Kind::Sub => format!("({} - {})", children[0], children[1]),
            Kind::Mod => format!("({} \\bmod {})", children[0], children[1]),
            Kind::Pow => format!("({}^{})", children[0], children[1]),
            Kind::Pred(name) => format!("\\operatorname{{{name}}}({})", children[0]),
            Kind::Eq => format!("{} = {}", children[0], children[1]),
            Kind::Lt => format!("{} < {}", children[0], children[1]),
            Kind::Le => format!("{} \\le {}", children[0], children[1]),
            Kind::Gt => format!("{} > {}", children[0], children[1]),
            Kind::And => format!("({} \\land {})", children[0], children[1]),
            Kind::Or => format!("({} \\lor {})", children[0], children[1]),
            Kind::Not => format!("\\lnot {}", children[0]),
            Kind::Implies => format!("({} \\to {})", children[0], children[1]),
            Kind::Forall(name) => format!("\\forall {name},\\, {}", children[0]),
            Kind::True => "\\top".to_string(),
            Kind::Nodup(values) => {
                let entries: Vec<String> = values.iter().map(i64::to_string).collect();
                format!("\\operatorname{{nodup}}({})", entries.join(","))
            }
            Kind::Residues {
                values,
                modulus,
                allowed,
            } => {
                let entries: Vec<String> = values.iter().map(i64::to_string).collect();
                let residues: Vec<String> = allowed.iter().map(i64::to_string).collect();
                format!(
                    "\\operatorname{{residues}}({}; {}; {})",
                    entries.join(","),
                    modulus,
                    residues.join("|")
                )
            }
        })
    }
}

/// The Typst dialect.
pub struct Typst;

impl GraphRenderer for Typst {
    type Output = String;
    type Error = Infallible;

    fn node(
        &mut self,
        kind: &Kind<'_>,
        _ty: Ty,
        _position: Position,
        scope: &[&str],
        children: &[String],
    ) -> Result<String, Self::Error> {
        Ok(match kind {
            Kind::Lit(value) => value.to_string(),
            Kind::Free(name) => (*name).to_string(),
            Kind::Bound(index) => scope
                .get(scope.len().wrapping_sub(1 + *index as usize))
                .copied()
                .unwrap_or("?")
                .to_string(),
            Kind::Succ => format!("({} + 1)", children[0]),
            Kind::Add => format!("({} + {})", children[0], children[1]),
            Kind::Mul => format!("({} dot {})", children[0], children[1]),
            Kind::Sub => format!("({} - {})", children[0], children[1]),
            Kind::Mod => format!("({} mod {})", children[0], children[1]),
            Kind::Pow => format!("({}^{})", children[0], children[1]),
            Kind::Pred(name) => format!("op(\"{name}\")({})", children[0]),
            Kind::Eq => format!("{} = {}", children[0], children[1]),
            Kind::Lt => format!("{} < {}", children[0], children[1]),
            Kind::Le => format!("{} <= {}", children[0], children[1]),
            Kind::Gt => format!("{} > {}", children[0], children[1]),
            Kind::And => format!("({} and {})", children[0], children[1]),
            Kind::Or => format!("({} or {})", children[0], children[1]),
            Kind::Not => format!("not {}", children[0]),
            Kind::Implies => format!("({} arrow {})", children[0], children[1]),
            Kind::Forall(name) => format!("forall {name}, {}", children[0]),
            Kind::True => "true".to_string(),
            Kind::Nodup(values) => {
                let entries: Vec<String> = values.iter().map(i64::to_string).collect();
                format!("op(\"nodup\")({})", entries.join(","))
            }
            Kind::Residues {
                values,
                modulus,
                allowed,
            } => {
                let entries: Vec<String> = values.iter().map(i64::to_string).collect();
                let residues: Vec<String> = allowed.iter().map(i64::to_string).collect();
                format!(
                    "op(\"residues\")({}; {}; {})",
                    entries.join(","),
                    modulus,
                    residues.join("|")
                )
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_PLUS_ONE: Graph<'static> = Graph::new(
        &[
            Node::new(Kind::Lit(1), Ty::Nat, &[]),
            Node::new(Kind::Lit(1), Ty::Nat, &[]),
            Node::new(Kind::Add, Ty::Nat, &[0, 1]),
        ],
        2,
    );

    #[test]
    fn the_dialects_share_the_traversal() {
        assert_eq!(ONE_PLUS_ONE.render(&mut Lean::term()).unwrap(), "(1 + 1)");
        assert_eq!(ONE_PLUS_ONE.render(&mut Tex).unwrap(), "(1 + 1)");
        assert_eq!(ONE_PLUS_ONE.render(&mut Typst).unwrap(), "(1 + 1)");
    }
}
