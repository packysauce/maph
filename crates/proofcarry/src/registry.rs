//! Every node in the suite registers itself at link time, so there is no list to keep.
//!
//! # Why a link-time registry
//!
//! [`crate::nodegraph`] describes one picture. A *suite* of them needs a list, and a hand-maintained
//! list is the one thing this crate keeps deleting: it drifts the moment a type is added and nobody
//! remembers the file. [`inventory`] solves that properly -- each `#[derive(Node)]` contributes a
//! static, the linker collects them, and nothing has to be edited when a node appears.
//!
//! ```text
//!   #[derive(Node)]            the derive emits an inventory::submit!
//!   #[node(refs(Input, Node))] and names what it refers to
//!   inventory::iter::<NodeSpec> the CLI walks everything that was linked
//! ```
//!
//! # What that does *not* buy, said plainly
//!
//! The registry is complete **for the program that was linked**. A node behind a switched-off feature
//! is absent, and nothing reports the absence -- the same asymmetry as
//! [`crate::toolbox::PresenceIsFreeAndAbsenceCostsATest`], one level up: presence is a `submit!` and
//! absence is silence.
//!
//! # So the refs are checked, not trusted
//!
//! `#[node(refs(...))]` is the one *declared* thing here, and it could lie. It does not get the chance:
//! every spec carries a function that produces the **derived** schema, and the CLI compares the
//! declared refs against the `$ref`s actually in it. A ref that is declared and absent, or present and
//! undeclared, is reported. So the table is typed once and machine-checked afterwards, which is the only
//! arrangement this crate accepts.
//!
//! The check has to strip the `$defs` table to do it, and that turned out to be the whole trick: the
//! derive puts the **transitive closure** into `$defs`, so the first run of this verb reported `Graph`
//! as referring to `Source` three steps down. The direct edges are the `$ref`s outside the definitions
//! table -- [`direct_references`] reads those, and [`definition_names`] reads the closure, which is
//! worth reporting separately because it is the closure a picture would have to unroll.
//!
//! ```
//! use proofcarry::registry::SchemaJson;
//! use proofcarry::nodegraph::Source;
//! use schemars::JsonSchema;
//!
//! // the trait is the bridge: any type with a schema can publish one as plain JSON
//! let document = <Source as SchemaJson>::schema_json();
//! assert!(document.to_string().contains("back"));
//! ```

pub use inventory;

use schemars::JsonSchema;

/// One node, as the linker holds it.
pub struct NodeSpec {
    /// The Rust type's own name.
    pub name: &'static str,
    /// What the derive was *told* this node refers to. Checked against the schema, not trusted.
    pub refs: &'static [&'static str],
    /// The derived schema, as plain JSON.
    pub schema: fn() -> serde_json::Value,
}

inventory::collect!(NodeSpec);

/// One claim, as the linker holds it.
///
/// The same idea as [`NodeSpec`], one layer down. A claim used to be found by grepping the source for its
/// `impl Claim` line, which works only on code a human wrote -- and `#[math]` expands that impl, so the scan sees
/// the attribute and never the impl. So the claim **says so** instead, and the CLI walks whatever was linked.
///
/// What that costs, plainly: presence is a `submit!` and **absence is silence**. A claim with no attribute is
/// simply not counted, where the scan would have named it -- which is why the verb prints the count rather than
/// asserting a total.
pub struct ClaimSpec {
    /// The claim's name, as `#[math]` was told it.
    pub name: &'static str,
    /// The sentence the claim says, when one was written.
    pub says: Option<&'static str>,
    /// Which module declares it, from `module_path!`.
    pub module: &'static str,
}

inventory::collect!(ClaimSpec);

/// One tool of the analytic toolbox, as the marker type that declares it.
///
/// The toolbox used to be a hand-written `const` array with a text file as its source, which meant *parsing text* to
/// find out what the crate contained -- the exact thing `#[math]` exists to remove. Now a tool is a type, the registry
/// is the table, and the `const` the claims read is generated from it.
///
/// The number is **derived from the sorted name**, so nothing hands out counters and adding a tool cannot renumber
/// another one by accident. What it costs is that a rename moves a number, which is honest: the number was never a
/// fact about the tool.
#[cfg(feature = "registry")]
pub struct ToolSpec {
    /// The tool's name, which is how prerequisites refer to it.
    pub name: &'static str,
    /// How much of it is built: `whole`, `part`, `refused` or `none`.
    pub have: &'static str,
    /// What it needs, by name.
    pub needs: &'static [&'static str],
    /// This tool's name is a **placeholder**: the result it stands for has no name yet.
    pub unnamed: bool,
}

#[cfg(feature = "registry")]
inventory::collect!(ToolSpec);

/// Every declared tool, in the order the table numbers them: by name.
#[cfg(feature = "registry")]
pub fn tools() -> Vec<&'static ToolSpec> {
    let mut found: Vec<&'static ToolSpec> = inventory::iter::<ToolSpec>().collect();
    found.sort_by_key(|spec| spec.name);
    found
}

/// One **data type**, as the type graph holds it: what it is made of, read off its own fields.
///
/// This is the registry that answers *"what is a real number made of"* rather than *"what can I do"*. A type whose
/// refs are all primitives is an **atom**, and the atoms are the honest answer to where `Real`, `Frac` and `Period`
/// actually live in this crate.
///
/// The refs are **derived**, not declared: `#[derive(Refs)]` reads the field types, so the graph cannot claim an edge
/// a field does not have. That is deliberately the opposite of `NodeSpec`, where the refs are declared and then
/// checked against a schema -- both arrangements are fine, and the derived one is possible here because a Rust field
/// type is already the answer.
#[cfg(feature = "registry")]
pub struct TypeSpec {
    /// The Rust type's own name.
    pub name: &'static str,
    /// The type names its fields mention, deduplicated and sorted.
    pub refs: &'static [&'static str],
    /// Which module declares it, from `module_path!`.
    pub module: &'static str,
}

