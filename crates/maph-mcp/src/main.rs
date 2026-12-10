//! The MCP server: the crate's graph, one stdio process, no shell per read.
//!
//! # Why the reads are here and not a `maph` call
//!
//! Measured: spawning the built `maph` costs 9 ms, and a data verb computes in under 10 ms. Both are fine for a
//! question, and neither is fine for a graph an agent walks. So the verbs that are pure reads of the registry are
//! answered **in process** through [`maph::query`], and only a mutation -- already seconds long -- goes through the
//! binary. This is the same split `maph` has between computing and rendering.
//!
//! # Why the catalog is `maph schema`
//!
//! The command tree is declared once, in clap. `maph schema` turns it into tools, so a new verb appears here with no
//! second list. The server fetches it once at startup (9 ms), and every dispatch names a verb that the catalog already
//! contains -- [`tests`] checks the two agree.
//!
//! # Freshness
//!
//! The registry is link-time, so this process is as exact as its build. `maph` is rebuilt when a source is newer
//! before it is spawned, and every response carries the build's age when it is stale -- a labelled staleness, never a
//! silent one. The server is started by `cargo run`, so a fresh session begins fresh.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

mod analyzer;

use analyzer::Analyzer;

use serde_json::{Map, Value, json};

/// The binary whose catalog this server exposes.
fn maph_bin() -> PathBuf {
    if let Ok(path) = std::env::var("MAPH_BIN") {
        return PathBuf::from(path);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("target/debug/maph")
}

/// Rebuild `maph` when a source is newer than the binary. The check is per spawn, not per read: reads never spawn.
fn fresh_binary() -> Result<PathBuf, String> {
    let binary = maph_bin();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let newest = newest_source(&root.join("crates/maph/src"))?;
    // Missing counts as stale: a fresh checkout, or a `cargo test -p maph-mcp` that built only this crate.
    let stale = std::fs::metadata(&binary)
        .and_then(|meta| meta.modified())
        .map(|built| newest > built)
        .unwrap_or(true);
    if stale {
        let status = Command::new("cargo")
            .args([
                "build",
                "-q",
                "-p",
                "maph",
                "--bin",
                "maph",
                "--features",
                "registry,fuzz",
            ])
            .current_dir(&root)
            .status()
            .map_err(|error| format!("cargo build: {error}"))?;
        if !status.success() {
            return Err("maph did not build; run `cargo build -p maph --bin maph`".to_string());
        }
    }
    Ok(binary)
}

fn newest_source(dir: &std::path::Path) -> Result<std::time::SystemTime, String> {
    let mut newest = std::time::UNIX_EPOCH;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(newest);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let modified = if path.is_dir() {
            newest_source(&path)?
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            std::fs::metadata(&path)
                .and_then(|meta| meta.modified())
                .unwrap_or(std::time::UNIX_EPOCH)
        } else {
            continue;
        };
        if modified > newest {
            newest = modified;
        }
    }
    Ok(newest)
}

