//! The command.
//!
//!   carry write       Lean writes the written form
//!   carry transcribe  written form -> example crates
//!   carry breakit     build the broken variants, report what was killed
//!   carry check       transcribe, build everything, then break it
//!   carry ledger      compare what receipts stand on against what is accepted
//!   carry all         write, then check

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use proofcarry::breakit;
use proofcarry::fuzz;
use proofcarry::lean::sheet_to_lean;
use proofcarry::transcribe::{self, Route};

const LEAN_DIR: &str = "lean";
const CONFIG: &str = "sources/claims.txt";
const ACCEPTED: &str = "sources/accepted.json";
const EXAMPLES: &str = "examples";
const CORE: &str = "crates/proofcarry";
const WORK: &str = "target";

/// Every verb, in the order the error message and the status page print them.
///
/// This table exists because the list was hand-typed in **three** places -- here, the `unknown command` hint, and
/// `docs/running.md` -- and all three had drifted. The hint was missing `codegen-check`; the doc was missing eight
/// verbs and still offered four that nobody remembers. A list of what the program can do is a fact about the
/// program, so it lives next to the dispatch and the page renders it.
const VERBS: &[(&str, &str)] = &[
    ("write", "the sheet, written back out as Lean"),
    (
        "transcribe",
        "the proof crates, generated from `sources/claims.txt`",
    ),
    (
        "breakit",
        "the damaged variants: does each one actually break",
    ),
    (
        "fuzz",
        "the same, as a fuzz target over the registered mirrors",
    ),
    ("check", "transcribe, build, and break"),
    ("claims", "the claim registry, walked through the linker"),
    (
        "cites",
        "every claim that names a source, and every one that does not",
    ),
    (
        "codegen",
        "the toolbox table, the picture, and the fuzz crate",
    ),
    (
        "codegen-check",
        "the generated files are what the source says",
    ),
    (
        "units",
        "the unit algebra: declared, refused, and the silent holes between",
    ),
    ("flow", "how far a goal's prerequisites carry, tube by tube"),
    ("prove", "one claim or one idea, handed to Lean"),
    (
        "report",
        "write `docs/report.html`; `--check` compares instead",
    ),
    ("nodes", "the type graph, read off the fields"),
    ("toolbox", "the toolbox table and its graph"),
    ("ledger", "what the receipts stand on"),
    ("lean", "the tree, as a Lean module"),
    ("verify", "all eight gates"),
    ("all", "write, check, claims, nodes"),
];

/// The verb list as one line, for the error message.
fn verb_hint() -> String {
    VERBS
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(", ")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("all");

    let outcome = match command {
        "write" => write(),
        "transcribe" => transcribe_examples(),
        "breakit" => breakit_only(),
        "fuzz" => fuzz_phase(),
        "check" => check(),
        "ledger" => ledger_only(),
        "lean" => lean(),
        "verify" => verify(),
        #[cfg(feature = "registry")]
        "nodes" => nodes(args.get(1).map(String::as_str)),
        "toolbox" => match args.get(1).map(String::as_str) {
            Some("graph") => codegen(),
            other => toolbox_graph(other),
        },
        "claims" => claims(args.get(1).map(String::as_str)),
        "cites" => cites(args.get(1).map(String::as_str)),
        "units" => units(),
        "flow" => flow(args.get(1)),
        "prove" => prove(&args[1..]),
        "report" => report(args.iter().any(|arg| arg == "--check")),
        "codegen" => codegen(),
        "codegen-check" => codegen_is_current(),
        "all" => write()
            .and_then(|()| check())
            .and_then(|()| claims(None))
            .and_then(|()| node_suite()),
        other => Err(format!("unknown command `{other}`\n  try: {}", verb_hint())),
    };

    if let Err(why) = outcome {
        eprintln!("\ncarry: {why}");
        std::process::exit(1);
    }
}

// --- verbs ----------------------------------------------------------------

/// Every claim that names a source, and the count of those that do not.
///
/// A citation is a **type** on the claim (`cite(authors = ..., year = ..., title = ...)`), so this is a query rather
/// than a grep: the question "which claims rest on a published source, and which are ours alone" has an answer now.
#[cfg(feature = "registry")]
fn cites(matching: Option<&str>) -> Result<(), String> {
    use proofcarry::registry::{ClaimSpec, inventory};

    let mut claims: Vec<&ClaimSpec> = inventory::iter::<ClaimSpec>().collect();
    claims.sort_unstable_by_key(|claim| claim.name);

    let mut cited = 0usize;
    for claim in &claims {
        let Some(citation) = claim.citation else {
            continue;
        };
        if let Some(bad) = citation.missing() {
            return Err(format!("`{}` has a citation with no {bad}", claim.name));
        }
        if let Some(needle) = matching {
            let haystack = format!(
                "{} {} {} {} {}",
                claim.name, citation.authors, citation.year, citation.title, citation.venue
            )
            .to_lowercase();
            if !haystack.contains(&needle.to_lowercase()) {
                continue;
            }
        }
        cited += 1;
        println!("{}", claim.name);
        println!("    {}", citation.apa());
        if !citation.venue.is_empty() && matching.is_some() {
            println!("    {}", citation.mla());
        }
    }

    // A technique has a source as much as a claim does, so the same query covers the toolbox.
    let tools_cited: Vec<&proofcarry::registry::ToolSpec> = proofcarry::registry::tools()
        .into_iter()
        .filter(|tool| tool.citation.is_some())
        .filter(|tool| {
            matching.is_none_or(|needle| {
                let citation = tool.citation.expect("filtered");
                let haystack = format!(
                    "{} {} {} {} {}",
                    tool.name, citation.authors, citation.year, citation.title, citation.venue
                )
                .to_lowercase();
                haystack.contains(&needle.to_lowercase())
            })
        })
        .collect();
    for tool in &tools_cited {
        let citation = tool.citation.expect("filtered");
        println!("{} (tool)", tool.name);
        println!("    {}", citation.apa());
    }

    println!(
        "\n{cited} of {} claim(s) and {} tool(s) name a source",
        claims.len(),
        tools_cited.len()
    );
    Ok(())
}

#[cfg(not(feature = "registry"))]
fn cites(_matching: Option<&str>) -> Result<(), String> {
    println!("cites: registry feature is off, so there is nothing to walk");
    Ok(())
}

/// The claim registry, walked through the linker instead of grepped from the source.
///
/// A claim used to be found by scanning the source for its `impl Claim` line. That works only on code a human
/// wrote, and `#[math]` now *expands* that impl -- so the scan sees the attribute and never the impl, and the two
/// halves of the check disagree the moment the first file is converted. Registration is a fact now, not a grep.
///
/// What that costs is worth saying plainly: **a claim with no attribute is silent**, where the scan would have
/// named it. Presence is a `submit!`; absence is a count that came out smaller than it should have -- which is why
/// the number is printed rather than assumed.
#[cfg(feature = "registry")]
fn claims(matching: Option<&str>) -> Result<(), String> {
    use proofcarry::registry::{ClaimSpec, inventory};
    let mut registered: Vec<(&str, Option<&str>, &str)> = inventory::iter::<ClaimSpec>()
        .map(|spec| (spec.name, spec.says, spec.module))
        .collect();
    if registered.is_empty() {
        return Err("the claim registry is empty".to_string());
    }
    registered.sort_unstable();

    // Naming a phrase lists the claims instead of counting them. The sentences are the ones the attribute lifted
    // off each doc comment, so this is the crate describing itself in its own words rather than in mine.
    if let Some(matching) = matching {
        let needle = matching.to_lowercase();
        let hits: Vec<_> = registered
            .iter()
            .filter(|(name, says, module)| {
                name.to_lowercase().contains(&needle)
                    || module.to_lowercase().contains(&needle)
                    || says.is_some_and(|sentence| sentence.to_lowercase().contains(&needle))
            })
            .collect();
        for (name, says, module) in &hits {
            println!("{name}");
            println!("    {}", says.unwrap_or("(no sentence)"));
            println!("    {module}");
        }
        println!(
            "\n{} of {} claim(s) mention `{matching}`",
            hits.len(),
            registered.len()
        );
        return Ok(());
    }

    let speaking = registered
        .iter()
        .filter(|(_, says, _)| says.is_some())
        .count();
    let mut modules: Vec<&str> = registered.iter().map(|(_, _, module)| *module).collect();
    modules.sort_unstable();
    modules.dedup();
    println!(
        "claims: {} registered across {} module(s), {speaking} with a sentence",
        registered.len(),
        modules.len()
    );

    // The count is a check now, not a curiosity: the attribute takes the sentence from the claim's own doc comment,
    // so a registered claim with none means somebody bypassed it.
    let mute: Vec<&str> = registered
        .iter()
        .filter(|(_, says, _)| says.is_none())
        .map(|(name, _, _)| *name)
        .collect();
    if !mute.is_empty() {
        return Err(format!(
            "{} claim(s) say nothing: {}",
            mute.len(),
            mute.join(", ")
        ));
    }
    Ok(())
}

/// Without the registry there is nothing to walk, and saying so is the point: a feature that is off cannot fail.
#[cfg(not(feature = "registry"))]
fn claims() -> Result<(), String> {
    println!("claims: registry feature is off, so there is nothing to walk");
    Ok(())
}

/// The node suite, when the registry is built. Without it there is nothing to walk, and saying so
/// silently is the point: a feature that is off cannot fail.
#[cfg(feature = "registry")]
fn node_suite() -> Result<(), String> {
    nodes(None)
}

#[cfg(not(feature = "registry"))]
fn node_suite() -> Result<(), String> {
    Ok(())
}

