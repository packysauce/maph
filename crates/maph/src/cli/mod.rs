//! The `maph` binary: one module per verb family.
//!
//! It was one 2,617-line `main.rs` carrying five sections separated by `// --- name ---` banners. The banners were
//! the seams all along, so this is that file cut along them -- verbs, pieces, reporting, codegen, the report -- with
//! the command tree, the table types and `escaped` in one place. Nothing changed but the addresses.

//! The command.
//!
//!   maph write       Lean writes the written form
//!   maph transcribe  written form -> example crates
//!   maph breakit     build the broken variants, report what was killed
//!   maph check       transcribe, build everything, then break it
//!   maph ledger      compare what receipts stand on against what is accepted
//!   maph all         write, then check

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

pub mod bounds;
pub mod codegen;
pub mod contribute;
pub mod errors;
pub mod gale;
pub mod pieces;
pub mod portfolio;
pub mod prove;
pub mod report;
pub mod reporting;
pub mod schema;
pub mod search;
pub mod shapes;
pub mod site;
pub mod tool;
pub mod verbs;

// The command line, declared once.
//
// This used to be a hand-written `match args.first()` plus a `VERBS` table and a separate `try:` string in the error
// message -- three lists of the same thing, two of which had drifted. A `clap` tree is the list: the variants are the
// verbs, their doc comments are the help, and `verbs()` walks the tree to build the table the report renders.
#[derive(clap::Parser)]
#[command(
    name = "maph",
    about = "Proofs written in Lean, re-checked by the Rust compiler.",
    disable_help_subcommand = true,
    subcommand_required = false,
    arg_required_else_help = false
)]
pub struct Cli {
    /// say more about what is happening (`-v`, `-vv`)
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,
    /// print one JSON object on stdout, for a tool that drives this rather than a person reading it
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub command: Option<Verb>,
}

