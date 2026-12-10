//! The registries as JSON: one implementation, and every reader calls it.
//!
//! `maph --json` renders these values to stdout; the MCP worker serves the same values as resources. Neither is a
//! second implementation of "what the crate contains" -- both walk the link-time registry through this module.
//!
//! Everything here is a **view**, never a cache. A view reads the registry on each call, so a claim added between two
//! calls is in the second one; a cache would be the drift this crate keeps deleting.

use serde_json::{Value, json};

use crate::registry::{ClaimKind, ClaimSpec, claim_census, inventory, verdict_names};

/// One citation, or `null`.
fn citation(citation: Option<&crate::citation::Citation>) -> Value {
    match citation {
        Some(citation) => json!({
            "authors": citation.authors,
            "year": citation.year,
            "title": citation.title,
            "venue": citation.venue,
        }),
        None => Value::Null,
    }
}

/// One claim, in the shape every query shares.
pub fn claim_value(claim: &ClaimSpec) -> Value {
    json!({
        "name": claim.name,
        "says": claim.says,
        "module": claim.module,
        "subject": claim.subject,
        "needs": claim.needs,
        "is_claim": claim.is_claim,
        "lean": claim
            .lean
            .map(|(prop, by, body)| json!({"prop": prop, "by": by, "body": body})),
        "citation": citation(claim.citation),
    })
}

/// How a claim is spelled as a Rust path: `maph::geometry::planes`.
pub fn module_path(module: &str) -> String {
    module
        .strip_prefix("maph::")
        .unwrap_or(module)
        .replace("::", "/")
}

/// Every registered claim, or the ones whose name, module or sentence mention `matching`.
pub fn claims(matching: Option<&str>) -> Value {
    let mut registered: Vec<&ClaimSpec> = inventory::iter::<ClaimSpec>().collect();
    registered.sort_unstable_by_key(|claim| claim.name);

    let chosen: Vec<&ClaimSpec> = match matching {
        Some(needle) => {
            let needle = needle.to_lowercase();
            registered
                .iter()
                .copied()
                .filter(|claim| {
                    claim.name.to_lowercase().contains(&needle)
                        || claim.module.to_lowercase().contains(&needle)
                        || claim
                            .says
                            .is_some_and(|sentence| sentence.to_lowercase().contains(&needle))
                })
                .collect()
        }
        None => registered.clone(),
    };

    let mut modules: Vec<&str> = registered.iter().map(|claim| claim.module).collect();
    modules.sort_unstable();
    modules.dedup();
    // The same census `maph claims` prints and `maph report` draws: a generic claim is not a witness the harness
    // can evaluate, so `checked` is the callable population and the other three are published beside it. Counting
    // `registered - vocabulary` here is what made the MCP resource say 216 where the verb said 100.
    let census = claim_census();
    let verdicts = verdict_names();

    json!({
        "count": registered.len(),
        "matched": chosen.len(),
        "modules": modules.len(),
        "with_sentence": registered.iter().filter(|claim| claim.says.is_some()).count(),
        "checked": census.callable,
        "callable": census.callable,
        "generic": census.generic,
        "verdict": census.verdict,
        "vocabulary": census.vocabulary,
        "claims": chosen
            .iter()
            .map(|claim| {
                let mut value = claim_value(claim);
                value["kind"] = json!(ClaimKind::of(claim, &verdicts).key());
                value
            })
            .collect::<Vec<_>>(),
    })
}

/// The claim graph, or one claim's edges.
pub fn deps(only: Option<&str>) -> Result<Value, String> {
    use crate::claimgraph::ClaimGraph;

    let graph = ClaimGraph::from_registry();
    if let Some(name) = only {
        let Some(node) = graph.nodes().iter().find(|node| node.name == name) else {
            return Err(format!("no claim is named `{name}`"));
        };
        return Ok(json!({
            "name": name,
            "needs": node.needs,
            "rested_on_by": graph.rested_on_by(name),
            "foundation": node.is_foundation(),
        }));
    }

    let dangling = graph.dangling();
    let ordered = graph.order();
    Ok(json!({
        "claims": graph.nodes().len(),
        "edges": graph.edges(),
        "foundations": graph.foundations(),
        "dangling": dangling
            .iter()
            .map(|(from, to)| json!({"from": from, "to": to}))
            .collect::<Vec<_>>(),
        "acyclic": ordered.is_ok(),
        "cycle": ordered.as_ref().err(),
        "order": ordered.ok(),
    }))
}

