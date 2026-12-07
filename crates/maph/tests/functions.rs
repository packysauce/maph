//! Every declared function, held to the same two contracts.
//!
//! A function node's rules are mathematics, but *which claim checks each one* is a fact about this crate. A name that
//! matches nothing is worse than no name at all: it makes a rule look checked while nothing checks it. That is exactly
//! what happened when the exponential moved from a symbol to a function -- three call sites still pointed at the
//! deleted type -- so this walks the whole population rather than one function at a time.

use maph::registry::{ClaimSpec, FunctionSpec, SentenceSpec, functions, inventory};

fn registered() -> Vec<&'static str> {
    // a rule may name a claim type, a `sentence!`, or a function node: all three are checks
    let claims = inventory::iter::<ClaimSpec>().map(|claim: &ClaimSpec| claim.name);
    let sentences = inventory::iter::<SentenceSpec>().map(|sentence| sentence.name);
    let functions = functions().map(|spec| spec.name);
    claims.chain(sentences).chain(functions).collect()
}

/// `l_series` -> `LSeriesAt`, the way `#[maph]` derives it.
fn application_of(name: &str) -> String {
    let mut out = String::new();
    for word in name.split('_').filter(|word| !word.is_empty()) {
        let mut characters = word.chars();
        if let Some(first) = characters.next() {
            out.extend(first.to_uppercase());
            out.push_str(characters.as_str());
        }
    }
    out.push_str("At");
    out
}

fn declared() -> Vec<&'static FunctionSpec> {
    let mut all: Vec<&FunctionSpec> = functions().collect();
    all.sort_by_key(|spec| spec.name);
    all
}

#[test]
fn every_rule_names_a_registered_claim_or_says_it_is_prose() {
    let names = registered();
    let mut checked = 0usize;
    let mut prose = 0usize;
    for spec in declared() {
        for rule in spec.rules {
            if rule.claim.is_empty() {
                prose += 1;
            } else {
                assert!(
                    names.contains(&rule.claim),
                    "`{}` names claim `{}`, which is not registered",
                    spec.name,
                    rule.claim
                );
                checked += 1;
            }
        }
    }
    // the counts are printed by `carry rules`; here the point is that the walk found any
    assert!(
        checked + prose > 0,
        "no function declared a rule, so this test checked nothing"
    );
}

/// A rule is a claim *about* the function, and a claim that neither the function calls nor that calls the function is
/// a **label**: it makes the graph look argued while nothing joins the two.
///
/// Measured before this test existed: of 61 rules, **59** named a claim with no call in either direction. That is not
/// a missing proof, it is a fake edge -- `FunctionSpec::edges` mixes `calls`, `bounds` and `rules` into one list, so a
/// rule weighs the same as a call in every walk of the graph. This is the test that tells them apart.
#[test]
fn every_rule_is_a_connection_and_not_only_a_label() {
    let all = declared();
    let mut labels: Vec<String> = Vec::new();
    for spec in &all {
        for rule in spec.rules {
            if rule.claim.is_empty() {
                continue;
            }
            let downward = spec.calls.contains(&rule.claim);
            let upward = all
                .iter()
                .find(|other| other.name == rule.claim)
                .map(|claim| claim.calls.contains(&spec.name))
                .unwrap_or(false);
            if !downward && !upward {
                labels.push(format!("{} -> {}", spec.name, rule.claim));
            }
        }
    }
    assert!(
        labels.is_empty(),
        "{} rule(s) name a claim with no call in either direction:\n  {}",
        labels.len(),
        labels.join("\n  ")
    );
}

#[test]
/// Every edge points at something that exists — a function via the **body**, a claim via a **rule**.
///
/// There is no `needs` list to validate any more: a function edge is a call in the body, so a misspelled one does not
/// compile, and a claim edge is a rule's third argument, which is what this test can still check by name.
fn every_edge_points_at_something() {
    let claims = registered();
    let all = declared();
    for spec in &all {
        for rule in spec.rules {
            if !rule.claim.is_empty() {
                assert!(
                    claims.contains(&rule.claim),
                    "`{}` names claim `{}`, which is not registered",
                    spec.name,
                    rule.claim
                );
            }
        }
    }
}

/// The two derive from different places, and both places are the source.
#[test]
fn edges_come_from_the_body_and_the_rules() {
    let all = declared();
    let find = |name: &str| all.iter().find(|spec| spec.name == name).expect("declared");
    // a function edge: `sine`'s body calls `exponential`
    assert!(find("sine").edges(&all).contains(&"exponential"));
    assert!(find("cosine").edges(&all).contains(&"exponential"));
    // and `wobble` calls `zero_count`, which is the definition it is written as
    assert!(find("wobble").edges(&all).contains(&"zero_count"));
    // a claim edge comes from a rule, not from the body
    assert!(
        find("sine")
            .edges(&all)
            .contains(&"the_sine_vanishes_at_whole_turns")
    );
}