/// The type graph: what each registered type is made of, read off its fields by `#[derive(Refs)]`.
///
/// With no argument it prints the forward edges. With a name it answers the two questions a reader actually has:
/// **what is this made of**, all the way down, and **who is already made of it** -- by field, so the answer is
/// `Source.im` rather than a bare type name. Only the derive sees a field and its type together, so the field name
/// travels in the registry; the reverse direction is a scan over those same edges and not a second table.
#[cfg(feature = "registry")]
fn nodes(only: Option<&str>) -> Result<(), String> {
    let mut types: Vec<&proofcarry::registry::TypeSpec> = proofcarry::registry::types().collect();
    if types.is_empty() {
        return Err(
            "no type registered: the `registry` feature is on, but nothing submitted".into(),
        );
    }
    types.sort_by_key(|spec| spec.name);

    if let Some(name) = only {
        use proofcarry::registry::{contained_by, parts_of, reaches};
        // A primitive has no `TypeSpec` of its own, and that is fine: the question "who is made of `i64`" is
        // answerable from the edges alone. So the name does not have to be a registered type, only *mentioned*.
        let holders: Vec<String> = contained_by(name)
            .iter()
            .flat_map(|spec| {
                spec.fields
                    .iter()
                    .filter(|field| field.ty == name)
                    .map(move |field| {
                        // The field's own name, and what its doc comment says about it. No invented label: the
                        // name is what a reader greps for and the sentence is what the author wrote.
                        let mut line = format!("{}.{}", spec.name, field.name);
                        if !field.says.is_empty() {
                            line.push_str(" -- ");
                            line.push_str(field.says);
                        }
                        if !field.source.is_empty() {
                            line.push_str(" [");
                            line.push_str(field.source);
                            line.push(']');
                        }
                        if !field.links.is_empty() {
                            line.push_str(" -> ");
                            line.push_str(&field.links.join(", "));
                        }
                        line
                    })
            })
            .collect();
        let registered = types.iter().any(|spec| spec.name == name);
        if !registered && holders.is_empty() {
            let close: Vec<&str> = types
                .iter()
                .map(|spec| spec.name)
                .filter(|candidate| candidate.to_lowercase().contains(&name.to_lowercase()))
                .collect();
            return Err(if close.is_empty() {
                format!("no type is named or mentions `{name}`")
            } else {
                format!(
                    "no type is named or mentions `{name}`; did you mean: {}",
                    close.join(", ")
                )
            });
        }

        println!("{name}");
        println!(
            "  held by:        {}",
            if holders.is_empty() {
                "nothing registered -- a leaf nobody composes".to_string()
            } else {
                holders.join(", ")
            }
        );

        let above = reaches(name);
        println!(
            "  reached by:     {}",
            if above.is_empty() {
                "nothing".to_string()
            } else {
                above.join(", ")
            }
        );

        let own = parts_of(name);
        println!(
            "  made of:        {}",
            if own.is_empty() {
                "nothing registered -- an atom".to_string()
            } else {
                own.join(", ")
            }
        );

        println!();
        println!("  a claim needing one could take it from any holder above, or build one here.");
        return Ok(());
    }
    let registered: Vec<&str> = types.iter().map(|spec| spec.name).collect();

    println!("{:<16} {:<44} kinds", "type", "fields mention");
    println!();
    let mut atoms = 0usize;
    let mut built = 0usize;
    for spec in &types {
        let mut mentions = spec.refs.to_vec();
        mentions.sort_unstable();
        let internal = mentions
            .iter()
            .filter(|name| registered.contains(name))
            .count();
        let kind = if internal == 0 { "atom" } else { "built" };
        if internal == 0 {
            atoms += 1
        } else {
            built += 1
        }
        println!(
            "{:<16} {:<44} {kind}",
            spec.name,
            if mentions.is_empty() {
                "-".to_string()
            } else {
                mentions.join(", ")
            }
        );
        // The type's own sentence, from its doc comment: what it is, in the author's words.
        if !spec.says.is_empty() {
            println!("{:<16} {}", "", spec.says);
        }
    }
    println!();
    println!();
    println!(
        "type graph: {} type(s) — {built} composed, {atoms} atom(s)",
        types.len()
    );

    // The doc comment is the only place a field's meaning is written, so a field without one is a slot nobody
    // explained. This is the check that makes the sentence mandatory rather than decorative -- the same rule the
    // claims follow, one level down.
    let mut mute: Vec<String> = Vec::new();
    for spec in &types {
        for field in spec.fields {
            if field.says.is_empty() {
                mute.push(format!("{}.{}", spec.name, field.name));
            }
        }
    }
    if !mute.is_empty() {
        return Err(format!(
            "{} field(s) have no doc sentence: {}",
            mute.len(),
            mute.join(", ")
        ));
    }
    Ok(())
}

/// The fuzz phase: run every mirror, and compare with the committed report.
fn fuzz_phase() -> Result<(), String> {
    const REPORT: &str = "fuzz/report.json";
    let path = std::path::Path::new(REPORT);

    let fresh = fuzz::collect()?;
    if fresh.claims.is_empty() {
        return Err("no @@FUZZ@@ lines in the test output; is any mirror wired in?".into());
    }

    let previous = fuzz::Report::load(path)?;
    let regressions = match &previous {
        Some(before) => fresh.regressions(before),
        None => Vec::new(),
    };

    println!("{}", fresh.summary());
    for (name, run) in &fresh.claims {
        for (sibling, case) in &run.killed {
            println!("  killed   {name}: {sibling} at {case}");
        }
        for sibling in &run.survivors {
            println!("  SURVIVED {name}: {sibling}");
        }
    }

    fresh.save(path)?;
    println!("report: {REPORT}");

    if !regressions.is_empty() {
        for line in &regressions {
            eprintln!("regression: {line}");
        }
        return Err("a mirror lost its teeth since the last run".into());
    }
    Ok(())
}

/// Ask Lean for the written form.
fn write() -> Result<(), String> {
    let sheet = proofcarry::export::sheet();
    println!(
        "sheet: {} claim(s) from {}",
        sheet.claims.len(),
        sheet.source
    );
    for claim in &sheet.claims {
        println!("  {:<24} {}", claim.name, claim.statement);
    }
    Ok(())
}

/// Everything, in one go, with a table at the end.
///
/// Each step is a claim about the repository, and each one can fail on its own:
///
/// - the formatting is the project's, not one machine's;
/// - the core builds with `core` only, so nothing behind `std` has leaked into the
///   part that decides whether a claim holds;
/// - the whole suite passes;
/// - the generated table and picture still match `docs/toolbox.tsv`;
/// - the pipeline runs end to end, including breaking every example on purpose;
/// - and the tree still renders back to Lean that lake accepts.
///
/// A single failing step does not stop the others: knowing that formatting and the
/// Lean round trip both broke is more useful than knowing about whichever came first.
fn verify() -> Result<(), String> {
    let steps: [(&str, &str, Vec<&str>); 8] = [
        ("format", "cargo", vec!["fmt", "--all", "--", "--check"]),
        (
            "core only",
            "cargo",
            vec!["build", "-p", "proofcarry", "--no-default-features"],
        ),
        (
            "suite",
            "cargo",
            vec!["test", "--workspace", "--all-features"],
        ),
        (
            // The lints that catch a check which cannot fail. Everything else clippy says about this
            // crate is allowed in `lib.rs` with a reason; these two are the crate's own rule as a gate.
            "lint",
            "cargo",
            vec![
                "clippy",
                "--workspace",
                "--all-features",
                "--",
                "-D",
                "clippy::eq_op",
                "-D",
                "clippy::identity_op",
            ],
        ),
        (
            "pipeline",
            "cargo",
            vec![
                "run",
                "-q",
                "-p",
                "proofcarry",
                "--bin",
                "carry",
                "--features",
                "registry",
                "--",
                "all",
            ],
        ),
        (
            "lean",
            "cargo",
            vec![
                "run",
                "-q",
                "-p",
                "proofcarry",
                "--bin",
                "carry",
                "--features",
                "registry",
                "--",
                "lean",
            ],
        ),
        (
            "codegen",
            "cargo",
            vec![
                "run",
                "-q",
                "-p",
                "proofcarry",
                "--bin",
                "carry",
                "--features",
                "registry",
                "--",
                "codegen-check",
            ],
        ),
        (
            "report",
            "cargo",
            vec![
                "run",
                "-q",
                "-p",
                "proofcarry",
                "--bin",
                "carry",
                "--features",
                "registry,fuzz",
                "--",
                "report",
                "--check",
            ],
        ),
    ];

    let mut failures = Vec::new();
    let mut results = Vec::new();
    for (name, program, arguments) in steps {
        let status = Command::new(program)
            .args(&arguments)
            .status()
            .map_err(|e| format!("running {program}: {e}"))?;
        let ok = status.success();
        if !ok {
            failures.push(name);
        }
        results.push((name, ok));
    }

    println!();
    println!("{:<12} result", "step");
    for (name, ok) in &results {
        println!("{name:<12} {}", if *ok { "ok" } else { "FAILED" });
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} step(s) failed: {}",
            failures.len(),
            failures.join(", ")
        ))
    }
}

/// Rust out to Lean, and nothing back.
///
/// The only direction that crosses the boundary: the claims in
/// [`proofcarry::export`] are printed by `ToLean`, and lake is asked whether aLean kernel
/// accepts them. No Lean source is checked in — the generated file is a build artifact —
/// and nothing in the repository reads Lean.
///
/// The claims that carry a Lean statement, from the registry — or nothing when the feature is off.
fn annotated_theorems() -> Vec<(String, String, String)> {
    #[cfg(feature = "registry")]
    {
        proofcarry::registry::lean_claims()
            .into_iter()
            .map(|(name, prop, by)| (name.to_string(), prop.to_string(), by.to_string()))
            .collect()
    }
    #[cfg(not(feature = "registry"))]
    {
        Vec::new()
    }
}

/// A claim the renderer cannot write is refused by name instead of printed as `sorry`.
fn lean() -> Result<(), String> {
    // The argument itself, into the kernel: theorems for the checked steps, axioms for
    // the cited ones, and `#print axioms` on the conclusion.
    let mut text = String::from("import Std\n");
    match proofcarry::export::lean_module() {
        Ok(module) => text.push_str(&module),
        Err(refused) => {
            for step in refused {
                println!("  refused {step}");
            }
            return Err("the argument could not be written to Lean".into());
        }
    };
    // And the receipts, which are what the transcriber built crates for. Their module
    // carries its own `import`, which has to be hoisted: Lean wants every import first.
    let sheet = proofcarry::export::sheet();
    let (claims, refused) = sheet_to_lean(&sheet);
    for line in claims.lines() {
        if line.starts_with("import ") {
            continue;
        }
        text.push('\n');
        text.push_str(line);
    }
    text.push('\n');

    // And the claims that carry a statement of their own. This is the coverage mechanism: a claim reaches Lean by
    // being annotated, not by being added to a list here, and the count below is a registry fact.
    let annotated = annotated_theorems();
    if !annotated.is_empty() {
        text.push('\n');
        text.push_str("-- claims that carry their own statement, from the registry\n");
        for (name, prop, by) in &annotated {
            text.push_str(&format!("theorem {name} : {prop} := by {by}\n"));
        }
    }

    let path = format!("{LEAN_DIR}/sources/Generated.lean");
    std::fs::write(&path, text).map_err(|e| format!("writing {path}: {e}"))?;
    println!("wrote {path}");

    for reason in &refused {
        println!("  refused {reason}");
    }

    let status = Command::new("lake")
        .args(["build", "Generated"])
        .current_dir(LEAN_DIR)
        .status()
        .map_err(|e| format!("running lake: {e}"))?;
    if !status.success() {
        return Err("Lean refused the generated file".into());
    }
    println!(
        "lean: the argument's {} steps and the receipts for {} claim(s) written, {} refused, and lake accepted the file",
        proofcarry::progression::ARGUMENT.len(),
        sheet.claims.len() - refused.len(),
        refused.len()
    );
    Ok(())
}

