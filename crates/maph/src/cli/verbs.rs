//! Verbs.

use super::*;
use crate::cli::pieces::{
    cargo, ledger, products, refuse_if_kit_broken, run_variants, write_products,
};
use crate::cli::reporting::{print_coverage, print_refusals};

/// Every symbol rule, and whether a **claim** checks its formula.
///
/// A rule written in prose is an assumption with a citation; a rule that names a claim is a formula the compiler
/// checks. This verb counts the difference, because "the assumption says so out loud" only works if somebody can see
/// how many are still assumptions.
#[cfg(feature = "registry")]
pub fn rules(json: bool) -> Result<(), String> {
    if json {
        println!("{}", envelope("rules", true, maph::query::rules(), None));
        return Ok(());
    }
    // `is_checked` consults **both** registers. A rule that names a migrated `#[maph] fn` statement is naming a
    // registered check, and looking only at `ClaimSpec` here is what made this verb abort at the first such rule.
    let standalone: [(&str, maph::symbol::Rule); 2] = [
        ("leibniz", maph::leibniz::LIMIT),
        ("progression", maph::progression::engine()),
    ];

    let mut prose = 0usize;
    let mut checked = 0usize;
    let mut labels = 0usize;
    let specs: Vec<_> = maph::registry::functions().collect();
    for (name, rule) in standalone {
        if rule.claim.is_empty() {
            prose += 1;
            println!("{name}: prose      {}", rule.says);
        } else if maph::registry::is_checked(rule.claim) {
            checked += 1;
            println!("{name}: checked    {}  [{}]", rule.says, rule.claim);
        } else {
            return Err(format!(
                "`{}` names claim `{}`, which is not registered",
                rule.says, rule.claim
            ));
        }
    }
    // the function nodes: a function has no `impl`, so its rules live on the generated type
    for spec in &specs {
        // a check registered as a node declares no rules of its own; it is a sentence, not a symbol, and printing
        // "0 rule(s)" for every one of them buries the functions this verb is about
        if spec.rules.is_empty() {
            continue;
        }
        println!("{} (function): {} rule(s)", spec.name, spec.rules.len());
        for rule in spec.rules {
            if rule.claim.is_empty() {
                prose += 1;
                println!("  prose      {}", rule.says);
            } else if !maph::registry::is_checked(rule.claim) {
                return Err(format!(
                    "`{}` names claim `{}`, which is not registered",
                    rule.says, rule.claim
                ));
            } else if connected(&specs, spec.name, rule.claim) {
                checked += 1;
                println!("  checked    {}  [{}]", rule.says, rule.claim);
            } else {
                labels += 1;
                println!(
                    "  label      {}  [{}: no call in either direction]",
                    rule.says, rule.claim
                );
            }
        }
    }

    println!(
        "\n{checked} checked by a claim, {prose} still prose, {labels} named but connected to nothing"
    );
    if labels > 0 {
        return Err(format!(
            "{labels} rule(s) name a claim with no call in either direction -- connect it, or drop the name and let \
             the rule be prose"
        ));
    }
    Ok(())
}

/// Is the rule an **edge** — does the function call the claim, or the claim call the function?
///
/// The distinction this verb exists for, and the one `is_checked` cannot see: a name that resolves but connects to
/// nothing makes the graph look argued while nothing joins the two. Measured on 2026-12-07: **45 of 47** named rules
/// were labels.
///
/// A `struct` claim carries no `calls` at all, so a rule naming one can never be an edge: it is either upgraded to a
/// `#[maph] fn` statement or demoted to prose.
fn connected(specs: &[&maph::registry::FunctionSpec], owner: &str, claim: &str) -> bool {
    let calls = |name: &str, other: &str| {
        specs
            .iter()
            .find(|spec| spec.name == name)
            .map(|spec| spec.calls.contains(&other))
            .unwrap_or(false)
    };
    calls(owner, claim) || calls(claim, owner)
}

#[cfg(not(feature = "registry"))]
pub fn rules(_json: bool) -> Result<(), String> {
    println!("rules: registry feature is off, so there is nothing to walk");
    Ok(())
}

/// One function node, printed as the function.
///
/// The verb exists for one question -- "what have we got that *is* `zeta`" -- and it answers with the shape the macro
/// read off the `fn`, the equation that defines it, and every rule with the claim that checks it. Nothing here is a
/// verdict on whether the function is complete: a rule naming no claim is printed as prose, which is the fact.
#[cfg(feature = "registry")]
pub fn function(
    name: Option<&str>,
    tex: bool,
    typst: bool,
    mermaid: bool,
    json: bool,
) -> Result<(), String> {
    if json {
        let value = maph::query::function(name);
        let found = value["functions"]
            .as_array()
            .is_some_and(|found| !found.is_empty());
        println!(
            "{}",
            envelope(
                "function",
                found,
                value,
                if found {
                    None
                } else {
                    Some("no function with that name")
                }
            )
        );
        return if found {
            Ok(())
        } else {
            Err("no function with that name".to_string())
        };
    }
    use maph::registry::{FunctionSpec, functions};

    let specs: Vec<&FunctionSpec> = functions().collect();

    if mermaid {
        // the web, as the registry holds it: solid for a body call, dotted for a `where` bound
        println!("flowchart TD");
        for spec in &specs {
            println!("  {}[\"{}\"]", spec.name, spec.name);
        }
        for spec in &specs {
            for called in spec.calls {
                if specs.iter().any(|other| other.name == *called) {
                    println!("  {} --> {}", spec.name, called);
                }
            }
            for bound in spec.bounds {
                if let Some(target) = specs
                    .iter()
                    .find(|other| maph::registry::application_name(other.name) == **bound)
                {
                    println!("  {} -.-> {}", spec.name, target.name);
                }
            }
            // A rule names the claim that checks it. When that claim is itself a node -- which every `fn the_`
            // statement now is -- the edge can be drawn, so a symbol and the checks that vouch for it are one
            // picture instead of two lists that a reader has to join by hand.
            for rule in spec.rules {
                if !rule.claim.is_empty() && specs.iter().any(|other| other.name == rule.claim) {
                    println!("  {} -.-> {}", spec.name, rule.claim);
                }
            }
        }
        return Ok(());
    }
    let found: Option<&FunctionSpec> = match name {
        Some(wanted) => specs.iter().copied().find(|spec| spec.name == wanted),
        None if specs.len() == 1 => Some(specs[0]),
        None => None,
    };
    let Some(spec) = found else {
        if !tex && !typst {
            println!("{} function(s) declared:", specs.len());
            for spec in &specs {
                println!("  {:<16} {} -> {}", spec.name, spec.signature, spec.returns);
            }
            return Ok(());
        }
        let Some(wanted) = name else {
            return Err("which function? give a name".to_string());
        };
        return Err(format!(
            "no function named `{wanted}`; declared: {}",
            specs
                .iter()
                .map(|spec| spec.name)
                .collect::<Vec<_>>()
                .join(", ")
        ));
    };

    if tex {
        if spec.definition.is_empty() {
            println!("{}", spec.tex);
        } else {
            println!(
                "{}
\\[
{}
\\]",
                spec.tex, spec.definition
            );
        }
        return Ok(());
    }
    if typst {
        if spec.definition_typst.is_empty() {
            println!("{}", spec.typst);
        } else {
            println!("{}", spec.definition_typst);
        }
        return Ok(());
    }

    println!("{}", spec.name);
    println!("  shape     {}", spec.signature);
    println!("  takes     {}", spec.args.join(", "));
    println!("  returns   {}", spec.returns);
    println!("  module    {}", spec.module);
    if let Some(subject) = spec.subject {
        println!("  subject   {subject}");
    }
    println!("  tex       {}", spec.tex);
    println!("  typst     {}", spec.typst);
    if !spec.definition.is_empty() {
        println!("  defines   {}", spec.definition);
    }
    let calls = spec.called(&specs);
    let binds = spec.bound(&specs);
    if !calls.is_empty() {
        println!("  calls     {}", calls.join(", "));
    }
    if !binds.is_empty() {
        println!("  binds     {}", binds.join(", "));
    }
    let edges = spec.edges(&specs);
    if !edges.is_empty() {
        println!("  rests on  {}", edges.join(", "));
    }
    println!("  rules");
    for rule in spec.rules {
        if rule.claim.is_empty() {
            println!("    prose    {}", rule.says);
        } else {
            println!("    claim    {}  [{}]", rule.says, rule.claim);
        }
        println!("             {}", rule.status);
    }
    Ok(())
}

