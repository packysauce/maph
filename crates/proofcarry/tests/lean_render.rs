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
fn the_registry_renders_every_receipt() {
    // No fixture: the claims live in Rust, and only the claims that survive the break-it
    // harness are in it. A claim no mutation can kill is not a receipt.
    let sheet = proofcarry::export::sheet();
    let (text, refused) = sheet_to_lean(&sheet);

    assert!(
        refused.is_empty(),
        "every receipt should render: {refused:?}"
    );
    for name in ["transposes", "and_symm"] {
        assert!(
            text.contains(&format!("theorem {name}")),
            "{name} is missing"
        );
    }
    assert!(!text.contains("sorry"), "a hole must never be papered over");
    assert!(text.contains("import Std"), "the module needs its import");
    assert!(
        text.contains("end ProofCarry.Generated"),
        "the module needs closing"
    );
}

#[test]
fn the_argument_goes_into_the_kernel_with_its_citations_visible() {
    let module = proofcarry::export::lean_module().expect("the argument should render");

    // checked steps are theorems the kernel evaluates
    assert!(module.contains("theorem character_values : ∀ a : Nat, a % 4 < 4"));
    assert!(module.contains("theorem pairs_shrink"));
    assert!(module.contains("theorem finite_class_is_bounded"));

    // cited steps are axioms, declared as propositions and then assumed — and their names
    // come from the citation types, not from strings typed twice
    assert!(module.contains("axiom EulerProductLog : Prop"));
    assert!(module.contains("axiom step_EulerProductLog : EulerProductLog"));
    assert!(module.contains("axiom ZetaPole : Prop"));

    // every step of the argument is present, in order
    let steps = proofcarry::progression::ARGUMENT.len();
    assert_eq!(proofcarry::export::LEAN_STEPS.len(), steps);
    for lean in proofcarry::export::LEAN_STEPS {
        assert!(module.contains(lean.name), "{} is missing", lean.name);
    }

    // and the conclusion asks the kernel what it rests on
    assert!(module.contains("theorem infinitely_many_primes_in_each_class : True"));
    assert!(module.contains("#print axioms infinitely_many_primes_in_each_class"));
}

#[test]
fn the_kernel_audit_is_exactly_our_citations() {
    let module = proofcarry::export::lean_module().expect("the argument renders");

    // the conclusion depends on the cited steps and nothing else, so `#print axioms`
    // answers the question we are actually asking
    assert!(module.contains("depends on axioms") == false); // generated by Lean, not us
    assert!(module.contains("#print axioms infinitely_many_primes_in_each_class"));

    let conclusion = module
        .split("theorem infinitely_many_primes_in_each_class")
        .nth(1)
        .expect("the conclusion");
    let body = conclusion.split("trivial").next().unwrap();
    // four cited steps, no checked ones
    assert_eq!(body.matches("have _ := step_").count(), 4, "got {body}");
    assert!(
        !body.contains("have _ := character_values"),
        "a checked step leaked in"
    );

    // and the primes Lean re-checks are in the module, separately
    assert!(module.contains("def isPrime (n : Nat) : Bool"));
    for (prime, remainder) in proofcarry::export::FOUND_PRIMES {
        assert!(
            module.contains(&format!(
                "found_prime_{prime} : isPrime {prime} = true ∧ {prime} % 4 = {remainder}"
            )),
            "{prime} is missing"
        );
    }
}