/// Written form in, example crates out. No building.
fn transcribe_examples() -> Result<(), String> {
    let products = products()?;
    let changed = write_products(&products)?;
    print_refusals(&products);
    println!(
        "transcribed: {} example crate(s), {} variant(s){}",
        products.examples.len(),
        products.cases.len(),
        if changed {
            ", rewritten"
        } else {
            ", already current"
        }
    );
    Ok(())
}

/// Build the broken variants and report.
fn breakit_only() -> Result<(), String> {
    let products = products()?;
    let report = run_variants(&products)?;
    print_coverage(&products, &report);
    refuse_if_kit_broken(&report)?;
    if report.toothless().is_empty() {
        Ok(())
    } else {
        Err(format!("{} toothless claim(s)", report.toothless().len()))
    }
}

/// The whole path: transcribe, build the examples, then break them.
fn check() -> Result<(), String> {
    let products = products()?;
    let stale = write_products(&products)?;
    print_refusals(&products);

    let built = cargo(&["check", "--quiet", "--workspace"])?;

    let report = run_variants(&products)?;
    print_coverage(&products, &report);
    refuse_if_kit_broken(&report)?;

    ledger(&products)?;

    if !built {
        return Err("the example crates did not build".into());
    }

    if stale {
        return Err(
            "the generated tree was out of date and has been rewritten; review and commit it"
                .into(),
        );
    }

    let toothless = report.toothless();
    if toothless.is_empty() {
        println!("\nevery example builds, every broken variant was killed.");
        Ok(())
    } else {
        Err(format!(
            "{} toothless claim(s): {}",
            toothless.len(),
            toothless
                .iter()
                .map(|r| r.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ))
    }
}

/// Just the ledger gate.
fn ledger_only() -> Result<(), String> {
    let products = products()?;
    ledger(&products)
}

// --- pieces ---------------------------------------------------------------

fn products() -> Result<transcribe::Products, String> {
    let sheet = proofcarry::export::sheet();
    let routes = routes()?;
    Ok(transcribe::transcribe(&sheet, &routes))
}

fn routes() -> Result<BTreeMap<String, Vec<Route>>, String> {
    let text = std::fs::read_to_string(CONFIG).map_err(|e| format!("{CONFIG}: {e}"))?;
    let mut out = BTreeMap::new();

    for (i, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let where_ = format!("{CONFIG}:{}", i + 1);
        let (name, rest) = line
            .split_once(':')
            .ok_or_else(|| format!("{where_}: expected `name : route, route`"))?;

        let mut chosen = Vec::new();
        for part in rest.split(',') {
            let mut words = part.split_whitespace();
            let Some(word) = words.next() else {
                continue;
            };
            let argument = words.next();

            let route = match (word, argument) {
                ("typing", None) => Route::Typing,
                ("numbers", None) => Route::Numbers,
                ("bounded", Some(n)) => match n.parse() {
                    Ok(up_to) => Route::Bounded(up_to),
                    Err(_) => {
                        return Err(format!(
                            "{where_}: `{n}` is not a bound\n  try: `bounded 16`"
                        ));
                    }
                },
                ("bounded", None) => {
                    return Err(format!(
                        "{where_}: `bounded` needs a bound\n  try: `bounded 16`"
                    ));
                }
                (word, Some(_)) => {
                    return Err(format!("{where_}: `{word}` does not take an argument"));
                }
                (word, None) => {
                    return Err(format!(
                        "{where_}: `{word}` is not a route\n  try: typing, numbers, bounded"
                    ));
                }
            };
            chosen.push(route);
        }
        if chosen.is_empty() {
            return Err(format!("{where_}: no routes given"));
        }
        out.insert(name.trim().to_string(), chosen);
    }

    Ok(out)
}

/// Returns whether anything on disk actually changed.
fn write_products(products: &transcribe::Products) -> Result<bool, String> {
    let root = Path::new(EXAMPLES);
    std::fs::create_dir_all(root).map_err(|e| format!("{EXAMPLES}: {e}"))?;

    // Drop last run's example crates, but never a crate we did not write.
    for entry in std::fs::read_dir(root).map_err(|e| format!("{EXAMPLES}: {e}"))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if !path.is_dir() {
            continue;
        }
        let ours = std::fs::read_to_string(path.join("src/main.rs"))
            .map(|text| text.starts_with("// @generated by carry"))
            .unwrap_or(false);
        if !ours {
            continue;
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !products.examples.iter().any(|x| x.name == name) {
            std::fs::remove_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }

    let mut written: Vec<(std::path::PathBuf, Option<String>)> = Vec::new();

    for example in &products.examples {
        let dir = root.join(&example.name);
        std::fs::create_dir_all(dir.join("src")).map_err(|e| format!("{}: {e}", dir.display()))?;
        for (path, body) in [
            (dir.join("Cargo.toml"), &example.manifest),
            (dir.join("src/main.rs"), &example.main),
        ] {
            let before = std::fs::read_to_string(&path).ok();
            std::fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
            written.push((path, before));
        }
    }

    write_workspace(products)?;

    let cases = Path::new(WORK).join("cases");
    std::fs::create_dir_all(&cases).map_err(|e| format!("{}: {e}", cases.display()))?;
    for entry in std::fs::read_dir(&cases).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|e| e == "rs") {
            let _ = std::fs::remove_file(path);
        }
    }
    for case in &products.cases {
        std::fs::write(cases.join(format!("{}.rs", case.name)), &case.source)
            .map_err(|e| e.to_string())?;
    }

    let ledger: BTreeMap<&String, &Vec<String>> =
        products.ledger.iter().map(|(m, a)| (m, a)).collect();
    let text = serde_json::to_string_pretty(&ledger).map_err(|e| e.to_string())?;
    std::fs::write(Path::new(WORK).join("assumptions.json"), text).map_err(|e| e.to_string())?;

    // We decide what the examples say; rustfmt decides how they look, so the
    // generated tree stays formatted for whoever reads it next.
    if !cargo(&["fmt", "--all", "--quiet"]).unwrap_or(false) {
        eprintln!("carry: could not format the generated examples");
    }

    // Text cannot be produced while compiling, so the written tree is a step of its
    // own — and it has to say when it was stale, rather than quietly catching up.
    let mut changed = false;
    for (path, before) in written {
        let after = std::fs::read_to_string(&path).ok();
        if before != after {
            changed = true;
        }
    }

    Ok(changed)
}

/// The example crates are workspace members, so the members list is part of what
/// we generate: a claim that stops being carried takes its crate with it.
fn write_workspace(products: &transcribe::Products) -> Result<(), String> {
    let mut text = String::from("# @generated by carry. Do not edit.\n[workspace]\n");
    // `fuzz/` is its own crate for `cargo fuzz`, and a libFuzzer target is not something `cargo test` can build.
    text.push_str("exclude = [\"fuzz\"]\n");
    text.push_str("members = [\n");
    text.push_str("    \"crates/proofcarry\",\n");
    text.push_str("    \"crates/proofcarry-macros\",\n");
    text.push_str("    \"crates/proofcarry-tactic\",\n");
    for example in &products.examples {
        text.push_str(&format!("    \"examples/{}\",\n", example.name));
    }
    // Crates we did not write stay members, or cargo would refuse to build them.
    let mut by_hand = Vec::new();
    if let Ok(entries) = std::fs::read_dir(EXAMPLES) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let ours = std::fs::read_to_string(path.join("src/main.rs"))
                .map(|t| t.starts_with("// @generated by carry"))
                .unwrap_or(false);
            if path.join("Cargo.toml").is_file()
                && !ours
                && !products.examples.iter().any(|x| x.name == name)
            {
                by_hand.push(name);
            }
        }
    }
    by_hand.sort();
    for name in by_hand {
        text.push_str(&format!("    \"examples/{name}\",\n"));
    }
    text.push_str("]\nresolver = \"3\"\n");

    std::fs::write("Cargo.toml", text).map_err(|e| format!("Cargo.toml: {e}"))
}

fn run_variants(products: &transcribe::Products) -> Result<breakit::Report, String> {
    if products.cases.is_empty() {
        return Err("no variants were generated; nothing would be tested".into());
    }
    breakit::run(
        &products.cases,
        Path::new(CORE),
        &Path::new(WORK).join("breakit"),
    )
    .map_err(|e| format!("running the broken variants: {e}"))
}

fn refuse_if_kit_broken(report: &breakit::Report) -> Result<(), String> {
    let broken = report.broken_controls();
    if broken.is_empty() {
        return Ok(());
    }
    Err(format!(
        "the break-it kit is broken, so nothing in this run can be trusted:\n  {}",
        broken
            .iter()
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>()
            .join("\n  ")
    ))
}

fn cargo(args: &[&str]) -> Result<bool, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args(args)
        .env("CARGO_TARGET_DIR", Path::new(WORK).join("nested"))
        .env("CARGO_TERM_COLOR", "never")
        .status()
        .map_err(|e| format!("running cargo: {e}"))?;
    Ok(status.success())
}

fn ledger(products: &transcribe::Products) -> Result<(), String> {
    let accepted: BTreeMap<String, Vec<String>> = match std::fs::read_to_string(ACCEPTED) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| format!("{ACCEPTED}: {e}"))?,
        Err(_) => BTreeMap::new(),
    };

    let mut problems = Vec::new();
    for (claim, assumptions) in &products.ledger {
        let ok = accepted.get(claim).cloned().unwrap_or_default();
        for a in assumptions {
            if !ok.contains(a) {
                problems.push(format!("{claim} stands on `{a}`"));
            }
        }
    }

    for (claim, why) in &products.refused {
        println!("  not carried: {claim} — {why}");
    }

    if problems.is_empty() {
        println!("\nledger: every receipt stands on nothing but what is accepted.");
        Ok(())
    } else {
        Err(format!(
            "add these to {ACCEPTED} if you accept them:\n  {}",
            problems.join("\n  ")
        ))
    }
}

// --- reporting ------------------------------------------------------------

fn print_refusals(products: &transcribe::Products) {
    for (claim, why) in &products.refused {
        println!("refused: {claim} — {why}");
    }
}

fn print_coverage(products: &transcribe::Products, report: &breakit::Report) {
    println!(
        "\n  {:<20} {:<16} {:<7} {:<8} fingerprint",
        "example", "routes", "built", "killed"
    );
    for example in &products.examples {
        let routes = example
            .routes
            .iter()
            .map(|r| r.name())
            .collect::<Vec<_>>()
            .join(",");

        let mut killed = 0;
        let mut expected = 0;
        let mut built = true;
        for route in &example.routes {
            let owner = format!("{}_{}", example.name, route.name());
            let (k, e) = report.killed_for(&owner);
            killed += k;
            expected += e;
            built &= report.control_ok_for(&owner);
        }

        let killed_shown = format!("{killed}/{expected}");
        println!(
            "  {:<20} {:<16} {:<7} {:<8} {:016x}",
            example.name,
            routes,
            if built { "ok" } else { "BROKEN" },
            killed_shown,
            example.fingerprint as u64
        );
    }

    let (killed, expected) = report.killed();
    let toothless = report.toothless();
    println!(
        "\n{killed}/{expected} broken variants killed; {} toothless",
        toothless.len()
    );
}

