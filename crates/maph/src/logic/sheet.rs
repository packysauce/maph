//! The written form of a proof.
//!
//! Lean fills in a proof and writes one of these. The transcriber reads it and
//! nothing else, so this file is the whole contract between the proposer and the
//! checker.
//!
//! The shapes here are deliberately small. Anything that does not fit is a
//! refusal with a name, never a guess.

use std::fmt;
use std::path::Path;

use crate::formula::{GraphBuf, GraphRenderer, Kind, Ty};
use serde::{Deserialize, Serialize};

/// Bumped whenever a reader would have to change.
pub const FORMAT: u32 = 1;

/// A number, as the proof sheet understands it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nat {
    /// A literal, exactly as written in the source.
    Lit(u64),
    /// A value parameter, as in "for every `a`".
    Var(String),
    /// One more than the inner number.
    Succ(Box<Nat>),
    /// The inner two numbers, added.
    Add(Box<Nat>, Box<Nat>),
}

/// The shape of a claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    /// A type parameter, as in "for every type `P`".
    Var(String),
    /// A claim about numbers.
    Nat(Nat),
    /// Both sides.
    And(Box<Shape>, Box<Shape>),
    /// Either side.
    Or(Box<Shape>, Box<Shape>),
    /// The first side is impossible.
    Refutes(Box<Shape>),
    /// The two numbers are one number.
    Same(Nat, Nat),
    /// A **finite list**, and the statement that its entries are pairwise distinct.
    ///
    /// This is what makes [`Proof::Decide`] honest. The list is carried as data, not as text, so the Lean statement
    /// is *generated from* the crate's own constant and the two sides cannot drift. And the statement is genuinely
    /// finite — the twelve are the subject, not a window over an infinite domain — so `decide` is proving the claim
    /// rather than a shadow of it.
    Nodup(Vec<i64>),
    /// The same list, and every entry is congruent to one of a few residues.
    ///
    /// A second shape for a second real property: every fundamental discriminant is `0` or `1 mod 4`, which is a
    /// statement about the twelve and not a window over anything. The values travel as data for the same reason.
    Residues {
        /// The integers the claim is about.
        values: Vec<i64>,
        /// What the residues are taken modulo.
        modulus: i64,
        /// The residues allowed.
        allowed: Vec<i64>,
    },
}

/// The proof, as far as the transcriber needs to know it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Proof {
    /// A reflexive proof: both sides already are one thing.
    Refl,
    /// The proof is an application of a named lemma, which is not read into.
    Lemma(String),
    /// The proof is a **decision procedure**: Lean runs the decider and the kernel checks the answer.
    ///
    /// This is the honest rendering of a claim whose statement genuinely *is* finite — a table of twelve
    /// discriminants, a list of primes below a bound. It is **not** a way to render a claim about every natural:
    /// proving a window is proving a shadow of the statement, which is a beautiful way to say nothing. So the
    /// variant is named for what it does rather than for the tactic, and the doc says when it is a lie.
    Decide,
    /// A place the proof has not been filled in.
    Hole,
    /// A hypothesis, by name.
    Var(String),
    /// A maker applied to its parts.
    Maker { name: String, parts: Vec<Proof> },
    /// One part of a value, by field name.
    Take { part: String, of: Box<Proof> },
}

/// One thing taken as given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    pub ty: Shape,
}

/// One claim, as read out of Lean.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub name: String,
    /// The statement as Lean prints it, for the receipt's doc comment.
    #[serde(default)]
    pub statement: String,
    /// Types the claim is generic over.
    #[serde(default)]
    pub type_params: Vec<String>,
    /// Things taken as given.
    #[serde(default)]
    pub params: Vec<Param>,
    pub goal: Shape,
    pub proof: Proof,
    /// Anything the proof stands on that Lean did not itself prove.
    #[serde(default)]
    pub assumptions: Vec<String>,
}

impl Claim {
    /// True when the claim says "for every number", which no receipt can carry.
    pub fn is_value_quantified(&self) -> bool {
        self.params.iter().any(|p| matches!(p.ty, Shape::Nat(_)))
    }

    /// True when the proof has a hole in it.
    pub fn has_hole(&self) -> bool {
        fn found(p: &Proof) -> bool {
            match p {
                Proof::Hole => true,
                Proof::Var(_) | Proof::Refl | Proof::Lemma(_) | Proof::Decide => false,
                Proof::Maker { parts, .. } => parts.iter().any(found),
                Proof::Take { of, .. } => found(of),
            }
        }
        found(&self.proof)
    }
}

