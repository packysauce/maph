//! The declared layer order, checked rather than remembered.
//!
//! `lib.rs` says what each domain is: `number` closes, `structure` holds the carriers, `analysis` brackets,
//! `geometry` refuses to evaluate, `logic` is what a claim is made of, and `pipeline` is what leaves the crate.
//! That sentence is only true while nothing imports upward — and before this test, four edges did.
//!
//! The check reads the source, strips comments (so a doc link is not a dependency), and asserts that every
//! `crate::<domain>` reference runs **downward**. A handful of vocabulary modules are **leaves**: they carry a
//! marker trait or a sentence and no computation, so they may be imported from any rank, and they must not
//! acquire a domain edge of their own.
//!
//! `PENDING` is the debt list. Each entry names the seam move that removes it, and the test fails both when a
//! new edge crosses the order and when a `PENDING` entry no longer describes anything — a whitelist that
//! outlives its violation is the same lie as a passing check that cannot fail.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Every unit and the rank it sits at. A unit may import only from a **lower** rank.
const DOMAINS: &[(&str, u8)] = &[
    ("number", 0),
    ("ir", 0),
    ("structure", 1),
    ("analysis", 2),
    ("geometry", 3),
    ("logic", 2),
    ("statistics", 3),
    ("gl", 3),
    ("operators", 4),
    ("rewrite", 5),
    ("search", 7),
    ("pipeline", 7),
    ("query", 7),
    ("cli", 8),
    // The map of the domains names all of them, so it sits above all of them.
    ("rungs", 9),
];

/// Edges that still point upward, one row per (unit, domain) pair: **how many** references cross, why they are
/// there, and what would remove them.
///
/// This is a burn-down with a dial rather than a switch. A new crossing fails the test, and so does **any change in
/// a count** — a pair that gained one is new debt, and one that lost one means the row is stale and the number
/// should come down. That is what makes partial progress visible: moving `Frac` out of `analysis` took `number ->
/// analysis` from 15 to 10 without emptying the pair.
const CROSSING: &[(&str, &str, usize, &str)] = &[
    (
        "analysis",
        "logic",
        2,
        "`expr` and `formula`: analysis writes its propositions in the symbol language",
    ),
    (
        "logic",
        "analysis",
        1,
        "`moment`: the registry's arithmetic vocabulary",
    ),
    (
        "number",
        "analysis",
        3,
        "`leibniz` and `limit`: the number tower borrows the analytic names for its claims",
    ),
    (
        "number",
        "logic",
        3,
        "`foundation` and `typed`: the proof vocabulary the fixed-width numbers are described in",
    ),
    (
        "number",
        "structure",
        3,
        "`character`, `kronecker`, `rotor`: the number tower speaks in carriers",
    ),
    (
        "structure",
        "pipeline",
        1,
        "`pipeline`, `forage`, `handoff`: a carrier builds a picture",
    ),
];

/// Vocabulary modules: a trait, a sentence, a citation. Importable anywhere, and dependency-free themselves.
const LEAVES: &[&str] = &["subject", "citation", "defined", "claims"];

/// Modules anyone may call, at any rank: the crate **reflecting on itself**.
///
/// The registry is a link-time census — `markers()`, `products()`, `functions()` — and a census that says "every
/// unit has a marker" has to see every unit, so it cannot live below them. A domain reading it is asking the crate
/// about itself, which is reflection rather than dependency. The registry's **own** imports are still counted: a
/// reflection that reached upward would be a real cycle, and the pair would appear on the list.
///
/// This is an exemption for the *caller*, not for the callee.
const REFLECTION: &[&str] = &["registry"];

/// Submodule names two domains both export, so `crate::<name>` does not say which one is meant.
///
/// The three are real: `crate::zeta` resolves through `pub use analysis::*` to the analytic module, and
/// `crate::gl::zeta` names the shader one. `quaternion` splits between the carrier and its shader body, and
/// `bonnet` between the geometry claim and its picture. A new collision is a naming decision, so the test
/// fails on one rather than guessing.
const AMBIGUOUS: &[&str] = &["bonnet", "quaternion", "zeta"];

/// Every `pub mod X;` a domain declares, so `crate::gauss` is attributed to `structure` and not ignored.
fn submodules(source: &Path) -> BTreeMap<String, Vec<&'static str>> {
    let mut found: BTreeMap<String, Vec<&'static str>> = BTreeMap::new();
    for (domain, _) in DOMAINS {
        // Every `mod.rs` under the domain, not just its own: `number/circle/symbol.rs` declares `symbol`, and a
        // scan that stopped at the top level would stop seeing `crate::symbol::…` from any domain at all — a check
        // that cannot fail, which is the one thing this gate exists to avoid.
        let mut manifests = Vec::new();
        every_mod_file(&source.join(domain), &mut manifests);
        for manifest in manifests {
            let Ok(text) = fs::read_to_string(&manifest) else {
                continue;
            };
            submodules_of(&text, domain, &mut found);
        }
    }
    found
}

fn every_mod_file(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            every_mod_file(&path, out);
        } else if path.file_name().is_some_and(|name| name == "mod.rs") {
            out.push(path);
        }
    }
}

fn submodules_of(
    text: &str,
    domain: &'static str,
    found: &mut BTreeMap<String, Vec<&'static str>>,
) {
    for line in text.lines() {
        let line = code_of(line).trim();
        let Some(rest) = line.strip_prefix("pub mod ") else {
            continue;
        };
        let Some(name) = rest.strip_suffix(';') else {
            continue;
        };
        let name = name.trim();
        if !name.is_empty() {
            found.entry(name.to_string()).or_default().push(domain);
        }
    }
}