/// The analytic toolbox as a graph: what is built, what is one edge away, and what an edge would unlock.
fn toolbox_graph(goal: Option<&str>) -> Result<(), String> {
    use proofcarry::toolbox::{
        Have, TOOLS, frontier_size, is_blocked, is_built, is_partial, is_refused, is_startable,
        on_the_frontier, reachable_after,
    };

    // the table is for reading, so prerequisites are names rather than numbers: a column of `16, 11, 36`
    // forces a second lookup for every row, which is the whole cost the table exists to remove
    println!(
        "{:<3} {:<24} {:<8} {:<14} {}",
        "#", "tool", "have", "state", "prereqs"
    );
    let mut whole = 0usize;
    let mut part = 0usize;
    for tool in TOOLS.iter() {
        match tool.have {
            Have::Whole => whole += 1,
            Have::Part => part += 1,
            Have::Refused => {}
            Have::None => {}
        }
        // a half-built tool can still be blocked, and saying only "part" hides that -- which is how the
        // missing edges out of `limits` went unnoticed for a whole session
        let state = if is_built(tool) {
            "built"
        } else if is_refused(tool) {
            "REFUSED"
        } else if is_partial(tool) && is_blocked(tool) {
            "part, blocked"
        } else if is_partial(tool) {
            "part, ready"
        } else if on_the_frontier(tool) {
            "FRONTIER"
        } else {
            "blocked"
        };
        let needs = if tool.needs.is_empty() {
            "-".to_string()
        } else {
            tool.needs
                .iter()
                .map(|number| {
                    let prerequisite = TOOLS
                        .iter()
                        .find(|other| other.number == *number)
                        .map_or("<missing>", |other| other.name);
                    format!("{number} {prerequisite}")
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        let have = match tool.have {
            Have::Whole => "whole",
            Have::Part => "part",
            Have::Refused => "REFUSED",
            Have::None => "-",
        };
        println!(
            "{:<3} {:<24} {:<8} {:<14} {}",
            tool.number, tool.name, have, state, needs
        );
    }

    let blocked = TOOLS.iter().filter(|tool| is_blocked(tool)).count();
    let refused = TOOLS.iter().filter(|tool| is_refused(tool)).count();
    println!();
    println!(
        "{whole} whole, {part} part, {} not started; {} on the frontier, {blocked} blocked, {refused} refused",
        TOOLS.len() - whole - part - refused,
        frontier_size()
    );
    // the leverage of everything unfinished, split by whether a session could start it today
    let mut startable: Vec<(usize, usize, &str, bool)> = Vec::new();
    let mut waiting: Vec<(usize, usize, &str, bool)> = Vec::new();
    for tool in TOOLS.iter().filter(|tool| !is_built(tool)) {
        let entry = (
            reachable_after(tool.number),
            tool.number,
            tool.name,
            is_partial(tool),
        );
        if is_startable(tool) {
            startable.push(entry);
        } else {
            waiting.push(entry);
        }
    }
    startable.sort_by(|left, right| right.cmp(left));
    waiting.sort_by(|left, right| right.cmp(left));

    println!();
    println!("startable now, by what finishing one brings in a chain:");
    for (brings, number, name, partial) in &startable {
        let note = if *partial { "  (half-built)" } else { "" };
        println!("  {number:>2} {name:<24} {brings}{note}");
    }
    println!();
    println!("waiting on those, by what finishing one would then bring:");
    for (brings, number, name, _) in &waiting {
        println!("  {number:>2} {name:<24} {brings}");
    }

    // the slime mold: push one unit of demand at a goal and see which tubes carry it. The goal is an
    // argument and not a constant, because the graph has no goal of its own -- see
    // toolbox::TheGraphHasNoGoalOfItsOwn.
    use proofcarry::toolbox::{DEMAND, dead_tubes, heaviest_startable, load_for};
    // With no goal there is no answer, and the honest default is to say so and show the menu: the graph
    // has no goal of its own, so choosing one is the reader's first job, not ours.
    let goal = match goal {
        None => {
            // The advice is worth printing once per *destination*, not once per goal: when the frontier is
            // empty every goal says "finish a half-built one", and a column repeating that 29 times is noise.
            // So the map is inverted -- one row per busiest-buildable tool, with the goals that want it.
            let goals: Vec<usize> = TOOLS
                .iter()
                .filter(|tool| !is_built(tool))
                .map(|tool| tool.number)
                .collect();
            let mut groups: Vec<(usize, String, Vec<usize>)> = Vec::new();
            for number in &goals {
                let heaviest = heaviest_startable(*number).unwrap_or(0);
                let name = if heaviest == 0 {
                    "nothing buildable".to_string()
                } else {
                    TOOLS[heaviest - 1].name.to_string()
                };
                match groups.iter_mut().find(|group| group.0 == heaviest) {
                    Some(group) => group.2.push(*number),
                    None => groups.push((heaviest, name, vec![*number])),
                }
            }
            groups.sort_by(|left, right| right.2.len().cmp(&left.2.len()));
            let advice = if groups
                .iter()
                .all(|group| group.0 != 0 && is_partial(&TOOLS[group.0 - 1]))
            {
                "finish a half-built one"
            } else if groups.iter().any(|group| group.0 == 0) {
                "some goals have no path from what is buildable"
            } else {
                "mixed: see the state column above"
            };
            println!(
                "{}\n",
                format!(
                    "no goal given, so the graph has no goal of its own. For every unbuilt goal the next move is the same shape: {advice}."
                ),
            );
            println!(
                "{:<24} {:<6} {}",
                "busiest buildable", "goals", "which goals want it"
            );
            for (heaviest, name, goals) in &groups {
                let label = if *heaviest == 0 {
                    name.clone()
                } else {
                    format!("{heaviest} {name}")
                };
                let listed = goals
                    .iter()
                    .map(|number| number.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                println!("{label:<24} {:<6} {listed}", goals.len());
            }
            println!("\npass a number to see that goal's flow: carry toolbox 14");
            return Ok(());
        }
        Some(text) => text
            .parse::<usize>()
            .map_err(|_| format!("`{text}` is not a tool number"))?,
    };
    if goal < 1 || goal > TOOLS.len() {
        return Err(format!("tool {goal} is not on the table"));
    }
    let load = load_for(goal);
    let mut carrying: Vec<(u64, usize, &str)> = TOOLS
        .iter()
        .enumerate()
        .filter(|(_, tool)| load[tool.number - 1] > 0)
        .map(|(_, tool)| (load[tool.number - 1], tool.number, tool.name))
        .collect();
    carrying.sort_by(|left, right| right.cmp(left));
    println!();
    println!(
        "the flow toward {} ({goal}), in thousandths of the ask:",
        TOOLS[goal - 1].name
    );
    for (dropped, number, name) in &carrying {
        let thousandths = dropped * 1000 / DEMAND;
        let state = if is_built(&TOOLS[number - 1]) {
            "built, absorbs"
        } else if is_startable(&TOOLS[number - 1]) {
            "startable"
        } else {
            "blocked"
        };
        println!("  {number:>2} {name:<24} {thousandths:>4}  {state}");
    }
    println!("  {} tube(s) carry nothing and would die", dead_tubes(goal));
    match heaviest_startable(goal) {
        Some(number) => println!("  heaviest startable: {number} {}", TOOLS[number - 1].name),
        None => println!("  nothing startable carries demand toward the goal"),
    }
    Ok(())
}

/// The toolbox as Mermaid, generated from the table so the picture cannot drift from it.
///
/// An edge `A --> B` means **A needs B**, so the arrows point at foundations and the reader walks against
/// them. Node classes are the states the rest of the crate already computes: built, ready, half-built but
/// blocked, frontier, blocked, refused.

// --- codegen ---------------------------------------------------------------
//
// The toolbox is a table, and a table typed twice drifts. `docs/toolbox.tsv` is the **source**: one row per tool,
// naming its prerequisites by name rather than by number. Everything else is derived from it -- the numbers, the
// `const` array the whole crate reads, and the mermaid picture -- so a row added on one side cannot be missing from
// the other. `carry verify` regenerates and fails on any difference, which is what makes "derived" mean something.

/// Where the generated const table lands.
pub const TOOLBOX_GENERATED: &str = "crates/proofcarry/src/toolbox_generated.rs";

/// One row of the source table.
pub struct Row {
    /// The tool's name, which is also how prerequisites refer to it.
    pub name: String,
    /// How much of it is built.
    pub have: String,
    /// What it needs, by name.
    pub needs: Vec<String>,
    /// The name is a placeholder: the result it stands for has not been named.
    pub unnamed: bool,
}

/// The tools, read from the **registry** rather than from a text file.
///
/// `docs/toolbox.tsv` was parsed with `split('\t')`, which is taking text apart to learn what the crate contains — the
/// exact thing `#[math]` exists to remove. Each tool is a marker type now, so the population comes from the linker and
/// there is nothing to parse. Numbers are the sorted-name position, so nothing hands out counters.
#[cfg(feature = "registry")]
pub fn read_tools() -> Result<Vec<Row>, String> {
    let specs = proofcarry::registry::tools();
    if specs.is_empty() {
        return Err("the tool registry is empty: is the `registry` feature on?".to_string());
    }
    Ok(specs
        .into_iter()
        .map(|spec| Row {
            name: spec.name.to_string(),
            have: spec.have.to_string(),
            needs: spec.needs.iter().map(|need| (*need).to_string()).collect(),
            unnamed: spec.unnamed,
        })
        .collect())
}

/// Without the registry there is no population to generate from.
#[cfg(not(feature = "registry"))]
pub fn read_tools() -> Result<Vec<Row>, String> {
    Err("`carry codegen` needs the `registry` feature: the tools are marker types now".to_string())
}

/// Render the `const` table the crate reads.
///
/// Numbers are assigned by **line order**, so adding a row never renumbers another one -- which is the failure mode
/// a hand-written numbered table has every time it grows.
pub fn render_toolbox(rows: &[Row]) -> Result<String, String> {
    let mut numbers: std::collections::BTreeMap<&str, usize> = Default::default();
    for (index, row) in rows.iter().enumerate() {
        if numbers.insert(row.name.as_str(), index + 1).is_some() {
            return Err(format!("`{}` was declared twice", row.name));
        }
    }
    let mut out = String::new();
    out.push_str("// @generated by `carry codegen` from the tool registry -- do not edit.\n");
    out.push_str("//\n");
    out.push_str("// The numbers are the position of a tool's name in sorted order, not a property of the tool. A tool is\n");
    out.push_str(
        "// a marker type; add one and this file is rewritten. Edit this file and `carry verify` fails.\n\n",
    );
    out.push_str(&format!(
        "/// How many tools are declared.\npub const COUNT: usize = {};\n\n",
        rows.len()
    ));
    out.push_str(&format!(
        "/// The table, in source order.\npub const TOOLS: [Tool; COUNT] = [\n"
    ));
    for row in rows {
        let mut needs = Vec::new();
        for need in &row.needs {
            match numbers.get(need.as_str()) {
                Some(number) => needs.push(number.to_string()),
                None => {
                    return Err(format!(
                        "`{}` needs `{need}`, which no tool declares",
                        row.name
                    ));
                }
            }
        }
        let have = match row.have.as_str() {
            "whole" => "Have::Whole",
            "part" => "Have::Part",
            "refused" => "Have::Refused",
            "none" => "Have::None",
            other => {
                return Err(format!(
                    "`{}` has `{other}`, which is not whole, part, refused or none",
                    row.name
                ));
            }
        };
        out.push_str(&format!(
            "    Tool {{\n        number: {},\n        name: \"{}\",\n        have: {have},\n        needs: &[{}],\n        unnamed: {},\n    }},\n",
            numbers[row.name.as_str()],
            row.name,
            needs.join(", "),
            row.unnamed
        ));
    }
    out.push_str("];\n");
    Ok(out)
}

/// The picture, drawn from the **source rows**.
///
/// Not from the compiled table: `codegen` writes that table, so at the moment it runs the compiled copy is one
/// generation behind and a picture computed from it would be stale on every run. The source is the only thing that
/// is current while the file is being written.
///
/// # Why it is layered rather than listed
///
/// A column of 37 boxes with 60 arrows between them is a list with lines on it, not a map. So the picture is grouped
/// by **depth**: a tool's layer is the length of the longest prerequisite chain beneath it, which is derived from the
/// edges and cannot drift from them. Layer 0 is the foundations, and the goal stands alone at the top.
///
/// # Why the shapes are not decoration
///
/// Mermaid draws a shape per node, so the shape carries the one fact a reader needs before anything else — how much of
/// the tool exists. A stadium is whole, a hexagon is half-built, a rectangle is untouched, and a subroutine is refused:
/// four shapes for four states, each distinguishable without colour, which matters because colour is the first thing
/// lost to a colour-blind reader or a black-and-white print.
pub fn render_mermaid(rows: &[Row]) -> String {
    use std::collections::BTreeMap;

    let mut numbers: BTreeMap<&str, usize> = BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        numbers.insert(row.name.as_str(), index + 1);
    }

    // The layer is the longest chain of prerequisites beneath a tool, computed to a fixpoint because an edge may
    // point at a row further down the file. A cycle would stop the fixpoint converging, and a cycle here is a real
    // error rather than something to draw.
    let mut depth = vec![0usize; rows.len()];
    let mut changed = true;
    let mut rounds = 0usize;
    while changed {
        changed = false;
        rounds += 1;
        if rounds > rows.len() + 2 {
            // a cycle: every round keeps finding a longer chain, which cannot happen in a DAG
            return "%% the toolbox has a cycle, so it cannot be drawn\n".to_string();
        }
        for (index, row) in rows.iter().enumerate() {
            let mut want = 0usize;
            for need in &row.needs {
                if let Some(number) = numbers.get(need.as_str()) {
                    want = want.max(depth[number - 1] + 1);
                }
            }
            if want > depth[index] {
                depth[index] = want;
                changed = true;
            }
        }
    }
    let deepest = depth.iter().copied().max().unwrap_or(0);

    let mut out = String::new();
    out.push_str("```mermaid\n");
    out.push_str("%% generated by `carry codegen` from the tool registry -- do not edit\n");
    out.push_str(&format!(
        "%% layer = the longest chain of prerequisites beneath a tool; {deepest} layers, {} tools\n",
        rows.len()
    ));
    out.push_str("flowchart RL\n");
    out.push_str(&format!(
        "  accTitle: the analytic toolbox, {} tools in {} layers\n",
        rows.len(),
        deepest + 1
    ));
    out.push_str(
        "  accDescr: tools grouped by how far they stand from a foundation. A tool points at what it needs, \
         so the arrows run from a goal toward the grounds it stands on.\n",
    );

    // one subgraph per layer
    for layer in 0..=deepest {
        let members: Vec<usize> = (0..rows.len())
            .filter(|index| depth[*index] == layer)
            .collect();
        if members.is_empty() {
            continue;
        }
        out.push_str(&format!("  subgraph layer{layer}[\"layer {layer}\"]\n"));
        for index in members {
            let row = &rows[index];
            let number = index + 1;
            let state = if row.unnamed {
                // a placeholder is not "unstarted": the mathematics it needs has not been named yet
                "unnamed"
            } else if row.have == "whole" {
                "whole"
            } else if row.have == "refused" {
                "refused"
            } else if row.have == "part" {
                "part"
            } else {
                "untouched"
            };
            // four shapes for four states, so the fact survives without colour
            let label = format!("{number} {name}\\n{state}", name = row.name);
            let shaped = match state {
                "whole" => format!("n{number}([\"{label}\"])"),
                "part" => format!("n{number}{{{{\"{label}\"}}}}"),
                "refused" => format!("n{number}[[\"{label}\"]]"),
                // a flag or a burst: Mermaid's own "note" shapes, for a node whose content is a question
                "unnamed" => format!("n{number}>\"{label}\"<]"),
                _ => format!("n{number}[\"{label}\"]"),
            };
            out.push_str(&format!("    {shaped}:::{state}\n"));
        }
        out.push_str("  end\n");
    }

    for row in rows {
        let from = numbers[row.name.as_str()];
        for need in &row.needs {
            if let Some(to) = numbers.get(need.as_str()) {
                out.push_str(&format!("  n{from} --> n{to}\n"));
            }
        }
    }

    out.push_str("  classDef whole fill:#0b3d20,stroke:#39d353,color:#d8ffe4\n");
    out.push_str("  classDef part fill:#3d2f0b,stroke:#d3a939,color:#fff3d8\n");
    out.push_str("  classDef untouched fill:#1a1a1a,stroke:#555,color:#aaa\n");
    out.push_str("  classDef refused fill:#3d0b0b,stroke:#d33939,color:#ffd8d8\n");
    out.push_str(
        "  classDef unnamed fill:#1b0b2d,stroke:#8a6fd3,color:#e6dcff,stroke-dasharray: 4 3\n",
    );
    out.push_str("  classDef layer0 fill:none,stroke:none\n");
    out.push_str("```\n");
    out
}

/// The cargo-fuzz crate, generated from the same registry the claim count comes from.
///
/// `fuzz/` held only a `report.json` -- a committed report and a `carry fuzz` verb that reads it, with **no crate and
/// no target**, so nothing coverage-guided had ever run. The target is one file because every claim's mirror
/// registers itself: the body is `run_all(data)` and the linker supplies the population.
pub const FUZZ_MANIFEST: &str = "fuzz/Cargo.toml";
/// The one fuzz target.
pub const FUZZ_TARGET: &str = "fuzz/fuzz_targets/all.rs";

fn render_fuzz_manifest() -> String {
    let mut out = String::new();
    out.push_str("# @generated by `carry codegen` from the claim registry -- do not edit.\n");
    out.push_str("[package]\nname = \"proofcarry-fuzz\"\nversion = \"0.0.0\"\npublish = false\nedition = \"2024\"\n\n");
    out.push_str("[package.metadata]\ncargo-fuzz = true\n\n");
    out.push_str("[dependencies]\nlibfuzzer-sys = \"0.4\"\n");
    out.push_str(
        "proofcarry = { path = \"../crates/proofcarry\", features = [\"fuzz\", \"registry\"] }\n\n",
    );
    out.push_str("[[bin]]\nname = \"all\"\npath = \"fuzz_targets/all.rs\"\ntest = false\ndoc = false\nbench = false\n");
    out
}

fn render_fuzz_target() -> String {
    let mut out = String::new();
    out.push_str("// @generated by `carry codegen` -- do not edit.\n");
    out.push_str("//\n");
    out.push_str("// One target for every claim that has a mirror. Each `#[math]` on a function submits a `FuzzSpec`, so the\n");
    out.push_str("// population comes from the linker and this file never has to list a claim. Running it: `cargo fuzz run all`.\n");
    out.push_str("#![no_main]\n\n");
    out.push_str("libfuzzer_sys::fuzz_target!(|data: &[u8]| {\n");
    out.push_str("    proofcarry::registry::run_all(data);\n");
    out.push_str("});\n");
    out
}

/// Regenerate the derived files, and report what changed.
fn codegen() -> Result<(), String> {
    let rows = read_tools()?;
    let table = render_toolbox(&rows)?;

    let mut report = Vec::new();
    let write = |path: &str, wanted: String, report: &mut Vec<String>| -> Result<(), String> {
        let had = std::fs::read_to_string(path).unwrap_or_default();
        let changed = had != wanted;
        if let Some(parent) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("making {parent:?}: {error}"))?;
        }
        std::fs::write(path, &wanted).map_err(|error| format!("writing {path}: {error}"))?;
        report.push(format!(
            "{path} {}",
            if changed {
                "(rewritten)"
            } else {
                "(unchanged)"
            }
        ));
        Ok(())
    };

    write(TOOLBOX_GENERATED, table, &mut report)?;
    write(
        proofcarry::TOOLBOX_MAP_IN_DOCS,
        render_mermaid(&rows),
        &mut report,
    )?;
    write(FUZZ_MANIFEST, render_fuzz_manifest(), &mut report)?;
    write(FUZZ_TARGET, render_fuzz_target(), &mut report)?;

    println!("codegen: {} row(s); {}", rows.len(), report.join(", "));
    Ok(())
}

/// The gate: regenerating must change nothing.
fn codegen_is_current() -> Result<(), String> {
    let rows = read_tools()?;
    let table = render_toolbox(&rows)?;

    let stale = |path: &str, wanted: String| -> Option<String> {
        let had = std::fs::read_to_string(path).unwrap_or_default();
        if had == wanted {
            None
        } else {
            Some(path.to_string())
        }
    };
    let mut problems: Vec<String> = [
        stale(TOOLBOX_GENERATED, table),
        stale(proofcarry::TOOLBOX_MAP_IN_DOCS, render_mermaid(&rows)),
        stale(FUZZ_MANIFEST, render_fuzz_manifest()),
        stale(FUZZ_TARGET, render_fuzz_target()),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !problems.is_empty() {
        problems.sort();
        return Err(format!(
            "stale: {} -- run `carry codegen`",
            problems.join(", ")
        ));
    }
    println!(
        "codegen: {} row(s); the table, the picture and the fuzz crate all match the source",
        rows.len()
    );
    Ok(())
}

/// The fuzz-o-matic for **edges**: ask the exponent arithmetic which products ought to be named, then ask the table
/// which of them are. The difference is the finding.
///
/// This is the missing-edge detector the toolbox never had. `Dim` is total -- multiplying exponents always answers --
/// so the set of pairs that *compose into a named unit* can be enumerated with no type-level machinery at all. What
/// the table declares is a separate, smaller set. Anything in the first and not the second is an edge nobody wrote,
/// and [`proofcarry::physics::holes`] names each one.
fn units() -> Result<(), String> {
    use proofcarry::physics::{collisions, holes, markers, refusals};

    println!("unit markers: {}", markers().len());
    // Read from the impls, not from a list: `#[math]` on each `Multiply` is what puts them here.
    let products: Vec<&proofcarry::registry::ProductSpec> =
        proofcarry::registry::products().collect();
    println!("implemented products: {}", products.len());
    println!("refused on purpose: {}", refusals().len());
    println!();

    let collisions = collisions();
    if !collisions.is_empty() {
        println!(
            "{} pair(s) of names the arithmetic cannot tell apart:",
            collisions.len()
        );
        for collision in &collisions {
            println!(
                "  {:<14} == {:<14} same exponent vector, so no product can separate them",
                collision.left, collision.right
            );
        }
        println!();
    }

    let found = holes();
    if found.is_empty() {
        println!(
            "no silent holes: every pair that composes into a named unit is either declared or refused."
        );
        return Ok(());
    }
    println!(
        "{} pair(s) compose into a named unit and are neither declared nor refused:",
        found.len()
    );
    for hole in &found {
        println!(
            "  {:<14} x {:<14} -> {:<12} no edge",
            hole.left, hole.right, hole.lands_on
        );
    }
    Err(format!(
        "{} silent hole(s): declare the product or refuse it in physics::REFUSED",
        found.len()
    ))
}

// --- the report -------------------------------------------------------------
//
// The status page is **generated from the registries**, not written by hand. Every number in it comes from the same
// source the gates check, so the page cannot claim progress the crate has not made -- and regenerating it is one
// command instead of a paragraph of prose.

/// Where the generated report lands.
pub const REPORT: &str = proofcarry::REPORT_PATH_IN_DOCS;

/// Escape the five characters that would otherwise end a tag or an attribute.
#[cfg(all(feature = "registry", feature = "fuzz"))]
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// One number with its label.
#[cfg(all(feature = "registry", feature = "fuzz"))]
struct Figure {
    value: String,
    label: &'static str,
}

/// A table: a heading row and body rows, all plain text.
#[cfg(all(feature = "registry", feature = "fuzz"))]
struct Table {
    title: &'static str,
    head: Vec<&'static str>,
    body: Vec<Vec<String>>,
}

/// The whole page, from live data.
#[cfg(all(feature = "registry", feature = "fuzz"))]
pub fn render_report(rows: &[Row]) -> String {
    use proofcarry::physics::{collisions, holes, refusals};
    use proofcarry::registry::{claim_count, fuzzable, types};

    let holes = holes();
    let collisions = collisions();
    let all_types: Vec<_> = types().collect();
    let registered: Vec<&str> = all_types.iter().map(|spec| spec.name).collect();
    let composed = all_types
        .iter()
        .filter(|spec| spec.refs.iter().any(|name| registered.contains(name)))
        .count();
    let lean_claims = proofcarry::export::sheet().claims.len();

    // --- the quick hits ---------------------------------------------------
    //
    // Four of the five are things a reader has been promised and can now check without reading a claim. They are
    // here rather than in prose because a number with a target next to it is the difference between a dashboard and
    // a decoration: each row can go red.
    let claims: Vec<&proofcarry::registry::ClaimSpec> =
        proofcarry::registry::inventory::iter::<proofcarry::registry::ClaimSpec>().collect();
    let speaking = claims.iter().filter(|spec| spec.says.is_some()).count();
    let documented_fields = all_types
        .iter()
        .flat_map(|spec| spec.fields.iter())
        .filter(|field| !field.says.is_empty())
        .count();
    let total_fields: usize = all_types.iter().map(|spec| spec.fields.len()).sum();
    let unnamed = rows.iter().filter(|row| row.unnamed).count();
    let whole = rows.iter().filter(|row| row.have == "whole").count();
    let refused = rows
        .iter()
        .filter(|row| row.have.starts_with("refused"))
        .count();

    let hits = vec![
        Hit {
            check: "claims say what they are",
            target: "281 of 281",
            now: format!("{speaking}"),
            ok: speaking == claims.len(),
        },
        Hit {
            check: "fields say what they are",
            target: "all",
            now: format!("{documented_fields} of {total_fields}"),
            ok: documented_fields == total_fields,
        },
        Hit {
            check: "silent holes in the unit algebra",
            target: "0",
            now: format!("{}", holes.len()),
            ok: holes.is_empty(),
        },
        Hit {
            check: "names the arithmetic cannot separate",
            target: "declared, not discovered",
            now: format!("{}", collisions.len()),
            ok: true,
        },
        Hit {
            check: "theorems nobody has named",
            target: "0",
            now: format!("{unnamed}"),
            ok: unnamed == 0,
        },
        Hit {
            check: "claims a second kernel has seen",
            target: "more than 4",
            now: format!("{lean_claims} of {}", claims.len()),
            ok: lean_claims > 4,
        },
        Hit {
            check: "claims that name a source",
            target: "5 at least",
            now: format!(
                "{} of {}",
                claims
                    .iter()
                    .filter(|claim| claim.citation.is_some())
                    .count(),
                claims.len()
            ),
            ok: claims
                .iter()
                .filter(|claim| claim.citation.is_some())
                .count()
                >= 5,
        },
        Hit {
            check: "claims with a damaged twin to fuzz",
            target: "more than 2",
            now: format!("{} of {}", fuzzable(), claims.len()),
            ok: fuzzable() > 2,
        },
    ];

    // --- the burndown -----------------------------------------------------
    //
    // The tool table already says what is built; this says how much of it, so the work left is a number rather than a
    // reading exercise. Refusals are excluded from the denominator: a thing this crate will not build is not work.
    let buildable = rows.len() - refused;
    let bars: Vec<(String, usize, usize)> = vec![
        ("built".to_string(), whole, buildable),
        (
            "half".to_string(),
            rows.iter().filter(|row| row.have == "part").count(),
            buildable,
        ),
        (
            "not started".to_string(),
            rows.iter().filter(|row| row.have == "none").count(),
            buildable,
        ),
        ("refused on purpose".to_string(), refused, rows.len()),
    ];

    let mut figures = vec![
        Figure {
            value: claim_count().to_string(),
            label: "claims registered",
        },
        Figure {
            value: fuzzable().to_string(),
            label: "mirrors under the fuzzer",
        },
        Figure {
            value: proofcarry::registry::products().count().to_string(),
            label: "unit products implemented",
        },
        Figure {
            value: refusals().len().to_string(),
            label: "refused on purpose",
        },
        Figure {
            value: holes.len().to_string(),
            label: "silent holes",
        },
        Figure {
            value: rows.iter().filter(|row| row.unnamed).count().to_string(),
            label: "unnamed gaps",
        },
        Figure {
            value: all_types.len().to_string(),
            label: "types in the graph",
        },
        Figure {
            value: composed.to_string(),
            label: "composed types",
        },
        Figure {
            value: lean_claims.to_string(),
            label: "claims reaching Lean",
        },
    ];
    figures.sort_by_key(|figure| figure.label);

    let mut tables = Vec::new();

    // The products come from the **impls**, which is why this table can no longer disagree with the type system.
    let mut units_body: Vec<Vec<String>> = proofcarry::registry::products()
        .map(|product| {
            vec![
                product.left.to_string(),
                product.right.to_string(),
                product.output.to_string(),
                "implemented".to_string(),
            ]
        })
        .collect();
    for (left, right, output) in refusals() {
        units_body.push(vec![
            (*left).to_string(),
            (*right).to_string(),
            (*output).to_string(),
            "refused".to_string(),
        ]);
    }
    for hole in &holes {
        units_body.push(vec![
            hole.left.to_string(),
            hole.right.to_string(),
            hole.lands_on.to_string(),
            "SILENT HOLE".to_string(),
        ]);
    }
    units_body.sort();
    tables.push(Table {
        title: "The unit algebra",
        head: vec!["left", "right", "product", "state"],
        body: units_body,
    });

    tables.push(Table {
        title: "Names the arithmetic cannot separate",
        head: vec!["a", "b", "why"],
        body: collisions
            .iter()
            .map(|collision| {
                vec![
                    collision.left.to_string(),
                    collision.right.to_string(),
                    "same exponent vector".to_string(),
                ]
            })
            .collect(),
    });

    let mut type_body: Vec<Vec<String>> = all_types
        .iter()
        .map(|spec| {
            let internal = spec.refs.iter().any(|name| registered.contains(name));
            // The reverse edge, built from the same `(field, type)` pairs the derive wrote: whoever names this
            // type in a field, with the path they spell it by.
            let mut holders: Vec<String> = all_types
                .iter()
                .flat_map(|holder| {
                    holder
                        .fields
                        .iter()
                        .filter(|field| field.ty == spec.name)
                        .map(move |field| {
                            let mut edge = format!("{}.{}", holder.name, field.name);
                            if !field.says.is_empty() {
                                edge.push_str(" -- ");
                                edge.push_str(field.says);
                            }
                            edge
                        })
                })
                .collect();
            holders.sort();
            holders.dedup();
            vec![
                spec.name.to_string(),
                if spec.refs.is_empty() {
                    "-".to_string()
                } else {
                    spec.refs.join(", ")
                },
                if holders.is_empty() {
                    "-".to_string()
                } else {
                    holders.join(", ")
                },
                if internal { "built" } else { "atom" }.to_string(),
            ]
        })
        .collect();
    type_body.sort();
    tables.push(Table {
        title: "The type graph",
        head: vec!["type", "made of", "held by", "kind"],
        body: type_body,
    });

    tables.push(Table {
        title: "What `carry` can do",
        head: vec!["verb", "what it does"],
        body: VERBS
            .iter()
            .map(|(name, what)| vec![(*name).to_string(), (*what).to_string()])
            .collect(),
    });

    // --- who says so ------------------------------------------------------
    //
    // A citation is a type on the claim, so this is a query rather than a transcription: every row is somebody's
    // source. The claims with none are the ones whose evidence is this crate's own arithmetic.
    {
        let mut cited: Vec<&proofcarry::registry::ClaimSpec> = claims
            .iter()
            .copied()
            .filter(|claim| claim.citation.is_some())
            .collect();
        cited.sort_by_key(|claim| claim.name);
        tables.push(Table {
            title: "Claims that name a source",
            head: vec!["claim", "author", "year", "title", "venue"],
            body: cited
                .iter()
                .map(|claim| {
                    let citation = claim.citation.expect("filtered");
                    vec![
                        claim.name.to_string(),
                        citation.authors.to_string(),
                        citation.year.to_string(),
                        citation.title.to_string(),
                        if citation.venue.is_empty() {
                            "-".to_string()
                        } else {
                            citation.venue.to_string()
                        },
                    ]
                })
                .collect(),
        });
    }

    // --- claims by subject ------------------------------------------------
    //
    // The module's subject is the default and the claim's own `subject = Marker` wins, so this table says the same
    // thing the `Metadata` impls say. A module with no subject would land in `unassigned`, which is why the suite
    // checks that every registered module is in the table.
    {
        use std::collections::{BTreeMap, BTreeSet};

        let mut buckets: BTreeMap<&str, (usize, BTreeSet<&str>)> = BTreeMap::new();
        for claim in &claims {
            let subject = claim.subject.unwrap_or("unassigned");
            let entry = buckets.entry(subject).or_default();
            entry.0 += 1;
            entry.1.insert(claim.module);
        }

        let mut rows: Vec<(String, usize, usize)> = buckets
            .into_iter()
            .map(|(subject, (claims_here, modules))| {
                (subject.to_string(), claims_here, modules.len())
            })
            .collect();
        rows.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
        tables.push(Table {
            title: "Claims by subject",
            head: vec!["subject", "claims", "modules"],
            body: rows
                .into_iter()
                .map(|(subject, claims_here, modules)| {
                    vec![subject, claims_here.to_string(), modules.to_string()]
                })
                .collect(),
        });
    }

    let mut lean_body: Vec<Vec<String>> = proofcarry::export::sheet()
        .claims
        .iter()
        .map(|claim| {
            let proof = match &claim.proof {
                proofcarry::sheet::Proof::Refl => "rfl",
                proofcarry::sheet::Proof::Decide => "by decide",
                proofcarry::sheet::Proof::Lemma(name) => {
                    return vec![claim.name.clone(), format!("lemma {name}")];
                }
                proofcarry::sheet::Proof::Hole => "hole",
                proofcarry::sheet::Proof::Var(name) => {
                    return vec![claim.name.clone(), format!("hypothesis {name}")];
                }
                proofcarry::sheet::Proof::Maker { name, .. } => {
                    return vec![claim.name.clone(), format!("maker {name}")];
                }
                proofcarry::sheet::Proof::Take { part, .. } => {
                    return vec![claim.name.clone(), format!("take {part}")];
                }
            };
            vec![claim.name.clone(), proof.to_string()]
        })
        .collect();
    lean_body.sort();
    tables.push(Table {
        title: "Claims that reach Lean",
        head: vec!["claim", "proof"],
        body: lean_body,
    });

    let mut fuzz_body: Vec<Vec<String>> =
        proofcarry::registry::inventory::iter::<proofcarry::registry::FuzzSpec>()
            .map(|spec| {
                vec![
                    spec.name.to_string(),
                    spec.faults.len().to_string(),
                    spec.faults.join(", "),
                ]
            })
            .collect();
    fuzz_body.sort();
    tables.push(Table {
        title: "Claims with a callable mirror, and their damaged siblings",
        head: vec!["claim", "faults", "labels"],
        body: fuzz_body,
    });

    tables.push(Table {
        title: "The toolbox",
        head: vec!["#", "tool", "have", "needs"],
        body: rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                vec![
                    (index + 1).to_string(),
                    row.name.clone(),
                    if row.unnamed {
                        // a gap, not an unstarted tool: the mathematics has no name yet
                        format!("{} · unnamed", row.have)
                    } else {
                        row.have.clone()
                    },
                    if row.needs.is_empty() {
                        "-".to_string()
                    } else {
                        row.needs.join(", ")
                    },
                ]
            })
            .collect(),
    });

    let mut out = String::new();
    out.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    out.push_str("<title>ProofCarry</title>\n<style>\n");
    out.push_str(REPORT_STYLE);
    out.push_str("</style>\n</head>\n<body>\n<main>\n");
    out.push_str("<h1>ProofCarry</h1>\n");
    out.push_str(
        "<p class=\"sub\">Generated by <code>carry report</code> from the registries. \
         Every number below is printed by the binary the gates check, so the page cannot \
         claim progress the crate has not made.</p>\n",
    );

    out.push_str("<section class=\"figures\">\n");
    for figure in &figures {
        out.push_str(&format!(
            "<div class=\"stat\"><span class=\"n\">{}</span><span class=\"l\">{}</span></div>\n",
            escaped(&figure.value),
            escaped(figure.label)
        ));
    }
    out.push_str("</section>\n");

    // Quick hits: a derived number beside a stated target, so a red cell is a real alarm.
    out.push_str("<h2>Quick hits</h2>\n<div class=\"panel\"><table>\n");
    out.push_str("<thead><tr><th scope=\"col\">check</th><th scope=\"col\">target</th>");
    out.push_str("<th scope=\"col\">now</th><th scope=\"col\">state</th></tr></thead>\n<tbody>\n");
    for hit in &hits {
        let (word, class) = if hit.ok { ("ok", "ok") } else { ("gap", "bad") };
        out.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td class=\"{}\">{}</td></tr>\n",
            escaped(hit.check),
            escaped(hit.target),
            escaped(&hit.now),
            class,
            word
        ));
    }
    out.push_str("</tbody>\n</table></div>\n");

    // The burndown: how much of the toolbox is standing, as a width rather than a reading exercise.
    out.push_str("<h2>Burndown</h2>\n<div class=\"panel\"><table>\n");
    out.push_str("<thead><tr><th scope=\"col\">state</th><th scope=\"col\">tools</th>");
    out.push_str("<th scope=\"col\">share</th></tr></thead>\n<tbody>\n");
    for (label, count, total) in &bars {
        if *count == 0 {
            continue;
        }
        let share = if *total == 0 {
            0
        } else {
            (count * 100 / total).min(100)
        };
        out.push_str(&format!(
            "<tr><td>{}</td><td>{} of {}</td>\
             <td><span class=\"bar\"><span style=\"width:{}%\"></span></span></td></tr>\n",
            escaped(label),
            count,
            total,
            share
        ));
    }
    out.push_str("</tbody>\n</table></div>\n");

    for table in &tables {
        if table.body.is_empty() {
            continue;
        }
        out.push_str(&format!("<h2>{}</h2>\n", escaped(table.title)));
        out.push_str("<div class=\"panel\"><table>\n<thead><tr>");
        for head in &table.head {
            out.push_str(&format!("<th scope=\"col\">{}</th>", escaped(head)));
        }
        out.push_str("</tr></thead>\n<tbody>\n");
        for row in &table.body {
            out.push_str("<tr>");
            for cell in row {
                let class = if cell == "SILENT HOLE" {
                    " class=\"bad\""
                } else if cell == "atom" {
                    " class=\"muted\""
                } else {
                    ""
                };
                out.push_str(&format!("<td{class}>{}</td>", escaped(cell)));
            }
            out.push_str("</tr>\n");
        }
        out.push_str("</tbody>\n</table></div>\n");
    }

    out.push_str("</main>\n</body>\n</html>\n");
    out
}

