//! The written form, back out as Lean.
//!
//! These pin the rendering itself, not the claims. A reader of the generated file has
//! no way to notice a silent drift in it, so a test has to.

// A constant assertion is this crate's idiom: the check happens at compile time and the test only names it.
#![allow(clippy::assertions_on_constants)]
use maph::lean::{ToLean, sheet_to_lean};
use maph::sheet::{Claim, Nat, Param, Proof, Shape};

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
    let sheet = maph::export::sheet();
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
    let module = maph::export::lean_module().expect("the argument should render");

    // the universal statements our type system proves, printed rather than re-proved
    // recorded with the operators, so the shape is the tree's: fully parenthesised
    assert!(
        module.contains(
            "∀ k : Nat, (((2 * k) + 1) * ((2 * k) + 3)) < (((2 * k) + 5) * ((2 * k) + 3))"
        )
    );
    assert!(module.contains("∀ count : Nat, count ≤ (2 * count)"));
    assert!(module.contains("∀ n : Nat, ∀ d : Nat, (n < d → (n * 1) < (d * 1))"));
    // the opening step is a statement about the character, not about counting: it names `chi4`, which the
    // file defines from the Rust table, and it is quantified over the four residues
    assert!(
        module.contains("∀ a : Fin 4, (chi4 a = 0 ∨ (chi4 a * chi4 a) = 1)"),
        "the character's values are not stated about the character"
    );

    // the twelve checked rows are theorems; the cited divergence is an axiom carrying its
    // source, and it is never printed as a theorem
    assert!(
        module.contains(
            "axiom ReciprocalPrimesDiverge : (ReciprocalSumDiverges 1 ∧ ReciprocalSumDiverges 3)"
        ),
        "the cited row is not an axiom in the module"
    );
    assert!(
        module.contains("-- cited: Euler (1737)"),
        "the axiom lost its source"
    );
    assert!(
        module.contains("def ReciprocalSumDiverges (r : Nat) : Prop :="),
        "the axiom's statement has no definition behind it"
    );
    assert!(
        module.contains("SqueezeStaysPositive, ReciprocalPrimesDiverge⟩"),
        "the conclusion does not rest on the cited axiom"
    );
    assert!(
        !module.contains("theorem ReciprocalPrimesDiverge"),
        "a citation was printed as a theorem"
    );
    assert!(
        !module.contains("cited, not translated"),
        "a citation survived the reduction"
    );

    // every checked leaf in the derived tree reached the file, under its own name
    for name in [
        "CharacterValues",
        "CharactersOrthogonal",
        "PairsShrink",
        "PartialSumsClearOfZero",
        "PrimeInClassThree",
        "ValueBelowOne",
        "BoundedTermCannotCarry",
        "FiniteClassIsBounded",
        "LogOfEulerProductRegroups",
        "ZetaPoleBlocksEachHalf",
        "NonzeroBracketExcludesZero",
        "SqueezeStaysPositive",
    ] {
        assert!(
            module.contains(&format!("theorem {name}")),
            "{name} is missing"
        );
    }

    // and the conclusion is a real conjunction, with the kernel asked what it rests on.
    // The conjunction is emitted by the tree itself now, so its name is the tree's name.
    assert!(module.contains("theorem DirichletArgument :"));
    assert!(module.contains("#print axioms DirichletArgument"));
    assert!(!module.contains(": True"), "True verifies nothing");
}

#[test]
fn the_module_asserts_nothing_it_has_not_proved() {
    let module = maph::export::lean_module().expect("the argument renders");

    // exactly one axiom of ours, and it is the cited divergence: the kernel's audit names it
    // alongside the three standard axioms rather than letting it pass as arithmetic
    assert_eq!(
        module.matches("\naxiom ").count(),
        1,
        "exactly the cited divergence is an axiom"
    );
    assert!(
        module.contains("\naxiom ReciprocalPrimesDiverge :"),
        "the one axiom is not the divergence"
    );
    assert!(module.contains(
        "∀ bounded : Nat, ∀ free : Nat, ∀ total : Nat, ((bounded + free) > total → (bounded ≤ total → free > (total - bounded)))"
    ));

    // the primes Lean re-checks with its own search are in the module, separately
    assert!(module.contains("def isPrime (n : Nat) : Bool"));
    for prime in maph::export::FOUND {
        let remainder = prime % 4;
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
    let module = maph::export::lean_module().expect("the argument renders");

    for (name, statement) in [
        (
            "LogOfEulerProductRegroups",
            "∀ a : Nat, ∀ b : Nat, (a * b) = (b * a)",
        ),
        (
            "ZetaPoleBlocksEachHalf",
            "∀ j : Nat, ((2 ^ j) * 2) = (2 ^ (j + 1))",
        ),
        (
            "NonzeroBracketExcludesZero",
            "∀ lo : Nat, ∀ hi : Nat, (0 < lo → (lo ≤ hi → 0 < hi))",
        ),
        ("SqueezeStaysPositive", "∀ n : Nat, 0 < (n + 1)"),
    ] {
        assert!(module.contains(name), "{name} is missing");
        assert!(module.contains(statement), "{name} lost its statement");
    }
}

#[test]
fn the_statement_is_in_the_file_and_marked_unproved() {
    let module = maph::export::lean_module().expect("the argument renders");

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
    assert!(module.contains("theorem DirichletArgument :"));
    assert!(module.contains("#check dirichlet_mod_four"));
}

#[test]
fn nothing_here_claims_the_theorem() {
    use maph::statement::{InfinitelyMany, PROVED};

    assert!(!PROVED, "the crate does not prove Dirichlet");
    assert!(!InfinitelyMany::<1>.is_proved());
    assert!(InfinitelyMany::<3>.restricted_to(200).is_proved());
    assert_eq!(InfinitelyMany::<3>.restricted_to(200).bound(), 200);
}
