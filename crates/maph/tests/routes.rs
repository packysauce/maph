//! One claim, its route, one example crate, and the broken variants each receipt
//! must come with.

use std::collections::BTreeMap;

use maph::sheet::{Claim, Nat, Param, Proof, Refusal, Shape, Sheet};
use maph::transcribe::{Example, Expect, Products, Route, transcribe};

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

fn and_symm() -> Claim {
    Claim {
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
    }
}

fn routes(name: &str, chosen: &[Route]) -> BTreeMap<String, Vec<Route>> {
    let mut map = BTreeMap::new();
    map.insert(name.to_string(), chosen.to_vec());
    map
}

fn sheet(claim: Claim) -> Sheet {
    Sheet {
        format: maph::sheet::FORMAT,
        source: "test".into(),
        claims: vec![claim],
    }
}

fn only_example(products: &Products) -> &Example {
    assert_eq!(products.examples.len(), 1, "expected one example crate");
    &products.examples[0]
}

#[test]
fn a_number_claim_yields_a_type_you_could_recognise() {
    let out = transcribe(
        &sheet(two_plus_two()),
        &routes("two_plus_two", &[Route::Numbers]),
    );
    let main = &only_example(&out).main;

    assert!(
        main.contains("pub struct TwoPlusTwo;"),
        "the claim should be a type:\n{main}"
    );
    assert!(
        main.contains("const LEFT: Node = Node::Sum(&Node::Number(2), &Node::Number(2));"),
        "the left side did not survive as a node:\n{main}"
    );
    assert!(
        main.contains("const RIGHT: Node = Node::Number(4);"),
        "the right side is not a node either:\n{main}"
    );
}

#[test]
fn the_receipt_is_derived_from_the_claim_rather_than_restating_it() {
    let out = transcribe(
        &sheet(two_plus_two()),
        &routes("two_plus_two", &[Route::Numbers]),
    );
    let main = &only_example(&out).main;

    assert!(
        main.contains(
            "pub const RECEIPT: SameNumber<{ TwoPlusTwo::LEFT_VALUE }, { TwoPlusTwo::RIGHT_VALUE }>"
        ),
        "the receipt should read the claim's derived values:\n{main}"
    );
}

#[test]
fn a_structural_receipt_is_a_const_fn_bound_to_claims() {
    let out = transcribe(&sheet(and_symm()), &routes("and_symm", &[Route::Typing]));
    let main = &only_example(&out).main;

    assert!(main.contains("pub const fn and_symm<P, Q>"), "{main}");
    assert!(main.contains("P: Claim,"), "no bound on P:\n{main}");
    assert!(main.contains("Q: Claim,"), "no bound on Q:\n{main}");
    // A receipt with arguments cannot be called without a proof to give it.
    assert!(!main.contains("pub const RECEIPT"), "{main}");
}