#[cfg(not(feature = "registry"))]
pub fn function(
    _name: Option<&str>,
    _tex: bool,
    _typst: bool,
    _mermaid: bool,
    _json: bool,
) -> Result<(), String> {
    println!("function: registry feature is off, so there is nothing to look up");
    Ok(())
}

/// The equations the registry states, found by their text.
///
/// A search, not a lookup: the phrase `diag` has to find `the_monomial`, and a name would not. The phrase reads the
/// definition, its Typst twin, and the function's own two spellings, so a query written in either dialect lands.
#[cfg(feature = "registry")]
pub fn formula(phrase: Option<&str>, json: bool) -> Result<(), String> {
    let value = maph::query::formula(phrase);
    if json {
        println!("{}", envelope("formula", true, value, None));
        return Ok(());
    }
    let rows = value["formulas"].as_array().cloned().unwrap_or_default();
    let width = rows
        .iter()
        .filter_map(|row| row["name"].as_str())
        .map(str::len)
        .max()
        .unwrap_or(0);
    for row in &rows {
        let name = row["name"].as_str().unwrap_or("");
        let definition = row["definition"].as_str().unwrap_or("");
        let spelling = if definition.is_empty() {
            row["tex"].as_str().unwrap_or("")
        } else {
            definition
        };
        println!("{name:width$}  {spelling}");
    }
    println!(
        "formulas: {} of {} stated · {} functions",
        rows.len(),
        value["stated"].as_u64().unwrap_or(0),
        value["functions"].as_u64().unwrap_or(0)
    );
    Ok(())
}

#[cfg(not(feature = "registry"))]
pub fn formula(_phrase: Option<&str>, _json: bool) -> Result<(), String> {
    println!("formula: registry feature is off, so there is nothing to search");
    Ok(())
}

/// The claim graph, through its visitors.
///
/// One shape -- claims and what they rest on -- and three renderings: a listing, a mermaid flowchart, and a
/// topological order. The order is also the cycle check, because a graph with a cycle has no order to give.
#[cfg(feature = "registry")]
pub fn deps(
    only: Option<&str>,
    mermaid: bool,
    order: bool,
    nodes: bool,
    json: bool,
) -> Result<(), String> {
    if json {
        let value = match maph::query::deps(only) {
            Ok(value) => value,
            Err(why) => {
                println!(
                    "{}",
                    envelope("deps", false, serde_json::Value::Null, Some(&why))
                );
                return Err(why);
            }
        };
        let finding = only.is_none()
            && (value["acyclic"] == false
                || value["dangling"]
                    .as_array()
                    .is_some_and(|dangling| !dangling.is_empty()));
        let error = finding.then_some("the graph has a dangling edge or a cycle");
        println!("{}", envelope("deps", !finding, value, error));
        return if finding {
            Err("the graph has a dangling edge or a cycle".to_string())
        } else {
            Ok(())
        };
    }
    use maph::claimgraph::{ClaimGraph, Mermaid, Text, Walk};

    let graph = ClaimGraph::from_registry();

    if let Some(name) = only {
        let Some(node) = graph.nodes().iter().find(|node| node.name == name) else {
            return Err(format!("no claim is named `{name}`"));
        };
        let above = graph.rested_on_by(name);
        println!("{name}");
        println!(
            "  rests on:     {}",
            if node.is_foundation() {
                "nothing".to_string()
            } else {
                node.needs.join(", ")
            }
        );
        println!(
            "  rested on by: {}",
            if above.is_empty() {
                "nothing".to_string()
            } else {
                above.join(", ")
            }
        );
        return Ok(());
    }

    let dangling = graph.dangling();
    let cycled = graph.order().err();

    if mermaid {
        // `--nodes` widens the same graph to the `At`-returning functions, so the family picture is the
        // same `Vec<Node>` walked by the same visitor. One rendering, two populations.
        let drawn = if nodes {
            ClaimGraph::from_registry_with_nodes()
        } else {
            graph
        };
        let mut visitor = Mermaid::default();
        drawn.walk(&mut visitor);
        print!("{}", visitor.text);
        return Ok(());
    }

    if order {
        match graph.order() {
            Ok(ordered) => {
                for (position, name) in ordered.iter().enumerate() {
                    println!("{:3}  {name}", position + 1);
                }
            }
            Err(stuck) => {
                return Err(format!(
                    "no order exists: {} sit in a cycle",
                    stuck.join(", ")
                ));
            }
        }
        return Ok(());
    }

    let mut visitor = Text::of(graph.clone());
    graph.walk(&mut visitor);
    // counted off the **graph**, which is derived from the bodies: counting the registry's `needs` field here said 0
    // while the graph had 7 edges, because the field is retired and the calls are where the dependencies are
    let named = graph
        .nodes()
        .iter()
        .filter(|node| !node.needs.is_empty())
        .count();
    println!(
        "claims: {} · with dependencies: {named} · foundations: {} · edges: {}",
        graph.nodes().len(),
        graph.foundations(),
        graph.edges()
    );
    if dangling.is_empty() {
        println!("every declared dependency names a claim");
    } else {
        for (from, to) in &dangling {
            println!("  {from} -> {to} (no such claim)");
        }
        return Err(format!("{} dangling claim edge(s)", dangling.len()));
    }
    match cycled {
        None => {
            println!("the graph is acyclic: an order exists and `maph deps --order` prints it")
        }
        Some(stuck) => {
            return Err(format!(
                "{} claim(s) sit in a cycle: {}",
                stuck.len(),
                stuck.join(", ")
            ));
        }
    }
    Ok(())
}

#[cfg(not(feature = "registry"))]
pub fn deps(
    _only: Option<&str>,
    _mermaid: bool,
    _order: bool,
    _nodes: bool,
    _json: bool,
) -> Result<(), String> {
    println!("deps: registry feature is off, so there is nothing to walk");
    Ok(())
}

/// The declaration graph: claims, statements, functions, and the disconnected pieces.
///
/// This is the graph the ideal-format front end will feed. It answers reachability, not truth: a function no claim
/// reaches is an orphan; an explicit `needs` that names nothing is dangling; a weak component with no root is
/// disconnected; a dependency loop is a cycle.
#[cfg(all(feature = "std", feature = "registry"))]
pub fn graph(components: bool, orphans: bool, check: bool, strict: bool) -> Result<(), String> {
    use maph::declaration::DeclGraph;

    let graph = DeclGraph::from_registry();
    let dangling = graph.dangling();
    let orphan_names = graph.orphans();
    let all_components = graph.components();
    let disconnected = graph.disconnected();
    let claim_cycle = graph.claim_cycle();
    let call_cycle = graph.cycle();

    println!(
        "declarations: {} · roots: {} · edges: {}",
        graph.nodes().len(),
        graph.roots(),
        graph.edges()
    );
    println!(
        "components: {} · disconnected: {} · orphans: {} · dangling: {}",
        all_components.len(),
        disconnected.len(),
        orphan_names.len(),
        dangling.len()
    );
    match &claim_cycle {
        None => println!("claim graph acyclic: true"),
        Some(stuck) => println!("claim graph acyclic: false · cycle: {}", stuck.join(", ")),
    }
    match &call_cycle {
        None => println!("call graph acyclic: true"),
        Some(stuck) => println!(
            "call graph acyclic: false (a call cycle is not a proof cycle) · {}",
            stuck.join(", ")
        ),
    }

    if components {
        for component in &disconnected {
            println!("  disconnected: {}", component.names.join(", "));
        }
    }
    if orphans {
        for name in &orphan_names {
            println!("  orphan: {name}");
        }
    }
    for (from, to) in &dangling {
        println!("  dangling: {from} -> {to}");
    }

    let strict_failure = strict && !orphan_names.is_empty();
    if check && (!dangling.is_empty() || claim_cycle.is_some() || strict_failure) {
        return Err(format!(
            "graph check failed: {} dangling, {} claim cycle, {} orphan{}",
            dangling.len(),
            claim_cycle.as_ref().map_or(0, Vec::len),
            orphan_names.len(),
            if strict { " (strict)" } else { "" }
        ));
    }
    Ok(())
}

