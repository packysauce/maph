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
fn the_argument_goes_into_the_kernel_as_mathematics() {
    let module = proofcarry::export::lean_module().expect("the argument should render");

    // the universal statements our type system proves, printed rather than re-proved
    assert!(module.contains("∀ k : Nat, (2 * k + 1) * (2 * k + 3) < (2 * k + 5) * (2 * k + 3)"));
    assert!(module.contains("∀ count : Nat, count ≤ 2 * count"));
    assert!(module.contains("∀ n d : Nat, n < d → n * 1 < d * 1"));
    assert!(module.contains("∀ a : Nat, a % 4 < 4"));

    // nothing is cited any more: every step is arithmetic or a reduction, and no axiom of
    // ours appears
    assert!(
        !module.contains("\naxiom "),
        "an assumption was printed as an axiom declaration"
    );
    assert!(
        !module.contains("cited, not translated"),
        "a citation survived the reduction"
    );

    // every checked step has a theorem, named after the step it renders
    for lean in proofcarry::export::LEAN_STEPS {
        assert!(module.contains(lean.name), "{} is missing", lean.name);
    }

    // and the conclusion is a real conjunction, with the kernel asked what it rests on
    assert!(module.contains("theorem arithmetic_behind_the_argument"));
    assert!(module.contains("#print axioms arithmetic_behind_the_argument"));
    assert!(!module.contains(": True"), "True verifies nothing");
}

#[test]
fn the_module_asserts_nothing_it_has_not_proved() {
    let module = proofcarry::export::lean_module().expect("the argument renders");

    // no axioms of ours, so the kernel's audit can only report its own standard ones
    assert!(!module.contains("\naxiom "), "no declaration of ours");
    assert!(module.contains(
        "∀ bounded free total : Nat, bounded + free > total → bounded ≤ total → free > total - bounded"
    ));

    // the primes Lean re-checks with its own search are in the module, separately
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

#[test]
fn the_four_reductions_carry_their_arithmetic_into_lean() {
    let module = proofcarry::export::lean_module().expect("the argument renders");

    for (name, statement) in [
        (
            "log_of_euler_product_regroups",
            "∀ a b : Nat, a * b = b * a",
        ),
        (
            "zeta_pole_blocks_each_half",
            "∀ j : Nat, 2 ^ j * 2 = 2 ^ (j + 1)",
        ),
        (
            "nonzero_bracket_excludes_zero",
            "∀ lo hi : Nat, 0 < lo → lo ≤ hi → 0 < hi",
        ),
        ("squeeze_stays_positive", "∀ n : Nat, 0 < n + 1"),
    ] {
        assert!(module.contains(name), "{name} is missing");
        assert!(module.contains(statement), "{name} lost its statement");
    }
}

#[test]
fn the_statement_is_in_the_file_and_marked_unproved() {
    let module = proofcarry::export::lean_module().expect("the argument renders");

    // the proposition itself, in Lean, so a reader can compare it with their own
    assert!(
        module.contains(
            "def InfinitelyManyInClass (r : Nat) : Prop := ∀ N, ∃ p, N < p ∧ InClass r p"
        )
    );
    assert!(module.contains("def dirichlet_mod_four : Prop :="));
    assert!(module.contains("Not proved in this file"));

    // and nothing claims to have proved it: the conclusion is the arithmetic, named as such
    assert!(!module.contains("theorem infinitely_many_primes_in_each_class"));
    assert!(module.contains("theorem arithmetic_behind_the_argument"));
    assert!(module.contains("#check dirichlet_mod_four"));
}

#[test]
fn nothing_here_claims_the_theorem() {
    use proofcarry::statement::{InfinitelyMany, PROVED};

    assert!(!PROVED, "the crate does not prove Dirichlet");
    assert!(!InfinitelyMany::<1>.is_proved());
    assert!(InfinitelyMany::<3>.restricted_to(200).is_proved());
    assert_eq!(InfinitelyMany::<3>.restricted_to(200).bound(), 200);
}

#[test]
fn the_rendering_cannot_drift_from_the_argument_it_renders() {
    use proofcarry::progression::{ARGUMENT, StepKind};

    // The two lists are matched by position, so the contract has to be checked per index.
    // What can be checked mechanically: lengths agree, and each rendering is shaped like
    // the kind of step it stands for — a checked step has a theorem and a proof, a cited
    // step carries no proof term at all.
    assert_eq!(proofcarry::export::LEAN_STEPS.len(), ARGUMENT.len());
    for (i, (step, lean)) in ARGUMENT
        .iter()
        .zip(proofcarry::export::LEAN_STEPS.iter())
        .enumerate()
    {
        assert!(!lean.name.is_empty(), "step {} has no name", i + 1);
        match step.kind {
            StepKind::Checked => {
                assert!(
                    !lean.statement.is_empty(),
                    "step {} has no statement",
                    i + 1
                );
                assert!(!lean.proof.is_empty(), "step {} has no proof", i + 1);
            }
            StepKind::Cited => {
                assert!(
                    lean.proof.is_empty(),
                    "step {} is cited but carries a proof",
                    i + 1
                );
            }
        }
    }

    // What cannot be checked mechanically, said out loud: nothing ties the Lean *statement*
    // to what the Rust gate proves. A true statement about a different thing passes Lean and
    // passes this test. The only defence is Lean rejecting false statements, which bounds
    // the damage to "true but possibly about something else".
}
