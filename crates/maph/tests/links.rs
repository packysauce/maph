//! Every relative link in the docs points at a file that exists.
//!
//! The crate was reorganised into folders — `src/rate.rs` became `src/analysis/rate.rs` — and sixty-four prose links
//! kept naming the old paths. Nothing noticed: `cargo build` does not read Markdown, and a broken link is a 404 in a
//! reader's browser rather than a compile error. This is the check that would have caught it.
//!
//! It resolves links the way a browser would, against the file's own directory, and it ignores anything inside a
//! fenced block, because those are examples of Markdown rather than links in it.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every Markdown file in the repository: the whole population, walked rather than listed, so a page added
/// anywhere is checked without anybody remembering it.
fn pages() -> Vec<PathBuf> {
    fn walk(directory: &Path, into: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if path.is_dir() {
                // build output and vendored checkouts are not documentation
                if name != "target" && name != ".git" && name != "node_modules" && name != ".lake" {
                    walk(&path, into);
                }
            } else if path.extension().is_some_and(|ext| ext == "md") {
                into.push(path);
            }
        }
    }
    let mut pages = Vec::new();
    walk(&root(), &mut pages);
    pages.sort();
    pages
}

/// Where a page's links are resolved from.
///
/// Normally its own directory. The one exception is a skill: `README.md` is a symlink to
/// `.github/skills/compiler-guided-proofs/SKILL.md`, so that text is read from the root *and* from its own folder —
/// and its links are written for the root. Both bases are tried, and a link fails only when neither has it.
fn bases(page: &Path) -> Vec<PathBuf> {
    let directory = page.parent().map(Path::to_path_buf).unwrap_or_default();
    let root = root();
    if page.starts_with(root.join(".github/skills")) {
        vec![directory, root]
    } else {
        vec![directory]
    }
}

/// The link targets on one page, skipping fenced blocks and anything that is not a file on disk.
fn targets(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let mut rest = line;
        while let Some(open) = rest.find("](") {
            let after = &rest[open + 2..];
            let Some(close) = after.find(')') else { break };
            let target = &after[..close];
            rest = &after[close..];
            // a URL, an anchor, or a mail link is not a file this repository can lose
            if target.starts_with("http")
                || target.starts_with('#')
                || target.starts_with("mailto:")
            {
                continue;
            }
            let target = target.split('#').next().unwrap_or(target);
            if target.is_empty() || target.contains("://") {
                continue;
            }
            found.push(target.to_string());
        }
    }
    found
}

#[test]
fn every_relative_link_in_the_docs_resolves() {
    let mut dangling = Vec::new();
    for page in pages() {
        let text = std::fs::read_to_string(&page).expect("a page to read");
        let from = bases(&page);
        for target in targets(&text) {
            if !from.iter().any(|base| base.join(&target).exists()) {
                let shown = page
                    .strip_prefix(root())
                    .unwrap_or(&page)
                    .to_string_lossy()
                    .to_string();
                dangling.push(format!("{shown}: {target}"));
            }
        }
    }
    assert!(
        dangling.is_empty(),
        "{} dangling link(s):\n{}",
        dangling.len(),
        dangling.join("\n")
    );
}

#[test]
fn the_targets_of_one_page_are_what_the_parser_finds() {
    // a parser that quietly finds nothing would pass the test above forever
    let text = "a [real](../crates/maph/src/lib.rs) one, an [anchor](#somewhere), \
                a [url](https://example.com/x), and a [lost](nowhere/at/all.md)";
    let found = targets(text);
    assert_eq!(
        found,
        vec!["../crates/maph/src/lib.rs", "nowhere/at/all.md"]
    );

    let fenced =
        "```markdown\n[not a link](../nowhere.rs)\n```\n[but this](../crates/maph/src/lib.rs)";
    assert_eq!(targets(fenced), vec!["../crates/maph/src/lib.rs"]);
}