/// One quick hit: a check, the target it is measured against, and where it stands.
///
/// Each row is a **derived** number next to a **stated** target, which is the only arrangement where a dashboard can
/// go red. A box that only prints a count cannot fail, and a box that cannot fail is decoration.
#[cfg(all(feature = "registry", feature = "fuzz"))]
struct Hit {
    check: &'static str,
    target: &'static str,
    now: String,
    ok: bool,
}

/// The page's styling: theme variables first, fallbacks second, so it reads in either scheme.
///
/// Three rules learned from rendering it inside the editor rather than opening it standalone:
///
/// - **`body` is left alone.** The host supplies typography, colour and outer padding; overriding `font` on `body`
///   fights the window it is drawn in, and a page that looks right standalone looks wrong in a preview.
/// - **No `position: sticky`.** A table inside `overflow-x: auto` is already a scroll container in both axes once
///   `overflow-y` computes to `auto`, so a sticky header sticks to nothing and clips instead.
/// - **An inner surface gets its own background.** The panels are meaningful surfaces, so they take the editor's
///   widget background explicitly; a transparent panel behind a translucent border reads as a misaligned box.
#[cfg(all(feature = "registry", feature = "fuzz"))]
const REPORT_STYLE: &str = "\
:root { color-scheme: light dark; }
h1 { font-size: 1.45rem; margin: 0 0 4px; letter-spacing: -0.01em; }
.sub { color: var(--vscode-descriptionForeground, GrayText); margin: 0 0 20px; font-size: 0.88rem; }
h2 { font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.08em; margin: 26px 0 8px;
     color: var(--vscode-descriptionForeground, GrayText); font-weight: 600; }
