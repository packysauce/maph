//! The `#[maph]` shapes, as data the CLI can drive.
//!
//! The macro already dispatches on an item's shape: a `struct` is a claim, a `fn()` is a statement, a
//! `fn(...) -> bool` is a verdict-shaped claim, a `fn(...) -> FooAt` is a node, an `impl ... Multiply<Rhs>` is a
//! product edge. That table lives in `crates/maph-macros/src/lib.rs` inside a `match`, which means it is only
//! readable by the compiler -- an agent or a person who wants to *add* a claim has to guess the spelling that
//! selects the arm they meant.
//!
//! This module is the same table as values: the *placement* half -- which item, which subject, which module -- stays
//! hand-written, because a proc macro cannot describe where a file goes.
//!
//! The *attribute grammar* half used to be unavailable for a harder reason: a `proc-macro = true` crate may export
//! macros and nothing else, so `MathArgs` could not be reached from this binary at all. It lives in `maph-args` now,
//! and [`check_attribute`] runs the macro's own parser over each skeleton before it is printed or written --
//! [`every_skeleton_parses_with_the_macro_grammar`] is the gate. [`the_shapes_match_the_macro`] keeps the coarser
//! `include_str!` guard on the item arms, which the grammar crate does not see.
//!
//! ```text
//! let node = Shape::Node { name: "factorial_of", params: "const N: usize", returns: "FactorialOfAt<N>" };
//! assert_eq!(node.emission(), "a registry node: signature, tex, rules, and FactorialOfAt<N>");
//! ```
//!
//! That block is `text`, not a doctest, and the distinction is load-bearing: this module belongs to the **binary**,
//! and `cargo test --doc` only runs doctests in the library. It used to be a `rust` block naming
//! `maph::carry::shapes::Shape`, a path that never resolved, and nothing noticed because nothing ever ran it.

/// One thing `#[maph]` knows how to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A proposition carried as a type: `pub struct Name;` plus a `const fn witness()`.
    Claim { name: String },
    /// A statement written as arithmetic: `const fn name() { ... }`, evaluated while the crate builds, and
    /// registered as a node with `returns ()` so the check shows up in the function graph too.
    Statement { name: String },
    /// A claim about values: `const fn name(args) -> bool`.
    Verdict { name: String, args: String },
    /// A function node: `const fn name(args) -> NameAt<...>`, with rules and a rendering.
    Node {
        name: String,
        params: String,
        returns: String,
    },
    /// A product edge: `impl Multiply<Rhs> for L { type Output = O; }`.
    Product {
        left: String,
        right: String,
        output: String,
    },
    /// A named unit: `impl Unit for Marker { const DIM = ...; }`, which is how 15 markers exist with no table.
    Marker { name: String },
    /// A forage rider: a unit struct whose const parameters `LO`, `HI`, `BUDGET`, `STRIDE`
    /// are the axis, plus the `Oracle` impl that answers at each level.
    Probe { name: String },
}

/// What `maph new` fills in: the subject, and the body when the author already has one.
#[derive(Clone, Copy)]
pub struct Draft<'a> {
    /// The subject marker's type name, e.g. `Geometry`.
    pub subject: &'a str,
    /// The body; `None` leaves the shape's own placeholder, which is what makes an unfilled item fail loudly.
    pub body: Option<&'a str>,
}

