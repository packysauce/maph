//! The graph renders itself; a writer is the dialect.
//!
//! This is the split `serde` uses and the split this crate needed. `Serialize` says
//! *what* a value is made of and leaves *how to write it* to a `Serializer`. The same
//! division works here:
//!
//! - [`Shape`] and [`Nat`] know their own structure, and
//!   [`Shape::render`] walks it;
//! - a [`ShapeRenderer`] decides what the walking *means* — a canonical string for a
//!   fingerprint, a Rust type, or Lean source.
//!
//! A dialect is therefore a struct implementing one trait, not a column in a table. And
//! a shape is added by handling it in [`Shape::render`] once, rather than in three
//! `match`es that have to agree with each other.
//!
//! # Why the earlier table was the wrong tool
//!
//! It centralised the spellings so they could be compared — which is real value — but it
//! meant a shape's meaning lived away from the shape, and the Rust column still had to
//! be coaxed into deriving its type names. With a writer, the shape owns the traversal
//! and the writer owns the spelling, so there is nothing left to keep in sync.
//!
//! # What a writer may refuse
//!
//! Not every shape has a reading in every dialect: a bare number is a value, not a
//! claim, so it has no Rust type and no Lean proposition. Writers say so through their
//! error type rather than inventing a spelling, which is why the trait has an `Error`.

use crate::sheet::{Nat, Shape};

/// A destination for a shape: the `Serializer` of this crate.
pub trait ShapeRenderer {
    /// What one rendered shape is.
    type Output;
    /// How this dialect refuses.
    type Error;

    /// A type parameter, by name.
    fn atom(&mut self, name: &str) -> Result<Self::Output, Self::Error>;

    /// A number in a position where a number belongs: beside an equals sign.
    fn number(&mut self, value: &Nat) -> Result<Self::Output, Self::Error>;

    /// A number standing where a *claim* should be.
    ///
    /// Not the same question, and the reason this trait has two number rules: `x = y`
    /// has numbers where they belong, while `Shape::Nat(4)` is a value pretending to be
    /// a proposition. A fingerprint can spell both; a type and a theorem cannot.
    fn bare_number(&mut self, value: &Nat) -> Result<Self::Output, Self::Error>;

    /// Two rendered sides, equal.
    fn equal(
        &mut self,
        left: Self::Output,
        right: Self::Output,
    ) -> Result<Self::Output, Self::Error>;

    /// Both sides at once.
    fn both(
        &mut self,
        left: Self::Output,
        right: Self::Output,
    ) -> Result<Self::Output, Self::Error>;

    /// Either side.
    fn either(
        &mut self,
        left: Self::Output,
        right: Self::Output,
    ) -> Result<Self::Output, Self::Error>;

    /// The first side is impossible.
    fn refutes(&mut self, inner: Self::Output) -> Result<Self::Output, Self::Error>;

    /// These integers are pairwise distinct.
    ///
    /// The list is **data**, so the statement is generated from the same constant the Rust side checks rather than
    /// retyped in a second place. A dialect that cannot say it refuses, and the refusal is the point of having this
    /// in the trait: a fingerprint can spell a list, and a theorem can only spell one whose entries it knows how to
    /// render.
    fn distinct(&mut self, values: &[i64]) -> Result<Self::Output, Self::Error>;

    /// Every one of these integers is congruent to one of the allowed residues.
    fn residues(
        &mut self,
        values: &[i64],
        modulus: i64,
        allowed: &[i64],
    ) -> Result<Self::Output, Self::Error>;
}

impl Shape {
    /// Walk this shape, letting the writer decide what it reads as.
    ///
    /// The traversal is in one place, so a shape cannot be known to one dialect and
    /// unknown to another by accident.
    pub fn render<R: ShapeRenderer>(&self, writer: &mut R) -> Result<R::Output, R::Error> {
        match self {
            Shape::Var(name) => writer.atom(name),
            Shape::Nat(value) => writer.bare_number(value),
            Shape::Same(left, right) => {
                // The two sides of an equality are numbers, not claims: they go to
                // the writer's number rule rather than back through the traversal.
                let left = writer.number(left)?;
                let right = writer.number(right)?;
                writer.equal(left, right)
            }
            Shape::And(left, right) => {
                let left = left.render(writer)?;
                let right = right.render(writer)?;
                writer.both(left, right)
            }
            Shape::Or(left, right) => {
                let left = left.render(writer)?;
                let right = right.render(writer)?;
                writer.either(left, right)
            }
            Shape::Refutes(inner) => {
                let inner = inner.render(writer)?;
                writer.refutes(inner)
            }
            Shape::Nodup(values) => writer.distinct(values),
            Shape::Residues {
                values,
                modulus,
                allowed,
            } => writer.residues(values, *modulus, allowed),
        }
    }
}

/// The fingerprint dialect: stable text, and nothing can go wrong.
///
/// This one never refuses, because every shape has a canonical spelling — that is the
/// point of a fingerprint. Deliberately *not* derived from anything else: a fingerprint
/// that drifts silently is worse than one written by hand, and changing it should be a
/// decision.
pub struct Canonical;

impl Canonical {
    /// The canonical text of a shape.
    pub fn write(shape: &Shape) -> String {
        let mut writer = Canonical;
        shape
            .render(&mut writer)
            .unwrap_or_else(|never| match never {})
    }
}

impl ShapeRenderer for Canonical {
    type Output = String;
    /// Unreachable: every shape has a canonical spelling.
    type Error = core::convert::Infallible;

    fn atom(&mut self, name: &str) -> Result<String, Self::Error> {
        Ok(format!("var({name})"))
    }

    fn number(&mut self, value: &Nat) -> Result<String, Self::Error> {
        Ok(canonical_nat(value))
    }

    fn bare_number(&mut self, value: &Nat) -> Result<String, Self::Error> {
        // A fingerprint can spell a value where a claim should be; it only has to
        // describe, not judge.
        Ok(canonical_nat(value))
    }

    fn equal(&mut self, left: String, right: String) -> Result<String, Self::Error> {
        Ok(format!("same({left}, {right})"))
    }

    fn both(&mut self, left: String, right: String) -> Result<String, Self::Error> {
        Ok(format!("and({left}, {right})"))
    }

    fn either(&mut self, left: String, right: String) -> Result<String, Self::Error> {
        Ok(format!("or({left}, {right})"))
    }

    fn refutes(&mut self, inner: String) -> Result<String, Self::Error> {
        Ok(format!("not({inner})"))
    }
    fn residues(
        &mut self,
        values: &[i64],
        modulus: i64,
        allowed: &[i64],
    ) -> Result<String, core::convert::Infallible> {
        let entries: Vec<String> = values.iter().map(i64::to_string).collect();
        let residues: Vec<String> = allowed.iter().map(i64::to_string).collect();
        Ok(format!(
            "residues({}; {}; {})",
            entries.join(","),
            modulus,
            residues.join("|")
        ))
    }

    fn distinct(&mut self, values: &[i64]) -> Result<String, core::convert::Infallible> {
        let entries: Vec<String> = values.iter().map(i64::to_string).collect();
        Ok(format!("nodup({})", entries.join(",")))
    }
}

/// A number, canonically.
pub fn canonical_nat(value: &Nat) -> String {
    match value {
        Nat::Lit(k) => format!("lit({k})"),
        Nat::Var(name) => format!("var({name})"),
        Nat::Succ(inner) => format!("succ({})", canonical_nat(inner)),
        Nat::Add(left, right) => {
            format!("add({}, {})", canonical_nat(left), canonical_nat(right))
        }
    }
}