#[test]
fn every_node_reports_a_shape() {
    for spec in declared() {
        assert!(!spec.name.is_empty(), "a function has no name");
        assert!(
            !spec.signature.is_empty(),
            "`{}` has no signature, so its shape is unknown",
            spec.name
        );
        assert!(
            !spec.returns.is_empty(),
            "`{}` has no return type",
            spec.name
        );
        // A statement is a node too, but it is a **check**, not a symbol: it takes nothing and returns `()`, so there
        // is no application for it to return and no equation for it to print. Its meaning is its sentence, which the
        // `says` slot carries; a check that wrote none is honest about that. A verdict is the same kind of thing with a
        // value instead of nothing, so `returns` is `bool` and the contract below is for real nodes only.
        if spec.returns == "()" || spec.returns == "bool" {
            continue;
        }
        // the contract: a function returns its own application, `Pascal(name)At`
        let head = spec.returns.split('<').next().unwrap_or("").trim();
        // A **plain** function returns a value, not an application: it is in the graph so that calls to it are edges,
        // and the contract below is about nodes. The cost of skipping on the return type is that a *node* which
        // stopped returning an `At` would slip past here -- and it would be visible instead as a node that draws an
        // edge to nothing, which the mermaid shows.
        if !head.ends_with("At") {
            continue;
        }
        assert_eq!(
            head,
            application_of(spec.name),
            "`{}` does not return its own application: {}",
            spec.name,
            spec.returns
        );
        // a node prints as itself: the markup and the defining equation are both written
        assert!(!spec.tex.is_empty(), "`{}` has no LaTeX", spec.name);
        assert!(!spec.typst.is_empty(), "`{}` has no Typst", spec.name);
        assert!(
            !spec.definition.is_empty(),
            "`{}` prints as a name rather than as the function",
            spec.name
        );
    }
}

/// `N(T)` takes a height and refuses one it is not defined at.
#[test]
fn the_zero_count_knows_its_domain() {
    use maph::count::ZeroCountAt;
    assert!(ZeroCountAt::<1, 1>::in_domain());
    assert!(ZeroCountAt::<7, 3>::in_domain());
    assert!(!ZeroCountAt::<0, 1>::in_domain());
}

/// The definitions are bounds, and the edges they make are still edges.
///
/// Whether a node *returns* is not this test's business any more: `tests/every_function.rs` calls every node, and a
/// stub panics there. What is checked here is the structure — a definition written as a `where` bound is an edge, and
/// it names the function it rests on rather than a string that happens to look like one.
#[test]
fn a_bound_is_an_edge() {
    let all = declared();
    let find = |name: &str| all.iter().find(|spec| spec.name == name).expect("declared");
    // sine is defined by the exponential as a bound, not a call
    assert!(find("sine").calls.is_empty());
    assert!(find("sine").bounds.contains(&"ExponentialAt"));
    assert!(find("sine").edges(&all).contains(&"exponential"));
    // and the count is defined by its wobble the same way
    assert!(find("zero_count").bounds.contains(&"WobbleAt"));
    assert!(find("zero_count").edges(&all).contains(&"wobble"));
}

/// A definition may be **mutual**; a load may not. That is why the toolbox is not derived from this graph.
///
/// `zero_count` is defined as the inverse of the wobble and `wobble` as the inverse of the count, so each names the
/// other in a `where` bound. That is a cycle in the definition graph and it is correct: a value-level loop would hit
/// `E0080`, a bound loop is exactly a mutual definition, and `Defined` is what lets one be written without the other
/// being evaluated.
///
/// `toolbox::load_for` asserts a cycle away, because the load is a physical quantity pushed back from a goal and a
/// cycle would never settle. So the two edges mean different things -- "defined by" versus "must be proved before" --
/// and a tool marker is not a duplicate of a function node. It is the acyclic graph.
#[test]
fn a_definition_may_be_mutual_but_a_load_may_not() {
    let all: Vec<_> = maph::registry::functions().collect();
    let edges = |name: &str| match all.iter().find(|spec| spec.name == name) {
        Some(spec) => spec
            .edges(&all)
            .iter()
            .map(|edge| edge.to_string())
            .collect::<Vec<_>>(),
        None => panic!("no node called `{name}`"),
    };

    // the cycle: each is defined by the other, and nothing is evaluated to say so
    assert!(edges("zero_count").contains(&"wobble".to_string()));
    assert!(edges("wobble").contains(&"zero_count".to_string()));

    // the toolbox has no cycle at all -- every load settles, which is what makes the flow a number
    let mut goal = 1usize;
    while goal <= maph::toolbox::COUNT {
        let _ = maph::toolbox::load_for(goal);
        goal += 1;
    }
}
