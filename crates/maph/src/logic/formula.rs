//! The const syntax graph: one IR for terms, relations, formulas, `Nat`, and `Shape`.
//!
//! The graph owns the traversal; a dialect owns the spelling. The core types here are `core`-only and
//! `const`-constructible; [`GraphBuf`] and the renderers are the runtime half behind `std`.
//!
//! The open extension points are deliberate:
//!
//! - [`Kind::Call`] names a maph function node instead of growing a variant per function;
//! - [`Ty::Named`] names a type the IR does not need to enumerate;
//! - [`FunctionNode`] is the marker type's view of itself: name, docstring, spellings, arity, return type,
//!   immediate callees.
//!
//! ```
//! use maph::formula::{Graph, Kind, Node, Ty};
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
//! assert_eq!(ONE_PLUS_ONE.root, 2);
//! assert_eq!(ONE_PLUS_ONE.nodes.len(), 3);
//! ```

use crate::symbol::Rule;
#[cfg(feature = "std")]
use core::convert::Infallible;

/// The type of a node. The known types are variants; `Named` is the open door, and it carries a type handle rather
/// than a loose string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ty {
    /// A natural number, or an expression over one.
    Nat,
    /// A signed integer: what `Directed<NEG, N, D>` is, and what a winding's *difference* needs.
    Int,
    /// A boolean-valued term.
    Bool,
    /// A proposition.
    Prop,
    /// A rational number.
    Rat,
    /// A real number.
    Real,
    /// A complex number.
    Complex,
    /// A universe, for the types that live above the numbers.
    Type,
    /// A type the IR names but does not enumerate: `ZetaAt<N, D>`, a user marker, ...
    Named(&'static TypeData),
    /// A function type, as the argument types followed by the return type.
    Fun(&'static [Ty]),
}

/// The display data for a type the IR did not name as a variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeData {
    /// The type's name.
    pub name: &'static str,
    /// The type as LaTeX.
    pub tex: &'static str,
    /// The type as Typst.
    pub typst: &'static str,
}

impl TypeData {
    /// A type's display data.
    pub const fn new(name: &'static str, tex: &'static str, typst: &'static str) -> Self {
        Self { name, tex, typst }
    }
}

/// A marker type that names a type the IR does not know as a variant.
pub trait TypeNode: Sync {
    /// The type's display data.
    const DATA: &'static TypeData;
}

/// The data a function call carries. The graph stores this handle, not the function's name as a loose string.
#[derive(Clone, Copy)]
pub struct FunctionData {
    /// The name, as the `fn` is spelled.
    pub name: &'static str,
    /// The first sentence of the doc comment.
    pub doc: &'static str,
    /// The function as LaTeX.
    pub tex: &'static str,
    /// The function as Typst.
    pub typst: &'static str,
    /// The equation that defines it, as LaTeX.
    pub definition: &'static str,
    /// The same equation as Typst.
    pub definition_typst: &'static str,
    /// How many arguments it takes.
    pub arity: usize,
    /// The return type.
    pub return_ty: Ty,
    /// The immediate callees, by name.
    pub calls: &'static [&'static str],
    /// The rules that define it.
    pub rules: &'static [Rule],
}

impl core::fmt::Debug for FunctionData {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("FunctionData")
            .field("name", &self.name)
            .finish()
    }
}

