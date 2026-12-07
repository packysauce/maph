//! A small, synchronous LSP client for one thing `carry` cannot answer: **where** a name is written.
//!
//! The CLI has no machine-readable location output. `rust-analyzer search` prints matched text with no file or line,
//! and `unresolved-references` panics on this tree. The LSP does answer, measured on 1.100.1: `workspace/symbol`
//! ready in ~2.5 s cold, `textDocument/references` returning 17 locations in 0.5 s.
//!
//! The client is deliberately narrow — initialize, symbol, references, definition, hover — because every method
//! beyond that is a capability to negotiate and a state machine to keep. It answers the `$ref`s a server sends back
//! with `null` and ignores notifications; that is the whole of what a client of this size needs.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// A running `rust-analyzer`, already initialized and ready for queries.
pub struct Analyzer {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: i64,
}

/// What a name resolved to: one symbol, or the several that share it.
pub enum Resolved {
    One { uri: String, position: Value },
    Many(Vec<String>),
}

impl Analyzer {
    /// Spawn and initialize. Returns only once the project is loaded, so the first query is not a false empty.
    pub fn start(root: &std::path::Path) -> Result<Self, String> {
        let mut child = Command::new("rust-analyzer")
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("rust-analyzer is not on PATH: {error}"))?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let stdout = BufReader::new(child.stdout.take().ok_or("no stdout")?);
        let mut analyzer = Self {
            child,
            stdin,
            stdout,
            next: 0,
        };

