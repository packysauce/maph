//! The server speaks MCP: initialize, list, call, read.
//!
//! This is the whole handshake against the real binary. It catches the two failures a unit test cannot: a catalog that
//! never reaches the wire, and a resource URI that resolves to nothing.

use std::io::{BufRead, BufReader, Read, Write};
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
        write!(self.input, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        self.input.flush().unwrap();

        let mut length = 0usize;
        loop {
            let mut line = String::new();
            self.output.read_line(&mut line).unwrap();
            let trimmed = line.trim();
            if trimmed.is_empty() {
                break;
            }
            if let Some(value) = trimmed
                .to_ascii_lowercase()
                .strip_prefix("content-length:")
                .and_then(|value| value.trim().parse::<usize>().ok())
            {
                length = value;
            }
        }
        let mut body = vec![0u8; length];
        self.output.read_exact(&mut body).unwrap();
        serde_json::from_slice(&body).unwrap()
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