impl PartialEq for FunctionData {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for FunctionData {}

/// Which numbers a binder ranges over — the axis the crate already spells three ways.
///
/// `Winding<TURNS>` is an unbounded count, `ForAll<N, F, P>` is a finite index, and `Directed<NEG, N, D>` carries its
/// sign in the type. Lean spells those `Nat`, `Fin q` and `Int`, and the three are not interchangeable: a `Nat`
/// standing in for a `usize` is a statement **stronger** than the one Rust evaluated, and an `Int` could not be
/// written at all before this variant existed.
///
/// The two bounded cases are separate on purpose. `Fin q` is right when the bound **is** the subject — "the twelve
/// discriminants" — and a generated `n < q` premise is right when the bound is a side condition. Choosing backwards
/// either infects every proof with `Fin` coercions or silently strengthens the claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain {
    /// Every natural: `Winding<TURNS>`, a count, `Bits`/`BitLength`.
    Unbounded,
    /// Below a bound that is a **side condition**: `Nat`, with `n < q` generated as a premise.
    Bounded(u128),
    /// Below a bound that is the **subject**: `Fin q`, and no premise.
    Finite(u128),
    /// A signed integer: `Directed<NEG, N, D>`, where the sign is in the type.
    Directed,
    /// A type the IR already names and that is not a number: `Complex`, `Rat`, a marker.
    ///
    /// The binder still has to say *what* it ranges over, so the domain carries the type rather than dropping it.
    Typed(Ty),
}

impl Domain {
    /// Every primitive width, as a domain: a `usize` is a natural below `2^64`, not a natural.
    ///
    /// The table is here rather than in the macro so a Rust integer and its Lean domain are one fact in one place.
    pub fn of_primitive(name: &str) -> Option<Self> {
        let domain = match name {
            "usize" | "u64" => Domain::Bounded(1 << 64),
            "u32" => Domain::Bounded(1 << 32),
            "u16" => Domain::Bounded(1 << 16),
            "u8" => Domain::Bounded(1 << 8),
            "isize" | "i64" => Domain::Directed,
            "i32" | "i16" | "i8" => Domain::Directed,
            "Nat" => Domain::Unbounded,
            "Int" => Domain::Directed,
            _ => return None,
        };
        Some(domain)
    }

    /// The body's type: what the bound variable *is* inside the statement.
    pub const fn ty(self) -> Ty {
        match self {
            Domain::Typed(ty) => ty,
            Domain::Directed => Ty::Int,
            _ => Ty::Nat,
        }
    }

    /// The binder's type as a dialect spells it, so each renderer keeps its own notation.
    #[cfg(feature = "std")]
    pub fn type_name_with(self, spell: impl Fn(Ty) -> String) -> String {
        match self {
            Domain::Finite(bound) => format!("Fin {bound}"),
            other => spell(other.ty()),
        }
    }

    /// The premise a bounded domain generates, when the bound is a guard rather than the subject.
    #[cfg(feature = "std")]
    pub fn guard(self, name: &str) -> Option<String> {
        match self {
            Domain::Bounded(bound) => Some(format!("{name} < {bound}")),
            _ => None,
        }
    }

    /// The binder as a dialect writes it: `n : Nat`, `i : Fin 12`, `w : Int`.
    ///
    /// Unparenthesised, because `∀ n : Nat, …` is what the file already contains and Lean reads both.
    #[cfg(feature = "std")]
    pub fn binder_with(self, name: &str, spell: impl Fn(Ty) -> String) -> String {
        format!("{name} : {}", self.type_name_with(spell))
    }
}

/// One node's operation.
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
    /// A quotient. With a `Rat` node it is field division; with a `Nat` node Lean truncates, which is the same as
    /// ours — the renderer annotates the numerator so the field is not inferred as `Nat` by accident.
    Div,
    /// A power.
    Pow,
    /// A call to a maph function node, by the marker's data. The children are the arguments.
    Call(&'static FunctionData),
    /// A call to a definition the emitted file writes, by name: `chi4 a`.
    ///
    /// The name resolves in the file the kernel is handed, so an undefined one fails `lake` rather than producing a
    /// statement about nothing. This is the variant `Term::Named` lowers to.
    Named(&'a str),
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
    /// A binder: the body is the only child, the name is the binder's source spelling, and the **domain** is which
    /// numbers it ranges over.
    Forall {
        /// The binder's source spelling.
        name: &'a str,
        /// What the binder ranges over: the axis the crate spells three ways.
        domain: Domain,
    },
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
    #[cfg(feature = "std")]
    pub fn render<R: GraphRenderer>(&self, writer: &mut R) -> Result<R::Output, R::Error> {
        render(self, writer)
    }
}

/// A maph function node, as its marker type sees itself.
///
/// The `#[maph]` macro implements this from the same data it already puts in `FunctionSpec`; the IR only ever
/// stores the `NAME`. A dialect can resolve the name to this trait and use the spelling and the immediate callees
/// without the IR learning any function's name.
pub trait FunctionNode: Sync {
    /// The function's data, as the graph stores it.
    const DATA: &'static FunctionData;
}

/// A graph built at runtime, borrowing the strings and lists it was lowered from.
#[cfg(feature = "std")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphBuf<'a> {
    /// The nodes.
    pub nodes: Vec<Node<'a>>,
    /// The node the graph denotes.
    pub root: u32,
}