        let root_uri = uri_of(&root.to_string_lossy());
        let id = analyzer.next_request();
        analyzer.send(json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "initialize",
            "params": {
                "processId": Value::Null,
                "rootUri": root_uri,
                "capabilities": {"workspace": {"workspaceFolders": true}},
                "workspaceFolders": [{"uri": root_uri, "name": "maph"}],
            }
        }))?;
        analyzer.wait_for(id)?;
        analyzer.send(json!({"jsonrpc": "2.0", "method": "initialized", "params": {}}))?;
        analyzer.wait_ready()?;
        Ok(analyzer)
    }

    const fn next_request(&mut self) -> i64 {
        self.next += 1;
        self.next
    }

    fn send(&mut self, message: Value) -> Result<(), String> {
        let body = message.to_string();
        write!(self.stdin, "Content-Length: {}\r\n\r\n{body}", body.len())
            .map_err(|error| format!("writing to rust-analyzer: {error}"))?;
        self.stdin
            .flush()
            .map_err(|error| format!("flushing to rust-analyzer: {error}"))
    }

    /// Read until the response with `id` arrives, answering any server-to-client request with `null`.
    fn wait_for(&mut self, id: i64) -> Result<Value, String> {
        loop {
            let Some(message) = read_frame(&mut self.stdout) else {
                return Err("rust-analyzer closed the connection".to_string());
            };
            if message.get("method").is_some() && message.get("id").is_some() {
                let reply =
                    json!({"jsonrpc": "2.0", "id": message["id"].clone(), "result": Value::Null});
                self.send(reply)?;
                continue;
            }
            if message.get("id").and_then(Value::as_i64) == Some(id) {
                if let Some(error) = message.get("error") {
                    return Err(format!("rust-analyzer: {error}"));
                }
                return Ok(message.get("result").cloned().unwrap_or(Value::Null));
            }
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_request();
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        self.wait_for(id)
    }

    /// Poll an empty symbol query until the project answers. `initialize` returns in ~0 ms, long before the crate
    /// graph exists, so a query issued immediately comes back empty and looks like "no such symbol".
    fn wait_ready(&mut self) -> Result<(), String> {
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(30) {
            let symbols = self.request("workspace/symbol", json!({"query": ""}))?;
            if symbols.as_array().is_some_and(|found| !found.is_empty()) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        Err("rust-analyzer did not finish loading the workspace in 30s".to_string())
    }

    /// Every symbol whose name contains `query`.
    pub fn symbols(&mut self, query: &str, limit: usize) -> Result<Value, String> {
        let found = self.request("workspace/symbol", json!({"query": query}))?;
        let symbols: Vec<Value> = found
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|symbol| {
                let location = symbol.get("location")?;
                Some(json!({
                    "name": symbol["name"],
                    "kind": kind_name(symbol["kind"].as_u64().unwrap_or(0)),
                    "path": path_of(location["uri"].as_str().unwrap_or("")),
                    "line": location["range"]["start"]["line"].as_u64().unwrap_or(0) + 1,
                    "column": location["range"]["start"]["character"].as_u64().unwrap_or(0) + 1,
                }))
            })
            .take(limit)
            .collect();
        Ok(json!({"query": query, "symbols": symbols}))
    }

    /// Resolve a name to exactly one declaration, or report the ones that share it. Never guesses.
    pub fn resolve(&mut self, name: &str) -> Result<Resolved, String> {
        let found = self.request("workspace/symbol", json!({"query": name}))?;
        let exact: Vec<&Value> = found
            .as_array()
            .into_iter()
            .flatten()
            .filter(|symbol| symbol["name"].as_str() == Some(name))
            .collect();
        match exact.as_slice() {
            [one] => Ok(Resolved::One {
                uri: one["location"]["uri"].as_str().unwrap_or("").to_string(),
                position: one["location"]["range"]["start"].clone(),
            }),
            [] => Err(format!("no symbol is named `{name}`")),
            many => Ok(Resolved::Many(
                many.iter()
                    .map(|symbol| {
                        format!(
                            "{} {}:{}",
                            symbol["name"].as_str().unwrap_or(""),
                            path_of(symbol["location"]["uri"].as_str().unwrap_or("")),
                            symbol["location"]["range"]["start"]["line"]
                                .as_u64()
                                .unwrap_or(0)
                                + 1
                        )
                    })
                    .collect(),
            )),
        }
    }

    pub fn references(&mut self, name: &str) -> Result<Value, String> {
        let (uri, position) = match self.resolve(name)? {
            Resolved::One { uri, position } => (uri, position),
            Resolved::Many(candidates) => {
                return Ok(json!({"symbol": name, "candidates": candidates, "references": []}));
            }
        };
        let found = self.request(
            "textDocument/references",
            json!({
                "textDocument": {"uri": uri},
                "position": position,
                "context": {"includeDeclaration": false},
            }),
        )?;
        Ok(json!({
            "symbol": name,
            "references": locations(&found),
        }))
    }

    pub fn definition(&mut self, name: &str) -> Result<Value, String> {
        let (uri, position) = match self.resolve(name)? {
            Resolved::One { uri, position } => (uri, position),
            Resolved::Many(candidates) => {
                return Ok(json!({"symbol": name, "candidates": candidates, "definitions": []}));
            }
        };
        let found = self.request(
            "textDocument/definition",
            json!({"textDocument": {"uri": uri}, "position": position}),
        )?;
        Ok(json!({"symbol": name, "definitions": locations(&found)}))
    }

    pub fn hover(&mut self, name: &str) -> Result<Value, String> {
        let (uri, position) = match self.resolve(name)? {
            Resolved::One { uri, position } => (uri, position),
            Resolved::Many(candidates) => {
                return Ok(
                    json!({"symbol": name, "candidates": candidates, "signature": Value::Null}),
                );
            }
        };
        let found = self.request(
            "textDocument/hover",
            json!({"textDocument": {"uri": uri}, "position": position}),
        )?;
        let contents = &found["contents"];
        let text = contents
            .get("value")
            .and_then(Value::as_str)
            .or_else(|| contents.as_str())
            .unwrap_or("")
            .to_string();
        Ok(json!({"symbol": name, "signature": text}))
    }
}

