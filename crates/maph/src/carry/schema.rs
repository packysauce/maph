//! The command tree as an MCP tool catalog.
//!
//! Derived, not typed: a new verb appears in the catalog because it appears in the clap tree, so there is no second
//! list to keep in step with `--help`. The three judgements clap cannot supply -- does it mutate the tree, is it slow,
//! and does it return data -- are a `match` that panics on an unknown verb, and [`super::shapes`]' own drift test is
//! the model: a hand-typed judgement is allowed when something checks it.

use super::Cli;

/// Arguments that select a *rendering* rather than change the question. A tool always wants the data.
const RENDER_FLAGS: [&str; 6] = ["json", "html", "html_file", "tex", "typst", "mermaid"];

/// What clap cannot tell us: `(returns, mutates, slow)`.
///
/// `returns` is the wire the verb actually writes: `json` for the ones with an envelope branch, `text` for the ones
/// that still print a table. It is not a wish — the server's fallback reads this to decide what it receives.
fn policy(name: &str) -> (&'static str, bool, bool) {
    match name {
        "claims" | "rules" | "shapes" | "deps" | "cites" | "flow" | "fences" | "index"
        | "context" | "function" | "nodes" => ("json", false, false),
        // conserved prints a padded table and has no --json branch yet, so the catalog says `text`:
        // `returns` is what the verb writes, not what it should write.
        "conserved" => ("text", false, false),
        "toolbox" | "units" | "ledger" | "forage" => ("text", false, false),
        // `--check` reads and `--write` mutates; the catalog cannot split a flag, so it says the
        // stronger of the two and the `mutating_verbs_say_so` test can hold it to that. `glsl` was
        // missing a policy from the rebase (it landed on the shader branch, the catalog on main).
        "bounds" | "glsl" => ("text", true, false),
        "report" => ("text", true, false),
        "verify" => ("text", false, true),
        "write" | "transcribe" | "breakit" | "check" | "codegen" | "codegen_check" | "all"
        | "fuzz" | "prove" | "lean" | "new" => (
            "text",
            name != "codegen_check",
            matches!(
                name,
                "breakit" | "check" | "all" | "fuzz" | "prove" | "lean"
            ),
        ),
        other => unreachable!("verb `{other}` has no catalog policy"),
    }
}

/// The whole catalog, as one JSON object.
pub fn catalog() -> serde_json::Value {
    use clap::CommandFactory;

    let mut tools = Vec::new();
    for sub in Cli::command().get_subcommands() {
        let name = sub.get_name().replace('-', "_");
        // The catalog is not a tool, and `help` is not a verb.
        if name == "schema" || name == "help" {
            continue;
        }
        let about = sub.get_about().map(ToString::to_string).unwrap_or_default();
        let mut properties = serde_json::Map::new();
        let mut required = Vec::new();

        for arg in sub.get_arguments() {
            let id = arg.get_id().to_string();
            if id == "help" || id == "version" || id == "verbose" {
                continue;
            }
            if arg
                .get_long()
                .is_some_and(|long| RENDER_FLAGS.contains(&long))
            {
                continue;
            }
            let key = arg
                .get_long()
                .map(|long| long.replace('-', "_"))
                .unwrap_or_else(|| id.clone());
            let help = arg.get_help().map(ToString::to_string).unwrap_or_default();
            let is_flag = matches!(arg.get_action(), clap::ArgAction::SetTrue);
            let mut schema = if is_flag {
                serde_json::json!({"type": "boolean", "description": help})
            } else if matches!(arg.get_action(), clap::ArgAction::Append) {
                serde_json::json!({
                    "type": "array",
                    "items": {"type": "string"},
                    "description": help,
                })
            } else {
                serde_json::json!({"type": "string", "description": help})
            };
            // `report` is a mutation by default; a tool calling it wants the comparison, not a rewrite.
            if name == "report" && key == "check" {
                schema["default"] = serde_json::json!(true);
            }
            if arg.is_required_set() {
                required.push(serde_json::Value::String(key.clone()));
            }
            properties.insert(key, schema);
        }

        let (returns, mutates, slow) = policy(&name);
        tools.push(serde_json::json!({
            "name": name,
            "about": about,
            "input": {
                "type": "object",
                "properties": properties,
                "required": required,
            },
            "returns": returns,
            "mutates": mutates,
            "slow": slow,
        }));
    }

    serde_json::json!({"tools": tools})
}

/// Print the catalog.
pub fn schema() -> Result<(), String> {
    println!(
        "{}",
        serde_json::json!({"verb": "schema", "ok": true, "data": catalog()})
    );
    Ok(())
}