#[cfg(feature = "std")]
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

#[cfg(feature = "std")]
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

#[cfg(feature = "std")]
impl<'a> GraphView<'a> for GraphBuf<'a> {
    fn nodes(&self) -> &[Node<'a>] {
        &self.nodes
    }
    fn root(&self) -> u32 {
        self.root
    }
}

/// Where a node sits, which is the one thing a spelling needs beyond the node itself.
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
#[cfg(feature = "std")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// What could not be written.
    pub what: String,
    /// Why not.
    pub why: String,
}

#[cfg(feature = "std")]
impl Refusal {
    /// A refusal.
    pub fn new(what: impl Into<String>, why: impl Into<String>) -> Self {
        Self {
            what: what.into(),
            why: why.into(),
        }
    }
}

#[cfg(feature = "std")]
impl core::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.what, self.why)
    }
}

/// The child position a node imposes.
#[cfg(feature = "std")]
const fn child_position(kind: &Kind<'_>) -> Position {
    match kind {
        Kind::Eq => Position::Number,
        Kind::Succ | Kind::Add | Kind::Mul | Kind::Sub | Kind::Mod | Kind::Pow | Kind::Call(_) => {
            Position::Expression
        }
        Kind::And | Kind::Or | Kind::Not | Kind::Implies => Position::Claim,
        _ => Position::Claim,
    }
}

/// Render a graph with a dialect.
#[cfg(feature = "std")]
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

