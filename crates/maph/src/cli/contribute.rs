//! `maph new`: the sticky note.
//!
//! Everything it writes is metadata and placement. It never invents mathematics: the body is either given or a panic,
//! and because `#[maph]` emits `const _: () = name();`, an unfilled slot fails the **build** rather than sitting
//! quiet. That is the whole contract -- a contribution you cannot forget to finish.
//!
//! The shapes come from [`super::shapes`]; this module adds the three things that are not the item: which module, which
//! subject, and which sheet route. It appends or inserts lines and never rewrites one.

use std::path::{Path, PathBuf};

use super::shapes::{Draft, Shape, all};

/// The subject markers, by the name a table shows and the type the attribute needs.
///
/// `Subject::ALL` carries the display strings; the marker type is a separate name for two of them ("Picture & tooling"
/// is `Picture`, "Proof machinery" is `Proofs`), so the pair is spelled here and a test holds it against `ALL`.
const MARKERS: [(&str, &str); 8] = [
    ("Numbers", "Numbers"),
    ("Number theory", "NumberTheory"),
    ("Algebra", "Algebra"),
    ("Analysis", "Analysis"),
    ("Geometry", "Geometry"),
    ("Units & physics", "UnitsPhysics"),
    ("Picture & tooling", "Picture"),
    ("Proof machinery", "Proofs"),
];

/// Is the name already a claim, sentence, function, type or tool?
fn exists(name: &str) -> bool {
    maph::registry::is_checked(name)
        || maph::registry::functions().any(|function| function.name == name)
        || maph::registry::types().any(|data_type| data_type.name == name)
        || maph::registry::tools().iter().any(|tool| tool.name == name)
}

/// The display name for a marker type, as `Subject::ALL` spells it.
fn display_of(marker: &str) -> Option<&'static str> {
    MARKERS
        .iter()
        .find(|(_, type_name)| *type_name == marker)
        .map(|(display, _)| *display)
}

/// The marker type for a subject the caller typed, ignoring case and the spaces in a display name.
fn marker_of(subject: &str) -> Option<&'static str> {
    let wanted: String = subject
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    MARKERS
        .iter()
        .find(|(display, type_name)| {
            let candidate: String = display
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
                .to_lowercase();
            candidate == wanted || type_name.to_lowercase() == wanted
        })
        .map(|(_, type_name)| *type_name)
}