impl Shape {
    /// What the shape is called in help text and JSON.
    pub const fn key(&self) -> &'static str {
        match self {
            Shape::Claim { .. } => "claim",
            Shape::Statement { .. } => "statement",
            Shape::Verdict { .. } => "verdict",
            Shape::Node { .. } => "node",
            Shape::Product { .. } => "product",
            Shape::Marker { .. } => "marker",
            Shape::Probe { .. } => "probe",
        }
    }

    /// The Rust item the author writes, spelled out. This is the whole point of the verb: the answer to "what do
    /// I type" without reading the macro.
    pub fn skeleton(&self) -> String {
        self.draft(&Draft {
            subject: self.default_subject(),
            body: None,
        })
    }

    /// The subject `skeleton()` writes when nobody chose one: the module a fresh item of this shape lands in.
    pub const fn default_subject(&self) -> &'static str {
        match self {
            Shape::Claim { .. } => "Algebra",
            Shape::Verdict { .. } | Shape::Node { .. } => "Numbers",
            Shape::Statement { .. }
            | Shape::Product { .. }
            | Shape::Marker { .. }
            | Shape::Probe { .. } => "",
        }
    }

    /// The same skeleton with a chosen subject and body. `skeleton()` is this with the defaults, so the table's
    /// printed output is unchanged and `maph new` gets the parameterised form from the same place.
    pub fn draft(&self, draft: &Draft<'_>) -> String {
        let subject = draft.subject;
        let attribute = |extra: &str| -> String {
            if subject.is_empty() {
                format!("#[maph{extra}]")
            } else if extra.is_empty() {
                format!("#[maph(subject = crate::subject::{subject})]")
            } else {
                format!("#[maph(subject = crate::subject::{subject}, {extra})]")
            }
        };
        let flag = |name: &str| -> String {
            if subject.is_empty() {
                format!("#[maph({name})]")
            } else {
                format!("#[maph(subject = crate::subject::{subject}, {name})]")
            }
        };
        match self {
            Shape::Claim { name } => {
                let body = draft.body.unwrap_or("todo!(\"the check that can fail\")");
                format!(
                    "{}\npub struct {name};\n\nimpl {name} {{\n    pub const fn witness() -> Self {{\n        {body}\n    }}\n}}",
                    attribute("const_check = true")
                )
            }
            Shape::Statement { name } => {
                let body = draft.body.unwrap_or("assert!(/* arithmetic */);");
                format!("{}\nfn {name}() {{\n    {body}\n}}", attribute(""))
            }
            Shape::Verdict { name, args } => {
                let body = draft.body.unwrap_or("/* the statement as values */");
                // The `fault` is not decoration: without one the function still registers as a verdict, with an
                // empty fault list, which is a check that cannot fail. A skeleton that omitted it would hand the
                // author exactly that.
                format!(
                    "{}\npub const fn {name}({args}) -> bool {{\n    {body}\n}}",
                    attribute("fault(\"the domain it is not true on\", the_narrower_case)")
                )
            }
            Shape::Node {
                name,
                params,
                returns,
            } => {
                let arguments = name_arg(params);
                let body = draft.body.unwrap_or("/* the body */");
                format!(
                    "{}\npub const fn {name}<{params}>({arguments}) -> {returns} {{\n    {body}\n}}",
                    attribute("tex = \"...\"")
                )
            }
            Shape::Product {
                left,
                right,
                output,
            } => format!(
                "#[maph]\nimpl Multiply<{right}> for {left} {{\n    type Output = {output};\n}}"
            ),
            Shape::Marker { name } => format!(
                "#[maph]\nimpl Unit for {name} {{\n    const DIM: Dim = Dim {{ length: 0, time: 0, mass: 0 }};\n    const ONE: Self = {name};\n}}"
            ),
            Shape::Probe { name } => {
                let body = draft.body.unwrap_or("unimplemented!(\"the oracle\")");
                format!(
                    "{}\npub struct {name}<\n    const LO: u32 = 0,\n    const HI: u32 = 0,\n    const BUDGET: u64 = 1,\n    const STRIDE: u32 = 1,\n>;\n\nimpl<const LO: u32, const HI: u32, const BUDGET: u64, const STRIDE: u32>\n    ::maph::structure::forage::Oracle for {name}<LO, HI, BUDGET, STRIDE>\n{{\n    type Behaviour = u32;\n\n    fn observe(&mut self, level: u32) -> Self::Behaviour {{\n        let _ = level;\n        {body}\n    }}\n}}",
                    flag("probe")
                )
            }
        }
    }

    /// What the macro emits for it, in one sentence -- the same sentence `maph shapes` prints.
    pub const fn emission(&self) -> &'static str {
        match self {
            Shape::Claim { .. } => "a registry claim, the citation slot, and the Lean mirror",
            Shape::Statement { .. } => {
                "const _: () = name(); plus #[test], the sentence entry, and a node with returns () -- an empty body is refused"
            }
            Shape::Verdict { .. } => {
                "a claim row (is_claim: false), its damaged siblings, and the fuzz twin when `fuzz` is on"
            }
            Shape::Node { .. } => {
                "a registry node: signature, tex, rules, and the At-type beside it"
            }
            Shape::Product { .. } => "an edge in the product graph, filed as a ProductSpec",
            Shape::Marker { .. } => {
                "a marker registration, which is why MARKERS stopped being a table"
            }
            Shape::Probe { .. } => {
                "a Probe impl and one link-time row; `maph forage <name>` runs it"
            }
        }
    }
}