#[cfg(not(all(feature = "std", feature = "registry")))]
pub fn graph(_components: bool, _orphans: bool, _check: bool, _strict: bool) -> Result<(), String> {
    println!("graph: std + registry are off, so there is nothing to walk");
    Ok(())
}

/// Every claim that names a source, and the count of those that do not.
///
/// A citation is a **type** on the claim (`cite(authors = ..., year = ..., title = ...)`), so this is a query rather
/// than a grep: the question "which claims rest on a published source, and which are ours alone" has an answer now.
#[cfg(feature = "registry")]
pub fn cites(matching: Option<&str>, json: bool) -> Result<(), String> {
    if json {
        println!(
            "{}",
            envelope("cites", true, maph::query::cites(matching), None)
        );
        return Ok(());
    }
    use maph::registry::{ClaimSpec, inventory};

    let mut claims: Vec<&ClaimSpec> = inventory::iter::<ClaimSpec>().collect();
    claims.sort_unstable_by_key(|claim| claim.name);

    let mut matched = 0usize;
    let mut claims_cited = 0usize;
    for claim in &claims {
        let Some(citation) = claim.citation else {
            continue;
        };
        if let Some(bad) = citation.missing() {
            return Err(format!("`{}` has a citation with no {bad}", claim.name));
        }
        claims_cited += 1;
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
        matched += 1;
        println!("{}", claim.name);
        println!("    {}", citation.apa());
        if !citation.venue.is_empty() && matching.is_some() {
            println!("    {}", citation.mla());
        }
    }

    // A sentence carries the same slot, so the query covers the migrated form as well as the claim types. Walking only
    // `ClaimSpec` here is what made a cited statement invisible.
    let mut sentences: Vec<&maph::registry::SentenceSpec> = maph::registry::sentences().collect();
    sentences.sort_unstable_by_key(|sentence| sentence.name);
    let mut sentences_cited = 0usize;
    for sentence in &sentences {
        let Some(citation) = sentence.citation else {
            continue;
        };
        if let Some(bad) = citation.missing() {
            return Err(format!("`{}` has a citation with no {bad}", sentence.name));
        }
        sentences_cited += 1;
        if let Some(needle) = matching {
            let haystack = format!(
                "{} {} {} {} {}",
                sentence.name, citation.authors, citation.year, citation.title, citation.venue
            )
            .to_lowercase();
            if !haystack.contains(&needle.to_lowercase()) {
                continue;
            }
        }
        matched += 1;
        println!("{} (sentence)", sentence.name);
        println!("    {}", citation.apa());
        if !citation.venue.is_empty() && matching.is_some() {
            println!("    {}", citation.mla());
        }
    }

    // A technique has a source as much as a claim does, so the same query covers the toolbox.
    let tools = maph::registry::tools();
    let tools_cited = tools.iter().filter(|tool| tool.citation.is_some()).count();
    for tool in tools.iter().filter(|tool| tool.citation.is_some()) {
        let citation = tool.citation.expect("filtered");
        if let Some(needle) = matching {
            let haystack = format!(
                "{} {} {} {} {}",
                tool.name, citation.authors, citation.year, citation.title, citation.venue
            )
            .to_lowercase();
            if !haystack.contains(&needle.to_lowercase()) {
                continue;
            }
        }
        matched += 1;
        println!("{} (tool)", tool.name);
        println!("    {}", citation.apa());
    }

    println!(
        "\n{claims_cited} of {} claim(s), {sentences_cited} of {} sentence(s) and {tools_cited} of {} tool(s) name a source",
        claims.len(),
        sentences.len(),
        tools.len()
    );
    if matching.is_some() {
        println!("{matched} citation(s) match");
    }
    Ok(())
}

#[cfg(not(feature = "registry"))]
pub fn cites(_matching: Option<&str>, _json: bool) -> Result<(), String> {
    println!("cites: registry feature is off, so there is nothing to walk");
    Ok(())
}

