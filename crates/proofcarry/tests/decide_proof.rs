//! `Proof::Decide` renders to Lean, and the sheet is honest about what it can carry.

use proofcarry::lean::ToLean;
use proofcarry::sheet::Proof;

/// The renderer arm exists and says `by decide`, which is what the kernel needs.
#[test]
fn a_decide_proof_renders_to_the_decider() {
    assert_eq!(
        Proof::Decide.to_lean().expect("a decide proof renders"),
        "by decide"
    );
    // and it is not confused with the other two after-the-fact proofs
    assert_ne!(
        Proof::Decide.to_lean().unwrap(),
        Proof::Refl.to_lean().unwrap()
    );
    assert_ne!(
        Proof::Decide.to_lean().unwrap(),
        Proof::Lemma("Nat.add_comm".into()).to_lean().unwrap()
    );
}

/// A hole still refuses, so `decide` did not become a way to smuggle one in.
#[test]
fn a_hole_is_still_refused() {
    assert!(
        Proof::Hole.to_lean().is_err(),
        "a hole rendered, which would compile without meaning it"
    );
}

/// The `decide` claim is about the crate's own twelve, and the numbers travel as data rather than as text.
#[test]
fn the_discriminants_reach_lean_from_the_constant() {
    use proofcarry::sheet::Shape;

    let sheet = proofcarry::export::sheet();
    let claim = sheet
        .claims
        .iter()
        .find(|claim| claim.name == "discriminants_are_distinct")
        .expect("the discriminants are not in the sheet");

    let Shape::Nodup(values) = &claim.goal else {
        panic!("the goal is not a finite distinctness statement");
    };
    assert_eq!(
        values.as_slice(),
        proofcarry::kronecker::D_VALUES,
        "the statement's list and the crate's constant disagree"
    );
    assert!(matches!(claim.proof, Proof::Decide));

    // and the rendered statement names every one of them
    let rendered = claim
        .goal
        .to_lean()
        .expect("a distinctness statement renders");
    for value in proofcarry::kronecker::D_VALUES {
        assert!(
            rendered.contains(&value.to_string()),
            "{value} is missing from the statement"
        );
    }
    assert!(
        rendered.contains("Nodup"),
        "the statement is not a distinctness claim"
    );
}

/// An empty list would be trivially distinct, so the renderer refuses it rather than producing a tautology.
#[test]
fn an_empty_list_is_refused() {
    use proofcarry::sheet::Shape;
    assert!(
        Shape::Nodup(Vec::new()).to_lean().is_err(),
        "the empty list rendered, so a tautology got a proof"
    );
}