/// The module holding the most claims of one subject, as `geometry/planes`.
fn dominant_module(display: &str) -> Option<String> {
    let mut counts: std::collections::BTreeMap<&str, usize> = Default::default();
    for claim in maph::registry::inventory::iter::<maph::registry::ClaimSpec>() {
        if claim.subject == Some(display) {
            *counts.entry(claim.module).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(module, _)| maph::query::module_path(module))
}

/// The subject most of a module's claims carry.
fn module_subject(path: &str) -> Option<String> {
    let mut counts: std::collections::BTreeMap<&str, usize> = Default::default();
    for claim in maph::registry::inventory::iter::<maph::registry::ClaimSpec>() {
        if maph::query::module_path(claim.module) == path {
            *counts
                .entry(claim.subject.unwrap_or("unassigned"))
                .or_default() += 1;
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(subject, _)| subject.to_string())
        .filter(|subject| subject != "unassigned")
}

/// The same shape, with the caller's name in it.
fn with_name(shape: &Shape, name: &str) -> Shape {
    match shape {
        Shape::Claim { .. } => Shape::Claim {
            name: name.to_string(),
        },
        Shape::Statement { .. } => Shape::Statement {
            name: name.to_string(),
        },
        Shape::Verdict { args, .. } => Shape::Verdict {
            name: name.to_string(),
            args: args.clone(),
        },
        Shape::Node {
            params, returns, ..
        } => Shape::Node {
            name: name.to_string(),
            params: params.clone(),
            returns: returns.clone(),
        },
        Shape::Marker { .. } => Shape::Marker {
            name: name.to_string(),
        },
        Shape::Product {
            left,
            right,
            output,
        } => Shape::Product {
            left: left.clone(),
            right: right.clone(),
            output: output.clone(),
        },
        Shape::Probe { .. } => Shape::Probe {
            name: name.to_string(),
        },
    }
}

/// Insert `pub mod <leaf>;` into a parent module file, in sorted position.
fn insert_mod(text: &str, leaf: &str) -> String {
    let declaration = format!("pub mod {leaf};");
    if text.contains(&declaration) {
        return text.to_string();
    }
    let mut out = String::new();
    let mut inserted = false;
    for line in text.lines() {
        if !inserted && let Some(rest) = line.strip_prefix("pub mod ") {
            let name = rest.trim_end_matches(';').trim();
            if name > leaf {
                out.push_str(&declaration);
                out.push('\n');
                inserted = true;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    if !inserted {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&declaration);
        out.push('\n');
    }
    out
}

fn patch(path: &Path, before: &str, after: &str) -> String {
    let _ = before;
    let mut out = String::new();
    out.push_str(&format!("--- {}\n+++ {}\n", path.display(), path.display()));
    for line in after.lines().filter(|line| !line.is_empty()) {
        let line: &str = line;
        if !before.lines().any(|had| had == line) {
            out.push_str(&format!("+{line}\n"));
        }
    }
    out
}

/// Scaffold one contribution.
pub fn new(
    shape: &str,
    name: &str,
    subject: Option<&str>,
    module: Option<&str>,
    body: Option<&str>,
    route: Option<&str>,
    dry_run: bool,
) -> Result<(), String> {
    let template = all()
        .into_iter()
        .find(|candidate| candidate.key() == shape)
        .ok_or_else(|| {
            format!(
                "no shape is called `{shape}`; try one of {}",
                all().iter().map(Shape::key).collect::<Vec<_>>().join(", ")
            )
        })?;

    if matches!(template, Shape::Node { .. }) {
        return Err(
            "a node's shape is its body; `maph shapes node --skeleton` prints the signature"
                .to_string(),
        );
    }
    if matches!(template, Shape::Product { .. }) {
        return Err(
            "a product needs two sides and an output; `maph shapes product --skeleton` prints it"
                .to_string(),
        );
    }
    if matches!(template, Shape::Probe { .. }) {
        return Err(
            "a probe's axis is its const parameters and its oracle is a body; `maph shapes probe --skeleton` prints both"
                .to_string(),
        );
    }
    let identifier = !name.is_empty()
        && name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !identifier {
        return Err(format!("`{name}` is not a Rust identifier"));
    }
    if exists(name) {
        return Err(format!("`{name}` is already registered"));
    }

    let wants_subject = matches!(
        template,
        Shape::Claim { .. } | Shape::Verdict { .. } | Shape::Node { .. }
    );
    let marker = match subject {
        Some(subject) => Some(marker_of(subject).ok_or_else(|| {
            format!(
                "no subject is called `{subject}`; try one of {}",
                maph::subject::ALL.join(", ")
            )
        })?),
        None => None,
    };

    let module = match module {
        Some(module) => module.trim_matches('/').to_string(),
        None => {
            let display = match marker {
                Some(marker) => display_of(marker).map(str::to_string),
                None => None,
            };
            display
                .as_deref()
                .and_then(dominant_module)
                .ok_or_else(|| {
                    format!(
                        "which module? pass --module (e.g. geometry/planes); subjects: {}",
                        maph::subject::ALL.join(", ")
                    )
                })?
        }
    };
    if module.contains("..") {
        return Err("--module cannot leave crates/maph/src".to_string());
    }

    let marker = match (marker, wants_subject) {
        (Some(marker), _) => marker.to_string(),
        (None, true) => module_subject(&module).and_then(|display| marker_of(&display).map(str::to_string)).ok_or_else(|| {
            format!(
                "which subject? `{module}` has no registered claims to infer it from; one of {}",
                maph::subject::ALL.join(", ")
            )
        })?,
        (None, false) => String::new(),
    };

    let item = with_name(&template, name).draft(&Draft {
        subject: &marker,
        // An unfilled body is a panic, not a comment: `#[maph]` evaluates it in a `const`, so the build fails with the
        // message rather than with a type error pointing at a placeholder.
        body: Some(body.unwrap_or("panic!(\"TODO: the statement, as arithmetic\")")),
    });

    // The grammer's own reader, before anything is written: a scaffold the macro would refuse is refused here,
    // where the message can say which shape and why, instead of at the next build.
    maph_args::check_attribute(&item).map_err(|why| {
        format!("`maph new {shape} {name}` would write an item the macro refuses: {why}")
    })?;

    let target = PathBuf::from(format!("crates/maph/src/{module}.rs"));
    let before = std::fs::read_to_string(&target).unwrap_or_default();
    if before.contains(&format!("fn {name}")) || before.contains(&format!("struct {name}")) {
        return Err(format!(
            "`{name}` is already written in {}",
            target.display()
        ));
    }

    let mut writes: Vec<(PathBuf, String)> = Vec::new();
    if before.is_empty() {
        // a new module: create the file and declare it in its parent
        let (parent_dir, leaf) = match module.rsplit_once('/') {
            Some((parent, leaf)) => (format!("crates/maph/src/{parent}"), leaf.to_string()),
            None => ("crates/maph/src".to_string(), module.clone()),
        };
        let parent_file = PathBuf::from(format!("{parent_dir}/mod.rs"));
        let parent_before = std::fs::read_to_string(&parent_file).unwrap_or_default();
        writes.push((parent_file, insert_mod(&parent_before, &leaf)));
        writes.push((target.clone(), format!("{item}\n")));
    } else {
        writes.push((target.clone(), format!("{before}\n\n{item}\n")));
    }

    let mut notes = Vec::new();
    if let Some(route) = route {
        if !matches!(route, "typing" | "numbers") && !route.starts_with("bounded ") {
            return Err(format!(
                "`{route}` is not a route; use typing, numbers, or `bounded <N>`"
            ));
        }
        let sheet = Path::new("sources/claims.txt");
        let before = std::fs::read_to_string(sheet).unwrap_or_default();
        writes.push((sheet.to_path_buf(), format!("{before}\n{name} : {route}\n")));
    } else {
        notes.push(format!(
            "no route: `maph check` will refuse `{name}` by name until sources/claims.txt carries one"
        ));
    }
    if matches!(template, Shape::Claim { .. }) {
        notes.push(
            "the struct form is the retired one; `statement` or `verdict` is what new work uses"
                .to_string(),
        );
    }
    if body.is_none() {
        notes.push(
            "the body is a panic, so the build fails until the statement is written -- that is the point"
                .to_string(),
        );
    }

    if dry_run {
        for (path, after) in &writes {
            let before = std::fs::read_to_string(path).unwrap_or_default();
            print!("{}", patch(path, &before, after));
        }
        for note in notes {
            println!("note: {note}");
        }
        return Ok(());
    }

    for (path, text) in writes {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        std::fs::write(&path, text).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    println!("scaffolded {name} in {}", target.display());
    for note in notes {
        println!("note: {note}");
    }
    Ok(())
}