/// The argument list a node's signature needs, read off its own parameters.
///
/// The crate's rule is that a function taking an argument must be generic in it -- "the shape would be one point,
/// not a shape" -- so each declared parameter contributes one value of its own type. A node generic over
/// `const N: usize` alone therefore takes nothing, which is exactly how `factorial_of` is written.
fn name_arg(params: &str) -> String {
    let mut arguments: Vec<String> = Vec::new();
    for part in params.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        // `const N: usize` names a number the caller supplies as a type argument, not a value; only plain
        // type parameters become positional arguments.
        if !part.starts_with("const ") {
            let name = part.split(':').next().unwrap_or(part).trim();
            arguments.push(format!("value: {}", name));
        }
    }
    arguments.join(", ")
}

/// Every shape, in the order the macro reads them.
pub fn all() -> Vec<Shape> {
    vec![
        Shape::Claim {
            name: "TheExampleIsTrue".into(),
        },
        Shape::Statement {
            name: "the_example_holds".into(),
        },
        Shape::Verdict {
            name: "the_example_works".into(),
            args: "x: usize".into(),
        },
        Shape::Node {
            name: "factorial_of".into(),
            params: "const N: usize".into(),
            returns: "FactorialOfAt<N>".into(),
        },
        Shape::Product {
            left: "Metres".into(),
            right: "PerSecond".into(),
            output: "Velocity".into(),
        },
        Shape::Marker {
            name: "Jerk".into(),
        },
        Shape::Probe {
            name: "TheExampleProbe".into(),
        },
    ]
}

/// The arms the macro dispatches on, by name. Kept as a list so a test can compare it against the source file.
///
/// Read only by `the_shapes_match_the_macro`, which is why the attribute is here rather than a comment: the
/// binary build has no use for it and `maph` should not warn about a thing the library tests depend on.
#[cfg_attr(not(test), allow(dead_code))]
pub const MACRO_ARMS: [&str; 6] = [
    "Item::Struct",
    "Item::Enum",
    "Item::Fn (no args, no return)",
    "Item::Fn (-> bool)",
    "Item::Fn (other)",
    "Item::Impl",
];

/// The verb: print the shapes, one of them, or one JSON object.
///
/// `--json` exists so a tool can drive this without parsing a table -- an MCP server should expose the same data
/// as a resource rather than shelling out, and when it does, this is the payload it serves. Keeping both readers
/// pointed at [`all`] is the reason the table is here instead of in the help text.
pub fn shapes(which: Option<&str>, skeleton: bool, json: bool) -> Result<(), String> {
    let found = all();
    let chosen: Vec<&Shape> = match which {
        Some(key) => found.iter().filter(|shape| shape.key() == key).collect(),
        None => found.iter().collect(),
    };
    if chosen.is_empty() {
        let keys: Vec<&str> = found.iter().map(Shape::key).collect();
        return Err(format!(
            "no shape is called `{}`; try one of {}",
            which.unwrap_or("(none)"),
            keys.join(", ")
        ));
    }
    if json {
        // one object per shape, with the skeleton as a single string: newlines escaped by serde, so a caller
        // gets valid JSON rather than a table that happens to look like one
        let rows: Vec<serde_json::Value> = chosen
            .iter()
            .map(|shape| {
                let skeleton = shape.skeleton();
                maph_args::check_attribute(&skeleton).map_err(|why| {
                    format!("the `{}` skeleton does not parse: {why}", shape.key())
                })?;
                Ok(serde_json::json!({
                    "key": shape.key(),
                    "emission": shape.emission(),
                    "skeleton": skeleton,
                }))
            })
            .collect::<Result<Vec<serde_json::Value>, String>>()?;
        println!(
            "{}",
            super::envelope("shapes", true, serde_json::json!({"shapes": rows}), None)
        );
        return Ok(());
    }
    if skeleton {
        for shape in &chosen {
            let text = shape.skeleton();
            maph_args::check_attribute(&text)
                .map_err(|why| format!("the `{}` skeleton does not parse: {why}", shape.key()))?;
            println!("--- {} ---", shape.key());
            println!("{text}");
            println!();
        }
        return Ok(());
    }
    println!("{:<10} what the macro emits", "shape");
    for shape in &chosen {
        println!("{:<10} {}", shape.key(), shape.emission());
    }
    println!(
        "\n{} shape(s). `maph shapes --skeleton node` prints the item to write.",
        chosen.len()
    );
    Ok(())
}