#[cfg(feature = "registry")]
inventory::collect!(TypeSpec);

/// Every registered data type.
#[cfg(feature = "registry")]
pub fn types() -> impl Iterator<Item = &'static TypeSpec> {
    inventory::iter::<TypeSpec>()
}

/// One claim that can be **fuzzed**: a statement written as values, and its damaged siblings.
///
/// Separate from [`ClaimSpec`] because a claim type cannot be called. Fuzzing needs the callable twin, and only the
/// function form of `#[math]` produces one -- so the two registries are genuinely different populations, and a claim
/// absent from this one is not a claim that failed, it is a claim nobody wrote a mirror for.
#[cfg(feature = "fuzz")]
pub struct FuzzSpec {
    /// The claim's name.
    pub name: &'static str,
    /// The damaged siblings' labels, in declaration order.
    pub faults: &'static [&'static str],
    /// Run one case. **Panics** when the statement fails on it, which is what a fuzz target wants.
    pub run: fn(&[u8]),
}

#[cfg(feature = "fuzz")]
inventory::collect!(FuzzSpec);

/// Push one byte tape through every registered mirror, and refuse the first one that breaks.
///
/// This is the whole of the generated fuzz target's body: one call, and every claim written as a function is under
/// the fuzzer. What it does **not** do is shrink: a finding stops the target with the raw tape, and turning that into
/// a minimal witness is `proptest`'s job, run afterwards over the same mirror.
#[cfg(feature = "fuzz")]
pub fn run_all(tape: &[u8]) -> usize {
    use crate::registry::inventory;
    let mut checked = 0usize;
    for spec in inventory::iter::<FuzzSpec>() {
        (spec.run)(tape);
        checked += 1;
    }
    checked
}

/// How many claims have a mirror, which is the ceiling on what the fuzzer can reach.
///
/// Printed rather than assumed for the same reason the claim count is: a mirror behind a switched-off feature is
/// absent, and absence is silence.
#[cfg(feature = "fuzz")]
pub fn fuzzable() -> usize {
    use crate::registry::inventory;
    inventory::iter::<FuzzSpec>().count()
}

/// A type that can hand over its own schema as JSON.
///
/// Blanket-implemented for every `JsonSchema`, which is why a node only has to derive the schema and
/// never writes a conversion.
pub trait SchemaJson {
    /// The schema, as plain JSON.
    fn schema_json() -> serde_json::Value;
}

impl<T: JsonSchema> SchemaJson for T {
    fn schema_json() -> serde_json::Value {
        serde_json::to_value(schemars::schema_for!(T)).expect("a derived schema is valid JSON")
    }
}

/// Every registered node, in whatever order the linker chose.
pub fn nodes() -> impl Iterator<Item = &'static NodeSpec> {
    inventory::iter::<NodeSpec>.into_iter()
}

/// The `$defs` names a schema **directly** refers to, deduplicated, in the order first seen.
///
/// The `$defs` block is stripped first, and this is not a detail. `schemars` puts the **transitive
/// closure** into `$defs`, so scanning the whole document would report `Graph` as referring to
/// `Source` when it only refers to `Node` and reaches `Source` three steps down. The direct edges
/// live in `properties`, `items` and their `$ref`s -- everything outside the definitions table.
pub fn direct_references(schema: &serde_json::Value) -> Vec<String> {
    let mut outer = schema.clone();
    if let Some(object) = outer.as_object_mut() {
        object.remove("$defs");
        object.remove("definitions");
    }
    names_after(&outer.to_string(), "#/$defs/")
}

/// The names in the definitions table: the **transitive closure**, which the direct edges generate.
pub fn definition_names(schema: &serde_json::Value) -> Vec<String> {
    let table = match schema.get("$defs").or_else(|| schema.get("definitions")) {
        Some(table) => table,
        None => return Vec::new(),
    };
    match table.as_object() {
        Some(object) => object.keys().cloned().collect(),
        None => Vec::new(),
    }
}

/// Every occurrence of `marker` followed by a name, deduplicated, in first-seen order.
fn names_after(text: &str, marker: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0usize;
    while index + marker.len() < bytes.len() {
        if text[index..].starts_with(marker) {
            let start = index + marker.len();
            let mut end = start;
            while end < bytes.len() {
                let byte = bytes[end];
                if byte.is_ascii_alphanumeric() || byte == b'_' {
                    end += 1;
                } else {
                    break;
                }
            }
            let name = text[start..end].to_string();
            if !name.is_empty() && !found.contains(&name) {
                found.push(name);
            }
            index = end;
        } else {
            index += 1;
        }
    }
    found
}

/// How many claims registered themselves. The same population `carry claims` walks.
#[cfg(feature = "registry")]
pub fn claim_count() -> usize {
    inventory::iter::<ClaimSpec>().count()
}

/// The registered claims, in a stable order so a generated report is byte-stable.
#[cfg(feature = "registry")]
pub fn claim_names() -> Vec<(&'static str, &'static str)> {
    let mut names: Vec<(&'static str, &'static str)> = inventory::iter::<ClaimSpec>()
        .map(|spec| (spec.name, spec.module))
        .collect();
    names.sort_unstable();
    names
}
