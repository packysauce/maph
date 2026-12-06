//! `carry bounds`: the `where` clauses a node needs, written by the compiler's own suggestion.
//!
//! A `#[maph]` node's `where` bound is a premise the compiler checks and the author cannot derive
//! by reading. `sine`'s `where ExponentialAt<N, D>: Defined` is true because the body calls
//! `exponential`, and only the type checker knows that call's requirement. So the tool asks the
//! compiler: `cargo check --message-format=json` names the unsatisfied bound and carries a
//! `suggested_replacement` with the span; `syn` finds the `#[maph] fn` containing that line; and
//! `prettyplease` writes the predicate into its `where`.
//!
//! `--check` is the gate: a node missing a bound the compiler infers fails, changing nothing.
//! `--write` is the generation: the predicates are added, and `cargo check` names the next one
//! until it is clean. On a tree whose `where`s are right it prints one line and writes nothing --
//! that is the measurement: the deduction's output against the hand-written bounds, no diffs.
//!
//! What the proc macro cannot do, and should not try: it sees the body's calls but not the traits
//! they require. The split is the style's sentence -- "a call in the body is a dependency, and a
//! `where` bound is a premise the compiler will not let a proof skip" -- one tool per clause.

use std::path::{Path, PathBuf};
use std::process::Command;

use quote::ToTokens;

/// One predicate the compiler wants on a `#[maph]` node.
pub struct Missing {
    /// The node's `fn` name.
    pub function: String,
    /// The source file the node is in.
    pub file: PathBuf,
    /// The predicate, parsed.
    pub predicate: syn::WherePredicate,
    /// The predicate, as the compiler wrote it.
    pub rendered: String,
}

/// Ask the compiler, then write the predicates that are missing.
pub fn run(name: Option<&str>, write: bool, check: bool) -> Result<(), String> {
    let root = workspace_root();
    let mut missing = ask(&root)?;
    if let Some(name) = name {
        missing.retain(|missing| missing.function == name);
    }
    if missing.is_empty() {
        println!("bounds: every `#[maph]` node's `where` clause is the compiler's");
        return Ok(());
    }
    for missing in &missing {
        println!(
            "{}: `{}` needs `{}`",
            missing
                .file
                .strip_prefix(&root)
                .unwrap_or(&missing.file)
                .display(),
            missing.function,
            missing.rendered
        );
    }
    if check {
        return Err(format!(
            "{} node(s) missing a bound the compiler infers",
            missing.len()
        ));
    }
    if write {
        for missing in &missing {
            write_predicate(missing)?;
        }
        println!(
            "bounds: wrote {} predicate(s) into `where` clauses; run `cargo check`",
            missing.len()
        );
    }
    Ok(())
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The predicates the compiler names, one row per missing (node, predicate).
fn ask(root: &Path) -> Result<Vec<Missing>, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = Command::new(cargo)
        .args(["check", "-p", "maph", "--lib", "--message-format=json"])
        .current_dir(root)
        .output()
        .map_err(|why| format!("cargo check: {why}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut missing: Vec<Missing> = Vec::new();
    for line in stdout.lines() {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if value["reason"] != "compiler-message" {
            continue;
        }
        // The bound errors: a trait not satisfied, a method not found, an ambiguous call, a
        // mismatched bound. Every one of them can name a `where` the node is missing.
        let code = value["message"]["code"]["code"].as_str().unwrap_or("");
        if !matches!(code, "E0277" | "E0599" | "E0283" | "E0271") {
            continue;
        }
        for child in value["message"]["children"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let Some(replacement) = child["suggested_replacement"].as_str() else {
                continue;
            };
            let Ok(predicate) = syn::parse_str::<syn::WherePredicate>(replacement) else {
                continue;
            };
            let Some(span) = child["spans"].as_array().and_then(|spans| spans.first()) else {
                continue;
            };
            let Some(file) = span["file_name"].as_str() else {
                continue;
            };
            if !file.starts_with("crates/maph/src/") {
                continue;
            }
            let line = span["line_start"].as_u64().unwrap_or(0) as usize;
            let path = root.join(file);
            let Ok(source) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(parsed) = syn::parse_file(&source) else {
                continue;
            };
            let Some(function) = node_around(&parsed, line) else {
                continue;
            };
            // A call site is reported once per use; the node needs the predicate once.
            if missing.iter().any(|already: &Missing| {
                already.function == function
                    && quote_like(&already.predicate) == quote_like(&predicate)
            }) {
                continue;
            }
            missing.push(Missing {
                function,
                file: path,
                predicate,
                rendered: replacement.to_string(),
            });
        }
    }
    Ok(missing)
}

/// The `#[maph] fn` whose body contains this source line.
fn node_around(file: &syn::File, line: usize) -> Option<String> {
    for item in &file.items {
        let syn::Item::Fn(function) = item else {
            continue;
        };
        if !function
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("maph"))
        {
            continue;
        }
        let start = function.sig.ident.span().start().line;
        let end = function.block.brace_token.span.close().start().line;
        if (start..=end).contains(&line) {
            return Some(function.sig.ident.to_string());
        }
    }
    None
}

/// Write one predicate into its node's `where`, or leave it alone when it is already there.
fn write_predicate(missing: &Missing) -> Result<(), String> {
    let source = std::fs::read_to_string(&missing.file)
        .map_err(|why| format!("{}: {why}", missing.file.display()))?;
    let mut file =
        syn::parse_file(&source).map_err(|why| format!("{}: {why}", missing.file.display()))?;
    let mut added = false;
    for item in &mut file.items {
        let syn::Item::Fn(function) = item else {
            continue;
        };
        if function.sig.ident != missing.function {
            continue;
        }
        let clause = function.sig.generics.make_where_clause();
        let rendered = quote_like(&missing.predicate);
        if clause
            .predicates
            .iter()
            .any(|predicate| quote_like(predicate) == rendered)
        {
            continue;
        }
        clause.predicates.push(missing.predicate.clone());
        added = true;
    }
    if !added {
        return Ok(());
    }
    let out = prettyplease::unparse(&file);
    std::fs::write(&missing.file, out).map_err(|why| format!("{}: {why}", missing.file.display()))
}

/// A predicate's text, for the equality check.
fn quote_like(predicate: &syn::WherePredicate) -> String {
    predicate.to_token_stream().to_string()
}