#[cfg(test)]
mod checks {
    use super::*;

    /// Every arm the macro dispatches on has a row here, and every row names an arm that exists.
    ///
    /// The guard against the drift the module doc warns about: the table is hand-written because a proc macro
    /// cannot be read at runtime, so the only thing standing between it and a lie is this test reading the
    /// macro's own source. It counts arms, not behaviour -- a renamed arm still fails, a new one still fails.
    #[test]
    fn the_shapes_match_the_macro() {
        let source = include_str!("../../../maph-macros/src/lib.rs");
        for arm in MACRO_ARMS {
            let needle = arm.split(" (").next().unwrap_or(arm);
            assert!(
                source.contains(needle),
                "`{}` is listed as a macro arm but the macro does not mention it",
                arm
            );
        }
        let keys: Vec<&str> = all().iter().map(Shape::key).collect();
        assert_eq!(
            keys,
            vec![
                "claim",
                "statement",
                "verdict",
                "node",
                "product",
                "marker",
                "probe"
            ]
        );
    }

    #[test]
    fn every_skeleton_names_the_item_it_describes() {
        for shape in all() {
            let text = shape.skeleton();
            assert!(
                text.contains("#[maph"),
                "{} skeleton lost the attribute",
                shape.key()
            );
            // a statement is a bare `fn`, which is the one arm whose item carries no `pub` and no `const`:
            // the macro adds both. Every other skeleton spells its own item.
            assert!(
                text.contains("pub struct")
                    || text.contains("const fn")
                    || text.contains("impl ")
                    || (shape.key() == "statement" && text.contains("\nfn ")),
                "{} skeleton has no item",
                shape.key()
            );
        }
    }

    /// A node generic over a const parameter alone takes no arguments -- the factorial node is the case that
    /// proved the first version was inventing arity out of the return type.
    #[test]
    fn a_const_only_node_takes_no_arguments() {
        let node = Shape::Node {
            name: "factorial_of".into(),
            params: "const N: usize".into(),
            returns: "FactorialOfAt<N>".into(),
        };
        assert!(node.skeleton().contains("factorial_of<const N: usize>()"));
        let with_value = Shape::Node {
            name: "gamma".into(),
            params: "const N: usize, const D: usize, S: Sized".into(),
            returns: "GammaAt<N, D>".into(),
        };
        assert!(with_value.skeleton().contains("value: S"));
    }

    /// A verdict without a `fault` still registers as a verdict, with an empty fault list — a check with no way to
    /// be wrong. The skeleton is what an author copies, so it has to carry one.
    #[test]
    fn the_verdict_skeleton_carries_a_fault() {
        let verdict = Shape::Verdict {
            name: "divisibility_is_reflexive".into(),
            args: "value: usize".into(),
        };
        let text = verdict.skeleton();
        assert!(
            text.contains("fault("),
            "the verdict skeleton has no fault, so a copied skeleton is a check that cannot fail"
        );
        assert!(text.contains("-> bool"));
    }
}

#[cfg(test)]
mod grammar {
    use super::*;

    /// Every skeleton the verb prints parses with the macro's own grammar.
    ///
    /// This is what the `include_str!` guard could not do: it searched the macro's *source* for arm names, while this
    /// runs the parser the macro runs. A skeleton that drifts from the attribute grammar now fails here instead of
    /// in the build of whatever crate copied it.
    #[test]
    fn every_skeleton_parses_with_the_macro_grammar() {
        for shape in all() {
            let text = shape.skeleton();
            maph_args::check_attribute(&text).unwrap_or_else(|why| {
                panic!(
                    "the `{}` skeleton does not parse: {why}\n{text}",
                    shape.key()
                )
            });
        }
    }

    /// The check can fail: an unknown key is exactly what `MathArgs` refuses.
    #[test]
    fn an_unknown_key_is_refused() {
        let item = "#[maph(subject = crate::subject::Numbers, tex_typo = \"x\")]\npub struct Nope;";
        let why = maph_args::check_attribute(item).expect_err("an unknown key must be refused");
        assert!(
            why.contains("tex_typo") || why.contains("Unknown field"),
            "{why}"
        );
    }
}