impl Nat {
    fn lower<'a>(&'a self, builder: &mut GraphBuf<'a>) -> u32 {
        match self {
            Nat::Lit(value) => builder.push(Kind::Lit(*value as i128), Ty::Nat, &[]),
            Nat::Var(name) => builder.push(Kind::Free(name.as_str()), Ty::Nat, &[]),
            Nat::Succ(inner) => {
                let inner = inner.lower(builder);
                builder.push(Kind::Succ, Ty::Nat, &[inner])
            }
            Nat::Add(left, right) => {
                let left = left.lower(builder);
                let right = right.lower(builder);
                builder.push(Kind::Add, Ty::Nat, &[left, right])
            }
        }
    }

    /// The number as a syntax graph.
    pub fn to_graph(&self) -> GraphBuf<'_> {
        let mut builder = GraphBuf::new();
        let root = self.lower(&mut builder);
        builder.finish(root)
    }
}

impl Shape {
    fn lower<'a>(&'a self, builder: &mut GraphBuf<'a>) -> u32 {
        match self {
            Shape::Var(name) => builder.push(Kind::Free(name.as_str()), Ty::Prop, &[]),
            Shape::Nat(value) => value.lower(builder),
            Shape::And(left, right) => {
                let left = left.lower(builder);
                let right = right.lower(builder);
                builder.push(Kind::And, Ty::Prop, &[left, right])
            }
            Shape::Or(left, right) => {
                let left = left.lower(builder);
                let right = right.lower(builder);
                builder.push(Kind::Or, Ty::Prop, &[left, right])
            }
            Shape::Refutes(inner) => {
                let inner = inner.lower(builder);
                builder.push(Kind::Not, Ty::Prop, &[inner])
            }
            Shape::Same(left, right) => {
                let left = left.lower(builder);
                let right = right.lower(builder);
                builder.push(Kind::Eq, Ty::Prop, &[left, right])
            }
            Shape::Nodup(values) => builder.push(Kind::Nodup(values), Ty::Prop, &[]),
            Shape::Residues {
                values,
                modulus,
                allowed,
            } => builder.push(
                Kind::Residues {
                    values,
                    modulus: *modulus,
                    allowed,
                },
                Ty::Prop,
                &[],
            ),
        }
    }

    /// The shape as a syntax graph.
    pub fn to_graph(&self) -> GraphBuf<'_> {
        let mut builder = GraphBuf::new();
        let root = self.lower(&mut builder);
        builder.finish(root)
    }

    /// Render the shape with a graph dialect.
    pub fn render<R: GraphRenderer>(&self, writer: &mut R) -> Result<R::Output, R::Error> {
        self.to_graph().render(writer)
    }
}

/// A sheet of claims, as Lean wrote it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sheet {
    pub format: u32,
    pub source: String,
    pub claims: Vec<Claim>,
}

/// Why a claim was not carried. Always named, never silent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The proof has a hole in it.
    Hole,
    /// The claim is about every number, and no receipt can say that.
    ValueQuantified,
    /// The chosen route cannot express this claim.
    RouteUnsupported(String),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Hole => write!(f, "the proof has a hole"),
            Refusal::ValueQuantified => {
                write!(
                    f,
                    "the claim is about every number, which no receipt can carry"
                )
            }
            Refusal::RouteUnsupported(why) => write!(f, "{why}"),
        }
    }
}

/// Reading a sheet failed.
#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Json(serde_json::Error),
    Format(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "reading the sheet: {e}"),
            Error::Json(e) => write!(f, "the sheet is not valid json: {e}"),
            Error::Format(why) => write!(f, "the sheet is malformed: {why}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Json(e)
    }
}

impl Sheet {
    /// Read a sheet, and refuse it whole if the format is not one we know.
    pub fn load(path: impl AsRef<Path>) -> Result<Sheet, Error> {
        let text = std::fs::read_to_string(path)?;
        let sheet: Sheet = serde_json::from_str(&text)?;
        if sheet.format != FORMAT {
            return Err(Error::Format(format!(
                "sheet says format {}, this build reads format {FORMAT}",
                sheet.format
            )));
        }
        Ok(sheet)
    }
}