/// One verb. The doc comment is what `maph --help` and the status page print.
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
        /// with `--mermaid`, draw the **nodes** instead: functions that return their own `At` type
        #[arg(long)]
        nodes: bool,
    },
    /// the declaration graph: claims, statements, functions, and the disconnected pieces
    Graph {
        /// print every weak component
        #[arg(long)]
        components: bool,
        /// print every declaration no root reaches
        #[arg(long)]
        orphans: bool,
        /// fail on dangling edges or a dependency cycle
        #[arg(long)]
        check: bool,
        /// with `--check`, also fail on orphans
        #[arg(long)]
        strict: bool,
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
        /// a graph to walk instead of the toolbox: JSON, `{"goal": 0, "nodes": [{"name", "built", "needs", "conductance"}]}`
        #[arg(long)]
        graph: Option<String>,
        /// build the most-loaded startable node, again and again, and print the order
        #[arg(long)]
        schedule: bool,
        /// print an HTML fragment, for a chat surface to render inline
        #[arg(long)]
        html: bool,
        /// write the whole page to `docs/flow.html` and print only its path
        #[arg(long)]
        html_file: bool,
    },
    /// which levels of a registered probe change behaviour
    Forage {
        /// the probe to run; omit to list the registered probes
        name: Option<String>,
    },
    /// every `//` comment that calls `X::witness()`, and whether `X` still exists
    Fences,
    /// the command tree as an MCP tool catalog: name, sentence, input schema, and whether it mutates
    Schema,
    /// the book's table of contents: one subject or module, its claims, and the gaps
    Index {
        /// a subject (`geometry`), a module prefix (`geometry/planes`), or nothing for every subject
        term: Option<String>,
    },
    /// one call, the whole neighbourhood of a name: claim, edges, rules, type, route
    Context {
        /// the name, as the registry spells it
        name: String,
    },
    /// scaffold a contribution from `maph shapes`, in the right module, with its metadata
    New {
        /// a `maph shapes` key: claim, statement, verdict, node, product, marker
        shape: String,
        /// the item's name, as it will be spelled
        name: String,
        /// the subject marker (`Geometry`, `Analysis`, …); omitted, the name is lowercased and matched
        #[arg(long)]
        subject: Option<String>,
        /// the module path under `crates/maph/src`, e.g. `geometry/planes`; omitted, derived from the subject
        #[arg(long)]
        module: Option<String>,
        /// the body; omitted, the scaffold panics and the build fails until it is written
        #[arg(long)]
        body: Option<String>,
        /// a sheet route: `typing`, `numbers`, or `bounded N`
        #[arg(long)]
        route: Option<String>,
        /// print the patch instead of writing it
        #[arg(long)]
        dry_run: bool,
    },
    /// a decision search: exhaust a space for a target, in parallel, with a census of why nodes died
    Search {
        /// the family to run (`four-cycles`); omit to list the families
        family: Option<String>,
        /// the number of vertices
        #[arg(long, default_value_t = 10)]
        n: usize,
        /// the edge count to decide
        #[arg(long)]
        target: Option<usize>,
    },
    /// exact Gale-Dual DD, No-Signaling outer-box vertices, and pairwise conservation audits
    Gale {
        /// action: `stab`, `dump`, `solve`, `ns`, `audit`, or `adm`; omit to list actions
        action: Option<String>,
        /// path to a `maph class walk checkpoint v1` file
        #[arg(long)]
        checkpoint: Option<String>,
        /// Bell scenario `sa,oa,sb,ob` (e.g. `2,4,2,4` or `2,3,3,3`) for `ns`
        #[arg(long)]
        scenario: Option<String>,
        /// 1-based class index for `dump`
        #[arg(long)]
        class: Option<usize>,
        /// optional directory with precomputed `ridges_<class>.txt` files for `audit`
        #[arg(long)]
        ridges_dir: Option<String>,
        /// path to a Gale matrix (`m k` + `k` rows) for `solve`
        #[arg(long)]
        matrix: Option<String>,
        /// maximum intermediate rays before capping Gale-Dual DD
        #[arg(long, default_value_t = 2_000_000)]
        ray_cap: usize,
        /// coprime-stride hologram policy: `auto` (use spare top word when free), `force` (promote to next Pow2 width to guarantee a hologram word), or `off`
        #[arg(long, default_value = "auto")]
        holo: String,
        /// leaf Gale dimension for `adm`'s recursion (default 32)
        #[arg(long)]
        leaf_k: Option<usize>,
        /// path to write a checkpoint for `walk`
        #[arg(long)]
        out: Option<String>,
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
    /// gather `web/` and the report into `public/`, the directory GitHub Pages serves
    Site {
        /// compare the generated index instead of writing it
        #[arg(long)]
        check: bool,
    },
    /// every picture in one page, generated from `cli::portfolio::SCENES`
    Portfolio {
        /// the file to write; omit to print it
        #[arg(long)]
        write: Option<String>,
        /// compare the file instead of writing it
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
    /// the equations the registry states, searched by their text; omit the phrase to list them
    Formula {
        /// text to find in a definition or one of its spellings
        phrase: Option<String>,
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
    /// the conservation laws the crate states, and what each conserves over what
    Conserved,
    /// what the receipts stand on
    Ledger,
    /// the mathematics, as GLSL; `--write <file>` replaces the block between the markers
    Glsl {
        /// the page whose generated block to replace
        #[arg(long)]
        write: Option<String>,
        /// compare the generated block instead of writing it
        #[arg(long)]
        check: bool,
        /// print one shader node and its dependencies instead of the page block
        #[arg(long)]
        node: Option<String>,
        /// print the shader table and every function without a body
        #[arg(long)]
        report: bool,
    },
    /// the mathematics, as WGSL; `--node <name>` prints one body with its dependencies
    Wgsl {
        /// print one WGSL node and its dependencies instead of the whole module
        #[arg(long)]
        node: Option<String>,
        /// print the WGSL table, its fields and its provenance
        #[arg(long)]
        report: bool,
    },
    /// print the CUDA module: every `#[cuda]` body, or one node with its dependencies, or the grid kernel
    Cuda {
        /// print one CUDA node and its dependencies instead of the whole module
        #[arg(long)]
        node: Option<String>,
        /// print the CUDA table, its fields and its provenance
        #[arg(long)]
        report: bool,
        /// print the grid canonicaliser's `.cu` source: the emitted bodies, the tables and the `__global__` wrapper
        #[arg(long)]
        kernel: bool,
        /// emit every registered step for this target and print what is missing, if anything
        #[arg(long)]
        steps: bool,
        /// const generic value for a parameterized node, repeatable: `--const DIM=39`
        #[arg(long = "const", value_name = "NAME=VALUE")]
        consts: Vec<String>,
    },
    /// print the Metal module: every `#[metal]` body, or one node with its dependencies, or the grid kernel
    Metal {
        /// print one MSL node and its dependencies instead of the whole module
        #[arg(long)]
        node: Option<String>,
        /// print the MSL table, its fields and its provenance
        #[arg(long)]
        report: bool,
        /// print the grid canonicaliser's `.metal` source: the emitted bodies, the tables and the `kernel` wrapper
        #[arg(long)]
        kernel: bool,
        /// emit every registered step for this target and print what is missing, if anything
        #[arg(long)]
        steps: bool,
        /// const generic value for a parameterized node, repeatable: `--const DIM=39`
        #[arg(long = "const", value_name = "NAME=VALUE")]
        consts: Vec<String>,
    },
    /// the algebra/operator table, and its trait witnesses
    Algebra {
        /// run every `OpSpec` witness; fail if a declared pair has no impl
        #[arg(long)]
        check: bool,
    },
    /// graph → graph rewriting: run a rule or a combinator pass
    #[cfg(feature = "registry")]
    Rewrite {
        /// a rule name
        #[arg(long)]
        rule: Option<String>,
        /// a named pass, or a `PassSpec` JSON file
        #[arg(long)]
        pass: Option<String>,
        /// run every rule's exact witness
        #[arg(long)]
        check: bool,
        /// print the rule and pass census
        #[arg(long)]
        report: bool,
        /// print the combinator tree and the remaining budget
        #[arg(long)]
        explain: bool,
        /// read the graph from a `GraphSpec` JSON file instead of the demo graph
        #[arg(long)]
        graph: Option<String>,
        /// write the resulting graph JSON to a file
        #[arg(long)]
        out: Option<String>,
    },
    /// the `where` clauses the compiler infers; `--check` gates, `--write` adds
    Bounds {
        /// one node's `fn` name
        name: Option<String>,
        /// write the missing predicates
        #[arg(long)]
        write: bool,
        /// fail when a predicate is missing, changing nothing
        #[arg(long)]
        check: bool,
    },
    /// the tree, as a Lean module
    Lean,
    /// the gates; `--only` runs a named subset
    Verify {
        /// a step to run, by name; repeatable. Omit to run every step
        #[arg(long)]
        only: Vec<String>,
    },
    /// write, check, claims, nodes
    All,
}

/// The verbs, built from the command tree: the name and the sentence above it.
#[cfg(any(test, feature = "fuzz"))]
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

/// One JSON object on stdout, and nothing else. The envelope every `--json` verb shares.
pub fn envelope(verb: &str, ok: bool, data: serde_json::Value, error: Option<&str>) -> String {
    let mut object = serde_json::json!({"verb": verb, "ok": ok, "data": data});
    if let Some(error) = error {
        object["error"] = serde_json::Value::String(error.to_string());
    }
    object.to_string()
}
