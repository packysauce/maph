//! The catalog is the command tree, and the tree is the catalog.
//!
//! `carry schema` derives one MCP tool per clap verb. This test is the drift guard: every tool is an object schema, the
//! catalog does not expose itself, and the data verbs a reader relies on are present. A new verb that the derivation
//! skips fails here rather than disappearing quietly.

use std::process::Command;

fn catalog() -> serde_json::Value {
    let output = Command::new(env!("CARGO_BIN_EXE_carry"))
        .arg("schema")
        .output()
        .expect("carry schema runs");
    assert!(output.status.success(), "carry schema failed");
    serde_json::from_slice(&output.stdout).expect("carry schema emits JSON")
}

#[test]
fn every_tool_is_an_object_schema_and_the_catalog_excludes_itself() {
    let catalog = catalog();
    let tools = catalog["data"]["tools"].as_array().expect("tools array");
    assert!(!tools.is_empty(), "the catalog is empty");

    for tool in tools {
        let name = tool["name"].as_str().expect("a tool has a name");
        assert!(!name.contains('-'), "`{name}` is not snake_case");
        assert_eq!(tool["input"]["type"], "object", "`{name}` input schema");
    }
    assert!(
        !tools.iter().any(|tool| tool["name"] == "schema"),
        "the catalog is not a tool"
    );
}

#[test]
fn the_data_verbs_are_all_in_the_catalog() {
    let catalog = catalog();
    let names: Vec<&str> = catalog["data"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    for wanted in [
        "claims", "deps", "context", "index", "fences", "rules", "cites", "nodes", "function",
        "shapes", "new",
    ] {
        assert!(
            names.contains(&wanted),
            "`{wanted}` is missing from the catalog"
        );
    }
}

#[test]
fn mutating_verbs_say_so() {
    let catalog = catalog();
    let tools = catalog["data"]["tools"].as_array().unwrap();
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        let mutates = tool["mutates"].as_bool().unwrap();
        match name {
            "claims" | "deps" | "context" | "index" | "fences" | "rules" | "cites" | "nodes"
            | "function" | "verify" => assert!(!mutates, "`{name}` is a read"),
            "write" | "transcribe" | "check" | "all" | "new" => {
                assert!(mutates, "`{name}` mutates")
            }
            _ => {}
        }
    }
}