/// The rules that name `name` as their claim.
fn rules_about(name: &str) -> Vec<Value> {
    let mut found = Vec::new();
    let standalone: [(&str, crate::symbol::Rule); 2] = [
        ("leibniz", crate::leibniz::LIMIT),
        ("progression", crate::progression::engine()),
    ];
    for (owner, rule) in standalone {
        if rule.claim == name {
            found.push(json!({"owner": owner, "says": rule.says, "status": rule.status}));
        }
    }
    for function in crate::registry::functions() {
        for rule in function.rules {
            if rule.claim == name {
                found.push(
                    json!({"owner": function.name, "says": rule.says, "status": rule.status}),
                );
            }
        }
    }
    found
}

/// One call, the whole neighbourhood of a name.
///
/// `missing` is the part that makes one call as honest as four: it names the populations the name was *not* found in,
/// so "not a tool" is a fact in the answer rather than something a reader infers from an absence.
pub fn context(name: &str) -> Value {
    use crate::claimgraph::ClaimGraph;
    use crate::registry::{contained_by, functions, parts_of, reaches, sentences, tools, types};

    let graph = ClaimGraph::from_registry();
    let node = graph.nodes().iter().find(|node| node.name == name);
    let claim = inventory::iter::<ClaimSpec>().find(|claim| claim.name == name);
    let function = functions().find(|function| function.name == name);
    let tool_specs = tools();
    let tool = tool_specs.iter().find(|tool| tool.name == name);
    let data_type = types().find(|data_type| data_type.name == name);
    // A statement's citation is on the sentence, not on the function: the two are registered separately, so a name
    // that is a `#[maph] fn` has its source in the sentence row and the function row says nothing about it.
    let sentence = sentences().find(|sentence| sentence.name == name);

    let mut found = Vec::new();
    let mut missing = Vec::new();
    for (label, present) in [
        ("claim", claim.is_some()),
        ("function", function.is_some()),
        ("tool", tool.is_some()),
        ("type", data_type.is_some()),
    ] {
        if present {
            found.push(label);
        } else {
            missing.push(label);
        }
    }
    if claim.is_none() && node.is_some() {
        // a sentence, which the graph carries but `ClaimSpec` does not
        if !found.contains(&"sentence") {
            found.push("sentence");
        }
        missing.retain(|label| *label != "claim");
    }

    let mut rules = rules_about(name);
    // The rules a **function** declares. `rules_about` finds rules only when the name is the claim they name, so a
    // node's own rules -- the edges from `l_series` to the Euler product and to Leibniz -- were invisible in `context`
    // and visible only in `function`, which made "one call, the whole neighbourhood" false for every node.
    if let Some(function) = function {
        for rule in function.rules {
            rules.push(json!({
                "owner": function.name,
                "claim": rule.claim,
                "says": rule.says,
                "status": rule.status,
            }));
        }
    }
    let route = routes().get(name).cloned();

    json!({
        "name": name,
        "found": found,
        "missing": missing,
        "claim": claim.map(claim_value),
        "citation": citation(
            claim.and_then(|claim| claim.citation)
                .or_else(|| sentence.and_then(|sentence| sentence.citation))
                .or_else(|| tool.and_then(|tool| tool.citation))
        ),
        "needs": node.map(|node| &node.needs),
        "rested_on_by": graph.rested_on_by(name),
        "rules": rules,
        "function": function.map(|function| json!({
            "signature": function.signature,
            "args": function.args,
            "returns": function.returns,
            "module": function.module,
            "calls": function.calls,
            "bounds": function.bounds,
            "laws": function.laws,
            "refs": function.refs,
            "tex": function.tex,
            "typst": function.typst,
        })),
        "tool": tool.map(|tool| json!({
            "name": tool.name,
            "have": tool.have,
            "needs": tool.needs,
            "unnamed": tool.unnamed,
        })),
        "type": data_type.map(|data_type| json!({
            "name": data_type.name,
            "says": data_type.says,
            "module": data_type.module,
            "fields": data_type.fields.iter().map(|field| json!({
                "name": field.name,
                "ty": field.ty,
                "says": field.says,
                "source": field.source,
                "links": field.links,
            })).collect::<Vec<_>>(),
        })),
        "held_by": contained_by(name).iter().map(|holder| holder.name).collect::<Vec<_>>(),
        // And the functions whose bodies name this type. A type is held by another type through a field, and by a
        // check through its body: `the_error_is_one_rotor_below_the_main_term` is a `fn()` whose only tie to `Rotor`
        // is the receiver of `Rotor::<1, 1>::turn()`, which is neither a call nor a bound.
        "used_by": functions()
            .filter(|function| function.refs.contains(&name))
            .map(|function| function.name)
            .collect::<Vec<_>>(),
        "made_of": parts_of(name),
        "reached_by": reaches(name),
        "route": route,
    })
}