#[cfg(feature = "std")]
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
    if let Kind::Forall { name, .. } = &node.kind {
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
///
/// ```
/// use maph::formula::{Graph, Kind, Lean, Node, Ty};
///
/// const ONE_PLUS_ONE: Graph<'static> = Graph::new(
///     &[
///         Node::new(Kind::Lit(1), Ty::Nat, &[]),
///         Node::new(Kind::Lit(1), Ty::Nat, &[]),
///         Node::new(Kind::Add, Ty::Nat, &[0, 1]),
///     ],
///     2,
/// );
///
/// assert_eq!(ONE_PLUS_ONE.render(&mut Lean::term()).unwrap(), "(1 + 1)");
/// ```
#[cfg(feature = "std")]
pub struct Lean {
    claim: bool,
}

#[cfg(feature = "std")]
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

#[cfg(feature = "std")]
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
            Kind::Div => match _ty {
                // `1 / (2*k + 1)` in an unannotated goal is `Nat` division, which truncates. The node's own type
                // decides, so a `Rat` quotient is a field division rather than a silent floor.
                Ty::Rat => format!("(({} : Rat) / {})", children[0], children[1]),
                _ => format!("({} / {})", children[0], children[1]),
            },
            Kind::Mod => format!("({} % {})", children[0], children[1]),
            Kind::Pow => format!("({} ^ {})", children[0], children[1]),
            Kind::Named(name) => {
                let arguments: Vec<String> =
                    children.iter().map(|child| lean_argument(child)).collect();
                if arguments.is_empty() {
                    (*name).to_string()
                } else {
                    format!("{} {}", name, arguments.join(" "))
                }
            }
            Kind::Call(data) => {
                if children.is_empty() {
                    data.name.to_string()
                } else {
                    let arguments: Vec<String> =
                        children.iter().map(|child| lean_argument(child)).collect();
                    format!("{} {}", data.name, arguments.join(" "))
                }
            }
            Kind::Eq => format!("{} = {}", children[0], children[1]),
            Kind::Lt => format!("{} < {}", children[0], children[1]),
            Kind::Le => format!("{} ≤ {}", children[0], children[1]),
            Kind::Gt => format!("{} > {}", children[0], children[1]),
            Kind::And => format!("({} ∧ {})", children[0], children[1]),
            Kind::Or => format!("({} ∨ {})", children[0], children[1]),
            Kind::Not => format!("({} → False)", children[0]),
            Kind::Implies => format!("({} → {})", children[0], children[1]),
            Kind::Forall { name, domain } => {
                let body = match domain.guard(name) {
                    Some(guard) => format!("({guard} → {})", children[0]),
                    None => children[0].clone(),
                };
                format!("∀ {}, {}", domain.binder_with(name, lean_ty), body)
            }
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

/// A Lean application argument is parenthesised when it is compound.
#[cfg(feature = "std")]
fn lean_argument(text: &str) -> String {
    if text.contains(' ') && !text.starts_with('(') && !text.starts_with('⟨') {
        format!("({text})")
    } else {
        text.to_string()
    }
}

/// A type's Typst spelling.
#[cfg(feature = "std")]
fn typst_ty(ty: Ty) -> String {
    match ty {
        Ty::Nat => "NN".to_string(),
        Ty::Int => "ZZ".to_string(),
        Ty::Bool => "BB".to_string(),
        Ty::Prop => "Prop".to_string(),
        Ty::Rat => "QQ".to_string(),
        Ty::Real => "RR".to_string(),
        Ty::Complex => "CC".to_string(),
        Ty::Type => "Type".to_string(),
        Ty::Named(data) => {
            if data.typst.is_empty() {
                data.name.to_string()
            } else {
                data.typst.to_string()
            }
        }
        Ty::Fun(_) => "Function".to_string(),
    }
}

/// A type's TeX spelling.
#[cfg(feature = "std")]
fn tex_ty(ty: Ty) -> String {
    match ty {
        Ty::Nat => "\\mathbb{N}".to_string(),
        Ty::Int => "\\mathbb{Z}".to_string(),
        Ty::Bool => "\\mathbb{B}".to_string(),
        Ty::Prop => "\\mathrm{Prop}".to_string(),
        Ty::Rat => "\\mathbb{Q}".to_string(),
        Ty::Real => "\\mathbb{R}".to_string(),
        Ty::Complex => "\\mathbb{C}".to_string(),
        Ty::Type => "\\mathrm{Type}".to_string(),
        Ty::Named(data) => {
            if data.tex.is_empty() {
                data.name.to_string()
            } else {
                data.tex.to_string()
            }
        }
        Ty::Fun(_) => "\\mathrm{Function}".to_string(),
    }
}

/// A type's Lean spelling.
#[cfg(feature = "std")]
fn lean_ty(ty: Ty) -> String {
    match ty {
        Ty::Nat => "Nat".to_string(),
        Ty::Int => "Int".to_string(),
        Ty::Bool => "Bool".to_string(),
        Ty::Prop => "Prop".to_string(),
        Ty::Rat => "Rat".to_string(),
        Ty::Real => "Real".to_string(),
        Ty::Complex => "Complex".to_string(),
        Ty::Type => "Type".to_string(),
        Ty::Named(data) => data.name.to_string(),
        Ty::Fun(_) => "Function".to_string(),
    }
}

/// The TeX dialect.
#[cfg(feature = "std")]
pub struct Tex;

#[cfg(feature = "std")]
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
            Kind::Div => format!("\\frac{{{}}}{{{}}}", children[0], children[1]),
            Kind::Mod => format!("({} \\bmod {})", children[0], children[1]),
            Kind::Pow => format!("({}^{})", children[0], children[1]),
            Kind::Call(data) => {
                format!("\\operatorname{{{}}}({})", data.name, children.join(", "))
            }
            Kind::Named(name) => {
                if children.is_empty() {
                    format!("\\operatorname{{{name}}}")
                } else {
                    format!("\\operatorname{{{name}}}({})", children.join(", "))
                }
            }
            Kind::Eq => format!("{} = {}", children[0], children[1]),
            Kind::Lt => format!("{} < {}", children[0], children[1]),
            Kind::Le => format!("{} \\le {}", children[0], children[1]),
            Kind::Gt => format!("{} > {}", children[0], children[1]),
            Kind::And => format!("({} \\land {})", children[0], children[1]),
            Kind::Or => format!("({} \\lor {})", children[0], children[1]),
            Kind::Not => format!("\\lnot {}", children[0]),
            Kind::Implies => format!("({} \\to {})", children[0], children[1]),
            Kind::Forall { name, domain } => {
                let body = match domain.guard(name) {
                    Some(guard) => format!("({} \\to {})", guard, children[0]),
                    None => children[0].clone(),
                };
                format!(
                    "\\forall {name} : {},\\, {body}",
                    domain.type_name_with(tex_ty)
                )
            }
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
#[cfg(feature = "std")]
pub struct Typst;

#[cfg(feature = "std")]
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
            Kind::Div => format!("(({}) / ({}))", children[0], children[1]),
            Kind::Mod => format!("({} mod {})", children[0], children[1]),
            Kind::Pow => format!("({}^{})", children[0], children[1]),
            Kind::Named(name) => {
                if children.is_empty() {
                    format!("op(\"{name}\")")
                } else {
                    format!("op(\"{name}\")({})", children.join(", "))
                }
            }
            Kind::Call(data) => format!("op(\"{}\")({})", data.name, children.join(", ")),
            Kind::Eq => format!("{} = {}", children[0], children[1]),
            Kind::Lt => format!("{} < {}", children[0], children[1]),
            Kind::Le => format!("{} <= {}", children[0], children[1]),
            Kind::Gt => format!("{} > {}", children[0], children[1]),
            Kind::And => format!("({} and {})", children[0], children[1]),
            Kind::Or => format!("({} or {})", children[0], children[1]),
            Kind::Not => format!("not {}", children[0]),
            Kind::Implies => format!("({} arrow {})", children[0], children[1]),
            Kind::Forall { name, domain } => {
                let body = match domain.guard(name) {
                    Some(guard) => format!("({} arrow {})", guard, children[0]),
                    None => children[0].clone(),
                };
                format!(
                    "forall {name} : {}, {body}",
                    domain.type_name_with(typst_ty)
                )
            }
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

#[cfg(all(test, feature = "std"))]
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

    #[test]
    fn a_call_is_one_node_for_every_function() {
        const IS_PRIME: FunctionData = FunctionData {
            name: "isPrime",
            doc: "",
            tex: "",
            typst: "",
            definition: "",
            definition_typst: "",
            arity: 1,
            return_ty: Ty::Bool,
            calls: &[],
            rules: &[],
        };
        const IS_PRIME_SEVEN: Graph<'static> = Graph::new(
            &[
                Node::new(Kind::Lit(7), Ty::Nat, &[]),
                Node::new(Kind::Call(&IS_PRIME), Ty::Bool, &[0]),
            ],
            1,
        );
        assert_eq!(
            IS_PRIME_SEVEN.render(&mut Lean::term()).unwrap(),
            "isPrime 7"
        );
        assert_eq!(
            IS_PRIME_SEVEN.render(&mut Tex).unwrap(),
            "\\operatorname{isPrime}(7)"
        );
    }
}