/// The domain a `crate::name` belongs to: the name itself, or the one domain that declares it.
fn domain_of(name: &str, modules: &BTreeMap<String, Vec<&'static str>>) -> Option<&'static str> {
    if let Some((domain, _)) = DOMAINS.iter().find(|(domain, _)| *domain == name) {
        return Some(domain);
    }
    if LEAVES.contains(&name) || AMBIGUOUS.contains(&name) {
        return None;
    }
    let owners = modules.get(name)?;
    (owners.len() == 1).then_some(owners[0])
}

fn rank(unit: &str) -> Option<u8> {
    DOMAINS
        .iter()
        .find(|(name, _)| *name == unit)
        .map(|(_, rank)| *rank)
}

fn is_leaf(unit: &str) -> bool {
    LEAVES.contains(&unit)
}

/// Which unit a file belongs to: its top-level directory, or its own name for a root file.
fn unit_of(path: &Path, source: &Path) -> String {
    let relative = path.strip_prefix(source).expect("a file under src");
    let first = relative
        .components()
        .next()
        .expect("a component")
        .as_os_str()
        .to_string_lossy()
        .into_owned();
    if relative.components().count() > 1 {
        first
    } else {
        path.file_stem()
            .expect("a stem")
            .to_string_lossy()
            .into_owned()
    }
}

fn every_source(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("readable directory") {
        let path = entry.expect("a dirent").path();
        if path.is_dir() {
            every_source(&path, out);
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            out.push(path);
        }
    }
}

/// The line's code, with its comment removed. A `//` inside a string literal is not a comment.
fn code_of(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut quoted = false;
    let mut index = 0;
    while index + 1 < bytes.len() {
        match bytes[index] {
            b'"' if index == 0 || bytes[index - 1] != b'\\' => quoted = !quoted,
            b'/' if !quoted && bytes[index + 1] == b'/' => return &line[..index],
            _ => {}
        }
        index += 1;
    }
    line
}

/// The `crate::target` identifiers on one line of code.
fn targets(line: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("crate::") {
        let after = &rest[at + "crate::".len()..];
        let end = after
            .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
            .unwrap_or(after.len());
        if end > 0 {
            found.push(&after[..end]);
        }
        rest = &after[end..];
    }
    found
}

#[test]
fn every_domain_imports_downward() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    every_source(&source, &mut files);
    assert!(files.len() > 100, "the walk found {} files", files.len());

    let modules = submodules(&source);
    // A collision the list above does not name is a new naming decision, not a silent ambiguity.
    let collision: Vec<&str> = modules
        .iter()
        .filter(|(_, owners)| owners.len() > 1)
        .map(|(name, _)| name.as_str())
        .collect();
    let mut expected: Vec<&str> = AMBIGUOUS.to_vec();
    expected.sort_unstable();
    assert_eq!(
        collision, expected,
        "the ambiguous submodule names changed; decide which domain each `crate::` path means"
    );

    let mut crossings: Vec<(String, String, String)> = Vec::new();

    // A leaf's own edges, so a vocabulary module cannot quietly grow a computation.
    let mut leaf_edges: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();

    for path in &files {
        let unit = unit_of(path, &source);
        let text = fs::read_to_string(path).expect("a source file");
        for (index, line) in text.lines().enumerate() {
            for target in targets(code_of(line)) {
                if target == unit {
                    continue;
                }
                if is_leaf(&unit) && domain_of(target, &modules).is_some() {
                    leaf_edges
                        .entry(LEAVES.iter().find(|leaf| **leaf == unit).expect("a leaf"))
                        .or_default()
                        .insert(target.to_string());
                }
                if REFLECTION.contains(&target) {
                    continue;
                }
                let Some(target_domain) = domain_of(target, &modules) else {
                    continue;
                };
                if target_domain == unit {
                    // Inside one domain, the module graph is its own business.
                    continue;
                }
                let (Some(here), Some(there)) = (rank(&unit), rank(target_domain)) else {
                    continue;
                };
                if there < here {
                    continue;
                }
                crossings.push((
                    unit.clone(),
                    format!("{target} ({target_domain})"),
                    format!(
                        "{}:{}",
                        path.strip_prefix(&source).expect("under src").display(),
                        index + 1
                    ),
                ));
            }
        }
    }

    let mut found: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (from, to, _) in &crossings {
        let domain = to
            .rsplit_once('(')
            .map(|(_, rest)| rest.trim_end_matches(')'))
            .unwrap_or("");
        *found.entry((from.clone(), domain.to_string())).or_default() += 1;
    }
    let listed: BTreeMap<(String, String), usize> = CROSSING
        .iter()
        .map(|(from, to, count, _)| ((from.to_string(), to.to_string()), *count))
        .collect();
    let mut drifted: Vec<String> = Vec::new();
    for (pair, count) in &found {
        match listed.get(pair) {
            None => drifted.push(format!("  new      {} -> {} ({count})", pair.0, pair.1)),
            Some(listed) if listed != count => drifted.push(format!(
                "  changed  {} -> {}: listed {listed}, found {count}",
                pair.0, pair.1
            )),
            Some(_) => {}
        }
    }
    for (pair, listed) in &listed {
        if !found.contains_key(pair) {
            drifted.push(format!(
                "  healed   {} -> {} (listed {listed})",
                pair.0, pair.1
            ));
        }
    }
    if std::env::var("MAPH_LAYERS_REPORT").is_ok() {
        for (from, to, at) in &crossings {
            eprintln!("EDGE {from} -> {to} ({at})");
        }
    }
    assert!(
        drifted.is_empty(),
        "the crossings changed; update CROSSING:\n{}",
        drifted.join("\n")
    );
    assert!(
        leaf_edges.is_empty(),
        "a vocabulary module grew a dependency: {leaf_edges:?}"
    );
}
