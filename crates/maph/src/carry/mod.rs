//! The `carry` binary: one module per verb family.
//!
//! It was one 2,617-line `main.rs` carrying five sections separated by `// --- name ---` banners. The banners were
//! the seams all along, so this is that file cut along them -- verbs, pieces, reporting, codegen, the report -- with
//! the command tree, the table types and `escaped` in one place. Nothing changed but the addresses.

//! The command.
//!
//!   carry write       Lean writes the written form
//!   carry transcribe  written form -> example crates
//!   carry breakit     build the broken variants, report what was killed
//!   carry check       transcribe, build everything, then break it
//!   carry ledger      compare what receipts stand on against what is accepted
//!   carry all         write, then check

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use maph::breakit;
use maph::fuzz;
use maph::lean::sheet_to_lean;
use maph::transcribe::{self, Route};

pub const LEAN_DIR: &str = "lean";
pub const CONFIG: &str = "sources/claims.txt";
pub const ACCEPTED: &str = "sources/accepted.json";
pub const EXAMPLES: &str = "examples";
pub const CORE: &str = "crates/maph";
pub const WORK: &str = "target";

pub mod codegen;
pub mod pieces;
pub mod probe;
pub mod report;
pub mod reporting;
pub mod shapes;
pub mod verbs;

// The command line, declared once.
//
// This used to be a hand-written `match args.first()` plus a `VERBS` table and a separate `try:` string in the error
// message -- three lists of the same thing, two of which had drifted. A `clap` tree is the list: the variants are the
// verbs, their doc comments are the help, and `verbs()` walks the tree to build the table the report renders.
#[derive(clap::Parser)]
#[command(
    name = "carry",
    about = "Proofs written in Lean, re-checked by the Rust compiler.",
    disable_help_subcommand = true,
    subcommand_required = false,
    arg_required_else_help = false
)]
pub struct Cli {
    /// say more about what is happening (`-v`, `-vv`)
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,
    #[command(subcommand)]
    pub command: Option<Verb>,
}

/// One verb. The doc comment is what `carry --help` and the status page print.
#[derive(clap::Subcommand)]
pub enum Verb {
    /// the sheet, written back out as Lean
    Write,
    /// the proof crates, generated from `sources/claims.txt`
    Transcribe,
    /// the damaged variants: does each one actually break
    Breakit,
    /// the same, as a fuzz target over the registered mirrors
    Fuzz,
    /// transcribe, build, and break
    Check,
    /// the claim registry, walked through the linker
    Claims {
        /// only the claims whose name, module or sentence mentions this
        phrase: Option<String>,
    },
    /// which symbol rules are checked formulae and which are still prose
    Rules,
    /// the `#[maph]` shapes: what item to write for each kind of object, and what the macro emits
    Shapes {
        /// one shape by key (`claim`, `statement`, `verdict`, `node`, `product`, `marker`)
        shape: Option<String>,
        /// print the item skeleton instead of the sentence about its emission
        #[arg(long)]
        skeleton: bool,
        /// print one JSON object, for a tool that drives this rather than a person reading it
        #[arg(long)]
        json: bool,
    },
    /// the claim graph: what rests on what, and which names nothing
    Deps {
        /// one claim, its dependencies, and who depends on it
        name: Option<String>,
        /// draw the graph as mermaid instead of listing it
        #[arg(long)]
        mermaid: bool,
        /// print a topological order: every claim after the ones it rests on
        #[arg(long)]
        order: bool,
    },
    /// every claim that names a source, and every one that does not
    Cites {
        /// only the citations whose author, year, title or venue mentions this
        phrase: Option<String>,
    },
    /// the toolbox table, the picture, and the fuzz crate
    Codegen,
    /// the generated files are what the source says
    CodegenCheck,
    /// the unit algebra: implemented, refused, and the silent holes between
    Units,
    /// how far a goal's prerequisites carry, tube by tube
    Flow {
        /// the tool to walk back from
        goal: Option<String>,
        /// print one JSON object instead of a padded table
        #[arg(long)]
        json: bool,
        /// print an HTML fragment, for a chat surface to render inline
        #[arg(long)]
        html: bool,
        /// write the whole page to `docs/flow.html` and print only its path
        #[arg(long)]
        html_file: bool,
    },
    /// one claim or one idea, handed to Lean
    #[command(trailing_var_arg = true, allow_hyphen_values = true)]
    Prove {
        /// a claim name, `--list`, or `--lean="<proposition>"`
        args: Vec<String>,
    },
    /// write `docs/report.html`; `--check` compares instead
    Report {
        /// compare instead of writing
        #[arg(long)]
        check: bool,
    },
    /// one function, printed as the function; omit the name to list them
    Function {
        /// the function's name, as its `fn` is spelled
        name: Option<String>,
        /// print it as LaTeX
        #[arg(long)]
        tex: bool,
        /// print it as Typst
        #[arg(long)]
        typst: bool,
        /// draw the web of functions as mermaid instead
        #[arg(long)]
        mermaid: bool,
    },
    /// the type graph, read off the fields
    Nodes {
        /// one type, or a name its fields mention
        name: Option<String>,
    },
    /// the toolbox table and its graph
    Toolbox {
        /// a goal to read the graph against, or `graph` to regenerate it
        what: Option<String>,
    },
    /// what the receipts stand on
    Ledger,
    /// the tree, as a Lean module
    Lean,
    /// all eight gates
    Verify,
    /// write, check, claims, nodes
    All,
}

/// The verbs, built from the command tree: the name and the sentence above it.
pub fn verbs() -> Vec<(String, String)> {
    use clap::CommandFactory;
    Cli::command()
        .get_subcommands()
        .map(|sub| {
            (
                sub.get_name().to_string(),
                sub.get_about().map(ToString::to_string).unwrap_or_default(),
            )
        })
        .collect()
}
