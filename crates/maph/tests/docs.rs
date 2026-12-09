//! Every `cargo run -p X` in the docs names a package that can actually run.
//!
//! `docs/about.md` told a newcomer to start with `two_plus_two` four times, and the crate did not exist — the
//! command failed with "package(s) `two_plus_two` not found in workspace". A runnable line is a claim about the
//! tree, so something has to read it.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the workspace root")
}

/// Whether a package directory holds a binary: `src/main.rs`, or a named one under `src/bin/`.
fn has_binary(root: &Path, dir: &str, name: &str) -> bool {
    let package = root.join(dir).join(name);
    package.join("src/main.rs").is_file()
        || package
            .join("src/bin")
            .join(name)
            .with_extension("rs")
            .is_file()
}

#[test]
fn every_run_instruction_names_a_package_with_a_binary() {
    let root = root();
    let manifest =
        std::fs::read_to_string(root.join("Cargo.toml")).expect("the workspace manifest");
    let members: Vec<&str> = manifest
        .lines()
        .filter_map(|line| {
            let line = line.trim().trim_end_matches(',');
            line.strip_prefix('"')
                .and_then(|rest| rest.strip_suffix('"'))
        })
        .collect();

    let mut checked = 0usize;
    let mut broken: Vec<String> = Vec::new();
    let mut silent: Vec<String> = Vec::new();

    let mut docs: Vec<PathBuf> = std::fs::read_dir(root.join("docs"))
        .expect("docs/")
        .map(|entry| entry.expect("a docs entry").path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("md"))
        .collect();
    docs.sort();

    for path in &docs {
        let text = std::fs::read_to_string(path).expect("a doc");
        let mentions = text.matches("cargo run -p ").count();
        let mut here = 0usize;
        for line in text.lines() {
            let Some(at) = line.find("cargo run -p ") else {
                continue;
            };
            let rest = &line[at + "cargo run -p ".len()..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            assert!(
                !name.is_empty(),
                "a run instruction with no package name in {path:?}"
            );
            here += 1;
            checked += 1;

            let member = members
                .iter()
                .any(|m| *m == format!("examples/{name}") || *m == format!("crates/{name}"));
            if !member
                || !(has_binary(&root, "examples", &name) || has_binary(&root, "crates", &name))
            {
                broken.push(format!("{name}  (member: {member}) in {}", path.display()));
            }
        }
        if mentions > 0 && here == 0 {
            silent.push(format!("{}", path.display()));
        }
    }

    assert!(
        checked > 0,
        "found no run instructions, so this checked nothing"
    );
    assert!(
        silent.is_empty(),
        "these docs mention `cargo run -p` but nothing parsed out of them: {silent:?}"
    );
    assert!(
        broken.is_empty(),
        "{} run instruction(s) name a package that is not a member with a binary:\n  {}",
        broken.len(),
        broken.join("\n  ")
    );
}
