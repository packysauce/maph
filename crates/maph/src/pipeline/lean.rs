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

use crate::sheet::{Claim, Param, Proof, Shape, Sheet};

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

impl From<crate::formula::Refusal> for Unrenderable {
    fn from(refusal: crate::formula::Refusal) -> Self {
        Self {
            what: refusal.what,
            why: refusal.why,
        }
    }
}

// --- the tree, visited ----------------------------------------------------

/// The Lean tree uses the crate's shared tree protocol.
///
/// A proof tree is recursive; a dependency graph is flat. They share the same effect
/// protocol: `Output`, `Final`, `Error`, fallible node methods, and one `finish` per walk.
/// `Lean` is therefore the tree's name for [`crate::tree::Tree`], and `LeanVisitor` is its
/// name for [`crate::tree::TreeVisitor`].
pub use crate::tree::{Tree as Lean, TreeVisitor as LeanVisitor, TreeVisitorExt};

/// A visitor that counts leaves, so a caller can check a tree against a ledger without the
/// count being a constant somewhere.
#[derive(Default)]
pub struct LeafCount {
    /// How many leaves were visited.
    pub count: usize,
}

impl LeanVisitor for LeafCount {
    type Output = ();
    type Final = ();
    type Error = core::convert::Infallible;

    fn leaf(&mut self, _name: &str, _statement: &str, _proof: &str) -> Result<(), Self::Error> {
        self.count += 1;
        Ok(())
    }

    fn axiom(&mut self, _name: &str, _statement: &str, _source: &str) -> Result<(), Self::Error> {
        self.count += 1;
        Ok(())
    }

    fn node(
        &mut self,
        _name: &str,
        _fields: &'static [&'static str],
        _children: Vec<()>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn finish(&mut self, _root: ()) -> Result<(), Self::Error> {
        Ok(())
    }
}

/// The visitor that writes Lean source: a proved leaf becomes a theorem, a cited one becomes
/// an axiom, and a node becomes the **conjunction of its children**, each field named.
///
/// This is the only place in the crate that knows the words `theorem`, `axiom`, `∧` and `:=`.
/// Everything that decides *what* is proved lives in the leaves.
///
/// A node is not a new claim — it is the tree stating that its steps hold together, which is a
/// proposition the kernel can check and a reader can compare against the derive. Before this,
/// `node` pushed a blank line, so the one tree the crate has reached Lean as a flat list.
#[derive(Default)]
pub struct Emitter {
    /// Where the declarations accumulate.
    pub text: String,
    /// The leaves, in the order the tree lists them: name and statement.
    ///
    /// Collected during the same walk that writes the text, so a count built from these cannot
    /// name a declaration the file does not contain.
    pub leaves: Vec<(String, String)>,
}

impl LeanVisitor for Emitter {
    /// A declaration's name and its statement, so a parent node can conjoin the statements and
    /// apply the names.
    type Output = (String, String);
    type Final = (String, String);
    type Error = core::convert::Infallible;

    fn leaf(
        &mut self,
        name: &str,
        statement: &str,
        proof: &str,
    ) -> Result<Self::Output, Self::Error> {
        self.text
            .push_str(&format!("theorem {name} : {statement} := {proof}\n"));
        self.leaves.push((name.to_string(), statement.to_string()));
        Ok((name.to_string(), statement.to_string()))
    }

    fn axiom(
        &mut self,
        name: &str,
        statement: &str,
        source: &str,
    ) -> Result<Self::Output, Self::Error> {
        self.text
            .push_str(&format!("-- cited: {source}\naxiom {name} : {statement}\n"));
        self.leaves.push((name.to_string(), statement.to_string()));
        Ok((name.to_string(), statement.to_string()))
    }

