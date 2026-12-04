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