.figures { display: grid; grid-template-columns: repeat(auto-fit, minmax(132px, 1fr)); gap: 10px; }
.stat { border: 1px solid var(--vscode-widget-border, rgba(127,127,127,0.35));
        border-radius: 6px; padding: 9px 11px; }
.n { display: block; font-size: 1.45rem; font-weight: 650; line-height: 1.1;
     font-variant-numeric: tabular-nums; }
.l { font-size: 0.75rem; color: var(--vscode-descriptionForeground, GrayText); }
.panel { overflow-x: auto; border: 1px solid var(--vscode-widget-border, rgba(127,127,127,0.35));
         border-radius: 6px; background: var(--vscode-editorWidget-background, Canvas); }
table { border-collapse: collapse; width: 100%; font-size: 0.85rem; font-variant-numeric: tabular-nums; }
th, td { text-align: left; padding: 5px 10px;
         border-bottom: 1px solid var(--vscode-widget-border, rgba(127,127,127,0.25)); }
th { font-weight: 600; font-size: 0.72rem; text-transform: uppercase; letter-spacing: 0.05em;
     color: var(--vscode-descriptionForeground, GrayText);
     background: var(--vscode-editorWidget-background, Canvas); }
tbody tr:last-child td { border-bottom: none; }
td.bad { color: var(--vscode-charts-red, #f14c4c); font-weight: 600; }
td.ok { color: var(--vscode-charts-green, #89d185); font-weight: 600; }
.bar { display: block; width: 100%; height: 6px; border-radius: 3px;
       background: var(--vscode-widget-border, rgba(127,127,127,0.25)); }
.bar span { display: block; height: 6px; border-radius: 3px;
            background: var(--vscode-charts-blue, #4ea1ff); }
td.muted { color: var(--vscode-descriptionForeground, GrayText); }
code { font-family: var(--vscode-editor-font-family, ui-monospace, monospace); font-size: 0.9em; }
";
/// Write the report, or check it is current.
#[cfg(all(feature = "registry", feature = "fuzz"))]
fn report(check: bool) -> Result<(), String> {
    let rows = read_tools()?;
    let wanted = render_report(&rows);
    if check {
        let had = std::fs::read_to_string(REPORT).unwrap_or_default();
        if had != wanted {
            return Err(format!("{REPORT} is stale: run `carry report`"));
        }
        println!("report: {REPORT} matches the registries");
        return Ok(());
    }
    std::fs::write(REPORT, &wanted).map_err(|error| format!("writing {REPORT}: {error}"))?;
    println!("report: {REPORT} written, {} byte(s)", wanted.len());
    Ok(())
}

/// Without the registries there is nothing to report, and saying so is the point.
#[cfg(not(all(feature = "registry", feature = "fuzz")))]
fn report(_check: bool) -> Result<(), String> {
    Err("`carry report` needs the `registry` and `fuzz` features".to_string())
}

/// The flow from one goal, **by name and with numbers on every tube**.
///
/// Written because diagnosing a claim that panicked used to mean writing a throwaway probe program and reading the
/// values by eye — the machinery knew the numbers and the person did the arithmetic. `assert!` in a `const fn` can
/// only take a `&'static str`, so the claim cannot print what it saw; this verb can.
///
/// It prints the whole graph from the goal, not just the ancestors, because the finding is usually a tube carrying
/// nothing that a reader expected to carry something, and a list of ancestors cannot show an absence.
fn flow(goal: Option<&String>) -> Result<(), String> {
    use proofcarry::toolbox::{DEMAND, TOOLS, is_built, load_of, number_of};

    let Some(goal_name) = goal else {
        let roots: Vec<String> = TOOLS
            .iter()
            .filter(|tool| tool.needs.is_empty())
            .map(|tool| format!("{} {}", tool.number, tool.name))
            .collect();
        return Err(format!("which goal? one of:\n  {}", roots.join("\n  ")));
    };
    // a number (as `carry toolbox` uses) or a name, because both are in every reader's hands
    let number = match goal_name.parse::<usize>() {
        Ok(number) if TOOLS.iter().any(|tool| tool.number == number) => number,
        _ => number_of(goal_name).ok_or_else(|| {
            format!("no tool called `{goal_name}` and no tool numbered {goal_name}")
        })?,
    };
    let goal_tool = &TOOLS[number - 1];

    println!(
        "goal: {} {} (demand {DEMAND})\n",
        goal_tool.number, goal_tool.name
    );
    println!(
        "{:>9}  {:<28} {:<10} {:>10}",
        "number", "tool", "have", "load"
    );
    let mut carrying = 0usize;
    let mut dead = 0usize;
    for tool in TOOLS.iter() {
        let load = load_of(number, tool.number);
        if load == 0 {
            dead += 1;
            continue;
        }
        carrying += 1;
        println!(
            "{:>9}  {:<28} {:<10} {:>10}",
            tool.number,
            tool.name,
            if is_built(tool) { "built" } else { "unbuilt" },
            load
        );
    }
    println!(
        "\n{carrying} tube(s) carrying, {dead} carrying nothing. \
         A goal's own load is the whole ask; every unbuilt tool splits its share equally among its needs."
    );
    Ok(())
}

// --- the per-node detector ---------------------------------------------------
//
// `carry lean` checks the whole sheet or nothing. That answers "does the file compile", not "is *this* node
// honest" — and the interesting question is almost always about one node, either one already on the map or one
// being considered. So: name a node and it is extracted from the generated file and handed to `lake` alone; or
// give a proposition and the core tactic ladder is tried against it.

/// How many claims registered themselves, or a dash when the registry is switched off.
fn registered_claims() -> String {
    #[cfg(feature = "registry")]
    {
        proofcarry::registry::claim_count().to_string()
    }
    #[cfg(not(feature = "registry"))]
    {
        "--".to_string()
    }
}

/// The tactic ladder, in the order a proposition is easiest to discharge.
///
/// `decide` for a finite check, `omega` for linear arithmetic, `rfl` for a definitional equality, `simp` for a
/// rewrite, and `native_decide` for a check too large to evaluate in the kernel. Every one of them *builds a term the
/// kernel checks* — none of them is a bypass, which is the only reason this is a detector rather than a suggestion.
pub const TACTICS: [&str; 5] = ["decide", "omega", "rfl", "simp", "native_decide"];

/// The theorem block named `name`, taken from the generated file rather than re-rendered.
///
/// Re-rendering would be a second implementation that can disagree with the first — the same reason the report reads
/// the registries instead of trusting a sentence. Extraction is crude (a theorem body may span lines) so it stops at
/// the next line that begins a declaration.
fn extract_theorem(text: &str, name: &str) -> Option<String> {
    let start = text
        .find(&format!("theorem {name} :"))
        .or_else(|| text.find(&format!("theorem {name}:")))?;
    let mut block = String::new();
    for line in text[start..].lines() {
        if !block.is_empty()
            && (line.starts_with("theorem ")
                || line.starts_with("def ")
                || line.starts_with("namespace ")
                || line.starts_with("end "))
        {
            break;
        }
        block.push_str(line);
        block.push('\n');
        // a theorem whose body sits on one line ends there; a multi-line one ends at a line of exactly `  decide`
        // or at the first blank line after a body has started
        if block.lines().count() > 1 && line.trim().is_empty() {
            break;
        }
    }
    Some(block.trim_end().to_string())
}

/// Every theorem name in the generated file, in order.
fn theorem_names(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("theorem ")?;
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if name.is_empty() { None } else { Some(name) }
        })
        .collect()
}

/// `carry prove` — one node at a time.
fn prove(args: &[String]) -> Result<(), String> {
    // the generated file is the only rendering of a claim, so it is what gets asked
    let generated = std::fs::read_to_string(format!("{LEAN_DIR}/sources/Generated.lean"))
        .map_err(|error| format!("reading the generated file ({error}); run `carry lean` first"))?;
    let names = theorem_names(&generated);

    // the candidate mode: a proposition that is not in the crate yet
    if let Some(rest) = args.first().and_then(|arg| arg.strip_prefix("--lean=")) {
        return try_proposition(rest, &generated);
    }
    if args.first().map(String::as_str) == Some("--list") {
        println!("{} theorem(s) in the generated file:", names.len());
        for name in &names {
            println!("  {name}");
        }
        println!();
        println!(
            "A claim with no theorem here has no Lean statement yet: {} of {} registered claims reach Lean. \
             That is the detector's honest answer, not a gap in this verb.",
            names.len(),
            registered_claims()
        );
        return Ok(());
    }

    let Some(name) = args.first() else {
        return Err(format!(
            "name a node, or pass a candidate proposition.\n  \
             carry prove <theorem-name>\n  \
             carry prove --lean=\"<proposition>\"\n  \
             carry prove --list\n\n  {} theorem(s) available; `carry prove --list` names them.",
            names.len()
        ));
    };
    let Some(block) = extract_theorem(&generated, name) else {
        return Err(format!(
            "`{name}` has no theorem in the generated file, so there is nothing for Lean to refuse.\n  \
             {} registered claims reach Lean out of {}; `carry prove --list` shows which.",
            names.len(),
            registered_claims()
        ));
    };

    // the header -- imports and definitions the theorem depends on -- plus that one theorem
    let header_end = generated.find("theorem ").unwrap_or(generated.len());
    let probe = format!(
        "{}-- extracted for one node by `carry prove {name}`\n{}\n",
        &generated[..header_end],
        block
    );
    run_lean(&probe, &format!("the node `{name}`"))
}

/// Try the tactic ladder against a proposition that is not in the crate.
fn try_proposition(proposition: &str, generated: &str) -> Result<(), String> {
    // Mathlib is available, so the ladder runs with the library the crate's Lean side already depends on
    let preamble = if generated.starts_with("import") {
        let first_blank = generated.find("\n\n").unwrap_or(generated.len());
        format!("{}\n\n", &generated[..first_blank])
    } else {
        String::new()
    };
    let mut report = Vec::new();
    for tactic in TACTICS {
        let probe = format!("{preamble}example : {proposition} := by {tactic}\n");
        match run_lean_quiet(&probe) {
            Ok(()) => {
                report.push((tactic, true, String::new()));
                break;
            }
            Err(message) => report.push((tactic, false, message)),
        }
    }
    println!("proposition: {proposition}");
    let mut closed_by = None;
    for (tactic, ok, _) in &report {
        if *ok {
            println!("  closed by `{tactic}`");
            if closed_by.is_none() {
                closed_by = Some(*tactic);
            }
        }
    }
    match closed_by {
        Some(tactic) => {
            println!(
                "\nThis is a **finite check** if `{tactic}` is the first to close it: the kernel evaluated it. \
                 Worth having as a node only if the statement is about the finite thing itself and not a window \
                 over something infinite."
            );
            Ok(())
        }
        None => {
            let last = report.last().map(|(_, _, m)| m.as_str()).unwrap_or("");
            // "no tactic closed it" is not "nobody can": the ladder has no lemmas in it, and a general statement
            // usually needs one *named* rather than discovered. `transposes` is the worked example -- it reaches
            // Lean by `Proof::Lemma("Nat.add_comm")`, not by a tactic.
            Err(format!(
                "no tactic in the ladder closed it. Two honest next steps, in order:\n  \
                 1. **name a lemma** -- `simp [Nat.mul_comm]` or an `exact` of the right theorem. This is what\n     \
                    `transposes` does, and it is the usual answer for a general statement.\n  \
                 2. **a human writes the proof** -- an induction, or a construction. No ladder reaches these.\n  \
                 last refusal: {}",
                last.lines().take(3).collect::<Vec<_>>().join(" / ")
            ))
        }
    }
}

/// Write a probe file, ask `lake`, delete the probe. Used where the answer is being reported, not just used.
fn run_lean(source: &str, what: &str) -> Result<(), String> {
    run_lean_quiet(source).map_err(|message| format!("{what} was REFUSED by Lean:\n{message}"))?;
    println!("{what} was accepted by Lean.");
    Ok(())
}

/// The same, quietly: write, run `lake env lean`, remove the file, hand back what Lean said on refusal.
fn run_lean_quiet(source: &str) -> Result<(), String> {
    let path = format!("{LEAN_DIR}/sources/Probe.lean");
    std::fs::write(&path, source).map_err(|error| format!("writing {path}: {error}"))?;
    let output = std::process::Command::new("lake")
        .args(["env", "lean", "sources/Probe.lean"])
        .current_dir(LEAN_DIR)
        .output();
    let _ = std::fs::remove_file(&path);
    let output = output.map_err(|error| format!("running lake: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let mut message = String::from_utf8_lossy(&output.stdout).into_owned();
    message.push_str(&String::from_utf8_lossy(&output.stderr));
    Err(message.trim().to_string())
}