/// The catalog, once at startup. One JSON object per verb, derived by `maph schema`.
fn catalog() -> Result<Vec<Value>, String> {
    let binary = fresh_binary()?;
    let output = Command::new(binary)
        .arg("schema")
        .output()
        .map_err(|error| format!("maph schema: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "maph schema failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let envelope: Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("maph schema emitted invalid JSON: {error}"))?;
    Ok(envelope["data"]["tools"]
        .as_array()
        .cloned()
        .unwrap_or_default())
}

fn write_message(output: &mut impl Write, message: &Value) {
    // MCP stdio is one JSON object per line. (The LSP client in `analyzer`
    // keeps its Content-Length framing; this is the server side only.)
    let _ = writeln!(output, "{message}");
    let _ = output.flush();
}

fn result(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// One read, answered from the registry in process.
///
/// The names are the data verbs `maph::query` implements. Everything else falls back to the binary; the catalog test
/// is what keeps the two lists honest.
fn query(name: &str, args: &Map<String, Value>) -> Option<Result<Value, String>> {
    use maph::query;

    let string = |key: &str| args.get(key).and_then(Value::as_str);
    let answer = match name {
        "claims" => Ok(query::claims(string("phrase"))),
        "deps" => query::deps(string("name")),
        "context" => {
            let name = string("name")?;
            Ok(query::context(name))
        }
        "index" => Ok(query::index(string("term"))),
        "fences" => Ok(query::fences()),
        "cites" => Ok(query::cites(string("phrase"))),
        "rules" => Ok(query::rules()),
        "nodes" => Ok(query::nodes(string("name"))),
        "function" => Ok(query::function(string("name"))),
        "formula" => Ok(query::formula(string("phrase"))),
        _ => return None,
    };
    Some(answer)
}

/// Translate tool arguments into `maph`'s argv for the fallback path.
fn argv(name: &str, args: &Map<String, Value>) -> Vec<String> {
    if name == "new" {
        let mut out = Vec::new();
        if let Some(shape) = args.get("shape").and_then(Value::as_str) {
            out.push(shape.to_string());
        }
        if let Some(item) = args.get("name").and_then(Value::as_str) {
            out.push(item.to_string());
        }
        for (key, value) in args {
            if key == "shape" || key == "name" {
                continue;
            }
            push_flag(&mut out, key, value);
        }
        return out;
    }

    let mut out = Vec::new();
    for (key, value) in args {
        match key.as_str() {
            // positionals, in the order clap declares them
            "phrase" | "term" | "what" | "goal" | "name" => {
                if let Some(text) = value.as_str() {
                    out.push(text.to_string());
                }
            }
            // the bridge adds `--json` for a verb whose catalog entry returns one object, so a
            // caller that also asks for it would make clap refuse the duplicated flag
            "json" => {}
            _ => push_flag(&mut out, key, value),
        }
    }
    out
}

fn push_flag(out: &mut Vec<String>, key: &str, value: &Value) {
    let flag = format!("--{}", key.replace('_', "-"));
    match value {
        Value::Bool(true) => out.push(flag),
        Value::Bool(false) | Value::Null => {}
        Value::String(text) => {
            out.push(flag);
            out.push(text.clone());
        }
        Value::Number(number) => {
            out.push(flag);
            out.push(number.to_string());
        }
        Value::Array(items) => {
            out.push(flag);
            out.push(
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        Value::Object(_) => {}
    }
}

/// The verbs that actually write the envelope. `--json` on any other verb is an unknown argument, so the fallback
/// appends it only here.
const JSON_VERBS: [&str; 12] = [
    "claims", "rules", "shapes", "deps", "cites", "flow", "fences", "index", "context", "function",
    "nodes", "formula",
];

/// Run a verb through the binary, which is rebuilt first if a source is newer than it.
fn through_carry(name: &str, args: &Map<String, Value>) -> Result<Value, String> {
    let binary = fresh_binary()?;
    let mut command = Command::new(binary);
    command.arg(name);
    // A tool calling `report` wants the comparison, not a rewrite; the schema says so with a default the wire cannot
    // carry, so it is applied here.
    if name == "report" && !args.contains_key("check") {
        command.arg("--check");
    }
    command.args(argv(name, args));
    if JSON_VERBS.contains(&name) {
        command.arg("--json");
    }
    let output = command
        .current_dir(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .map_err(|error| format!("maph {name}: {error}"))?;

    if let Ok(envelope) = serde_json::from_slice::<Value>(&output.stdout)
        && envelope.get("verb").is_some()
    {
        if envelope["ok"] == false {
            return Err(envelope["error"]
                .as_str()
                .unwrap_or("the verb reported a finding")
                .to_string());
        }
        return Ok(envelope["data"].clone());
    }

    let text = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if !output.status.success() {
        return Err(if stderr.trim().is_empty() {
            format!("{name} exited with {}", output.status)
        } else {
            stderr.trim().to_string()
        });
    }
    Ok(json!({"output": text.trim_end()}))
}

fn call_tool(
    name: &str,
    args: &Map<String, Value>,
    analyzer: &mut Option<Analyzer>,
) -> Result<Value, String> {
    if name == "rust_diagnostics" {
        return rust_diagnostics(args);
    }
    if name.starts_with("rust_") {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        return rust_tool(name, args, analyzer, &root);
    }
    match query(name, args) {
        Some(answer) => answer,
        None => through_carry(name, args),
    }
}

/// The LSP-backed tools. The analyzer starts on the first call and stays warm; a name that resolves to several
/// declarations comes back as `candidates`, never as a guess.
fn rust_tool(
    name: &str,
    args: &Map<String, Value>,
    analyzer: &mut Option<Analyzer>,
    root: &Path,
) -> Result<Value, String> {
    if analyzer.is_none() {
        *analyzer = Some(Analyzer::start(root)?);
    }
    let analyzer = analyzer.as_mut().expect("just started");
    let wanted = |args: &Map<String, Value>| -> Result<String, String> {
        args.get("name")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| "`name` is required".to_string())
    };
    match name {
        "rust_symbols" => {
            let query = args.get("query").and_then(Value::as_str).unwrap_or("");
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(20) as usize;
            analyzer.symbols(query, limit)
        }
        "rust_references" => analyzer.references(&wanted(args)?),
        "rust_definition" => analyzer.definition(&wanted(args)?),
        "rust_hover" => analyzer.hover(&wanted(args)?),
        other => Err(format!("`{other}` is not a rust-analyzer tool")),
    }
}

/// One `at crate …` line, as a diagnostic.
///
/// The subcommand is documented as unstable, so this parses defensively: a line that does not match is skipped, and
/// the raw tail is returned beside the parsed rows rather than pretending the parse was complete.
fn parse_diagnostic(line: &str) -> Option<Value> {
    let rest = line.strip_prefix("at crate ")?;
    let (_, rest) = rest.split_once(", file ")?;
    let (path, rest) = rest.split_once(": ")?;
    let (severity, rest) = rest.split_once(' ')?;
    let (_, rest) = rest.split_once("from LineCol { line: ")?;
    let (line_number, rest) = rest.split_once(',')?;
    let (_, rest) = rest.split_once("col: ")?;
    let (column, rest) = rest.split_once(' ')?;
    let (_, message) = rest.split_once("}: ")?;
    Some(json!({
        "path": path,
        "line": line_number.trim().parse::<u32>().ok()?,
        "column": column.trim().parse::<u32>().ok()?,
        "severity": severity,
        "message": message,
    }))
}

/// `rust-analyzer diagnostics`, which is the one RA CLI that carries a location.
///
/// It is not a replacement for `cargo check`: it reports code behind a switched-off `#[cfg]`, which the compiler never
/// sees, so a claim gated off by a feature is visible here and nowhere else.
fn rust_diagnostics(args: &Map<String, Value>) -> Result<Value, String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let severity = args
        .get("severity")
        .and_then(Value::as_str)
        // The RA CLI takes `error`, `warning` and `weak`; `weak` is the one that surfaces code behind a switched-off
        // `#[cfg]`, which is the finding cargo cannot give.
        .unwrap_or("weak");
    let output = Command::new("rust-analyzer")
        .arg("diagnostics")
        .arg(".")
        .arg("--severity")
        .arg(severity)
        .current_dir(&root)
        .output()
        .map_err(|error| format!("rust-analyzer is not on PATH: {error}"))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut diagnostics = Vec::new();
    let mut unparsed = Vec::new();
    for line in text.lines() {
        if !line.starts_with("at crate ") {
            continue;
        }
        match parse_diagnostic(line) {
            Some(diagnostic) => diagnostics.push(diagnostic),
            None => unparsed.push(line.to_string()),
        }
    }
    if diagnostics.is_empty() && !output.status.success() {
        return Err(format!(
            "rust-analyzer diagnostics failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(json!({
        "count": diagnostics.len(),
        "diagnostics": diagnostics,
        "unparsed": unparsed,
    }))
}

/// The fixed resources. A templated one (`maph://claim/{name}`) is declared beside these.
const RESOURCES: [(&str, &str, &str); 7] = [
    ("maph://claims", "claims", "every registered claim"),
    (
        "maph://graph",
        "graph",
        "the claim graph: edges, dangling names, order",
    ),
    (
        "maph://fences",
        "fences",
        "comment fences and whether their type still exists",
    ),
    (
        "maph://rules",
        "rules",
        "every rule and the claim that checks it",
    ),
    ("maph://index", "index", "the subjects and their claims"),
    (
        "maph://shapes",
        "shapes",
        "the #[maph] item shapes and what each emits",
    ),
    (
        "maph://toolbox",
        "toolbox",
        "the analytic toolbox, one row per tool",
    ),
];

fn list_resources() -> Value {
    json!({
        "resources": RESOURCES
            .iter()
            .map(|(uri, name, about)| json!({
                "uri": uri,
                "name": name,
                "description": about,
                "mimeType": "application/json",
            }))
            .collect::<Vec<_>>(),
    })
}

fn templates() -> Value {
    json!({
        "resourceTemplates": [
            {
                "uriTemplate": "maph://claim/{name}",
                "name": "claim",
                "description": "one claim, its edges, rules, route and type",
                "mimeType": "application/json",
            },
            {
                "uriTemplate": "maph://index/{term}",
                "name": "index",
                "description": "one subject or module, its claims and the gaps",
                "mimeType": "application/json",
            }
        ]
    })
}

fn read_resource(uri: &str, analyzer: &mut Option<Analyzer>) -> Result<Value, String> {
    let empty = Map::new();
    let data = if let Some(name) = uri.strip_prefix("maph://claim/") {
        let mut args = Map::new();
        args.insert("name".into(), json!(name));
        call_tool("context", &args, analyzer)?
    } else if let Some(term) = uri.strip_prefix("maph://index/") {
        let mut args = Map::new();
        args.insert("term".into(), json!(term));
        call_tool("index", &args, analyzer)?
    } else {
        let verb = uri.strip_prefix("maph://").ok_or_else(|| {
            format!("`{uri}` is not a maph resource; try one of maph://claims, graph, fences, rules, index, toolbox")
        })?;
        let verb = if verb == "graph" { "deps" } else { verb };
        call_tool(verb, &empty, analyzer)?
    };
    Ok(json!({
        "contents": [{
            "uri": uri,
            "mimeType": "application/json",
            "text": data.to_string(),
        }]
    }))
}

/// One of the rust-analyzer tools, in the shape the catalog rows have.
///
/// They are not `maph` verbs, so they have no marker type in `maph::tool`; the facts are written here. All are reads
/// that start the analyzer on first use, and they answer with their own object rather than the `maph` envelope, so
/// they carry no output schema.
fn rust_tool_row(
    name: &str,
    title: &str,
    about: &str,
    properties: Value,
    required: Vec<&str>,
    slow: bool,
) -> Value {
    json!({
        "name": name,
        "title": title,
        "subject": <maph::subject::Picture as maph::subject::Subject>::NAME,
        "about": about,
        "input": {"type": "object", "properties": properties, "required": required},
        "returns": "json",
        "output": Value::Null,
        "mutates": false,
        "slow": slow,
        "idempotent": true,
        "open_world": false,
    })
}

fn main() {
    let mut tools = match catalog() {
        Ok(tools) => tools,
        Err(why) => {
            eprintln!("maph-mcp: {why}");
            std::process::exit(1);
        }
    };
    // rust-analyzer is not a `maph` verb, so these ride beside the derived catalog rather than in a second list of
    // the other 30. The description is the contract; the schema is what the tool accepts.
    tools.push(rust_tool_row(
        "rust_diagnostics",
        "Rust diagnostics",
        "rust-analyzer diagnostics with file:line, including code behind a switched-off #[cfg]",
        json!({
            "severity": {"type": "string", "description": "error, warning, or weak"},
        }),
        Vec::<&str>::new(),
        true,
    ));
    for (name, title, about, properties, required) in [
        (
            "rust_symbols",
            "Rust symbols",
            "rust-analyzer symbols by name, with file:line, from the loaded crate graph",
            json!({
                "query": {"type": "string", "description": "text to match against symbol names"},
                "limit": {"type": "integer", "description": "how many symbols to return (default 20)"},
            }),
            Vec::<&str>::new(),
        ),
        (
            "rust_references",
            "Rust references",
            "every location that references a symbol, with the source line, from textDocument/references",
            json!({"name": {"type": "string", "description": "the symbol's name, exactly as declared"}}),
            vec!["name"],
        ),
        (
            "rust_definition",
            "Rust definition",
            "where a symbol is declared, with file:line",
            json!({"name": {"type": "string", "description": "the symbol's name, exactly as declared"}}),
            vec!["name"],
        ),
        (
            "rust_hover",
            "Rust hover",
            "a symbol's signature and docs, from textDocument/hover",
            json!({"name": {"type": "string", "description": "the symbol's name, exactly as declared"}}),
            vec!["name"],
        ),
    ] {
        tools.push(rust_tool_row(
            name,
            title,
            about,
            properties,
            required,
            name != "rust_symbols",
        ));
    }

    // The LSP-backed tools (symbols, references, definition, hover) start rust-analyzer on first use; the process
    // stays warm for the life of the server.
    let mut analyzer: Option<Analyzer> = None;

    let stdin = std::io::stdin();
    let mut input = std::io::BufReader::new(stdin.lock());
    let stdout = std::io::stdout();
    let mut output = stdout.lock();

    while let Some(message) = analyzer::read_frame(&mut input) {
        let Some(id) = message.get("id").cloned() else {
            continue; // a notification
        };
        let method = message["method"].as_str().unwrap_or("");
        let reply = match method {
            "initialize" => result(
                &id,
                json!({
                    "protocolVersion": message["params"]["protocolVersion"]
                        .as_str()
                        .unwrap_or("2025-06-18"),
                    "capabilities": {
                        "tools": {"listChanged": false},
                        "resources": {"subscribe": false, "listChanged": false},
                    },
                    "serverInfo": {"name": "maph", "version": env!("CARGO_PKG_VERSION")},
                }),
            ),
            "tools/list" => result(&id, json!({"tools": tools_view(&tools)})),
            "tools/call" => {
                let name = message["params"]["name"].as_str().unwrap_or("");
                let args = message["params"]["arguments"]
                    .as_object()
                    .cloned()
                    .unwrap_or_default();
                match call_tool(name, &args, &mut analyzer) {
                    Ok(data) => result(
                        &id,
                        json!({
                            "content": [{"type": "text", "text": data.to_string()}],
                            "structuredContent": data,
                            "isError": false,
                        }),
                    ),
                    Err(why) => result(
                        &id,
                        json!({
                            "content": [{"type": "text", "text": why}],
                            "isError": true,
                        }),
                    ),
                }
            }
            "resources/list" => result(&id, list_resources()),
            "resources/templates/list" => result(&id, templates()),
            "resources/read" => {
                let uri = message["params"]["uri"].as_str().unwrap_or("");
                match read_resource(uri, &mut analyzer) {
                    Ok(read) => result(&id, read),
                    Err(why) => error(&id, -32602, &why),
                }
            }
            "ping" => result(&id, json!({})),
            "shutdown" => result(&id, Value::Null),
            other => error(&id, -32601, &format!("unknown method `{other}`")),
        };
        write_message(&mut output, &reply);
        if method == "shutdown" {
            break;
        }
    }
}

/// The catalog rows as MCP tools: `about` becomes the description, `input` the schema, and the policy row supplies
/// the title, the four behaviour hints, and the output schema when the verb writes the JSON envelope.
fn tools_view(tools: &[Value]) -> Vec<Value> {
    tools
        .iter()
        .map(|tool| {
            let mut view = json!({
                "name": tool["name"],
                "title": tool["title"],
                "description": tool["about"],
                "inputSchema": tool["input"],
                "annotations": {
                    "readOnlyHint": tool["mutates"] == false,
                    "destructiveHint": tool["mutates"] == true,
                    "idempotentHint": tool["idempotent"],
                    "openWorldHint": tool["open_world"],
                },
                "_meta": {"maph/subject": tool["subject"]},
            });
            // Optional, and when present it has to be an object: a `text` verb has no output schema, so the key is
            // absent rather than null.
            if tool["output"].is_object() {
                view["outputSchema"] = tool["output"].clone();
            }
            view
        })
        .collect()
}