/// The book's table of contents: every subject, or the claims of one subject or module.
pub fn index(term: Option<&str>) -> Value {
    let mut registered: Vec<&ClaimSpec> = inventory::iter::<ClaimSpec>().collect();
    registered.sort_unstable_by_key(|claim| claim.name);

    let needle = term.map(str::to_lowercase);
    let matches = |claim: &ClaimSpec| -> bool {
        let Some(needle) = needle.as_deref() else {
            return true;
        };
        claim
            .subject
            .is_some_and(|subject| subject.to_lowercase().contains(needle))
            || claim.module.to_lowercase().contains(needle)
            || claim.name.to_lowercase().contains(needle)
    };

    let chosen: Vec<&ClaimSpec> = registered
        .iter()
        .copied()
        .filter(|claim| matches(claim))
        .collect();
    let routes = routes();

    let mut subjects: std::collections::BTreeMap<&str, (usize, std::collections::BTreeSet<&str>)> =
        Default::default();
    for claim in &registered {
        let subject = claim.subject.unwrap_or("unassigned");
        let entry = subjects.entry(subject).or_default();
        entry.0 += 1;
        entry.1.insert(claim.module);
    }

    let mut modules: std::collections::BTreeMap<&str, usize> = Default::default();
    for claim in &chosen {
        *modules.entry(claim.module).or_default() += 1;
    }

    let no_route: Vec<&str> = chosen
        .iter()
        .filter(|claim| claim.is_claim && !routes.contains_key(claim.name))
        .map(|claim| claim.name)
        .collect();

    let prose: Vec<Value> = crate::registry::functions()
        .flat_map(|function| function.rules.iter().map(move |rule| (function.name, rule)))
        .filter(|(_, rule)| rule.claim.is_empty())
        .map(|(owner, rule)| json!({"owner": owner, "says": rule.says}))
        .collect();

    json!({
        "term": term,
        "subjects": subjects
            .iter()
            .map(|(subject, (claims_here, modules))| json!({
                "subject": subject,
                "claims": claims_here,
                "modules": modules.len(),
            }))
            .collect::<Vec<_>>(),
        "matched": chosen.len(),
        "claims": chosen.iter().map(|claim| json!({
            "name": claim.name,
            "says": claim.says,
            "module": claim.module,
            "subject": claim.subject,
            "lean": claim.lean.is_some(),
            "cited": claim.citation.is_some(),
            "route": routes.get(claim.name),
        })).collect::<Vec<_>>(),
        "modules": modules
            .iter()
            .map(|(module, count)| json!({"module": module, "path": module_path(module), "claims": count}))
            .collect::<Vec<_>>(),
        "gaps": {
            "no_route": no_route,
            "prose_rules": prose,
        },
    })
}

/// Every claim, sentence and tool that names a source.
///
/// Three populations, because a citation is a fact about a statement and not about the shape it is written in. This
/// walked `ClaimSpec` alone while the text verb already covered all three, so five cited sentences and two cited
/// tools were visible to `maph cites` and invisible to `maph cites --json`. The MCP server serves this function.
///
/// `uncited` stays the claim types, which is the list that was there before; the sentences and tools are counted in
/// the text verb's summary line rather than listed here.
pub fn cites(matching: Option<&str>) -> Value {
    let needle = matching.map(str::to_lowercase);
    let mut cited = Vec::new();
    let mut uncited = Vec::new();
    let matches = |fields: &[&str]| {
        needle.as_ref().is_none_or(|needle| {
            fields
                .iter()
                .any(|field| field.to_lowercase().contains(needle))
        })
    };
    let cite = |kind: &str, name: &str, source: &crate::citation::Citation| {
        json!({
            "kind": kind,
            "name": name,
            "authors": source.authors,
            "year": source.year,
            "title": source.title,
            "venue": source.venue,
        })
    };
    for claim in inventory::iter::<ClaimSpec>() {
        if !matches(&[claim.name]) {
            continue;
        }
        match claim.citation {
            Some(source) => cited.push(cite("claim", claim.name, source)),
            None => uncited.push(claim.name),
        }
    }
    for sentence in crate::registry::sentences() {
        if let Some(source) = sentence.citation {
            if matches(&[
                sentence.name,
                source.authors,
                source.year,
                source.title,
                source.venue,
            ]) {
                cited.push(cite("sentence", sentence.name, source));
            }
        }
    }
    for tool in crate::registry::tools() {
        if let Some(source) = tool.citation {
            if matches(&[
                tool.name,
                source.authors,
                source.year,
                source.title,
                source.venue,
            ]) {
                cited.push(cite("tool", tool.name, source));
            }
        }
    }
    json!({"cited": cited, "uncited": uncited})
}

