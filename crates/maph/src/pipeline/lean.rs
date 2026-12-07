//! Writing the tree back out as Lean.
//!
//! The pipeline's usual direction is Lean in, Rust out: Lean elaborates a theorem,
//! [`crate::sheet`] reads the result, the transcriber installs it as a Rust crate.
//! This module runs the other way, and it can because the written form is already
//! Lean-shaped — `refl`, a lemma by name, a maker applied to its parts, a field taken
//! out of a value.
//!
//! Nothing here decides anything. It prints what the sheet says, in a syntax a
//! kernel will accept or reject. That makes the round trip testable: if Lean takes
//! the generated file, the two readings of the same tree agree.
//!
//! # Refusals, not guesses
//!
//! A hole cannot be rendered — a proof that is not filled in has no term — so it is
//! refused by name rather than printed as `sorry`. The distinction matters: `sorry`
//! compiles, and a file full of `sorry` compiles, and neither fact means anything.

use std::fmt;

use crate::sheet::{Claim, Nat, Param, Proof, Shape, Sheet};
use crate::spelling::ShapeRenderer;

/// Something the written form has no Lean syntax for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unrenderable {
    /// What could not be written.
    pub what: String,
    /// Why not.
    pub why: String,
}

impl Unrenderable {
    fn new(what: impl Into<String>, why: impl Into<String>) -> Self {
        Self {
            what: what.into(),
            why: why.into(),
        }
    }
}

impl fmt::Display for Unrenderable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.what, self.why)
    }
}

// --- the tree, visited ----------------------------------------------------

/// A destination for a proof tree: the `Serializer` of this crate.
///
/// The tree is Rust — a derived type whose fields are leaves — and a visitor decides what
/// the walking means. One visitor emits Lean source; another could emit a ledger, or check
/// that every leaf has a name. Nothing here knows Lean.
pub trait LeanVisitor {
    /// What one visit produces.
    type Output;
    /// A leaf that knows its own statement and its own proof term.
    fn leaf(&mut self, name: &str, statement: &str, proof: &str) -> Self::Output;
    /// A leaf taken on a source's authority: no proof term, and it must render as an axiom.
    fn axiom(&mut self, name: &str, statement: &str, source: &str) -> Self::Output;
    /// A node, with its children already visited.
    fn node(&mut self, name: &str, children: Vec<Self::Output>) -> Self::Output;
}

/// A proof tree that renders itself by walking into a [`LeanVisitor`].
///
/// The analogue of `Serialize`: a type knows its own shape, and the visitor decides how to
/// spell it. Leaves carry their statement, so there is no table mapping steps to Lean text —
/// which is how the representation stopped being something that could drift.
pub trait Lean {
    /// Walk this node, letting the visitor decide what it reads as.
    fn render<V: LeanVisitor>(&self, visitor: &mut V) -> V::Output;
}

/// A visitor that counts leaves, so a caller can check a tree against a ledger without the
/// count being a constant somewhere.
#[derive(Default)]
pub struct LeafCount {
    /// How many leaves were visited.
    pub count: usize,
}

impl LeanVisitor for LeafCount {
    type Output = ();
    fn leaf(&mut self, _name: &str, _statement: &str, _proof: &str) -> () {
        self.count += 1;
    }
    fn axiom(&mut self, _name: &str, _statement: &str, _source: &str) -> () {
        self.count += 1;
    }
    fn node(&mut self, _name: &str, _children: Vec<()>) -> () {}
}

/// The visitor that writes Lean source: a proved leaf becomes a theorem, a cited one becomes
/// an axiom, and a node becomes its children's text in order.
///
/// This is the only place in the crate that knows the words `theorem`, `axiom` and `:=`.
/// Everything that decides *what* is proved lives in the leaves.
#[derive(Default)]
pub struct Emitter {
    /// Where the declarations accumulate.
    pub text: String,
    /// The leaves, in the order the tree lists them: name and statement.
    ///
    /// Collected during the same walk that writes the text, so the conclusion built from
    /// these cannot name a declaration the file does not contain.
    pub leaves: Vec<(String, String)>,
}

