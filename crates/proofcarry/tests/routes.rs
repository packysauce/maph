//! One claim, several routes, one example crate, and the broken variants each
//! receipt must come with.

use std::collections::BTreeMap;

use proofcarry::sheet::{Claim, Nat, Param, Proof, Refusal, Shape, Sheet};
use proofcarry::transcribe::{Example, Expect, Products, Route, transcribe};

fn lit(n: u64) -> Nat {
    Nat::Lit(n)
}

fn add(a: Nat, b: Nat) -> Nat {
    Nat::Add(Box::new(a), Box::new(b))
}

fn two_plus_two() -> Claim {
    Claim {
        name: "two_plus_two".into(),
        statement: "2 + 2 = 4".into(),
        type_params: vec![],
        params: vec![],
        goal: Shape::Same(add(lit(2), lit(2)), lit(4)),
        proof: Proof::Refl,
        assumptions: vec![],
    }
}

fn routes(name: &str, chosen: &[Route]) -> BTreeMap<String, Vec<Route>> {
    let mut map = BTreeMap::new();
    map.insert(name.to_string(), chosen.to_vec());
    map
}

fn sheet(claim: Claim) -> Sheet {
    Sheet {
        format: proofcarry::sheet::FORMAT,
        source: "test".into(),
        claims: vec![claim],
    }
}

fn only_example(products: &Products) -> &Example {
    assert_eq!(products.examples.len(), 1, "expected one example crate");
    &products.examples[0]
}

#[test]
fn the_count_route_leaves_the_sum_to_the_compiler() {
    let out = transcribe(
        &sheet(two_plus_two()),
        &routes("two_plus_two", &[Route::Count]),
    );
    let main = &only_example(&out).main;

    assert!(
        main.contains("Same<Count<{ 2 + 2 }>, Count<4>>"),
        "the sum was evaluated by us instead of handed over:\n{main}"
    );
}

#[test]
fn the_makers_route_uses_named_numerals() {
    let out = transcribe(
        &sheet(two_plus_two()),
        &routes("two_plus_two", &[Route::Makers]),
    );
    let main = &only_example(&out).main;

    assert!(
        main.contains("Same<<Two as Sum<Two>>::Out, Four>"),
        "expected named numerals:\n{main}"
    );
}

#[test]
fn both_routes_share_one_crate_and_one_module_each() {
    let out = transcribe(
        &sheet(two_plus_two()),
        &routes("two_plus_two", &[Route::Makers, Route::Count]),
    );
    let example = only_example(&out);

    assert_eq!(example.name, "two_plus_two");
    assert_eq!(example.routes, vec![Route::Makers, Route::Count]);
    assert!(example.main.contains("pub mod makers {"));
    assert!(example.main.contains("pub mod count {"));
    assert!(
        example
            .manifest
            .contains("proofcarry = { path = \"../../crates/proofcarry\" }"),
        "the example must depend on proofcarry:\n{}",
        example.manifest
    );
}

#[test]
fn every_receipt_arrives_with_a_control_and_broken_variants() {
    let out = transcribe(
        &sheet(two_plus_two()),
        &routes("two_plus_two", &[Route::Makers]),
    );

    let control = out.cases.iter().find(|c| c.name.ends_with("__control"));
    assert!(matches!(control, Some(c) if c.expect == Expect::Build));
    assert!(
        control
            .unwrap()
            .source
            .contains("use proofcarry::claims::*;"),
        "the control must be checked against the shipped types"
    );

    let broken: Vec<_> = out
        .cases
        .iter()
        .filter(|c| c.expect == Expect::Fail)
        .collect();
    assert_eq!(
        broken.len(),
        2,
        "expected a wrong goal and a forgotten step"
    );
    assert!(
        broken
            .iter()
            .all(|c| c.name.contains("two_plus_two_makers"))
    );
}

#[test]
fn a_claim_about_every_number_is_refused_and_its_attempt_is_kept() {
    let claim = Claim {
        name: "add_comm".into(),
        statement: "∀ (a b : Nat), a + b = b + a".into(),
        type_params: vec![],
        params: vec![
            Param {
                name: "a".into(),
                ty: Shape::Nat(Nat::Var("a".into())),
            },
            Param {
                name: "b".into(),
                ty: Shape::Nat(Nat::Var("b".into())),
            },
        ],
        goal: Shape::Same(
            add(Nat::Var("a".into()), Nat::Var("b".into())),
            add(Nat::Var("b".into()), Nat::Var("a".into())),
        ),
        proof: Proof::Hole,
        assumptions: vec!["sorryAx".into()],
    };

    let out = transcribe(&sheet(claim), &routes("add_comm", &[Route::Makers]));

    assert!(
        out.examples.is_empty(),
        "a refused claim must not get an example crate"
    );
    assert_eq!(out.refused, vec![("add_comm".to_string(), Refusal::Hole)]);

    let attempt = out
        .cases
        .iter()
        .find(|c| c.name == "add_comm__unproved")
        .expect("the attempt should be kept as a broken variant");
    assert_eq!(attempt.expect, Expect::Fail);
    assert!(attempt.source.contains("Same::refl()"));
}

#[test]
fn a_claim_with_no_route_is_refused_by_name() {
    let out = transcribe(&sheet(two_plus_two()), &BTreeMap::new());
    assert!(out.examples.is_empty());
    assert_eq!(out.refused.len(), 1);
    assert!(matches!(out.refused[0].1, Refusal::RouteUnsupported(_)));
}

#[test]
fn a_receipt_only_applies_to_claims_and_not_to_data() {
    let claim = Claim {
        name: "and_symm".into(),
        statement: "∀ {P Q : Prop}, Q ∧ P → P ∧ Q".into(),
        type_params: vec!["P".into(), "Q".into()],
        params: vec![Param {
            name: "h".into(),
            ty: Shape::And(
                Box::new(Shape::Var("Q".into())),
                Box::new(Shape::Var("P".into())),
            ),
        }],
        goal: Shape::And(
            Box::new(Shape::Var("P".into())),
            Box::new(Shape::Var("Q".into())),
        ),
        proof: Proof::Maker {
            name: "And.intro".into(),
            parts: vec![
                Proof::Take {
                    part: "right".into(),
                    of: Box::new(Proof::Var("h".into())),
                },
                Proof::Take {
                    part: "left".into(),
                    of: Box::new(Proof::Var("h".into())),
                },
            ],
        },
        assumptions: vec![],
    };

    let out = transcribe(&sheet(claim), &routes("and_symm", &[Route::Typing]));
    let main = &only_example(&out).main;

    assert!(main.contains("P: Claim,"), "no bound on P:\n{main}");
    assert!(main.contains("Q: Claim,"), "no bound on Q:\n{main}");

    let misuse = out
        .cases
        .iter()
        .find(|c| c.name.ends_with("__not_a_claim"))
        .expect("instantiating at data types must be a broken variant");
    assert_eq!(misuse.expect, Expect::Fail);
    assert!(misuse.source.contains("and_symm::<u32, u32>"));
}
