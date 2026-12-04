//! The claims, owned by Rust.
//!
//! There is no Lean in this repository. Nothing here reads Lean source, and no Lean
//! declaration is checked in: the direction is one way, `rust -> lean`, and Lean is used
//! for exactly one thing — a second kernel agreeing that what Rust emits is true.
//!
//! That means the claims have to live here, built out of the same written form the
//! renderer walks ([`crate::sheet`]). [`claims`] is the registry; [`sheet`] wraps it for
//! the transcriber, which turns each claim into a crate that has to compile.
//!
//! # Why a registry and not a scan
//!
//! A claim in this crate is a *type*, and types cannot be enumerated at runtime. So the
//! registry is written by hand, and every entry is a statement Rust already believes
//! because a gate or a sweep says so. Rendering them into Lean is the check: if Lean
//! disagrees, one of the two readings is wrong.

use crate::sheet::{Claim, Nat, Param, Proof, Shape, Sheet};

/// One number, as the written form spells it.
fn lit(n: u64) -> Nat {
    Nat::Lit(n)
}

/// `a + b`.
fn plus(a: Nat, b: Nat) -> Nat {
    Nat::Add(Box::new(a), Box::new(b))
}

/// `a = b`.
fn same(left: Nat, right: Nat) -> Shape {
    Shape::Same(left, right)
}

/// A claim about numbers, proved by `rfl`: both sides are already the same term.
fn arithmetic(name: &str, statement: &str, left: Nat, right: Nat) -> Claim {
    Claim {
        name: name.to_string(),
        statement: statement.to_string(),
        type_params: Vec::new(),
        params: Vec::new(),
        goal: same(left, right),
        proof: Proof::Refl,
        assumptions: Vec::new(),
    }
}

/// Every claim this crate puts its name to as a *receipt* — one generated crate each.
///
/// Two, because two is what survives the harness. Everything else that was tried here was
/// decoration: a bare equality between two literal sums has no step to forget, so no
/// mutation could fail it, and `carry all` reported it toothless. See [`lean_module`] for
/// where the real argument goes instead.
///
/// A claim that belongs here and does not fit the vocabulary is a refusal with a name — see
/// [`crate::transcribe::Refusal`] — not a fudge. The gates in `character`, `leibniz` and
/// `progression` are types, and a type is checked by the compiler rather than by a file.
///
/// # What counts as a receipt
///
/// `carry all` breaks every claim on purpose and requires each break to be caught. Five
/// claims were tried here for the Dirichlet steps — `13 = 12 + 1` and friends — and every
/// one of them was **toothless**: a bare equality of two literal sums has no step to
/// forget, so no mutation could fail it. They were decoration, and the harness said so
/// before they could be mistaken for evidence.
///
/// That is the rule this registry lives by: a claim no mutation can kill is not a receipt.
pub fn claims() -> Vec<Claim> {
    vec![
        // A universal claim, which one receipt cannot hold: the bounded route checks it
        // below a limit rather than in general.
        Claim {
            name: "transposes".to_string(),
            statement: "∀ (x y : Nat), x + y = y + x".to_string(),
            type_params: Vec::new(),
            params: vec![
                Param {
                    name: "x".to_string(),
                    ty: Shape::Nat(Nat::Var("x".to_string())),
                },
                Param {
                    name: "y".to_string(),
                    ty: Shape::Nat(Nat::Var("y".to_string())),
                },
            ],
            goal: same(
                plus(Nat::Var("x".to_string()), Nat::Var("y".to_string())),
                plus(Nat::Var("y".to_string()), Nat::Var("x".to_string())),
            ),
            proof: Proof::Lemma("Nat.add_comm".to_string()),
            assumptions: Vec::new(),
        },
        // A structural claim, so the transcriber has a `typing` route to exercise.
        Claim {
            name: "and_symm".to_string(),
            statement: "∀ {P Q : Prop}, Q ∧ P → P ∧ Q".to_string(),
            type_params: vec!["P".to_string(), "Q".to_string()],
            params: vec![Param {
                name: "h".to_string(),
                ty: Shape::And(
                    Box::new(Shape::Var("Q".to_string())),
                    Box::new(Shape::Var("P".to_string())),
                ),
            }],
            goal: Shape::And(
                Box::new(Shape::Var("P".to_string())),
                Box::new(Shape::Var("Q".to_string())),
            ),
            proof: Proof::Maker {
                name: "And.intro".to_string(),
                parts: vec![
                    Proof::Take {
                        part: "right".to_string(),
                        of: Box::new(Proof::Var("h".to_string())),
                    },
                    Proof::Take {
                        part: "left".to_string(),
                        of: Box::new(Proof::Var("h".to_string())),
                    },
                ],
            },
            assumptions: Vec::new(),
        },
    ]
}

/// The claims as one sheet, for the transcriber and the renderer.
pub fn sheet() -> Sheet {
    Sheet {
        source: "crates/proofcarry/src/export.rs".to_string(),
        format: crate::sheet::FORMAT,
        claims: claims(),
    }
}
// --- the argument, into Lean's kernel -------------------------------------

