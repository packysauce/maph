//! The CLI verbs as **tools**: one marker type each, and the metadata the MCP tool list needs.
//!
//! `maph schema` derives a tool's *shape* from clap — its name, its arguments, its input schema. What clap cannot
//! supply is a judgement: does the verb write, is it slow, is it safe to repeat, does it leave the repository. Those
//! used to be a `match` returning a tuple, which is a table of judgements with nothing checking it.
//!
//! Here every verb is a marker type implementing [`Metadata`] — the same trait a claim uses to say what it is about —
//! and [`ToolMetadata`], which carries what the MCP `tools/list` entry says. A verb with no marker is a panic in the
//! catalog, and a subject that is not one of the subject markers cannot be written at all.

use maph::subject::{Metadata, Subject};

/// What a verb writes when it succeeds.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Returns {
    /// A JSON envelope: `{"verb", "ok", "data"}`, with `error` when one was raised.
    Json,
    /// A padded table, or a sentence.
    Text,
}

impl Returns {
    /// The word the catalog prints.
    pub const fn as_str(self) -> &'static str {
        match self {
            Returns::Json => "json",
            Returns::Text => "text",
        }
    }
}

/// What the tool list says about one verb, beyond what clap knows.
///
/// The four hints are the MCP `annotations`; `read_only` is their sum and is not stored twice.
pub trait ToolMetadata: Metadata {
    /// The verb, as clap spells it after `-` becomes `_`.
    const VERB: &'static str;
    /// A short human-readable name, for a client that shows one.
    const TITLE: &'static str;
    /// What it writes on success.
    const RETURNS: Returns;
    /// Does it change the tree?
    const MUTATES: bool;
    /// Does it build a crate, run a kernel, or sweep a fuzz target?
    const SLOW: bool;
    /// Does calling it again with the same arguments do the same thing?
    const IDEMPOTENT: bool;
    /// Does it reach outside the repository — a Lean toolchain, a fetched dependency?
    const OPEN_WORLD: bool;
}

/// One verb's metadata, flattened so a caller can walk the table without the trait's associated items.
#[derive(Clone, Copy)]
pub struct Facts {
    pub verb: &'static str,
    pub title: &'static str,
    pub subject: &'static str,
    pub returns: Returns,
    pub mutates: bool,
    pub slow: bool,
    pub idempotent: bool,
    pub open_world: bool,
}

macro_rules! tools {
    ($(
        $marker:ident => $verb:literal, $title:literal, $subject:ident,
        $returns:ident, $mutates:literal, $slow:literal, $idempotent:literal, $open_world:literal;
    )*) => {
        $(
            #[doc = concat!("The `", $verb, "` verb: ", $title, ".")]
            pub struct $marker;

            impl Metadata for $marker {
                type Domain = maph::subject::$subject;
            }

            impl ToolMetadata for $marker {
                const VERB: &'static str = $verb;
                const TITLE: &'static str = $title;
                const RETURNS: Returns = Returns::$returns;
                const MUTATES: bool = $mutates;
                const SLOW: bool = $slow;
                const IDEMPOTENT: bool = $idempotent;
                const OPEN_WORLD: bool = $open_world;
            }
        )*

        /// Every verb's facts, in the order the table names them.
        pub const ALL: &[Facts] = &[
            $(
                Facts {
                    verb: <$marker as ToolMetadata>::VERB,
                    title: <$marker as ToolMetadata>::TITLE,
                    subject: <<$marker as Metadata>::Domain as Subject>::NAME,
                    returns: <$marker as ToolMetadata>::RETURNS,
                    mutates: <$marker as ToolMetadata>::MUTATES,
                    slow: <$marker as ToolMetadata>::SLOW,
                    idempotent: <$marker as ToolMetadata>::IDEMPOTENT,
                    open_world: <$marker as ToolMetadata>::OPEN_WORLD,
                }
            ),*
        ];
    };
}

