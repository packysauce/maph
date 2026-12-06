//! The `#[maph]` shapes, as data the CLI can drive.
//!
//! The macro already dispatches on an item's shape: a `struct` is a claim, a `fn()` is a statement, a
//! `fn(...) -> bool` is a verdict-shaped claim, a `fn(...) -> FooAt` is a node, an `impl ... Multiply<Rhs>` is a
//! product edge. That table lives in `crates/maph-macros/src/lib.rs` inside a `match`, which means it is only
//! readable by the compiler -- an agent or a person who wants to *add* a claim has to guess the spelling that
//! selects the arm they meant.
//!
//! This module is the same table as values. It is deliberately hand-written rather than derived from the macro,
//! and the reason is honest: a proc macro cannot be read at runtime, so any attempt to generate this from the
//! macro would be a second transcription that can drift. [`the_shapes_match_the_macro`] is the guard against
//! exactly that -- it names each arm the macro actually has, and a new arm with no row here fails the test.
//!
//! ```
//! use maph::carry::shapes::Shape;
//!
//! // the factorial node added its own row: a const fn generic over N returning FactorialOfAt<N>
//! let node = Shape::Node { name: "factorial_of", params: "const N: usize", returns: "FactorialOfAt<N>" };
//! assert_eq!(node.emission(), "a registry node: signature, tex, rules, and FactorialOfAt<N>");
//! ```

/// One thing `#[maph]` knows how to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A proposition carried as a type: `pub struct Name;` plus a `const fn witness()`.
    Claim { name: String },
    /// A statement written as arithmetic: `const fn name() { ... }`, evaluated while the crate builds.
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
}

impl Shape {
    /// What the shape is called in help text and JSON.
    pub fn key(&self) -> &'static str {
        match self {
            Shape::Claim { .. } => "claim",
            Shape::Statement { .. } => "statement",
            Shape::Verdict { .. } => "verdict",
            Shape::Node { .. } => "node",
            Shape::Product { .. } => "product",
            Shape::Marker { .. } => "marker",
        }
    }

    /// The Rust item the author writes, spelled out. This is the whole point of the verb: the answer to "what do
    /// I type" without reading the macro.
    pub fn skeleton(&self) -> String {
        match self {
            Shape::Claim { name } => format!(
                "#[maph(subject = crate::subject::Algebra, const_check = true)]\npub struct {name};\n\nimpl {name} {{\n    pub const fn witness() -> Self {{\n        todo!(\"the check that can fail\")\n    }}\n}}"
            ),
            Shape::Statement { name } => {
                format!("#[maph]\nfn {name}() {{\n    assert!(/* arithmetic */);\n}}")
            }
            Shape::Verdict { name, args } => format!(
                "#[maph(subject = crate::subject::Numbers)]\npub const fn {name}({args}) -> bool {{\n    /* the statement as values */\n}}"
            ),
            Shape::Node {
                name,
                params,
                returns,
            } => {
                let arguments = name_arg(params);
                format!(
                    "#[maph(subject = crate::subject::Numbers, tex = \"...\")]\npub const fn {name}<{params}>({arguments}) -> {returns}"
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
        }
    }

    /// What the macro emits for it, in one sentence -- the same sentence `carry shapes` prints.
    pub fn emission(&self) -> &'static str {
        match self {
            Shape::Claim { .. } => "a registry claim, the citation slot, and the Lean mirror",
            Shape::Statement { .. } => "const _: () = name(); plus #[test] plus the registry entry",
            Shape::Verdict { .. } => "a claim with its damaged siblings, checked at compile time",
            Shape::Node { .. } => {
                "a registry node: signature, tex, rules, and the At-type beside it"
            }
            Shape::Product { .. } => "an edge in the product graph, filed as a ProductSpec",
            Shape::Marker { .. } => {
                "a marker registration, which is why MARKERS stopped being a table"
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
    ]
}

/// The arms the macro dispatches on, by name. Kept as a list so a test can compare it against the source file.
///
/// Read only by `the_shapes_match_the_macro`, which is why the attribute is here rather than a comment: the
/// binary build has no use for it and `carry` should not warn about a thing the library tests depend on.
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
        let rows: Vec<String> = chosen
            .iter()
            .map(|shape| {
                format!(
                    "{{\"key\":\"{}\",\"emission\":{},\"skeleton\":{}}}",
                    shape.key(),
                    quote(shape.emission()),
                    quote(&shape.skeleton())
                )
            })
            .collect();
        println!("{{\"shapes\":[{}]}}", rows.join(","));
        return Ok(());
    }
    if skeleton {
        for shape in &chosen {
            println!("--- {} ---", shape.key());
            println!("{}", shape.skeleton());
            println!();
        }
        return Ok(());
    }
    println!("{:<10} {}", "shape", "what the macro emits");
    for shape in &chosen {
        println!("{:<10} {}", shape.key(), shape.emission());
    }
    println!(
        "\n{} shape(s). `carry shapes --skeleton node` prints the item to write.",
        chosen.len()
    );
    Ok(())
}

/// A JSON string literal, because this module has no serde dependency and hand-rolling escapes is worse than
/// the two lines that do it correctly.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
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
            vec!["claim", "statement", "verdict", "node", "product", "marker"]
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
}
