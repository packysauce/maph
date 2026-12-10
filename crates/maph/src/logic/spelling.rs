//! The canonical dialect for the syntax graph.
//!
//! This used to be a `ShapeRenderer` with a method per shape constructor, and `Shape::render` walked a second time.
//! The graph owns the traversal now; a dialect is one `GraphRenderer`, and `Canonical` is the stable fingerprint
//! spelling. The split is the `serde` split the module always argued for: the data says what it is made of, and the
//! writer says how to spell it.
//!
//! The canonical spelling is deliberately written by hand rather than derived. A fingerprint that drifts silently is
//! worse than one that is written once, and changing it should be a decision.

use core::convert::Infallible;

use crate::formula::{GraphRenderer, Kind, Position, Ty};
use crate::sheet::Shape;

/// The fingerprint dialect: stable text, and nothing can go wrong.
///
/// Every graph node has a canonical spelling, so the error type is [`Infallible`].
pub struct Canonical;

impl Canonical {
    /// The canonical text of a shape.
    pub fn write(shape: &Shape) -> String {
        shape
            .render(&mut Canonical)
            .unwrap_or_else(|never| match never {})
    }
}

fn canonical_ty(ty: Ty) -> String {
    match ty {
        Ty::Nat => "nat".to_string(),
        Ty::Int => "int".to_string(),
        Ty::Bool => "bool".to_string(),
        Ty::Prop => "prop".to_string(),
        Ty::Rat => "rat".to_string(),
        Ty::Real => "real".to_string(),
        Ty::Complex => "complex".to_string(),
        Ty::Type => "type".to_string(),
        Ty::Named(data) => format!("named({})", data.name),
        Ty::Fun(_) => "fun".to_string(),
    }
}

impl GraphRenderer for Canonical {
    type Output = String;
    type Error = Infallible;

    fn node(
        &mut self,
        kind: &Kind<'_>,
        _ty: Ty,
        _position: Position,
        _scope: &[&str],
        children: &[String],
    ) -> Result<String, Self::Error> {
        Ok(match kind {
            Kind::Lit(value) => format!("lit({value})"),
            Kind::Free(name) => format!("var({name})"),
            Kind::Bound(index) => format!("bound({index})"),
            Kind::Succ => format!("succ({})", children[0]),
            Kind::Add => format!("add({}, {})", children[0], children[1]),
            Kind::Mul => format!("mul({}, {})", children[0], children[1]),
            Kind::Sub => format!("sub({}, {})", children[0], children[1]),
            Kind::Div => format!("div({}, {})", children[0], children[1]),
            Kind::Mod => format!("mod({}, {})", children[0], children[1]),
            Kind::Pow => format!("pow({}, {})", children[0], children[1]),
            Kind::Named(name) => {
                if children.is_empty() {
                    format!("named({name})")
                } else {
                    format!("named({}, {})", name, children.join(","))
                }
            }
            Kind::Call(data) => format!("call({}, {})", data.name, children.join(",")),
            Kind::Eq => format!("same({}, {})", children[0], children[1]),
            Kind::Lt => format!("lt({}, {})", children[0], children[1]),
            Kind::Le => format!("le({}, {})", children[0], children[1]),
            Kind::Gt => format!("gt({}, {})", children[0], children[1]),
            Kind::And => format!("and({}, {})", children[0], children[1]),
            Kind::Or => format!("or({}, {})", children[0], children[1]),
            Kind::Not => format!("not({})", children[0]),
            Kind::Implies => format!("implies({}, {})", children[0], children[1]),
            Kind::Forall { name, domain } => {
                let body = match domain.guard(name) {
                    Some(guard) => format!("implies({}, {})", guard, children[0]),
                    None => children[0].clone(),
                };
                format!(
                    "forall({name}, {}, {body})",
                    domain.type_name_with(canonical_ty)
                )
            }
            Kind::True => "true".to_string(),
            Kind::Nodup(values) => {
                let entries: Vec<String> = values.iter().map(i64::to_string).collect();
                format!("nodup({})", entries.join(","))
            }
            Kind::Residues {
                values,
                modulus,
                allowed,
            } => {
                let entries: Vec<String> = values.iter().map(i64::to_string).collect();
                let residues: Vec<String> = allowed.iter().map(i64::to_string).collect();
                format!(
                    "residues({}; {}; {})",
                    entries.join(","),
                    modulus,
                    residues.join("|")
                )
            }
        })
    }
}