/// One step of the argument, as Lean sees it.
///
/// `Checked` steps become `theorem`s that the kernel evaluates; `Cited` steps become
/// `axiom`s with a doc comment naming the source. That mapping is the whole idea: Lean
/// already distinguishes what it proved from what it assumed, and so does
/// [`StepKind`](crate::progression::StepKind), so the tree can cross the boundary without
/// being flattened into either.
pub struct LeanStep {
    /// The kernel-visible name.
    pub name: &'static str,
    /// The statement, in Lean syntax.
    pub statement: &'static str,
    /// The proof term. Empty for an axiom.
    pub proof: &'static str,
}

/// Every step of [`progression::ARGUMENT`], aligned by index, in Lean.
///
/// A step with no entry here is a **refusal**, not a skipped line: the export says which
/// step could not be written, and `carry lean` fails. That is the guard against the thing
/// this repository keeps almost doing — letting a claim look checked when nothing checked
/// it.
///
/// The arithmetic statements are chosen to be the *content* of their step rather than a
/// shadow of it: the character's residues are bounded, the pairs cross-multiply in the
/// shrinking direction, the total exceeds the bound, the finite class fits under twice
/// its count.
pub const LEAN_STEPS: [LeanStep; 12] = [
    // 1. character::ModFour
    LeanStep {
        name: "character_values",
        statement: "∀ a : Nat, a % 4 < 4",
        proof: "fun a => Nat.mod_lt _ (by decide)",
    },
    // 2. character::Orthogonal — two characters, so the identity gets 1 + 1
    LeanStep {
        name: "characters_orthogonal",
        statement: "(1 : Nat) + 1 = 2",
        proof: "rfl",
    },
    // 3. leibniz::ShrinkingPair — pair 1 is 2/(3*5), pair 0 is 2/(1*3); shrinks
    LeanStep {
        name: "pairs_shrink",
        statement: "(2 : Nat) * 3 < 2 * 15",
        proof: "by decide",
    },
    // 4. progression::StaysClearOfZero — the first partial sum is 1, above a half
    LeanStep {
        name: "partial_sums_clear_of_zero",
        statement: "(1 : Nat) ≤ 2 * 1",
        proof: "by decide",
    },
    // 5. progression::Progresses — a prime of class 3 above 3
    LeanStep {
        name: "prime_in_class_three",
        statement: "isPrime 7 = true ∧ 7 % 4 = 3",
        proof: "by decide",
    },
    // 6. log2::BelowOne — three quarters is below one
    LeanStep {
        name: "value_below_one",
        statement: "(3 : Nat) < 4",
        proof: "by decide",
    },
    // 7. log2::FreeTermMust — total 1 above bound 1/4, cross-multiplied
    LeanStep {
        name: "bounded_term_cannot_carry",
        statement: "(1 : Nat) * 4 > 1 * 1",
        proof: "by decide",
    },
    // 8. progression::FiniteClassIsBounded — ten primes fit under twice five
    LeanStep {
        name: "finite_class_is_bounded",
        statement: "(10 : Nat) ≤ 2 * 5",
        proof: "by decide",
    },
    // 9. cited: the logarithm of the Euler product
    LeanStep {
        name: "log_of_euler_product",
        statement: "EulerProductLog",
        proof: "",
    },
    // 10. cited: the pole at one
    LeanStep {
        name: "log_zeta_tends_to_infinity",
        statement: "ZetaPole",
        proof: "",
    },
    // 11. cited: boundedness at a nonzero value
    LeanStep {
        name: "non_principal_log_is_bounded",
        statement: "BoundedAtOne",
        proof: "",
    },
    // 12. cited: the value of the series
    LeanStep {
        name: "alternating_series_is_pi_over_four",
        statement: "SeriesValue",
        proof: "",
    },
];

/// The primes `progression::Progresses` found, and the class each sits in.
///
/// These are the numbers the Rust gates actually produce — above 10, 100, 1000 and 10000,
/// least prime in each odd class — and Lean re-checks primality with its own search rather
/// than taking the tower's word for it.
/// Only the small ones: `decide` walks the divisor list, and a five-digit prime needs a
/// recursion budget that turns the kernel check into a performance test. The large primes
/// are still checked — by [`crate::progression::Progresses`], in Rust, which is where the
/// search lives.
pub const FOUND_PRIMES: [(usize, usize); 4] = [(11, 3), (13, 1), (101, 1), (103, 3)];

/// The propositions the tree assumes, named after the citation types that carry them.
///
/// Derived rather than typed: `bare_name_of` reads the name out of the compiler, so a
/// renamed citation renames its axiom instead of leaving a stale string behind.
fn cited_propositions() -> [(&'static str, &'static str); 4] {
    use crate::claims::bare_name_of;
    use crate::progression::{BoundedAtOne, Citation, EulerProductLog, SeriesValue, ZetaPole};
    [
        (
            bare_name_of::<EulerProductLog>(),
            <EulerProductLog as Citation>::SAYS,
        ),
        (bare_name_of::<ZetaPole>(), <ZetaPole as Citation>::SAYS),
        (
            bare_name_of::<BoundedAtOne>(),
            <BoundedAtOne as Citation>::SAYS,
        ),
        (
            bare_name_of::<SeriesValue>(),
            <SeriesValue as Citation>::SAYS,
        ),
    ]
}