// The judgements clap cannot make. `slow` is a build, a kernel or a fuzz sweep; `idempotent` is false only where a
// second call collides (`new`) or draws fresh randomness (`fuzz`); `open_world` is the Lean toolchain, which
// materialises dependencies from outside the repository.
tools! {
    Write => "write", "Write the sheet", Proofs, Text, true, false, true, false;
    Transcribe => "transcribe", "Transcribe proofs", Proofs, Text, true, false, true, false;
    Breakit => "breakit", "Break it", Proofs, Text, true, true, true, false;
    Fuzz => "fuzz", "Fuzz", Proofs, Text, true, true, false, false;
    Check => "check", "Check", Proofs, Text, true, true, true, false;
    Claims => "claims", "Claims", Proofs, Json, false, false, true, false;
    Rules => "rules", "Symbol rules", Proofs, Json, false, false, true, false;
    Shapes => "shapes", "Shapes", Proofs, Json, false, false, true, false;
    Deps => "deps", "Claim graph", Proofs, Json, false, false, true, false;
    Graph => "graph", "Declaration graph", Proofs, Text, false, false, true, false;
    Cites => "cites", "Citations", Proofs, Json, false, false, true, false;
    Codegen => "codegen", "Codegen", Picture, Text, true, false, true, false;
    CodegenCheck => "codegen_check", "Codegen check", Picture, Text, false, false, true, false;
    Units => "units", "Units", UnitsPhysics, Text, false, false, true, false;
    Flow => "flow", "Flow", Proofs, Json, false, false, true, false;
    Forage => "forage", "Forage", Proofs, Text, false, false, true, false;
    Fences => "fences", "Fences", Proofs, Json, false, false, true, false;
    Index => "index", "Index", Proofs, Json, false, false, true, false;
    Context => "context", "Context", Proofs, Json, false, false, true, false;
    New => "new", "New", Proofs, Text, true, false, false, false;
    Prove => "prove", "Prove", Proofs, Text, true, true, true, true;
    Search => "search", "Decision search", Proofs, Text, false, true, true, false;
    Gale => "gale", "Exact Gale-Dual DD & polytope audit", Algebra, Json, false, true, true, false;
    Report => "report", "Report", Picture, Text, true, false, true, false;
    Site => "site", "Site", Picture, Text, true, false, true, false;
    Function => "function", "Functions", Proofs, Json, false, false, true, false;
    Formula => "formula", "Formulas", Proofs, Json, false, false, true, false;
    Nodes => "nodes", "Types", Picture, Json, false, false, true, false;
    Toolbox => "toolbox", "Toolbox", Proofs, Text, false, false, true, false;
    Conserved => "conserved", "Conservation laws", UnitsPhysics, Text, false, false, true, false;
    Ledger => "ledger", "Ledger", Proofs, Text, false, false, true, false;
    Glsl => "glsl", "GLSL", Picture, Text, true, false, true, false;
    Cuda => "cuda", "CUDA", Picture, Text, true, false, true, false;
    Metal => "metal", "Metal", Picture, Text, true, false, true, false;
    Portfolio => "portfolio", "Portfolio", Picture, Text, true, false, true, false;
    Wgsl => "wgsl", "WGSL", Picture, Text, true, false, true, false;
    Algebra => "algebra", "Algebras", Picture, Text, false, false, true, false;
    Rewrite => "rewrite", "Rewrites", Picture, Text, false, false, true, false;
    Bounds => "bounds", "Bounds", Proofs, Text, true, false, true, false;
    Lean => "lean", "Lean", Proofs, Text, true, true, true, true;
    Verify => "verify", "Verify", Proofs, Text, false, true, true, true;
    All => "all", "All", Proofs, Text, true, true, true, false;
}

/// The facts for one verb, or nothing when the verb has no marker.
pub fn find(verb: &str) -> Option<&'static Facts> {
    ALL.iter().find(|facts| facts.verb == verb)
}

#[cfg(test)]
mod checks {
    use super::*;

    /// Every row names a verb once, and every subject is one the crate knows.
    #[test]
    fn the_table_is_a_table() {
        let mut verbs: Vec<&str> = ALL.iter().map(|facts| facts.verb).collect();
        let count = verbs.len();
        verbs.sort_unstable();
        verbs.dedup();
        assert_eq!(count, verbs.len(), "a verb is named twice");
        for facts in ALL {
            assert!(
                maph::subject::ALL.contains(&facts.subject),
                "`{}` has subject `{}`, which is not one of {:?}",
                facts.verb,
                facts.subject,
                maph::subject::ALL
            );
            assert!(!facts.title.is_empty(), "`{}` has no title", facts.verb);
        }
    }
}
