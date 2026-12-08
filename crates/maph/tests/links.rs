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

/// Every file whose links are checked: the README and the docs, as one population with no list to maintain.
fn pages() -> Vec<PathBuf> {
    let root = root();
    let mut pages = Vec::new();
    let readme = root.join("README.md");
    if readme.is_file() {
        pages.push(readme);
    }
    let docs = root.join("docs");
    let mut entries: Vec<PathBuf> = std::fs::read_dir(&docs)
        .expect("docs/")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    entries.sort();
    pages.extend(entries);
    pages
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
        let directory = page.parent().expect("a page has a directory");
        for target in targets(&text) {
            let path = directory.join(&target);
            if !path.exists() {
                dangling.push(format!(
                    "{}: {target}",
                    page.file_name().unwrap_or_default().to_string_lossy()
                ));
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