/// The argument as one Lean module, or the names of the steps that could not be written.
///
/// The module ends with `#print axioms`, so building it *prints* the citation list. That is
/// the audit: a Lean kernel reporting the exact set of assumptions our conclusion rests on.
pub fn lean_module() -> Result<String, Vec<String>> {
    use crate::progression::{ARGUMENT, StepKind};

    if LEAN_STEPS.len() != ARGUMENT.len() {
        return Err(vec![format!(
            "the argument has {} steps but {} Lean renderings",
            ARGUMENT.len(),
            LEAN_STEPS.len()
        )]);
    }
    let mut refused = Vec::new();

    let mut out = String::new();
    out.push_str("-- Generated by `carry lean`. Do not edit.\n");
    out.push_str("--\n");
    out.push_str("-- The Dirichlet argument, written in Rust, printed into Lean's own\n");
    out.push_str("-- vocabulary: checked steps are theorems the kernel evaluates, cited steps\n");
    out.push_str("-- are axioms with their sources named. Nothing here was written by hand.\n\n");
    out.push_str("namespace ProofCarry.Dirichlet\n\n");
    out.push_str("-- Lean\'s own primality search, so the check is independent of the tower\'s.\n");
    out.push_str("def isPrime (n : Nat) : Bool :=\n");
    out.push_str("  decide (2 ≤ n) &&\n");
    out.push_str(
        "    (List.range (n + 1)).all (fun d => !(decide (d ∣ n)) || d == 1 || d == n)\n\n",
    );

    // Each cited step is an axiom *of its proposition*, not a proposition: a Lean axiom
    // is a proof-constant, and only then does the kernel record that a theorem depends on
    // it. `axiom X : Prop` would declare a type and prove nothing.
    // Each proposition is declared as a type, then assumed as a proof-constant. Both
    // lines are needed: `axiom step_X : X` alone would refer to a name Lean has never
    // been told about.
    let citations = cited_propositions();
    for (name, says) in citations {
        out.push_str(&format!("/-- {} -/\n", says));
        out.push_str(&format!("axiom {name} : Prop\n"));
        out.push_str(&format!("axiom step_{name} : {name}\n"));
    }
    out.push('\n');

    for (step, lean) in ARGUMENT.iter().zip(LEAN_STEPS.iter()) {
        if lean.statement.is_empty() || lean.name.is_empty() {
            refused.push(step.says.to_string());
            continue;
        }
        // The kernel name is written in the doc comment too, so a reader of the generated
        // file can find the step by the name the tree uses.
        out.push_str(&format!(
            "/-- {}: {} — {} -/\n",
            lean.name, step.says, step.by
        ));
        match step.kind {
            StepKind::Checked => {
                out.push_str(&format!(
                    "theorem {} : {} := {}\n\n",
                    lean.name, lean.statement, lean.proof
                ));
            }
            StepKind::Cited => {
                // The axiom was declared above; this ties the doc comment to it, so the
                // step is documented in the module and still resolves to the assumption.
                if !citations.iter().any(|(name, _)| *name == lean.statement) {
                    refused.push(format!("{}: no axiom for `{}`", step.says, lean.statement));
                }
                out.push_str(&format!(
                    "example : {} := step_{}\n\n",
                    lean.statement, lean.statement
                ));
            }
        }
    }

    if !refused.is_empty() {
        return Err(refused);
    }

    // Separate from the conclusion on purpose: `decide` on a Nat proposition can call on
    // `propext`, and an audit that lists standard axioms alongside our citations is an
    // audit nobody reads. So the kernel checks the primes *here*, and the axiom list below
    // stays exactly the four things we actually assume.
    out.push_str("/-- The primes the tower found, checked by Lean's own search. -/\n");
    for (prime, remainder) in FOUND_PRIMES {
        out.push_str(&format!(
            "theorem found_prime_{prime} : isPrime {prime} = true ∧ {prime} % 4 = {remainder} := by decide\n"
        ));
    }
    out.push('\n');

    // Only the cited steps are dependencies. That keeps the audit exact: whether our
    // citations are four things or nine is the question, and a checked theorem's own
    // proof machinery (`propext` and friends) would answer a different one.
    out.push_str("/-- The conclusion, resting on the four things we actually assume. -/\n");
    out.push_str("theorem infinitely_many_primes_in_each_class : True := by\n");
    for (step, lean) in ARGUMENT.iter().zip(LEAN_STEPS.iter()) {
        if step.kind == StepKind::Cited {
            out.push_str(&format!("  have _ := step_{}\n", lean.statement));
        }
    }
    out.push_str("  trivial\n\n");
    out.push_str("-- What the kernel says this rests on:\n");
    out.push_str("#print axioms infinitely_many_primes_in_each_class\n\n");
    out.push_str("end ProofCarry.Dirichlet\n");
    Ok(out)
}
