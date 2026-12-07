//! The command tree as an MCP tool catalog.
//!
//! Derived, not typed: a new verb appears in the catalog because it appears in the clap tree, so there is no second
//! list to keep in step with `--help`. What clap cannot supply -- whether a verb mutates, is slow, is idempotent,
//! leaves the repository, and what it is about -- is a marker type per verb in [`super::tool`], so a verb with no
//! policy is a panic here rather than a tool that quietly lost its hints.

use super::Cli;
use super::tool::{self, Returns};

/// Arguments that select a *rendering* rather than change the question. A tool always wants the data.
const RENDER_FLAGS: [&str; 6] = ["json", "html", "html_file", "tex", "typst", "mermaid"];

/// The envelope a `json` verb writes: `{"verb", "ok", "data"}`, and `error` when one was raised.
fn envelope_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "verb": {"type": "string"},
            "ok": {"type": "boolean"},
            "data": {},
            "error": {"type": "string"},
        },
        "required": ["verb", "ok", "data"],
        "additionalProperties": false,
    })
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
        let facts = tool::find(&name).unwrap_or_else(|| {
            panic!("verb `{name}` has no tool metadata; add a row to `carry::tool`")
        });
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

        tools.push(serde_json::json!({
            "name": name,
            "title": facts.title,
            "subject": facts.subject,
            "about": about,
            "input": {
                "type": "object",
                "properties": properties,
                "required": required,
            },
            "returns": facts.returns.as_str(),
            "mutates": facts.mutates,
            "slow": facts.slow,
            "idempotent": facts.idempotent,
            "open_world": facts.open_world,
            "output": if facts.returns == Returns::Json {
                envelope_schema()
            } else {
                serde_json::Value::Null
            },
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
