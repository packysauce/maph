//! The written form, back out as Lean.
//!
//! These pin the rendering itself, not the claims. A reader of the generated file has
//! no way to notice a silent drift in it, so a test has to.

use proofcarry::lean::{ToLean, Unrenderable, sheet_to_lean};
use proofcarry::sheet::{Claim, Nat, Param, Proof, Shape};

fn symm() -> Claim {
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

#[test]
fn a_claim_is_written_as_a_theorem() {
    let text = symm().to_lean().unwrap();
    assert!(
        text.contains("theorem and_symm {P Q : Prop} (h : (Q ∧ P)) : (P ∧ Q) :="),
        "unexpected header: {text}"
    );
    // a bare name takes no parentheses around it
    assert!(
        text.contains("(And.intro h.2 h.1)"),
        "unexpected body: {text}"
    );
}

#[test]
fn a_hole_is_refused_by_name_and_never_printed_as_sorry() {
    let mut claim = symm();
    claim.proof = Proof::Hole;
    let refused = claim.to_lean().unwrap_err();
    assert_eq!(refused.what, "and_symm");
    assert!(
        refused.why.contains("hole"),
        "the reason should name the hole"
    );
    // there is no text at all: nothing was printed, so nothing can be `sorry`
    assert!(claim.to_lean().is_err());
}

#[test]
fn a_bare_number_is_not_a_claim() {
    let refused = Shape::Nat(Nat::Lit(4)).to_lean().unwrap_err();
    assert!(refused.why.contains("not a claim"), "got {refused}");
}

#[test]
fn a_top_level_lemma_is_applied_to_every_parameter() {
    let mut claim = symm();
    claim.type_params.clear();
    claim.params = vec![
        Param {
            name: "x".into(),
            ty: Shape::Nat(Nat::Var("x".into())),
        },
        Param {
            name: "y".into(),
            ty: Shape::Nat(Nat::Var("y".into())),
        },
    ];
    claim.goal = Shape::Same(
        Nat::Add(
            Box::new(Nat::Var("x".into())),
            Box::new(Nat::Var("y".into())),
        ),
        Nat::Add(
            Box::new(Nat::Var("y".into())),
            Box::new(Nat::Var("x".into())),
        ),
    );
    claim.proof = Proof::Lemma("Nat.add_comm".into());
    let text = claim.to_lean().unwrap();
    assert!(text.contains("(Nat.add_comm x y)"), "got {text}");
    // a value parameter is a `Nat`, not a proposition
    assert!(text.contains("(x : Nat)"), "got {text}");
}

#[test]
fn the_registry_renders_every_claim_and_refuses_the_hole() {
    // No fixture: the claims live in Rust now, and this is that registry.
    let sheet = proofcarry::export::sheet();
    let (text, refused) = sheet_to_lean(&sheet);

    assert_eq!(refused.len(), 1, "only the hole should be refused");
    assert_eq!(refused[0].what, "four_plus_four");

    for name in [
        "two_plus_two",
        "one_two_three",
        "classes_add",
        "phi_four",
        "and_symm",
    ] {
        assert!(
            text.contains(&format!("theorem {name}")),
            "{name} is missing"
        );
    }
    assert!(
        !text.contains("four_plus_four"),
        "the hole was printed anyway"
    );
    assert!(!text.contains("sorry"), "a hole must never be papered over");
    assert!(text.contains("import Std"), "the module needs its import");
    assert!(
        text.contains("end ProofCarry.Generated"),
        "the module needs closing"
    );

    // Unrenderable is what a caller reports, so it has to read like a sentence.
    let reason: &Unrenderable = &refused[0];
    assert!(
        reason.to_string().starts_with("four_plus_four: "),
        "got {reason}"
    );
}