/// Every rule, with the claim that checks it — and whether that claim is actually **joined** to the function.
///
/// `checked` means the function calls the claim or the claim calls the function. A rule that merely *names* a
/// registered claim is a `label`: it makes the graph look argued while nothing connects the two. `maph rules` fails
/// on a label, and so does `every_rule_is_a_connection_and_not_only_a_label`.
pub fn rules() -> Value {
    let specs: Vec<_> = crate::registry::functions().collect();
    let joined = |owner: &str, claim: &str| {
        let calls = |name: &str, other: &str| {
            specs
                .iter()
                .find(|spec| spec.name == name)
                .map(|spec| spec.calls.contains(&other))
                .unwrap_or(false)
        };
        calls(owner, claim) || calls(claim, owner)
    };
    let mut all = Vec::new();
    let standalone: [(&str, crate::symbol::Rule); 2] = [
        ("leibniz", crate::leibniz::LIMIT),
        ("progression", crate::progression::engine()),
    ];
    for (owner, rule) in standalone {
        // a symbol rule is a `const`, so it has no body to call from: the connection test does not apply and these
        // are not counted as labels
        all.push(json!({
            "owner": owner,
            "says": rule.says,
            "status": rule.status,
            "claim": if rule.claim.is_empty() { Value::Null } else { Value::String(rule.claim.into()) },
            "connected": !rule.claim.is_empty(),
        }));
    }
    for function in crate::registry::functions() {
        for rule in function.rules {
            all.push(json!({
                "owner": function.name,
                "says": rule.says,
                "status": rule.status,
                "claim": if rule.claim.is_empty() { Value::Null } else { Value::String(rule.claim.into()) },
                "connected": !rule.claim.is_empty() && joined(function.name, rule.claim),
            }));
        }
    }
    let checked = all.iter().filter(|rule| rule["claim"].is_string()).count();
    let labels = all
        .iter()
        .filter(|rule| rule["claim"].is_string() && rule["connected"] == Value::Bool(false))
        .count();
    json!({"checked": checked, "prose": all.len() - checked, "labels": labels, "rules": all})
}

