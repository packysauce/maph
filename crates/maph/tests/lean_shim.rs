//! The Lean shim consumes the serialized `Expr` graph and asks the kernel to accept a declaration.
//!
//! Lean is not a build dependency of the crate. When the pinned toolchain is available (for example through `elan`),
//! this test runs the real `lean --run`; otherwise it reports the skip and returns.

use std::path::PathBuf;
use std::process::Command;

use maph::formula::Graph;
use maph::lean_expr::to_expr;

const REFLEXIVE: Graph<'static> = maph_macros::formula!(forall n, n = n);

fn lean() -> Option<PathBuf> {
    if let Ok(home) = std::env::var("HOME") {
        let candidate = PathBuf::from(home).join(".elan/bin/lean");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let candidate = PathBuf::from("lean");
    Command::new(&candidate)
        .arg("--version")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|_| candidate)
}

#[test]
fn the_lean_shim_checks_the_expr_graph() {
    let Some(lean) = lean() else {
        eprintln!("skipping the Lean shim: `lean` is not installed");
        return;
    };

    let json = to_expr(&REFLEXIVE)
        .expect("the statement is serializable")
        .to_json()
        .expect("the graph serializes");
    let path = std::env::temp_dir().join(format!("maph-lean-expr-{}.json", std::process::id()));
    std::fs::write(&path, json).expect("write the graph");

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let shim = root.join("lean/sources/ExprShim.lean");
    let output = Command::new(lean)
        .arg("--run")
        .arg(&shim)
        .arg(&path)
        .output()
        .expect("run lean");
    let _ = std::fs::remove_file(&path);

    assert!(
        output.status.success(),
        "lean failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("checked: Statement"),
        "lean did not check the declaration: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}
