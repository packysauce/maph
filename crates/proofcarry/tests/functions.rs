//! Every declared function, held to the same two contracts.
//!
//! A function node's rules are mathematics, but *which claim checks each one* is a fact about this crate. A name that
//! matches nothing is worse than no name at all: it makes a rule look checked while nothing checks it. That is exactly
//! what happened when the exponential moved from a symbol to a function -- three call sites still pointed at the
//! deleted type -- so this walks the whole population rather than one function at a time.

use proofcarry::registry::{ClaimSpec, FunctionSpec, functions, inventory};

fn registered() -> Vec<&'static str> {
    inventory::iter::<ClaimSpec>()
        .map(|claim: &ClaimSpec| claim.name)
        .collect()
}

/// `l_series` -> `LSeriesAt`, the way `#[function]` derives it.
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
            .contains(&"TheSineVanishesAtWholeTurns")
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
        // the contract: a function returns its own application, `Pascal(name)At`
        let head = spec.returns.split('<').next().unwrap_or("").trim();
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
    use proofcarry::count::ZeroCountAt;
    assert!(ZeroCountAt::<1, 1>::in_domain());
    assert!(ZeroCountAt::<7, 3>::in_domain());
    assert!(!ZeroCountAt::<0, 1>::in_domain());
}

/// The definitions are bounds now, so nothing loops and every node returns its marker.
///
/// This is the fix the loop needed: `where ExponentialAt<N, D>: Defined` says sine cannot exist at a shape where the
/// exponential does not, and the compiler enforces it. The relations survive as edges -- harvested from the `where`
/// clause -- and there is no value-level recursion left to overflow a stack.
#[test]
fn the_definitions_are_bounds_and_nothing_loops() {
    let all = declared();
    for spec in &all {
        assert!(
            spec.computes_directly,
            "`{}` still ends in `todo!()`, so the web is incomplete",
            spec.name
        );
        assert!(
            spec.computes(&all),
            "`{}` does not return, so a definition still loops at the value level",
            spec.name
        );
    }
    // and the edges that used to be calls are still there
    let find = |name: &str| all.iter().find(|spec| spec.name == name).expect("declared");
    assert!(find("sine").edges(&all).contains(&"exponential"));
    assert!(find("zero_count").edges(&all).contains(&"wobble"));
}

/// The name a `where` bound spells is the name the macro generates, and the two must agree or an edge silently vanishes.
#[test]
fn the_application_name_is_the_node_name() {
    use proofcarry::registry::application_name;
    assert_eq!(application_name("zeta"), "ZetaAt");
    assert_eq!(application_name("l_series"), "LSeriesAt");
    assert_eq!(application_name("zero_count"), "ZeroCountAt");
}