/// The type graph, or one type's edges.
pub fn nodes(only: Option<&str>) -> Value {
    use crate::registry::{contained_by, parts_of, reaches, types};

    let specs: Vec<_> = types().collect();
    let Some(name) = only else {
        return json!({
            "types": specs.iter().map(|spec| json!({
                "name": spec.name,
                "says": spec.says,
                "module": spec.module,
                "refs": spec.refs,
                "fields": spec.fields.iter().map(|field| json!({
                    "name": field.name,
                    "ty": field.ty,
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        });
    };

    json!({
        "name": name,
        "held_by": contained_by(name).iter().map(|holder| json!({
            "type": holder.name,
            "fields": holder.fields.iter().filter(|field| field.ty == name).map(|field| json!({
                "name": field.name,
                "says": field.says,
                "source": field.source,
                "links": field.links,
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "made_of": parts_of(name),
        "reached_by": reaches(name),
        "registered": specs.iter().any(|spec| spec.name == name),
    })
}

/// The function nodes, or one of them.
pub fn function(only: Option<&str>) -> Value {
    use crate::registry::{functions, sentences};

    let specs: Vec<_> = functions().collect();
    // the source each name names, from the sentence rows: a `#[maph] fn` registers a sentence and a function, and
    // the citation is written on the sentence
    let sources: std::collections::BTreeMap<&'static str, &'static crate::citation::Citation> =
        sentences()
            .filter_map(|sentence| sentence.citation.map(|source| (sentence.name, source)))
            .collect();
    let chosen: Vec<_> = match only {
        Some(name) => specs
            .iter()
            .copied()
            .filter(|spec| spec.name == name)
            .collect(),
        None => specs.clone(),
    };
    json!({
        "functions": chosen.iter().map(|spec| json!({
            "name": spec.name,
            "module": spec.module,
            "signature": spec.signature,
            "args": spec.args,
            "returns": spec.returns,
            "subject": spec.subject,
            "calls": spec.calls,
            "bounds": spec.bounds,
            "laws": spec.laws,
            "refs": spec.refs,
            "tex": spec.tex,
            "typst": spec.typst,
            "definition": spec.definition,
            "citation": citation(sources.get(spec.name).copied()),
            "rules": spec.rules.iter().map(|rule| json!({
                "says": rule.says,
                "status": rule.status,
                "claim": if rule.claim.is_empty() { Value::Null } else { Value::String(rule.claim.into()) },
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    })
}

/// The equations the registry states, found by their text.
///
/// A function's `definition` is the equation that defines it; `tex` and `typst` are the function's own spelling, and
/// `definition_typst` is the same equation as Typst. A search reads all four, because one formula spelled two ways is
/// one formula, and because a name is a lookup key rather than an answer: `diag` has to find `the_monomial`.
///
/// The phrase folds case, so `gl_3` finds `GL_3`. With no phrase, this lists every function that states an equation.
pub fn formula(matching: Option<&str>) -> Value {
    use crate::registry::functions;

    let needle = matching.map(str::to_lowercase);
    let mut total = 0usize;
    let mut stated = 0usize;
    let mut found = Vec::new();
    for spec in functions() {
        total += 1;
        if spec.definition.is_empty() && spec.definition_typst.is_empty() {
            continue;
        }
        stated += 1;
        let hit = needle.as_ref().is_none_or(|needle| {
            [spec.definition, spec.definition_typst, spec.tex, spec.typst]
                .iter()
                .any(|spelling| spelling.to_lowercase().contains(needle))
        });
        if !hit {
            continue;
        }
        found.push(json!({
            "name": spec.name,
            "module": spec.module,
            "definition": spec.definition,
            "definition_typst": spec.definition_typst,
            "tex": spec.tex,
            "typst": spec.typst,
        }));
    }
    let matched = found.len();
    json!({
        "formulas": found,
        "matched": matched,
        "stated": stated,
        "functions": total,
    })
}

/// Every `//` comment that calls `X::witness()`, and whether `X` still exists.
///
/// The drift skill calls this the one class nothing catches: a comment is never compiled, so a deleted type leaves no
/// error behind. The registry is the oracle -- a name is live if any register still holds it.
pub fn fences() -> Value {
    let mut fences = Vec::new();
    for root in ["crates", "examples"] {
        walk(std::path::Path::new(root), &mut fences);
    }
    let dead: Vec<&Value> = fences
        .iter()
        .filter(|fence| fence["registered"] == false)
        .collect();
    json!({
        "dead": dead.len(),
        "live": fences.len() - dead.len(),
        "fences": fences,
    })
}

/// The name a `witness()` fence calls, if the line is one.
///
/// Only `//` counts. A `///` fence is a doctest: it compiles, so a deleted type already fails the test run. The drift
/// class is the comment that never compiles at all.
fn witness_name(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with("//") || trimmed.starts_with("///") {
        return None;
    }
    let at = trimmed.find("::witness()")?;
    let before = &trimmed[..at];
    let name: String = before
        .chars()
        .rev()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if name.is_empty() || !name.starts_with(char::is_uppercase) {
        return None;
    }
    Some(name)
}

fn walk(dir: &std::path::Path, found: &mut Vec<Value>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name == "target") {
                continue;
            }
            walk(&path, found);
            continue;
        }
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            let Some(name) = witness_name(line) else {
                continue;
            };
            let registered = crate::registry::is_checked(&name)
                || crate::registry::functions().any(|function| function.name == name)
                || crate::registry::types().any(|data_type| data_type.name == name);
            found.push(json!({
                "path": path.display().to_string(),
                "line": index + 1,
                "name": name,
                "registered": registered,
            }));
        }
    }
}

/// The sheet's routes: claim -> the routes that carry it. Empty when the file is not there.
pub fn routes() -> std::collections::BTreeMap<String, String> {
    let Ok(text) = std::fs::read_to_string("sources/claims.txt") else {
        return Default::default();
    };
    let mut routes = std::collections::BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, route)) = line.split_once(':') else {
            continue;
        };
        routes.insert(name.trim().to_string(), route.trim().to_string());
    }
    routes
}

#[cfg(test)]
mod checks {
    use super::witness_name;

    /// A `//` fence names a type, and a `///` fence does not: the doc form is compiled, so a deleted name already
    /// fails the test run. The one class nothing caught is the comment that never compiles.
    #[test]
    fn only_a_comment_fence_is_a_fence() {
        assert_eq!(
            witness_name("// let _ = TheGone::witness();"),
            Some("TheGone".to_string())
        );
        assert_eq!(
            witness_name("    // let _ = TheGone::witness();"),
            Some("TheGone".to_string())
        );
        assert_eq!(witness_name("/// let _ = TheGone::witness();"), None);
        assert_eq!(witness_name("// use maph::gone::TheGone;"), None);
        assert_eq!(witness_name("// a sentence about witness()"), None);
        assert_eq!(witness_name("let _ = TheGone::witness();"), None);
    }
}