#[test]
fn every_receipt_arrives_with_a_control_and_broken_variants() {
    let out = transcribe(
        &sheet(two_plus_two()),
        &routes("two_plus_two", &[Route::Numbers]),
    );

    let control = out.cases.iter().find(|c| c.name.ends_with("__control"));
    assert!(matches!(control, Some(c) if c.expect == Expect::Build));
    assert!(
        control.unwrap().source.contains("use maph::claims::*;"),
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
}

#[test]
fn a_claim_with_a_hole_is_refused_outright() {
    let claim = Claim {
        name: "four_plus_four".into(),
        statement: "4 + 4 = 8".into(),
        type_params: vec![],
        params: vec![],
        goal: Shape::Same(add(lit(4), lit(4)), lit(8)),
        proof: Proof::Hole,
        assumptions: vec!["sorryAx".into()],
    };

    let out = transcribe(&sheet(claim), &routes("four_plus_four", &[Route::Numbers]));

    assert!(out.examples.is_empty(), "a hole must not yield a receipt");
    assert_eq!(
        out.refused,
        vec![("four_plus_four".to_string(), Refusal::Hole)]
    );
    assert!(
        out.cases.is_empty(),
        "there is no proof to attempt, so nothing should be built"
    );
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
    let out = transcribe(&sheet(and_symm()), &routes("and_symm", &[Route::Typing]));

    let misuse = out
        .cases
        .iter()
        .find(|c| c.name.ends_with("__not_a_claim"))
        .expect("instantiating at data types must be a broken variant");
    assert_eq!(misuse.expect, Expect::Fail);
    assert!(misuse.source.contains("and_symm::<u32, u32>"));
}

#[test]
fn a_claim_is_identified_by_what_it_says_not_by_its_name() {
    let same = transcribe(
        &sheet(two_plus_two()),
        &routes("two_plus_two", &[Route::Numbers]),
    );
    let again = transcribe(
        &sheet(two_plus_two()),
        &routes("two_plus_two", &[Route::Numbers]),
    );

    let mut changed = two_plus_two();
    changed.statement = "2 + 2 = 5".into();
    changed.goal = Shape::Same(add(lit(2), lit(2)), lit(5));
    let different = transcribe(&sheet(changed), &routes("two_plus_two", &[Route::Numbers]));

    assert_eq!(
        only_example(&same).fingerprint,
        only_example(&again).fingerprint,
        "the same claim must fingerprint the same way across runs"
    );
    assert_ne!(
        only_example(&same).fingerprint,
        only_example(&different).fingerprint,
        "a claim that changed shape kept its old identity"
    );
}

#[test]
fn the_fingerprint_travels_with_the_receipt() {
    let out = transcribe(
        &sheet(two_plus_two()),
        &routes("two_plus_two", &[Route::Numbers]),
    );
    let stamp = format!("0x{:032x}", only_example(&out).fingerprint);

    assert!(
        only_example(&out)
            .main
            .contains("pub const FINGERPRINT: u128 = "),
        "the artifact does not say which claim it proves"
    );
    assert!(
        only_example(&out).main.contains(&stamp),
        "the stamp in the artifact is not the claim's fingerprint"
    );
}

fn transposes() -> Claim {
    Claim {
        name: "transposes".into(),
        statement: "∀ (x y : Nat), x + y = y + x".into(),
        type_params: vec![],
        params: vec![
            Param {
                name: "x".into(),
                ty: Shape::Nat(Nat::Var("x".into())),
            },
            Param {
                name: "y".into(),
                ty: Shape::Nat(Nat::Var("y".into())),
            },
        ],
        goal: Shape::Same(
            add(Nat::Var("x".into()), Nat::Var("y".into())),
            add(Nat::Var("y".into()), Nat::Var("x".into())),
        ),
        proof: Proof::Lemma("Nat.add_comm".into()),
        assumptions: vec![],
    }
}

#[test]
fn a_claim_about_every_number_is_carried_by_the_sweep() {
    let out = transcribe(
        &sheet(transposes()),
        &routes("transposes", &[Route::Bounded(16)]),
    );
    let main = &only_example(&out).main;

    assert!(
        main.contains("pub const fn transposes(x: usize, y: usize) -> bool"),
        "the claim did not become a question:\n{main}"
    );
    assert!(
        main.contains("let left = x + y;")
            && main.contains("let right = y + x;")
            && main.contains("left == right"),
        "the sweep does not ask what was claimed:\n{main}"
    );
    assert!(
        main.contains("pub const BOUND: usize = 16;"),
        "the range is not declared:\n{main}"
    );
    assert!(
        main.contains("while x < BOUND") && main.contains("assert!(transposes(x, y));"),
        "nothing is swept:\n{main}"
    );
    assert!(
        main.contains("Not a proof for every number"),
        "the artifact implies more than it checks:\n{main}"
    );
}

#[test]
fn the_same_claim_is_refused_by_a_route_that_cannot_sweep() {
    let out = transcribe(
        &sheet(transposes()),
        &routes("transposes", &[Route::Numbers]),
    );

    assert!(out.examples.is_empty());
    assert_eq!(
        out.refused,
        vec![("transposes".to_string(), Refusal::ValueQuantified)]
    );
    assert!(
        out.cases.iter().any(|c| c.name == "transposes__unproved"),
        "the general attempt should be kept and expected to fail"
    );
}

/// `sources/claims.txt` is hand-typed, so its **completeness** has to be gated — the rule this crate applies to every
/// taxonomy it keeps. The direction that broke: five rows named claims that had left the sheet, so the file routed
/// nothing and no gate noticed, because `carry check` prints a refusal and exits zero.
///
/// Only this direction is asserted. A sheet claim with *no* row is a real gap with a real cause -- two of them have a
/// goal shape no route can carry -- so that stays a printed count rather than a failure.
#[test]
fn every_route_names_a_claim_in_the_sheet() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../sources/claims.txt"
    ))
    .expect("sources/claims.txt");

    let sheet = maph::export::sheet();
    let names: Vec<&str> = sheet
        .claims
        .iter()
        .map(|claim| claim.name.as_str())
        .collect();

    let mut routed = 0usize;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let name = line.split(':').next().expect("a line with a colon").trim();
        assert!(
            names.contains(&name),
            "`{name}` is routed in sources/claims.txt but is not a claim in the sheet: {:?}",
            names
        );
        routed += 1;
    }
    assert!(routed > 0, "no routes were read at all");
}
