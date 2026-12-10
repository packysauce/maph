//! The server speaks MCP: initialize, list, call, read.
//!
//! This is the whole handshake against the real binary. It catches the two failures a unit test cannot: a catalog that
//! never reaches the wire, and a resource URI that resolves to nothing.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

struct Server {
    child: std::process::Child,
    input: std::process::ChildStdin,
    output: BufReader<std::process::ChildStdout>,
    next: u64,
}

impl Server {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_maph-mcp"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the server starts");
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            input,
            output,
            next: 0,
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let body = json!({"jsonrpc": "2.0", "id": self.next, "method": method, "params": params})
            .to_string();
        writeln!(self.input, "{body}").unwrap();
        self.input.flush().unwrap();

        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        serde_json::from_str(line.trim()).unwrap()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn the_handshake_lists_calls_and_reads() {
    let mut server = Server::start();

    let init = server.call(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}}),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "maph");

    let tools = server.call("tools/list", json!({}));
    let tools = tools["result"]["tools"].as_array().expect("tools");
    assert!(tools.len() > 20, "the catalog did not reach the wire");
    let names: Vec<&str> = tools
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    for wanted in ["claims", "context", "index", "fences", "new"] {
        assert!(
            names.contains(&wanted),
            "`{wanted}` missing from tools/list"
        );
    }

    // The list carries the current tool metadata: a title, the four behaviour hints, and an output schema where the
    // verb writes the JSON envelope.
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        assert!(
            !tool["title"].as_str().unwrap_or("").is_empty(),
            "`{name}` reached the wire without a title"
        );
        for hint in [
            "readOnlyHint",
            "destructiveHint",
            "idempotentHint",
            "openWorldHint",
        ] {
            assert!(
                tool["annotations"][hint].is_boolean(),
                "`{name}` is missing `{hint}`"
            );
        }
    }
    let claims = tools.iter().find(|tool| tool["name"] == "claims").unwrap();
    assert!(
        claims["outputSchema"].is_object(),
        "`claims` writes the envelope, so it has an output schema"
    );
    let units = tools.iter().find(|tool| tool["name"] == "units").unwrap();
    assert!(
        units.get("outputSchema").is_none(),
        "`units` prints a table, so it has no output schema"
    );

    let called = server.call(
        "tools/call",
        json!({"name": "claims", "arguments": {"phrase": "winding"}}),
    );
    assert_eq!(called["result"]["isError"], false);
    let claims = &called["result"]["structuredContent"];
    assert!(
        claims["count"].as_u64().unwrap_or(0) > 0,
        "the registry came back empty"
    );

    let read = server.call("resources/read", json!({"uri": "maph://claims"}));
    let text = read["result"]["contents"][0]["text"]
        .as_str()
        .expect("resource text");
    let parsed: Value = serde_json::from_str(text).expect("the resource is JSON");
    assert!(parsed["count"].as_u64().unwrap_or(0) > 0);
}

/// The formula query, over the wire: a phrase finds an equation that no name search reaches.
///
/// `diag` is in `the_monomial`'s definition and nowhere in its name, so this is the query the verb exists for. The
/// second half asks in lowercase for an uppercase formula (`GL_3`), which is what the case fold is for.
#[test]
fn a_formula_is_found_by_its_text() {
    let mut server = Server::start();

    let called = server.call(
        "tools/call",
        json!({"name": "formula", "arguments": {"phrase": "diag"}}),
    );
    assert_eq!(called["result"]["isError"], false, "{called}");
    let found = &called["result"]["structuredContent"];
    let names: Vec<&str> = found["formulas"]
        .as_array()
        .expect("formulas")
        .iter()
        .filter_map(|row| row["name"].as_str())
        .collect();
    assert_eq!(names, ["the_monomial"], "`diag` should find one formula");

    let called = server.call(
        "tools/call",
        json!({"name": "formula", "arguments": {"phrase": "gl_3"}}),
    );
    let found = &called["result"]["structuredContent"];
    let names: Vec<&str> = found["formulas"]
        .as_array()
        .expect("formulas")
        .iter()
        .filter_map(|row| row["name"].as_str())
        .collect();
    assert!(names.contains(&"su3"), "the phrase folds case: {names:?}");
}

/// The LSP half: a name resolves to locations, and each one carries the source line.
///
/// This fails rather than skips when `rust-analyzer` is absent, because a tool that silently does nothing is the
/// failure this repo keeps naming. It is slow on purpose: the analyzer loads the crate graph once per server.
#[test]
fn the_lsp_tools_answer_with_locations() {
    let mut server = Server::start();
    server.call(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}}),
    );

    let symbols = server.call(
        "tools/call",
        json!({"name": "rust_symbols", "arguments": {"query": "WindsNTimes", "limit": 5}}),
    );
    let found = &symbols["result"]["structuredContent"]["symbols"];
    assert!(
        found.as_array().is_some_and(|symbols| !symbols.is_empty()),
        "no symbols came back: {}",
        symbols["result"]
    );

    let references = server.call(
        "tools/call",
        json!({"name": "rust_references", "arguments": {"name": "WindsNTimes"}}),
    );
    let refs = &references["result"]["structuredContent"]["references"];
    let refs = refs.as_array().expect("references array");
    assert!(!refs.is_empty(), "no references came back");
    let first = &refs[0];
    assert!(
        first["path"]
            .as_str()
            .is_some_and(|path| path.ends_with(".rs")),
        "a reference needs a path: {first}"
    );
    assert!(
        first["line"].as_u64().unwrap_or(0) >= 1,
        "lines are 1-based"
    );
    assert!(
        !first["text"].as_str().unwrap_or("").is_empty(),
        "a reference needs its source line: {first}"
    );
}
