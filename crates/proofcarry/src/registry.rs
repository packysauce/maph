//! Every claim, tool and type registers itself at link time, so there is no list to keep.
//!
//! # Why a link-time registry
//!
//! A hand-maintained list is the one thing this crate keeps deleting: it drifts the moment something is added and
//! nobody remembers the file. [`inventory`] solves that properly -- each `#[math]` or `#[derive(Refs)]` contributes a
//! static, the linker collects them, and nothing has to be edited when a claim, a tool or a type appears.
//!
//! ```text
//!   #[math]              a claim, or a tool: the four impls and a ClaimSpec, or a ToolSpec
//!   #[math(fault(..))]   plus a FuzzSpec, because a claim written as a function has a callable mirror
//!   #[derive(Refs)]      a data type: a TypeSpec whose refs are read off its own fields
//! ```
//!
//! # Three populations, deliberately separate
//!
//! A **claim** is a proposition with a witness; a **tool** is a technique on the map; a **type** is what something is
//! made of. They overlap but they are not the same set, and conflating them is how `carry style` came to count things
//! that were not claims. The counts are printed rather than assumed, because presence is a `submit!` and absence is
//! silence.
//!
//! # What the registry does not buy, said plainly
//!
//! It is complete **for the program that was linked**. A claim behind a switched-off feature is absent, and nothing
//! reports the absence.

pub use inventory;

/// One claim, as the linker holds it.
///
/// The same idea as the type registry, one layer down. A claim used to be found by grepping the source for its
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
    /// The claim's Lean statement and the tactic that closes it, when one was written at the claim.
    ///
    /// At the claim rather than in an export file, because a hand-kept list is what kept coverage at four: the
    /// statement has to live beside the check it is about, or nobody updates it.
    pub lean: Option<(&'static str, &'static str)>,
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
/// a field does not have. The retired `NodeSpec` did it the other way -- refs declared, then checked against a schema --
/// and both arrangements work, but the derived one is possible here because a Rust field type is already the answer.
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

/// How many claims registered themselves. The same population `carry claims` walks.
#[cfg(feature = "registry")]
pub fn claim_count() -> usize {
    inventory::iter::<ClaimSpec>().count()
}

/// Every claim that carries a Lean statement, in a stable order.
#[cfg(feature = "registry")]
pub fn lean_claims() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut found: Vec<(&'static str, &'static str, &'static str)> = inventory::iter::<ClaimSpec>()
        .filter_map(|spec| spec.lean.map(|(prop, by)| (spec.name, prop, by)))
        .collect();
    found.sort_unstable();
    found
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