impl Drop for Analyzer {
    fn drop(&mut self) {
        let _ = self.send(
            json!({"jsonrpc": "2.0", "id": 999999, "method": "shutdown", "params": Value::Null}),
        );
        let _ = self.send(json!({"jsonrpc": "2.0", "method": "exit", "params": Value::Null}));
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// One framed message.
///
/// rust-analyzer (LSP) speaks `Content-Length` headers; MCP stdio speaks one JSON
/// object per line. The server serves both from the same reader, so detect the
/// frame instead of assuming one dialect.
pub fn read_frame(input: &mut impl BufRead) -> Option<Value> {
    loop {
        let mut line = String::new();
        if input.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(value) = trimmed
            .to_ascii_lowercase()
            .strip_prefix("content-length:")
            .and_then(|value| value.trim().parse::<usize>().ok())
        {
            // Consume any remaining headers up to the blank line that ends them.
            loop {
                let mut header = String::new();
                if input.read_line(&mut header).ok()? == 0 {
                    return None;
                }
                if header.trim().is_empty() {
                    break;
                }
            }
            let mut body = vec![0u8; value];
            std::io::Read::read_exact(input, &mut body).ok()?;
            return serde_json::from_slice(&body).ok();
        }
        if trimmed.starts_with('{') {
            return serde_json::from_str(trimmed).ok();
        }
    }
}

#[cfg(test)]
mod framing_tests {
    use super::read_frame;
    use std::io::Cursor;

    #[test]
    fn reads_a_newline_delimited_message() {
        let mut input = Cursor::new(b"{\"jsonrpc\":\"2.0\",\"id\":1}\n");
        let message = read_frame(&mut input).expect("one message");
        assert_eq!(message["id"], 1);
    }

    #[test]
    fn reads_a_content_length_message() {
        let body = b"{\"jsonrpc\":\"2.0\",\"id\":2}";
        let frame = format!("Content-Length: {}\r\n\r\n", body.len());
        let mut input = Cursor::new([frame.as_bytes(), body].concat());
        let message = read_frame(&mut input).expect("one message");
        assert_eq!(message["id"], 2);
    }

    #[test]
    fn skips_blank_lines_between_messages() {
        let mut input = Cursor::new(b"\n\n{\"jsonrpc\":\"2.0\",\"id\":3}\n");
        let message = read_frame(&mut input).expect("one message");
        assert_eq!(message["id"], 3);
    }
}

fn locations(found: &Value) -> Vec<Value> {
    let items: Vec<&Value> = match found {
        Value::Array(items) => items.iter().collect(),
        Value::Null => Vec::new(),
        other => vec![other],
    };
    items
        .into_iter()
        .map(|location| {
            let uri = location["uri"].as_str().unwrap_or("");
            let line = location["range"]["start"]["line"].as_u64().unwrap_or(0);
            let character = location["range"]["start"]["character"]
                .as_u64()
                .unwrap_or(0);
            json!({
                "path": path_of(uri),
                "line": line + 1,
                "column": character + 1,
                "text": source_line(uri, line as usize),
            })
        })
        .collect()
}

/// The line at `line` (0-based) in the file the URI names, or an empty string.
fn source_line(uri: &str, line: usize) -> String {
    let path = path_of(uri);
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| text.lines().nth(line).map(|line| line.trim().to_string()))
        .unwrap_or_default()
}

fn uri_of(path: &str) -> String {
    let mut out = String::from("file://");
    for byte in path.bytes() {
        match byte {
            b'/' | b'-' | b'.' | b'_' | b'~' => out.push(byte as char),
            other if other.is_ascii_alphanumeric() => out.push(other as char),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// `file:///a/b%20c.rs` → `/a/b c.rs`.
fn path_of(uri: &str) -> String {
    let rest = uri.strip_prefix("file://").unwrap_or(uri);
    let bytes = rest.as_bytes();
    let mut out = String::with_capacity(rest.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap_or("");
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte as char);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index] as char);
        index += 1;
    }
    out
}

const fn kind_name(kind: u64) -> &'static str {
    match kind {
        1 => "file",
        2 => "module",
        3 => "namespace",
        4 => "package",
        5 => "class",
        6 => "method",
        7 => "property",
        8 => "field",
        9 => "constructor",
        10 => "enum",
        11 => "interface",
        12 => "function",
        13 => "variable",
        14 => "constant",
        15 => "string",
        16 => "number",
        17 => "boolean",
        18 => "array",
        19 => "object",
        20 => "key",
        21 => "null",
        22 => "enum member",
        23 => "struct",
        24 => "event",
        25 => "operator",
        26 => "type parameter",
        _ => "unknown",
    }
}

#[cfg(test)]
mod checks {
    use super::{kind_name, path_of, uri_of};

    /// A URI round trip is what makes a location clickable: the path in the answer has to open.
    #[test]
    fn a_uri_round_trips() {
        let path = "/Users/packy/src/proofcarry/crates/maph/src/carry/shapes.rs";
        assert_eq!(path_of(&uri_of(path)), path);
        assert_eq!(
            path_of("file:///tmp/a%20b.rs"),
            "/tmp/a b.rs",
            "a space survives the decode"
        );
    }

    #[test]
    fn a_kind_is_named() {
        assert_eq!(kind_name(23), "struct");
        assert_eq!(kind_name(12), "function");
        assert_eq!(kind_name(0), "unknown");
    }
}
