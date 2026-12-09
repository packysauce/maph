//! Prove.

use super::*;

//
// `maph lean` checks the whole sheet or nothing. That answers "does the file compile", not "is *this* node
// honest" — and the interesting question is almost always about one node, either one already on the map or one
// being considered. So: name a node and it is extracted from the generated file and handed to `lake` alone; or
// give a proposition and the core tactic ladder is tried against it.

/// How many claims registered themselves, or a dash when the registry is switched off.
pub fn registered_claims() -> String {
    #[cfg(feature = "registry")]
    {
        maph::registry::claim_count().to_string()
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
pub fn extract_theorem(text: &str, name: &str) -> Option<String> {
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
pub fn theorem_names(text: &str) -> Vec<String> {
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

/// Split the generated declarations into the ones a registry entry names and the ones nothing does.
///
/// A declaration is part of the graph when its name **is** a graph node. `CharactersOrthogonal` is not a claim of
/// this crate, so its theorem is a fragment: true arithmetic about a subject it never mentions. Counting the two
/// populations together is what let "32 of 232" read as coverage when four claims were covered.
pub fn split_by_registry(names: &[String]) -> (Vec<String>, Vec<String>) {
    #[cfg(feature = "registry")]
    let registered: Vec<&'static str> = maph::registry::claim_names()
        .into_iter()
        .map(|(name, _)| name)
        .chain(maph::registry::sentences().map(|sentence| sentence.name))
        .collect();
    #[cfg(not(feature = "registry"))]
    let registered: Vec<&'static str> = Vec::new();

    let mut named = Vec::new();
    let mut fragments = Vec::new();
    for name in names {
        if registered.iter().any(|entry| *entry == name.as_str()) {
            named.push(name.clone());
        } else {
            fragments.push(name.clone());
        }
    }
    (named, fragments)
}

/// How many registered claims carry a Lean statement of their own.
fn tuple_count() -> usize {
    #[cfg(feature = "registry")]
    {
        maph::registry::lean_claims().len()
    }
    #[cfg(not(feature = "registry"))]
    {
        0
    }
}

/// How many registered statements were recorded at all.
fn sentence_count() -> usize {
    #[cfg(feature = "registry")]
    {
        maph::registry::sentences().count()
    }
    #[cfg(not(feature = "registry"))]
    {
        0
    }
}

/// `maph prove` — one node at a time.
pub fn prove(args: &[String]) -> Result<(), String> {
    // the generated file is the only rendering of a claim, so it is what gets asked
    let generated = std::fs::read_to_string(format!("{LEAN_DIR}/sources/Generated.lean"))
        .map_err(|error| format!("reading the generated file ({error}); run `maph lean` first"))?;
    let names = theorem_names(&generated);

    // the candidate mode: a proposition that is not in the crate yet
    if let Some(rest) = args.first().and_then(|arg| arg.strip_prefix("--lean=")) {
        return try_proposition(rest, &generated);
    }
    if args.first().map(String::as_str) == Some("--list") {
        let (named, fragments) = split_by_registry(&names);
        println!("{} declaration(s) in the generated file:", names.len());
        for name in &names {
            let mark = if named.iter().any(|n| n == name) {
                "claim"
            } else {
                "  -  "
            };
            println!("  {mark}  {name}");
        }
        println!();
        println!(
            "{} carries the name of a registered claim. A name is **not** a statement: a theorem may be called \
             `FiniteClassIsBounded` and prove `count <= 2 * count`, which is arithmetic no finite class appears in.",
            named.len()
        );
        println!(
            "{} name nothing in the registry. {} registered claim(s) carry a `lean(...)` statement at the claim, \
             and {} declared statement(s) exist in total.",
            fragments.len(),
            tuple_count(),
            sentence_count()
        );
        return Ok(());
    }

    let Some(name) = args.first() else {
        return Err(format!(
            "name a node, or pass a candidate proposition.\n  \
             maph prove <theorem-name>\n  \
             maph prove --lean=\"<proposition>\"\n  \
             maph prove --list\n\n  {} theorem(s) available; `maph prove --list` names them.",
            names.len()
        ));
    };
    let Some(block) = extract_theorem(&generated, name) else {
        return Err(format!(
            "`{name}` has no declaration in the generated file, so there is nothing for Lean to refuse.\n  \
             The file has {} declaration(s) and {} registered claim(s); `maph prove --list` shows which names \
             came from the registry and which were written by hand.",
            names.len(),
            registered_claims()
        ));
    };

    // the header -- imports and definitions the theorem depends on -- plus that one theorem
    let header_end = generated.find("theorem ").unwrap_or(generated.len());
    let probe = format!(
        "{}-- extracted for one node by `maph prove {name}`\n{}\n",
        &generated[..header_end],
        block
    );
    run_lean(&probe, &format!("the node `{name}`"))
}

/// Try the tactic ladder against a proposition that is not in the crate.
pub fn try_proposition(proposition: &str, generated: &str) -> Result<(), String> {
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
pub fn run_lean(source: &str, what: &str) -> Result<(), String> {
    run_lean_quiet(source).map_err(|message| format!("{what} was REFUSED by Lean:\n{message}"))?;
    println!("{what} was accepted by Lean.");
    Ok(())
}

/// The same, quietly: write, run `lake env lean`, remove the file, hand back what Lean said on refusal.
pub fn run_lean_quiet(source: &str) -> Result<(), String> {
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