    fn node(
        &mut self,
        name: &str,
        fields: &'static [&'static str],
        children: Vec<Self::Output>,
    ) -> Result<Self::Output, Self::Error> {
        let mut out = String::new();
        out.push_str(&format!(
            "/-- `{name}`: its {} step(s), in field order",
            children.len()
        ));
        if !fields.is_empty() {
            out.push_str(" — ");
            out.push_str(&fields.join(", "));
        }
        out.push_str(". -/\n");

        let statement = match children.as_slice() {
            [] => "True".to_string(),
            [(_, statement)] => format!("({statement})"),
            many => many
                .iter()
                .map(|(_, statement)| format!("({statement})"))
                .collect::<Vec<_>>()
                .join(" ∧\n    "),
        };
        let application = match children.as_slice() {
            [] => "trivial".to_string(),
            [(name, _)] => name.clone(),
            many => format!(
                "⟨{}⟩",
                many.iter()
                    .map(|(name, _)| name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        };
        out.push_str(&format!(
            "theorem {name} :\n    {statement} :=\n  {application}\n"
        ));
        self.text.push_str(&out);
        self.text.push('\n');
        Ok((name.to_string(), statement))
    }

    fn finish(&mut self, root: Self::Output) -> Result<Self::Final, Self::Error> {
        Ok(root)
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
///     type Final = String;
///     type Error = core::convert::Infallible;
///     fn leaf(&mut self, name: &str, statement: &str, proof: &str) -> Result<String, Self::Error> {
///         Ok(format!("theorem {name} : {statement} := {proof}"))
///     }
///     fn axiom(&mut self, name: &str, statement: &str, _source: &str) -> Result<String, Self::Error> {
///         Ok(format!("axiom {name} : {statement}"))
///     }
///     fn node(
///         &mut self,
///         _name: &str,
///         _fields: &'static [&'static str],
///         children: Vec<String>,
///     ) -> Result<String, Self::Error> {
///         Ok(children.join("\n"))
///     }
///     fn finish(&mut self, root: String) -> Result<String, Self::Error> {
///         Ok(root)
///     }
/// }
///
/// let mut text = Text(String::new());
/// assert_eq!(
///     Doubling.walk(&mut text).unwrap(),
///     "theorem Doubling : ∀ count : Nat, count ≤ (2 * count) := fun count => by omega"
/// );
/// ```
#[macro_export]
macro_rules! leaf_recorded {
    ($(#[$meta:meta])* $vis:vis $name:ident, $formula:expr, $proof:literal) => {
        $(#[$meta])*
        $vis struct $name;

        impl $crate::lean::Lean for $name {
            fn render<V: $crate::lean::LeanVisitor>(
                &self,
                visitor: &mut V,
            ) -> Result<V::Output, V::Error> {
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
/// use maph::expr::{Formula, RECIPROCAL_SUM_DIVERGES, Term};
/// use maph::lean::{Lean, LeanVisitor};
///
/// maph::axiom_recorded!(
///     pub Diverges,
///     Formula::pred(&RECIPROCAL_SUM_DIVERGES, Term::lit(3)),
///     "Euler (1737)"
/// );
///
/// struct Text(String);
/// impl LeanVisitor for Text {
///     type Output = String;
///     type Final = String;
///     type Error = core::convert::Infallible;
///     fn leaf(&mut self, name: &str, statement: &str, proof: &str) -> Result<String, Self::Error> {
///         Ok(format!("theorem {name} : {statement} := {proof}"))
///     }
///     fn axiom(&mut self, name: &str, statement: &str, _source: &str) -> Result<String, Self::Error> {
///         Ok(format!("axiom {name} : {statement}"))
///     }
///     fn node(
///         &mut self,
///         _name: &str,
///         _fields: &'static [&'static str],
///         children: Vec<String>,
///     ) -> Result<String, Self::Error> {
///         Ok(children.join("\n"))
///     }
///     fn finish(&mut self, root: String) -> Result<String, Self::Error> {
///         Ok(root)
///     }
/// }
///
/// let mut text = Text(String::new());
/// assert_eq!(
///     Diverges.walk(&mut text).unwrap(),
///     "axiom Diverges : ReciprocalSumDiverges 3"
/// );
/// ```
#[macro_export]
macro_rules! axiom_recorded {
    ($(#[$meta:meta])* $vis:vis $name:ident, $formula:expr, $source:expr) => {
        $(#[$meta])*
        $vis struct $name;

        impl $crate::lean::Lean for $name {
            fn render<V: $crate::lean::LeanVisitor>(
                &self,
                visitor: &mut V,
            ) -> Result<V::Output, V::Error> {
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

impl ToLean for Shape {
    fn to_lean(&self) -> Result<String, Unrenderable> {
        self.render(&mut crate::formula::Lean::claim())
            .map_err(Unrenderable::from)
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
        self.to_proof_graph()
            .render(&mut crate::proof_graph::Lean)
            .map_err(Unrenderable::from)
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
