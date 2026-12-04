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

/// The claim that this crate could build with a `decide` proof would be a tautology, so it does not build one.
///
/// `Shape` is `Var`, `Nat`, `And`, `Or`, `Refutes`, `Same` — small enough that the only decidable statement
/// available is `n = n` over literals. That is a beautiful way to say nothing, which is why the export carries two
/// receipts and no `decide` claim, and why this file tests the *arm* rather than a use of it.
#[test]
fn the_sheet_has_no_decide_claim_because_it_could_only_be_vacuous() {
    let sheet = proofcarry::export::sheet();
    assert!(
        sheet
            .claims
            .iter()
            .all(|claim| !matches!(claim.proof, Proof::Decide)),
        "a `decide` claim exists, and with this Shape language it can only be a tautology"
    );
    // and the two receipts are still there, so the absence is a decision and not an empty file
    assert_eq!(sheet.claims.len(), 2);
}
