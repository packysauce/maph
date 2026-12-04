//! One table, three dialects.
//!
//! The written form is rendered in three places: as Rust types for the example crates,
//! as Lean source on the way back out, and as a canonical string for the fingerprint
//! that decides whether a claim changed. Each of those used to be its own `match` over
//! the six shapes, so adding a shape meant finding three places and keeping them in
//! agreement by hand.
//!
//! This is the single table. A dialect is a column; a shape is a row; adding a shape is
//! one row plus whatever the shape means.
//!
//! # Why a table and not a trait
//!
//! A trait would put each spelling next to its consumer, which is the right default and
//! was the wrong one here: the whole difficulty is that the three spellings must be
//! *consistent*, and a table makes that a thing you can read at once and test directly.
//! The trait still earns its keep for anything that owns behaviour — [`crate::lean`]
//! carries `ToLean` for that reason — but the shape names are data.

/// How a shape is written as a Rust type.
///
/// The name of a type is read from the type itself through
/// [`crate::claims::Written`], so a rename cannot leave this table lying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RustForm {
    /// The shape *is* a type parameter: written as the parameter's own name.
    Parameter,
    /// A type from the core, applied to its children. The name comes from
    /// `Written::NAME`, never from this table.
    Applied { name: &'static str, arity: usize },
}

/// Which language a shape is being rendered into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    /// The canonical string, used for fingerprints. Stable across refactors.
    Canonical,
    /// A Rust type, for the generated example crates.
    Rust,
    /// Lean source.
    Lean,
}

/// One row: a shape, and how it reads in each dialect.
///
/// Templates use `{0}`, `{1}` for their children. A `None` column means the shape has
/// no reading in that dialect, which is a refusal rather than an empty string: a
/// negation is not writable as a Rust receipt *yet*, and saying so is better than
/// inventing a type.
pub struct Spelling {
    /// The name in the written form.
    pub name: &'static str,
    /// How many children the shape takes.
    pub arity: usize,
    /// The canonical text, for fingerprints.
    pub canonical: &'static str,
    /// How the shape is written as a Rust type, when it can be.
    pub rust: Option<RustForm>,
    /// The Lean spelling, when there is one.
    pub lean: Option<&'static str>,
    /// Why a dialect has no spelling, when it has none. Empty when every column is
    /// filled, so a reader can see the gap and its reason in the same row.
    pub gap: &'static str,
}

impl Spelling {
    /// The template for one dialect. Rust has no template: it is built from
    /// [`RustForm`] instead, because its type name is not a string in this table.
    pub const fn template(&self, dialect: Dialect) -> Option<&'static str> {
        match dialect {
            Dialect::Canonical => Some(self.canonical),
            Dialect::Rust => None,
            Dialect::Lean => self.lean,
        }
    }
}

/// Every shape the written form knows, in one place.
///
/// A shape that is not here cannot be rendered, and the readers are written so that
/// they refuse rather than guess — see `lean/ProofCarry/Emit.lean` and the table in
/// `docs/running.md` for what that costs in coverage.
pub const SPELLINGS: [Spelling; 6] = [
    Spelling {
        name: "var",
        arity: 1,
        canonical: "var({0})",
        rust: Some(RustForm::Parameter),
        lean: Some("{0}"),
        gap: "",
    },
    Spelling {
        name: "nat",
        arity: 1,
        canonical: "{0}",
        // A bare number is a value, not a claim: no Rust type, and no Lean proposition.
        rust: None,
        lean: None,
        gap: "a bare number is a value, not a claim",
    },
    Spelling {
        name: "same",
        arity: 2,
        canonical: "same({0}, {1})",
        rust: Some(RustForm::Applied {
            name: <crate::claims::SameNumber<0, 0> as crate::claims::Written>::NAME,
            arity: 2,
        }),
        lean: Some("({0} = {1})"),
        gap: "",
    },
    Spelling {
        name: "and",
        arity: 2,
        canonical: "and({0}, {1})",
        rust: Some(RustForm::Applied {
            name: <crate::claims::And<crate::claims::True, crate::claims::True> as crate::claims::Written>::NAME,
            arity: 2,
        }),
        lean: Some("({0} ∧ {1})"),
        gap: "",
    },
    Spelling {
        name: "or",
        arity: 2,
        canonical: "or({0}, {1})",
        rust: Some(RustForm::Applied {
            name: <crate::claims::Or<crate::claims::True, crate::claims::True> as crate::claims::Written>::NAME,
            arity: 2,
        }),
        lean: Some("({0} ∨ {1})"),
        gap: "",
    },
    Spelling {
        name: "refutes",
        arity: 1,
        canonical: "not({0})",
        // No receipt shape for a negation yet, though Lean can write one.
        rust: None,
        lean: Some("({0} → False)"),
        gap: "negation has no receipt shape yet; a proof of not-P needs a type, not a trait",
    },
];

/// The row for a shape, by name.
pub fn spelling(name: &str) -> Option<&'static Spelling> {
    SPELLINGS.iter().find(|s| s.name == name)
}

/// Fill a template's `{0}`, `{1}` slots.
pub fn fill(template: &str, children: &[String]) -> Option<String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let close = rest[open..].find('}')? + open;
        let index: usize = rest[open + 1..close].parse().ok()?;
        out.push_str(children.get(index)?);
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    Some(out)
}

/// Render a shape in a dialect, given its children already rendered.
pub fn render(dialect: Dialect, name: &str, children: &[String]) -> Option<String> {
    let row = spelling(name)?;
    if children.len() != row.arity {
        return None;
    }
    if dialect == Dialect::Rust {
        return render_rust(row, children);
    }
    fill(row.template(dialect)?, children)
}

/// The Rust spelling alone, for callers that want to check it.
pub fn render_rust_source(name: &str, children: &[String]) -> Option<String> {
    let row = spelling(name)?;
    if children.len() != row.arity {
        return None;
    }
    render_rust(row, children)
}

/// The Rust spelling: `And<P, Q>`, with `And` read from the type itself.
fn render_rust(row: &Spelling, children: &[String]) -> Option<String> {
    match row.rust? {
        RustForm::Parameter => children.first().cloned(),
        RustForm::Applied { name, arity } => {
            if children.len() != arity {
                return None;
            }
            Some(format!("{name}<{}>", children.join(", ")))
        }
    }
}