/// The claim registry, walked through the linker instead of grepped from the source.
///
/// A claim used to be found by scanning the source for its `impl Claim` line. That works only on code a human
/// wrote, and `#[maph]` now *expands* that impl -- so the scan sees the attribute and never the impl, and the two
/// halves of the check disagree the moment the first file is converted. Registration is a fact now, not a grep.
///
/// What that costs is worth saying plainly: **a claim with no attribute is silent**, where the scan would have
/// named it. Presence is a `submit!`; absence is a count that came out smaller than it should have -- which is why
/// the number is printed rather than assumed.
///
/// The report separates the four populations the registry can actually tell apart, because "registered" and
/// "checked" are not the same number: a **callable** claim has a witness with no parameters, and the generated
/// harness evaluates it; a **generic** claim needs parameters, so it is checked only where an author instantiates
/// it, which the linker cannot observe; a **verdict** is a `fn(args) -> bool` mirror with at least one `fault(..)`,
/// a check with a fuzz target registered as a claim row but not a `Claim` type (the criterion is the fault, not the
/// return type, so a plain bool-returning helper is not counted); a **vocabulary** row is a name for an operation,
/// not a check. The verdict count is the same with or without `--features fuzz`, because the fault rows are always
/// registered.
#[cfg(feature = "registry")]
pub fn claims(matching: Option<&str>, json: bool) -> Result<(), String> {
    use maph::registry::{ClaimSpec, inventory};
    let mut registered: Vec<&ClaimSpec> = inventory::iter::<ClaimSpec>().collect();
    if registered.is_empty() {
        return Err("the claim registry is empty".to_string());
    }
    registered.sort_unstable_by_key(|spec| spec.name);
    let census = claim_census();
    let verdicts = verdict_names();

    if json {
        // The JSON view is `query::claims`, the same value the MCP resource serves, so there is no second table
        // here to drift: the census fields and the per-claim `kind` are built there, from the registry's own
        // `claim_census`.
        println!(
            "{}",
            envelope("claims", true, maph::query::claims(matching), None)
        );
        return Ok(());
    }

    // Naming a phrase lists the claims instead of counting them. The sentences are the ones the attribute lifted
    // off each doc comment, so this is the crate describing itself in its own words rather than in mine.
    if let Some(matching) = matching {
        let needle = matching.to_lowercase();
        let hits: Vec<&ClaimSpec> = registered
            .iter()
            .copied()
            .filter(|spec| {
                spec.name.to_lowercase().contains(&needle)
                    || spec.module.to_lowercase().contains(&needle)
                    || spec
                        .says
                        .is_some_and(|sentence| sentence.to_lowercase().contains(&needle))
            })
            .collect();
        for spec in &hits {
            println!("{}", spec.name);
            println!("    {}", spec.says.unwrap_or("(no sentence)"));
            println!("    {}", spec.module);
            println!("    {}", ClaimKind::of(spec, &verdicts).sentence());
        }
        println!(
            "\n{} of {} claim(s) mention `{matching}`",
            hits.len(),
            registered.len()
        );
        return Ok(());
    }

    let speaking = registered.iter().filter(|spec| spec.says.is_some()).count();
    let mut modules: Vec<&str> = registered.iter().map(|spec| spec.module).collect();
    modules.sort_unstable();
    modules.dedup();
    println!(
        "claims: {} registered across {} module(s), {speaking} with a sentence, {} checked (callable), {} generic, {} verdict, {} vocabulary",
        registered.len(),
        modules.len(),
        census.callable,
        census.generic,
        census.verdict,
        census.vocabulary
    );
    // The sentence the counts owe the reader: a generic claim is not a check the build ran, and the registry cannot
    // see whether anybody instantiated one. Saying that here is what keeps the numbers from reading as a lie.
    println!(
        "  a generic claim is checked only where its author instantiates it: any never-instantiated witness is in \
         that number, and the linker cannot say which -- an instantiation is a call site, not a submission"
    );

    // The count is a check now, not a curiosity: the attribute takes the sentence from the claim's own doc comment,
    // so a registered claim with none means somebody bypassed it.
    let mute: Vec<&str> = registered
        .iter()
        .filter(|spec| spec.says.is_none())
        .map(|spec| spec.name)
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

/// The census is the library's, not the verb's: `maph claims`, `maph report` and the JSON view all read
/// [`maph::registry::claim_census`], so the three cannot publish different numbers. The re-export keeps the
/// pre-existing `crate::cli::verbs::claim_census` path working.
#[cfg(feature = "registry")]
pub use maph::registry::{ClaimKind, claim_census, verdict_names};

#[cfg(all(test, feature = "registry"))]
mod claim_report {
    use super::*;
    use maph::registry::{ClaimSpec, inventory};

    /// The report's four numbers are the registry's own population, with no row counted twice or dropped.
    #[test]
    fn the_census_partitions_the_registry() {
        let census = claim_census();
        let total = inventory::iter::<ClaimSpec>().count();
        assert_eq!(
            census.callable + census.generic + census.verdict + census.vocabulary,
            total,
            "the four populations do not add up to the registry"
        );
        assert!(
            census.callable > 0,
            "no claim is callable, so `generated_harness` has nothing to evaluate"
        );
        assert!(
            census.verdict > 0,
            "no verdict (a boolean claim with a fault) was found"
        );
    }

    /// `evaluate` is the harness's call, so it belongs only to a `Claim` type: a verdict or a model is not one.
    #[test]
    fn only_claims_are_callable() {
        for spec in inventory::iter::<ClaimSpec>() {
            if spec.evaluate.is_some() {
                assert!(
                    spec.is_claim,
                    "`{}` is not a `Claim` type, yet it carries a witness to call",
                    spec.name
                );
            }
        }
    }

    /// A verdict is a check: the `-> bool` rows are in the verdict bucket, not in the vocabulary one.
    #[test]
    fn a_verdict_is_not_vocabulary() {
        let verdicts = verdict_names();
        let census = claim_census();
        let verdict_rows = inventory::iter::<ClaimSpec>()
            .filter(|spec| !spec.is_claim && verdicts.contains(spec.name))
            .count();
        assert_eq!(census.verdict, verdict_rows);
        assert!(
            census.vocabulary + census.verdict
                == inventory::iter::<ClaimSpec>()
                    .filter(|spec| !spec.is_claim)
                    .count()
        );
    }
}

/// Without the registry there is nothing to walk, and saying so is the point: a feature that is off cannot fail.
#[cfg(not(feature = "registry"))]
pub fn claims(_matching: Option<&str>, _json: bool) -> Result<(), String> {
    println!("claims: registry feature is off, so there is nothing to walk");
    Ok(())
}

/// The node suite, when the registry is built. Without it there is nothing to walk, and saying so
/// silently is the point: a feature that is off cannot fail.
#[cfg(feature = "registry")]
pub fn node_suite() -> Result<(), String> {
    nodes(None, false)
}

#[cfg(not(feature = "registry"))]
pub fn node_suite() -> Result<(), String> {
    Ok(())
}

/// The type graph: what each registered type is made of, read off its fields by `#[derive(Refs)]`.
///
/// With no argument it prints the forward edges. With a name it answers the two questions a reader actually has:
/// **what is this made of**, all the way down, and **who is already made of it** -- by field, so the answer is
/// `Source.im` rather than a bare type name. Only the derive sees a field and its type together, so the field name
/// travels in the registry; the reverse direction is a scan over those same edges and not a second table.
#[cfg(feature = "registry")]
pub fn nodes(only: Option<&str>, json: bool) -> Result<(), String> {
    if json {
        let value = maph::query::nodes(only);
        let found = only.is_none()
            || value["registered"] == true
            || value["held_by"]
                .as_array()
                .is_some_and(|held| !held.is_empty())
            || value["made_of"]
                .as_array()
                .is_some_and(|made| !made.is_empty())
            || value["reached_by"]
                .as_array()
                .is_some_and(|reached| !reached.is_empty());
        println!(
            "{}",
            envelope(
                "nodes",
                found,
                value,
                if found {
                    None
                } else {
                    Some("no type is named or mentions that")
                }
            )
        );
        return if found {
            Ok(())
        } else {
            Err("no type is named or mentions that".to_string())
        };
    }
    let mut types: Vec<&maph::registry::TypeSpec> = maph::registry::types().collect();
    if types.is_empty() {
        return Err(
            "no type registered: the `registry` feature is on, but nothing submitted".into(),
        );
    }
    types.sort_by_key(|spec| spec.name);

    if let Some(name) = only {
        use maph::registry::{contained_by, parts_of, reaches};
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
        // A type is composed by fields and *used* by bodies. `maph nodes` is the type graph, so this is the one line
        // where a receiver-only tie (`Rotor` in `Rotor::<1, 1>::turn()`) becomes visible from the type's side.
        let used = maph::query::context(name)["used_by"].clone();
        let used: Vec<String> = used
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|name| name.as_str().map(str::to_string))
            .collect();
        if !used.is_empty() {
            println!("  used by:        {}", used.join(", "));
        }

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
    let mut composite = 0usize;
    for spec in &types {
        let mut mentions = spec.refs.to_vec();
        mentions.sort_unstable();
        let internal = mentions
            .iter()
            .filter(|name| registered.contains(name))
            .count();
        let kind = if internal == 0 { "atom" } else { "composite" };
        if internal == 0 {
            atoms += 1
        } else {
            composite += 1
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
        "type graph: {} type(s) — {composite} composed, {atoms} atom(s)",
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
pub fn fuzz_phase() -> Result<(), String> {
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
pub fn write() -> Result<(), String> {
    let sheet = maph::export::sheet();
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
/// - and again with `std` and no `registry`: `registry = ["std", ..]` is an implication, not an
///   equivalence, so `std && !registry` is a build somebody can ask for and it has to compile;
/// - the whole suite passes;
/// - the generated table and picture still match `docs/toolbox.tsv`;
/// - the pipeline runs end to end, including breaking every example on purpose;
/// - and the tree still renders back to Lean that lake accepts.
///
/// A single failing step does not stop the others: knowing that formatting and the
/// Lean round trip both broke is more useful than knowing about whichever came first.
///
/// `only` narrows the run to the steps named. It exists because **the twelve steps are not the cost**: warm, every
/// `maph`-side step together is under two seconds, while `suite` and `lint` are 75s and 62s of compilation. So the
/// useful narrowing is by name -- skip the two compiles while iterating on a doc, and run them once before a push.
pub fn verify(only: &[String]) -> Result<(), String> {
    let steps: [(&str, &str, Vec<&str>); 13] = [
        ("format", "cargo", vec!["fmt", "--all", "--", "--check"]),
        (
            "core only",
            "cargo",
            vec!["build", "-p", "maph", "--no-default-features"],
        ),
        (
            // `registry` implies `std`, not the other way round, so every subset has to compile on its
            // own: this is the one where `std` is on and the linker table is not.
            "core + std",
            "cargo",
            vec![
                "build",
                "-p",
                "maph",
                "--no-default-features",
                "--features",
                "std",
            ],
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
                // A `let _ = node();` binds nothing: the call is the edge, and the binding is a
                // sentence that looks like a step in a derivation and is not one. The gate refuses
                // the shape so the work list is the compiler's, never a list somebody keeps.
                "-D",
                "clippy::let_unit_value",
            ],
        ),
        (
            "pipeline",
            "cargo",
            vec![
                "run",
                "-q",
                "-p",
                "maph",
                "--bin",
                "maph",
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
                "maph",
                "--bin",
                "maph",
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
                "maph",
                "--bin",
                "maph",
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
                "maph",
                "--bin",
                "maph",
                "--features",
                "registry,fuzz",
                "--",
                "report",
                "--check",
            ],
        ),
        // The site is generated from `web/`, so a page added and the index not regenerated is the same class of
        // staleness the report gate catches -- and the index is the only page a visitor lands on first.
        (
            "site",
            "cargo",
            vec![
                "run",
                "-q",
                "-p",
                "maph",
                "--bin",
                "maph",
                "--features",
                "registry",
                "--",
                "site",
                "--check",
            ],
        ),
        (
            "bounds",
            "cargo",
            vec![
                "run",
                "-q",
                "-p",
                "maph",
                "--bin",
                "maph",
                "--features",
                "registry",
                "--",
                "bounds",
                "--check",
            ],
        ),
        (
            // The shaders in `web/` are a second rendering of `gl::prelude()`. They were written by
            // `maph glsl --write` but nothing checked them, so a change to the maths left the pictures
            // describing the old function. The population is the markers, not a list of pages.
            "glsl",
            "cargo",
            vec![
                "run",
                "-q",
                "-p",
                "maph",
                "--bin",
                "maph",
                "--features",
                "registry",
                "--",
                "glsl",
                "--check",
            ],
        ),
        (
            // The portfolio is generated from `cli::portfolio::SCENES`, so a scene edited in Rust and not
            // regenerated is a page that describes the old table. Same class as the shader blocks above.
            "portfolio",
            "cargo",
            vec![
                "run",
                "-q",
                "-p",
                "maph",
                "--bin",
                "maph",
                "--features",
                "registry",
                "--",
                "portfolio",
                "--check",
            ],
        ),
    ];

    let mut failures = Vec::new();
    let mut results = Vec::new();
    // A name nobody has is a typo, and running nothing while exiting zero is the failure this whole verb exists to
    // refuse, so an unknown name is an error rather than a silent skip.
    if !only.is_empty() {
        for wanted in only {
            if !steps.iter().any(|(name, _, _)| name == wanted) {
                return Err(format!(
                    "no step is called `{wanted}`; the steps are {}",
                    steps
                        .iter()
                        .map(|(name, _, _)| *name)
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        }
    }
    for (name, program, arguments) in steps {
        if !only.is_empty() && !only.iter().any(|wanted| wanted == name) {
            continue;
        }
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
/// [`maph::export`] are printed by `ToLean`, and lake is asked whether aLean kernel
/// accepts them. No Lean source is checked in — the generated file is a build artifact —
/// and nothing in the repository reads Lean.
///
/// The claims that carry a Lean statement, from the registry — or nothing when the feature is off.
pub fn annotated_theorems() -> Vec<(String, String, String, String)> {
    #[cfg(feature = "registry")]
    {
        maph::registry::lean_claims()
            .into_iter()
            .map(|(name, prop, by, body)| {
                (
                    name.to_string(),
                    prop.to_string(),
                    by.to_string(),
                    body.to_string(),
                )
            })
            .collect()
    }
    #[cfg(not(feature = "registry"))]
    {
        Vec::new()
    }
}

/// A claim the renderer cannot write is refused by name instead of printed as `sorry`.
/// The lowering's dispatch — the `target-cpu` of the Lean rendering. The
/// default (`mathlib: false`) lowers self-contained: every leaf a theorem,
/// every citation an axiom. `mathlib: true` is the human-target rendering:
/// known-named mathematics delegates to Mathlib's imports instead of
/// re-deriving centuries of it, the way a compiler delegates to the runtime
/// rather than emitting its own malloc. The `std::fmt::Debug` alternate mode
/// (`{:#?}`) of the proof tree.
#[derive(Clone, Copy, Debug)]
pub struct LeanConfig {
    pub mathlib: bool,
}

impl Default for LeanConfig {
    fn default() -> Self {
        LeanConfig { mathlib: false }
    }
}

/// The delegation table: a symbol's name in Mathlib, when the lowering knows
/// one. Grows by the wheel-check rule — an entry lands only when the Mathlib
/// name has been verified to exist, not guessed.
pub fn mathlib_home(symbol: &str) -> Option<&'static str> {
    match symbol {
        "gamma" => Some("Mathlib.Analysis.SpecialFunctions.Gamma.Basic (Complex.Gamma)"),
        "pi" => Some("Mathlib.Analysis.SpecialFunctions.Trigonometric (Real.pi)"),
        _ => None,
    }
}

/// The import preamble for a config. Mathlib is a dependency of the lake
/// tree (Contour.lean imports it), so the generated module stands on it —
/// the delegation is the standing posture, not an alternate mode.
pub fn preamble(cfg: &LeanConfig) -> String {
    let mut s = String::from("import Std\nimport Mathlib\n");
    if cfg.mathlib {
        s.push_str("import Mathlib.Analysis.SpecialFunctions.Gamma.Basic\n");
        s.push_str("import Mathlib.Analysis.SpecialFunctions.Trigonometric\n");
    }
    s
}

pub fn lean() -> Result<(), String> {
    let cfg = LeanConfig::default();
    lean_with(&cfg)
}

/// The argument itself, into the kernel: theorems for the checked steps, axioms for
/// the cited ones, and `#print axioms` on the conclusion.
pub fn lean_with(cfg: &LeanConfig) -> Result<(), String> {
    let mut text = preamble(cfg);

    // The claims that carry a statement of their own, **before** the argument: a statement may name a `def` the
    // body writes, and Lean's only ordering is the file's. This is the coverage mechanism: a claim reaches Lean by
    // being annotated, not by being added to a list here, and the count below is a registry fact.
    let annotated = annotated_theorems();
    if !annotated.is_empty() {
        text.push('\n');
        text.push_str("-- claims that carry their own statement, from the registry\n");
        for (name, prop, by, body) in &annotated {
            // A body is the Lean `def` the statement is about, so it comes first and the theorem can name it.
            if !body.is_empty() {
                text.push_str(body);
                text.push('\n');
            }
            // `by` is a tactic, and an author may or may not have written the keyword.
            let tactic = by.strip_prefix("by ").unwrap_or(by);
            text.push_str(&format!("theorem {name} : {prop} := by {tactic}\n"));
        }
    }

    match maph::export::lean_module() {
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
    let sheet = maph::export::sheet();
    let (claims, refused) = sheet_to_lean(&sheet);
    for line in claims.lines() {
        if line.starts_with("import ") {
            continue;
        }
        text.push('\n');
        text.push_str(line);
    }
    text.push('\n');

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
        maph::progression::ARGUMENT.len(),
        sheet.claims.len() - refused.len(),
        refused.len()
    );
    Ok(())
}

/// Written form in, example crates out. No building.
pub fn transcribe_examples() -> Result<(), String> {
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
pub fn breakit_only() -> Result<(), String> {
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
pub fn check() -> Result<(), String> {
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

/// The conservation laws: every claim that says a total is fixed, and what it conserves over.
///
/// This is the census Blender's rigid-body wiring reads: a law whose quantity is a turn count becomes a hinge,
/// one whose quantity is demand becomes a spring with a rest length. Nothing here decides that mapping -- it
/// prints what the claims declared, in name order, so the host can.
pub fn conserved() -> Result<(), String> {
    use maph::registry::{conserved as laws, inventory};
    let _ = inventory::iter::<maph::registry::ConservedSpec>;
    let mut rows: Vec<&'static maph::registry::ConservedSpec> = laws().collect();
    if rows.is_empty() {
        println!("no claim states a conservation law yet");
        return Ok(());
    }
    rows.sort_by_key(|law| law.claim);
    println!("{:<40} {:<14} {:<34} equals", "claim", "quantity", "over");
    for law in &rows {
        println!(
            "{:<40} {:<14} {:<34} {}",
            law.claim, law.quantity, law.over, law.equals
        );
    }
    println!(
        "\n{} law(s) registered through #[maph(conserved)]",
        rows.len()
    );
    Ok(())
}

/// Just the ledger gate.
pub fn ledger_only() -> Result<(), String> {
    let products = products()?;
    ledger(&products)
}

/// A list of names, or a dash.
fn names(value: &serde_json::Value) -> String {
    match value.as_array() {
        Some(items) if !items.is_empty() => items
            .iter()
            .map(|item| item.as_str().unwrap_or("").to_string())
            .collect::<Vec<_>>()
            .join(", "),
        _ => "nothing".to_string(),
    }
}

/// Every `//` comment that calls `X::witness()`, and whether `X` still exists.
///
/// The drift skill calls this the one class nothing catches: a comment is never compiled, so a deleted type leaves no
/// error behind. A dead fence is a dangling edge that no gate could see until this verb existed.
#[cfg(feature = "registry")]
pub fn fences(json: bool) -> Result<(), String> {
    let value = maph::query::fences();
    let dead = value["dead"].as_u64().unwrap_or(0);
    let total = value["fences"].as_array().map_or(0, Vec::len) as u64;
    if json {
        println!(
            "{}",
            envelope(
                "fences",
                dead == 0,
                value,
                (dead > 0).then_some("dead comment fences")
            )
        );
    } else {
        for fence in value["fences"].as_array().into_iter().flatten() {
            if fence["registered"] == false {
                println!(
                    "{}:{}  {} -- not registered",
                    fence["path"].as_str().unwrap_or(""),
                    fence["line"],
                    fence["name"].as_str().unwrap_or("")
                );
            }
        }
        println!("\n{dead} dead of {total} fence(s)");
    }
    if dead == 0 {
        Ok(())
    } else {
        Err(format!("{dead} dead comment fence(s)"))
    }
}

#[cfg(not(feature = "registry"))]
pub fn fences(_json: bool) -> Result<(), String> {
    println!("fences: registry feature is off, so there is nothing to walk");
    Ok(())
}

/// The book's table of contents: claims by subject, and the two gaps nobody can see today without a join.
#[cfg(feature = "registry")]
pub fn index(term: Option<&str>, json: bool) -> Result<(), String> {
    let value = maph::query::index(term);
    if json {
        println!("{}", envelope("index", true, value, None));
        return Ok(());
    }
    let matched = value["matched"].as_u64().unwrap_or(0);
    match term {
        Some(term) => println!("{term}: {matched} claim(s)"),
        None => println!(
            "{} subject(s), {matched} claim(s)",
            value["subjects"].as_array().map_or(0, Vec::len)
        ),
    }
    for claim in value["claims"].as_array().into_iter().flatten() {
        println!(
            "  {:<42} {:<30} {}",
            claim["name"].as_str().unwrap_or(""),
            claim["module"].as_str().unwrap_or(""),
            claim["route"].as_str().unwrap_or("(no route)")
        );
    }
    let gaps = &value["gaps"];
    let no_route = gaps["no_route"].as_array().map_or(0, Vec::len);
    let prose = gaps["prose_rules"].as_array().map_or(0, Vec::len);
    println!("\n{no_route} claim(s) with no route, {prose} rule(s) still prose");
    Ok(())
}

#[cfg(not(feature = "registry"))]
pub fn index(_term: Option<&str>, _json: bool) -> Result<(), String> {
    println!("index: registry feature is off, so there is nothing to walk");
    Ok(())
}

/// One call, the whole neighbourhood of a name: claim, edges, rules, type, function, tool, route.
///
/// This is the round-trip fix. "What is this node" used to be `claims`, `deps`, `function` and `rules` -- four tool
/// calls, four model turns. Here it is one payload, and `missing` says which populations did not contain the name so
/// the absence is a fact rather than an inference.
#[cfg(feature = "registry")]
pub fn context(name: &str, json: bool) -> Result<(), String> {
    let value = maph::query::context(name);
    let found = value["found"]
        .as_array()
        .is_some_and(|found| !found.is_empty());
    let error = (!found).then_some("no population holds that name");
    if json {
        println!("{}", envelope("context", found, value, error));
        return if found {
            Ok(())
        } else {
            Err(error.unwrap().to_string())
        };
    }
    println!("{name}");
    println!("  found     {}", names(&value["found"]));
    if let Some(claim) = value["claim"].as_object() {
        println!(
            "  says      {}",
            claim["says"].as_str().unwrap_or("(no sentence)")
        );
        println!(
            "  module    {}",
            claim["module"].as_str().unwrap_or("(none)")
        );
        println!(
            "  subject   {}",
            claim["subject"].as_str().unwrap_or("(none)")
        );
        println!("  is_claim  {}", claim["is_claim"]);
    }
    if let Some(function) = value["function"].as_object() {
        println!(
            "  shape     {}",
            function["signature"].as_str().unwrap_or("")
        );
        println!("  calls     {}", names(&function["calls"]));
        println!("  binds     {}", names(&function["bounds"]));
        if function["laws"]
            .as_array()
            .is_some_and(|laws| !laws.is_empty())
        {
            println!("  laws      {}", names(&function["laws"]));
        }
        if function["refs"]
            .as_array()
            .is_some_and(|refs| !refs.is_empty())
        {
            println!("  uses      {}", names(&function["refs"]));
        }
    }
    if let Some(tool) = value["tool"].as_object() {
        println!("  have      {}", tool["have"].as_str().unwrap_or(""));
        println!("  needs     {}", names(&tool["needs"]));
    }
    if let Some(data_type) = value["type"].as_object() {
        println!(
            "  made of   {}",
            names(&serde_json::Value::Array(
                data_type["fields"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|field| field["ty"].clone())
                    .collect()
            ))
        );
    }
    if let Some(rules) = value["rules"].as_array()
        && !rules.is_empty()
    {
        println!("  rules");
        for rule in rules {
            println!(
                "    {}  [{}]",
                rule["says"].as_str().unwrap_or(""),
                rule["status"].as_str().unwrap_or("")
            );
        }
    }
    println!("  needs     {}", names(&value["needs"]));
    println!("  rested on by  {}", names(&value["rested_on_by"]));
    println!(
        "  route     {}",
        value["route"].as_str().unwrap_or("(no route)")
    );
    println!("  missing   {}", names(&value["missing"]));
    if !found {
        return Err(error.unwrap().to_string());
    }
    Ok(())
}

#[cfg(not(feature = "registry"))]
pub fn context(_name: &str, _json: bool) -> Result<(), String> {
    println!("context: registry feature is off, so there is nothing to look up");
    Ok(())
}

/// The start of the generated GLSL block. The page is hand-written around it.
pub const GLSL_BEGIN: &str = "// BEGIN GENERATED glsl (maph glsl)";

/// The end of the generated GLSL block.
pub const GLSL_END: &str = "// END GENERATED glsl";

/// Print the shader prelude, or splice it into a page between the markers.
///
/// The source is `maph::gl::prelude()`: the functions in [`maph::gl::zeta`], rendered by the `#[glsl]` attribute and
/// ordered by their calls. Nothing here decides what the shader says.
/// `maph algebra`: the declared algebras and operations, and the trait witnesses that enforce them.
pub fn algebra(check: bool) -> Result<(), String> {
    use maph::operators::{ALGEBRAS, OPS, targets_of};

    if check {
        for operation in OPS {
            (operation.witness)();
        }
        println!("algebra: {} op(s), every witness passed", OPS.len());
        return Ok(());
    }

    println!("algebras: {}", ALGEBRAS.len());
    println!();
    println!("{:<12} {:<6} representations", "algebra", "dim");
    for algebra in ALGEBRAS {
        let dimension = algebra
            .dimension
            .map(|dimension| dimension.to_string())
            .unwrap_or_else(|| "-".to_string());
        println!(
            "{:<12} {:<6} {}",
            algebra.name,
            dimension,
            algebra.representations.join(", ")
        );
    }

    println!();
    println!("ops: {}", OPS.len());
    println!();
    println!(
        "{:<12} {:<14} {:<34} {:<20} glsl / blender",
        "algebra", "op", "inputs", "output"
    );
    for operation in OPS {
        let targets = targets_of(operation);
        let glsl = targets.and_then(|targets| targets.glsl).unwrap_or("-");
        let blender = targets
            .and_then(|targets| targets.blender_name())
            .unwrap_or("-");
        println!(
            "{:<12} {:<14} {:<34} {:<20} {} / {}",
            operation.algebra,
            operation.name,
            operation.inputs.join(", "),
            operation.output,
            glsl,
            blender,
        );
    }
    Ok(())
}

/// `maph rewrite`: graph → graph rules and combinator pass programs.
#[cfg(feature = "registry")]
pub fn rewrite(
    rule: Option<&str>,
    pass: Option<&str>,
    check: bool,
    report: bool,
    explain: bool,
    graph_path: Option<&str>,
    out: Option<&str>,
) -> Result<(), String> {
    use maph::rewrite::{Budget, GraphSpec, PassSpec, demo, find_pass, find_rule, passes, rules};

    if check {
        let mut count = 0;
        for rule in rules() {
            (rule.witness)();
            count += 1;
        }
        println!("rewrite: {count} rule(s), every witness passed");
        return Ok(());
    }

    if report || (rule.is_none() && pass.is_none()) {
        println!("rules: {}", rules().count());
        println!();
        println!("{:<14} {:<28} cost", "rule", "claim");
        for rule in rules() {
            println!("{:<14} {:<28} {}", rule.name, rule.claim, rule.cost);
        }
        println!();
        println!("passes: {}", passes().count());
        for pass in passes() {
            println!("  {}", pass.name);
        }
        return Ok(());
    }

    if rule.is_some() && pass.is_some() {
        return Err("--rule and --pass are exclusive".to_string());
    }

    let program = if let Some(name) = rule {
        find_rule(name).ok_or_else(|| format!("no rule `{name}`"))?;
        PassSpec::Rule(name.to_string())
    } else {
        let name = pass.expect("--rule or --pass");
        if std::path::Path::new(name).exists() {
            let text =
                std::fs::read_to_string(name).map_err(|why| format!("read {name}: {why}"))?;
            serde_json::from_str::<PassSpec>(&text).map_err(|why| format!("parse {name}: {why}"))?
        } else {
            find_pass(name).ok_or_else(|| format!("no pass `{name}`"))?;
            PassSpec::Named(name.to_string())
        }
    };

    let graph = match graph_path {
        Some(path) => {
            let text =
                std::fs::read_to_string(path).map_err(|why| format!("read {path}: {why}"))?;
            let spec: GraphSpec =
                serde_json::from_str(&text).map_err(|why| format!("parse {path}: {why}"))?;
            let graph = spec.to_graph().map_err(|why| format!("{path}: {why}"))?;
            if let Some(problem) = graph.ill_typed() {
                return Err(format!("{path}: {problem}"));
            }
            graph
        }
        None => demo(),
    };
    let before = graph.to_string();
    let mut budget = Budget::new(64, 64);
    let (after, outcome) = program.run(graph, &mut budget);
    if let Some(path) = out {
        let mut text = serde_json::to_string_pretty(&after.to_spec())
            .map_err(|why| format!("write {path}: {why}"))?;
        text.push('\n');
        std::fs::write(path, text).map_err(|why| format!("write {path}: {why}"))?;
        println!("outcome: {outcome:?}");
        println!("wrote:   {path}");
        return Ok(());
    }
    println!("before: {before}");
    println!("after:  {after}");
    println!("outcome: {outcome:?}");
    if !after.is_acyclic() {
        println!(
            "warning: cyclic graph {:?}; the budget is {budget:?}",
            after.cycles()
        );
    }
    if explain {
        println!("program: {program:#?}");
        println!("budget: {budget:?}");
    }
    Ok(())
}

pub fn wgsl(node: Option<&str>, report: bool) -> Result<(), String> {
    if report {
        let nodes: Vec<_> = maph::gl::wgsl_nodes().collect();
        let bound = nodes.iter().filter(|node| node.node.is_some()).count();
        println!(
            "WGSL nodes: {} ({bound} bound to a function, {} helper(s))",
            nodes.len(),
            nodes.len() - bound
        );
        println!();
        println!(
            "{:<22} {:<10} {:<20} {:<9} domain / error",
            "node", "shader", "function", "field"
        );
        for shader in &nodes {
            let field = shader
                .field
                .map(|field| format!("{}->{}", field.inputs, field.outputs))
                .unwrap_or_else(|| "-".to_string());
            println!(
                "{:<22} {:<10} {:<20} {:<9} {} / {}",
                shader.name,
                shader.root.name,
                shader.node.unwrap_or("-"),
                field,
                shader.domain.unwrap_or("-"),
                shader.error.unwrap_or("-"),
            );
        }
        println!();
        let spelled: Vec<&str> = nodes.iter().filter_map(|node| node.node).collect();
        println!("functions with a GLSL body but no WGSL body:");
        for function in maph::registry::functions() {
            if maph::toolbox::shader_for(function).is_some() && !spelled.contains(&function.name) {
                println!("  {}", function.name);
            }
        }
        return Ok(());
    }
    if let Some(name) = node {
        let Some(node) = maph::gl::wgsl_nodes().find(|node| node.name == name) else {
            let available = maph::gl::wgsl_nodes()
                .map(|node| node.name)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!("no WGSL node `{name}`; available: {available}"));
        };
        print!("{}", node.root.with_dependencies());
        return Ok(());
    }
    print!("{}", maph::gl::wgsl_roots());
    Ok(())
}

/// Parse repeatable `--const NAME=VALUE` into ordered `(name, value)` bindings.
fn parse_const_bindings(specs: &[String]) -> Result<Vec<(String, String)>, String> {
    let mut out: Vec<(String, String)> = Vec::new();
    for spec in specs {
        let Some((name, value)) = spec.split_once('=') else {
            return Err(format!("--const expects NAME=VALUE, got `{spec}`"));
        };
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("--const name `{name}` is not an identifier"));
        }
        if value.is_empty() || !value.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!("--const value `{value}` is not an integer literal"));
        }
        out.retain(|(key, _)| key != name);
        out.push((name.to_string(), value.to_string()));
    }
    Ok(out)
}

pub fn cuda(
    node: Option<&str>,
    report: bool,
    kernel: bool,
    steps: bool,
    consts: &[String],
) -> Result<(), String> {
    if steps {
        return steps_for_target("cuda");
    }
    if kernel {
        let source = maph::search::kernel::grid_canonical_source()
            .ok_or_else(|| "no grid group at the target".to_string())?;
        print!("{source}");
        return Ok(());
    }
    if report {
        let nodes: Vec<_> = maph::gl::cuda_nodes().collect();
        let bound = nodes.iter().filter(|node| node.node.is_some()).count();
        println!(
            "CUDA nodes: {} ({bound} bound to a function, {} helper(s))",
            nodes.len(),
            nodes.len() - bound
        );
        println!();
        println!(
            "{:<22} {:<10} {:<20} {:<9} domain / error",
            "node", "shader", "function", "field"
        );
        for shader in &nodes {
            let field = shader
                .field
                .map(|field| format!("{}->{}", field.inputs, field.outputs))
                .unwrap_or_else(|| "-".to_string());
            println!(
                "{:<22} {:<10} {:<20} {:<9} {} / {}",
                shader.name,
                shader.root.name,
                shader.node.unwrap_or("-"),
                field,
                shader.domain.unwrap_or("-"),
                shader.error.unwrap_or("-"),
            );
        }
        return Ok(());
    }
    if let Some(name) = node {
        let Some(node) = maph::gl::cuda_nodes().find(|node| node.root.name == name) else {
            let available = maph::gl::cuda_nodes()
                .map(|node| node.root.name)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!("no CUDA node `{name}`; available: {available}"));
        };
        let bindings = parse_const_bindings(consts)?;
        for (name, _) in &bindings {
            if !node.root.params.contains(&name.as_str()) {
                return Err(format!(
                    "`{name}` is not a const parameter of `{}`; parameters: {}",
                    node.root.name,
                    if node.root.params.is_empty() {
                        "none".to_string()
                    } else {
                        node.root.params.join(", ")
                    }
                ));
            }
        }
        print!("{}", node.root.with_dependencies_bound(&bindings)?);
        return Ok(());
    }
    if !consts.is_empty() {
        return Err("--const applies to one node: pass --node <name>".to_string());
    }
    print!("{}", maph::gl::cuda_roots());
    Ok(())
}

/// Emit every registered step for one target and report each: written, or the leaf that is missing.
///
/// This is the "what do we still have to metal-ize" list: the graph is the step's `BodyGraph`, the leaves are
/// the operations without a spelling for the target.
pub fn steps_for_target(target: &str) -> Result<(), String> {
    let mut ok = 0usize;
    let mut missing = 0usize;
    for step in maph::step::steps() {
        let emitted = match target {
            "metal" => step.metal(),
            _ => step.cuda(),
        };
        match emitted {
            Ok(text) => {
                ok += 1;
                let first = text
                    .lines()
                    .find(|line| !line.trim().is_empty())
                    .unwrap_or("");
                println!("  {:<18} ok      {}", step.name, first.trim());
            }
            Err(error) => {
                missing += 1;
                println!("  {:<18} missing {error}", step.name);
            }
        }
    }
    println!("{target}: {ok} step(s) written, {missing} with a missing leaf");
    // the operator table's leaves for this target: what an arbitrary graph would still need
    let mut bare: Vec<&str> = Vec::new();
    for spec in maph::operators::OPS {
        let Some(targets) = maph::operators::operation_targets(spec.algebra, spec.name) else {
            continue;
        };
        let spelled = match target {
            "metal" => targets.metal.is_some(),
            _ => targets.cuda.is_some(),
        };
        if !spelled {
            bare.push(spec.name);
        }
    }
    println!(
        "{target}: {} of {} operator row(s) with no spelling: {}",
        bare.len(),
        maph::operators::OPS.len(),
        bare.join(", ")
    );
    Ok(())
}

pub fn metal(
    node: Option<&str>,
    report: bool,
    kernel: bool,
    steps: bool,
    consts: &[String],
) -> Result<(), String> {
    if steps {
        return steps_for_target("metal");
    }
    if kernel {
        let source = maph::search::kernel::grid_canonical_metal_source()
            .ok_or_else(|| "no grid group at the target".to_string())?;
        print!("{source}");
        return Ok(());
    }
    if report {
        let nodes: Vec<_> = maph::gl::metal_nodes().collect();
        let bound = nodes.iter().filter(|node| node.node.is_some()).count();
        println!(
            "MSL nodes: {} ({bound} bound to a function, {} helper(s))",
            nodes.len(),
            nodes.len() - bound
        );
        println!();
        println!(
            "{:<22} {:<10} {:<20} {:<9} domain / error",
            "node", "shader", "function", "field"
        );
        for shader in &nodes {
            let field = shader
                .field
                .map(|field| format!("{}->{}", field.inputs, field.outputs))
                .unwrap_or_else(|| "-".to_string());
            println!(
                "{:<22} {:<10} {:<20} {:<9} {} / {}",
                shader.name,
                shader.root.name,
                shader.node.unwrap_or("-"),
                field,
                shader.domain.unwrap_or("-"),
                shader.error.unwrap_or("-"),
            );
        }
        return Ok(());
    }
    if let Some(name) = node {
        let Some(node) = maph::gl::metal_nodes().find(|node| node.root.name == name) else {
            let available = maph::gl::metal_nodes()
                .map(|node| node.root.name)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!("no MSL node `{name}`; available: {available}"));
        };
        let bindings = parse_const_bindings(consts)?;
        for (name, _) in &bindings {
            if !node.root.params.contains(&name.as_str()) {
                return Err(format!(
                    "`{name}` is not a const parameter of `{}`; parameters: {}",
                    node.root.name,
                    if node.root.params.is_empty() {
                        "none".to_string()
                    } else {
                        node.root.params.join(", ")
                    }
                ));
            }
        }
        print!("{}", node.root.with_dependencies_bound(&bindings)?);
        return Ok(());
    }
    if !consts.is_empty() {
        return Err("--const applies to one node: pass --node <name>".to_string());
    }
    print!("{}", maph::gl::metal_roots());
    Ok(())
}

pub fn glsl(
    write: Option<&str>,
    check: bool,
    node: Option<&str>,
    report: bool,
) -> Result<(), String> {
    if report {
        if write.is_some() || check || node.is_some() {
            return Err(
                "--report is read-only; do not combine it with --write, --check or --node"
                    .to_string(),
            );
        }
        #[cfg(feature = "registry")]
        {
            let functions: Vec<_> = maph::registry::functions().collect();
            let bound: Vec<_> = functions
                .iter()
                .filter_map(|function| {
                    maph::toolbox::shader_for(function).map(|shader| (function.name, shader))
                })
                .collect();
            let nodes: Vec<_> = maph::gl::shader_nodes().collect();
            let helpers = nodes.iter().filter(|shader| shader.node.is_none()).count();
            println!(
                "shader nodes: {} ({} bound to a function, {helpers} helper(s))",
                nodes.len(),
                bound.len()
            );
            println!();
            println!(
                "{:<22} {:<10} {:<20} {:<9} domain / error",
                "node", "shader", "function", "field"
            );
            for shader in &nodes {
                let field = shader
                    .field
                    .map(|field| format!("{}->{}", field.inputs, field.outputs))
                    .unwrap_or_else(|| "-".to_string());
                println!(
                    "{:<22} {:<10} {:<20} {:<9} {} / {}",
                    shader.name,
                    shader.root.name,
                    shader.node.unwrap_or("-"),
                    field,
                    shader.domain.unwrap_or("-"),
                    shader.error.unwrap_or("-"),
                );
            }
            println!();
            println!(
                "functions with a shader: {} of {}",
                bound.len(),
                functions.len()
            );
            println!("functions without one:");
            for function in &functions {
                if maph::toolbox::shader_for(function).is_none() {
                    println!("  {}", function.name);
                }
            }
            return Ok(());
        }
        #[cfg(not(feature = "registry"))]
        {
            return Err("--report needs the registry feature".to_string());
        }
    }
    if let Some(name) = node {
        if write.is_some() || check {
            return Err(
                "--node prints one shader node; it cannot be combined with --write or --check"
                    .to_string(),
            );
        }
        let Some(node) = maph::gl::shader_nodes().find(|node| node.name == name) else {
            let available = maph::gl::shader_nodes()
                .map(|node| node.name)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!("no shader node `{name}`; available: {available}"));
        };
        print!("{}", node.root.with_dependencies());
        return Ok(());
    }
    let source = maph::gl::shader_roots();
    let Some(path) = write else {
        if check {
            // Every page that carries a marker, so a page added later is covered without a list to edit. The one
            // generated page used to be checked only when somebody remembered to name it, which is the same as not
            // being checked at all.
            return check_pages(&source);
        }
        print!("{source}");
        return Ok(());
    };
    if check {
        return compare_block(path, &source);
    }
    splice_block(path, &source)?;
    println!("{path}: wrote {} bytes of GLSL", source.len());
    Ok(())
}

fn block_bounds(text: &str, path: &str) -> Result<(usize, usize), String> {
    let Some(start) = text.find(GLSL_BEGIN) else {
        return Err(format!("{path}: no `{GLSL_BEGIN}` marker"));
    };
    let body_start = start + GLSL_BEGIN.len();
    let Some(end) = text[body_start..].find(GLSL_END) else {
        return Err(format!("{path}: no `{GLSL_END}` marker"));
    };
    Ok((body_start, body_start + end))
}

fn splice_block(path: &str, source: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|why| format!("{path}: {why}"))?;
    let (start, end) = block_bounds(&text, path)?;
    let mut out = String::with_capacity(text.len() + source.len());
    out.push_str(&text[..start]);
    out.push('\n');
    out.push_str(source.trim_matches('\n'));
    out.push('\n');
    out.push_str(&text[end..]);
    std::fs::write(path, out).map_err(|why| format!("{path}: {why}"))
}

fn compare_block(path: &str, source: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|why| format!("{path}: {why}"))?;
    let (start, end) = block_bounds(&text, path)?;
    let current = text[start..end].trim_matches('\n');
    if current == source.trim_matches('\n') {
        println!("{path}: the generated GLSL block is current");
        Ok(())
    } else {
        Err(format!(
            "{path}: the generated GLSL block is stale; run `cargo run --bin maph -- glsl --write {path}`"
        ))
    }
}

/// Check every page under `web/` that carries a marker, in name order.
///
/// The population is the markers, not a list: a page with no marker is not a shader page, and a page with one is
/// checked whether or not anybody remembered it here.
fn check_pages(source: &str) -> Result<(), String> {
    let mut checked = 0usize;
    let mut stale: Vec<String> = Vec::new();
    let mut entries: Vec<std::path::PathBuf> = std::fs::read_dir("web")
        .map_err(|why| format!("web/: {why}"))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "html")
        })
        .collect();
    entries.sort();
    for path in entries {
        let text =
            std::fs::read_to_string(&path).map_err(|why| format!("{}: {why}", path.display()))?;
        if !text.contains(GLSL_BEGIN) {
            continue;
        }
        checked += 1;
        let shown = path.display().to_string();
        // a stale page is a finding, not a stop: the reader wants the whole list
        if let Err(why) = compare_block(&shown, source) {
            stale.push(why);
        }
    }
    if checked == 0 {
        return Err(format!(
            "no page under web/ carries `{GLSL_BEGIN}`, so this checked nothing"
        ));
    }
    if stale.is_empty() {
        println!("{checked} page(s) carry the generated block, all current");
        return Ok(());
    }
    for why in &stale {
        eprintln!("{why}");
    }
    Err(format!("{} page(s) are stale", stale.len()))
}

/// The `where` clauses the compiler infers: `--check` gates, `--write` adds.
pub fn bounds(name: Option<&str>, write: bool, check: bool) -> Result<(), String> {
    crate::cli::bounds::run(name, write, check)
}