impl LeanVisitor for Emitter {
    type Output = ();
    fn leaf(&mut self, name: &str, statement: &str, proof: &str) -> () {
        self.text
            .push_str(&format!("theorem {name} : {statement} := {proof}\n"));
        self.leaves.push((name.to_string(), statement.to_string()));
    }
    fn axiom(&mut self, name: &str, statement: &str, source: &str) -> () {
        self.text
            .push_str(&format!("-- cited: {source}\naxiom {name} : {statement}\n"));
        self.leaves.push((name.to_string(), statement.to_string()));
    }
    fn node(&mut self, _name: &str, children: Vec<()>) -> () {
        // a node is its children, written in the order the struct lists them, with a blank
        // line between so the file reads
        let _ = children;
        self.text.push('\n');
    }
}

/// Define a leaf whose statement is **recorded**, not typed.
///
/// The formula is built with the operators in [`crate::expr`], so the Lean text is rendered
/// from the same tree the Rust code builds. A leaf can no longer say one thing and mean
/// another: there is only the tree.
///
/// ```
/// use maph::expr::{Formula, Rel, Term};
/// use maph::lean::{Lean, LeanVisitor};
///
/// maph::leaf_recorded!(
///     pub Doubling,
///     Formula::forall(
///         "count",
///         Formula::rel(Rel::Le(Term::var("count"), Term::lit(2) * Term::var("count")))
///     ),
///     "fun count => by omega"
/// );
///
/// struct Text(String);
/// impl LeanVisitor for Text {
///     type Output = String;
///     fn leaf(&mut self, name: &str, statement: &str, proof: &str) -> String {
///         format!("theorem {name} : {statement} := {proof}")
///     }
///     fn axiom(&mut self, name: &str, statement: &str, _source: &str) -> String {
///         format!("axiom {name} : {statement}")
///     }
///     fn node(&mut self, _name: &str, children: Vec<String>) -> String {
///         children.join("\n")
///     }
/// }
///
/// let mut text = Text(String::new());
/// assert_eq!(
///     Doubling.render(&mut text),
///     "theorem Doubling : ∀ count : Nat, count ≤ (2 * count) := fun count => by omega"
/// );
/// ```
#[macro_export]
macro_rules! leaf_recorded {
    ($(#[$meta:meta])* $vis:vis $name:ident, $formula:expr, $proof:literal) => {
        $(#[$meta])*
        $vis struct $name;

        impl $crate::lean::Lean for $name {
            fn render<V: $crate::lean::LeanVisitor>(&self, visitor: &mut V) -> V::Output {
                let statement: $crate::expr::Formula = $formula;
                let full = ::core::any::type_name::<Self>();
                let bare = full.rsplit("::").next().unwrap_or(full);
                visitor.leaf(bare, &statement.lean(), $proof)
            }
        }
    };
}

/// Define a leaf whose statement is **recorded** and whose truth is **cited**.
///
/// The same tree-built statement as [`leaf_recorded!`], rendered as an axiom rather than a
/// theorem: the kernel is told what is assumed and which source it comes from, and
/// `#print axioms` lists the assumption by name. A cited step cannot be mistaken for one this
/// crate proved.
///
/// ```
/// use maph::expr::{Formula, Term};
/// use maph::lean::{Lean, LeanVisitor};
///
/// maph::axiom_recorded!(
///     pub Diverges,
///     Formula::pred("ReciprocalSumDiverges", Term::lit(3)),
///     "Euler (1737)"
/// );
///
/// struct Text(String);
/// impl LeanVisitor for Text {
///     type Output = String;
///     fn leaf(&mut self, name: &str, statement: &str, proof: &str) -> String {
///         format!("theorem {name} : {statement} := {proof}")
///     }
///     fn axiom(&mut self, name: &str, statement: &str, _source: &str) -> String {
///         format!("axiom {name} : {statement}")
///     }
///     fn node(&mut self, _name: &str, children: Vec<String>) -> String {
///         children.join("\n")
///     }
/// }
///
/// let mut text = Text(String::new());
/// assert_eq!(
///     Diverges.render(&mut text),
///     "axiom Diverges : ReciprocalSumDiverges 3"
/// );
/// ```
#[macro_export]
macro_rules! axiom_recorded {
    ($(#[$meta:meta])* $vis:vis $name:ident, $formula:expr, $source:expr) => {
        $(#[$meta])*
        $vis struct $name;

        impl $crate::lean::Lean for $name {
            fn render<V: $crate::lean::LeanVisitor>(&self, visitor: &mut V) -> V::Output {
                let statement: $crate::expr::Formula = $formula;
                let full = ::core::any::type_name::<Self>();
                let bare = full.rsplit("::").next().unwrap_or(full);
                visitor.axiom(bare, &statement.lean(), $source)
            }
        }
    };
}

/// Text that Lean can read.
///
/// The counterpart of [`crate::typed::ProofView`], in the other direction: a view
/// walks a proof into a tree for a reader, and this writes it into the language it
/// came from.
pub trait ToLean {
    /// The Lean text, or a refusal with a name.
    fn to_lean(&self) -> Result<String, Unrenderable>;
}

impl ToLean for Nat {
    fn to_lean(&self) -> Result<String, Unrenderable> {
        Ok(match self {
            Nat::Lit(n) => n.to_string(),
            Nat::Var(name) => name.clone(),
            Nat::Succ(inner) => format!("(Nat.succ {})", inner.to_lean()?),
            Nat::Add(left, right) => format!("({} + {})", left.to_lean()?, right.to_lean()?),
        })
    }
}

/// The Lean writer: a shape walks itself, and this decides what it reads as.
pub struct LeanWriter;

impl ToLean for Shape {
    fn to_lean(&self) -> Result<String, Unrenderable> {
        self.render(&mut LeanWriter)
    }
}

impl ShapeRenderer for LeanWriter {
    type Output = String;
    type Error = Unrenderable;

    fn atom(&mut self, name: &str) -> Result<String, Unrenderable> {
        Ok(name.to_string())
    }

    fn number(&mut self, value: &Nat) -> Result<String, Unrenderable> {
        value.to_lean()
    }

    fn bare_number(&mut self, _value: &Nat) -> Result<String, Unrenderable> {
        // A number on its own is a value, and a value is not a proposition.
        Err(Unrenderable::new(
            "a bare number",
            "a bare number is a value, not a claim",
        ))
    }

    fn equal(&mut self, left: String, right: String) -> Result<String, Unrenderable> {
        Ok(format!("({left} = {right})"))
    }

    fn residues(
        &mut self,
        values: &[i64],
        modulus: i64,
        allowed: &[i64],
    ) -> Result<String, Unrenderable> {
        if values.is_empty() || allowed.is_empty() || modulus == 0 {
            return Err(Unrenderable::new(
                "a degenerate residue claim",
                "an empty list, an empty set of residues, or a zero modulus would be true for no reason",
            ));
        }
        let entries: Vec<String> = values.iter().map(i64::to_string).collect();
        let tests: Vec<String> = allowed
            .iter()
            .map(|residue| format!("d % {modulus} == {residue}"))
            .collect();
        Ok(format!(
            "([{}] : List Int).all (fun d => {}) = true",
            entries.join(", "),
            tests.join(" || ")
        ))
    }

    fn distinct(&mut self, values: &[i64]) -> Result<String, Unrenderable> {
        if values.is_empty() {
            return Err(Unrenderable::new(
                "an empty list",
                "the empty list is trivially distinct, so it would be a tautology wearing a proof",
            ));
        }
        let entries: Vec<String> = values.iter().map(i64::to_string).collect();
        Ok(format!("([{}] : List Int).Nodup", entries.join(", ")))
    }

    fn both(&mut self, left: String, right: String) -> Result<String, Unrenderable> {
        Ok(format!("({left} ∧ {right})"))
    }

    fn either(&mut self, left: String, right: String) -> Result<String, Unrenderable> {
        Ok(format!("({left} ∨ {right})"))
    }

    fn refutes(&mut self, inner: String) -> Result<String, Unrenderable> {
        Ok(format!("({inner} → False)"))
    }
}

impl ToLean for Param {
    fn to_lean(&self) -> Result<String, Unrenderable> {
        // A parameter *is* a value, so a bare number here means `Nat`.
        let ty = match &self.ty {
            Shape::Nat(_) => "Nat".to_string(),
            other => other.to_lean()?,
        };
        Ok(format!("({} : {})", self.name, ty))
    }
}

impl ToLean for Proof {
    fn to_lean(&self) -> Result<String, Unrenderable> {
        Ok(match self {
            Proof::Refl => "rfl".to_string(),
            // `by decide` runs the compiled decider; the kernel still checks the term it produces.
            Proof::Decide => "by decide".to_string(),
            Proof::Lemma(name) => name.clone(),
            Proof::Hole => {
                return Err(Unrenderable::new(
                    "an unfilled proof",
                    "a hole has no term, and `sorry` would compile without meaning it",
                ));
            }
            Proof::Var(name) => name.clone(),
            Proof::Maker { name, parts } => {
                let mut out = format!("({name}");
                for part in parts {
                    out.push(' ');
                    out.push_str(&part.to_lean()?);
                }
                out.push(')');
                out
            }
            Proof::Take { part, of } => {
                let field = match part.as_str() {
                    "left" => "1",
                    "right" => "2",
                    other => {
                        return Err(Unrenderable::new(
                            format!("the field `{other}`"),
                            "only `left` and `right` have a Lean projection",
                        ));
                    }
                };
                // A bare name needs no parentheses: `h.2`, not `(h).2`.
                let inner = of.to_lean()?;
                let atomic = inner.chars().all(|c| c.is_alphanumeric() || c == '_');
                if atomic {
                    format!("{inner}.{field}")
                } else {
                    format!("({inner}).{field}")
                }
            }
        })
    }
}

impl ToLean for Claim {
    fn to_lean(&self) -> Result<String, Unrenderable> {
        // Every refusal inside a claim is reported against the claim, so a caller
        // holding only the name can still say which one did not cross.
        self.render()
            .map_err(|e| Unrenderable::new(self.name.clone(), e.to_string()))
    }
}

impl Claim {
    fn render(&self) -> Result<String, Unrenderable> {
        let mut out = String::new();
        if !self.statement.is_empty() {
            out.push_str(&format!("/-- {} -/\n", self.statement));
        }
        out.push_str("theorem ");
        out.push_str(&self.name);

        if !self.type_params.is_empty() {
            out.push_str(&format!(" {{{} : Prop}}", self.type_params.join(" ")));
        }
        for param in &self.params {
            out.push(' ');
            out.push_str(&param.to_lean()?);
        }
        out.push_str(&format!(" : {} :=", self.goal.to_lean()?));

        // A lemma stated at the top level is applied to every parameter, in order:
        // `Nat.add_comm` becomes `Nat.add_comm x y`.
        let body = match &self.proof {
            Proof::Lemma(name) if !self.params.is_empty() => {
                let arguments: Vec<&str> = self.params.iter().map(|p| p.name.as_str()).collect();
                format!("({} {})", name, arguments.join(" "))
            }
            other => other.to_lean()?,
        };
        out.push_str(&format!(" {body}"));
        Ok(out)
    }
}

/// The whole sheet as one Lean module.
///
/// Claims that cannot be rendered are left out and reported, so a reader sees which
/// part of the tree crossed the boundary and which part did not.
pub fn sheet_to_lean(sheet: &Sheet) -> (String, Vec<Unrenderable>) {
    let mut out = String::new();
    out.push_str("-- Generated from the written form by the Rust side. Do not edit.\n");
    out.push_str(&format!("-- Source sheet: {}\n", sheet.source));
    out.push_str("--\n");
    out.push_str("-- Lean accepting this file is the round trip closing: the tree was read\n");
    out.push_str(
        "-- out of Lean, checked in Rust, and written back in a syntax the kernel takes.\n",
    );
    out.push_str("import Std\n\n");
    out.push_str("namespace ProofCarry.Generated\n\n");

    let mut refused = Vec::new();
    for claim in &sheet.claims {
        match claim.to_lean() {
            Ok(text) => {
                out.push_str(&text);
                out.push_str("\n\n");
            }
            Err(reason) => refused.push(reason),
        }
    }

    out.push_str("end ProofCarry.Generated\n");
    (out, refused)
}
