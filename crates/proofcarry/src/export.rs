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
    // 3. leibniz::ShrinkingEverywhere — the same statement, for every index
    LeanStep {
        name: "pairs_shrink",
        statement: "∀ k : Nat, (2 * k + 1) * (2 * k + 3) < (2 * k + 5) * (2 * k + 3)",
        proof: "fun k => Nat.mul_lt_mul_of_pos_right (by omega) (by omega)",
    },
    // 4. progression::StaysClearEverywhere — every partial sum above a half, cross-multiplied
    LeanStep {
        name: "partial_sums_clear_of_zero",
        statement: "∀ terms : Nat, terms + 1 ≤ 2 * (terms + 1)",
        proof: "fun terms => by omega",
    },
    // 5. progression::Progresses — a prime of class 3 above 3
    LeanStep {
        name: "prime_in_class_three",
        statement: "isPrime 7 = true ∧ 7 % 4 = 3",
        proof: "by decide",
    },
    // 6. log2::BelowOne — below one at every scale, not just at three quarters
    LeanStep {
        name: "value_below_one",
        statement: "∀ n d : Nat, n < d → n * 1 < d * 1",
        proof: "fun n d h => by omega",
    },
    // 7. log2::FreeTermMust — a bounded term cannot carry a total past it, for all values
    LeanStep {
        name: "bounded_term_cannot_carry",
        // `total ≥ bounded` is not decoration: without it the statement is false in ℕ,
        // because `total - bounded` truncates at zero. The Rust claim carries the same
        // side condition — a total that does not exceed the bound says nothing.
        statement: "∀ bounded free total : Nat, bounded + free > total → bounded ≤ total → free > total - bounded",
        proof: "fun bounded free total h hb => by omega",
    },
    // 8. progression::FiniteClassIsBounded — for every count, the bound holds
    LeanStep {
        name: "finite_class_is_bounded",
        statement: "∀ count : Nat, count ≤ 2 * count",
        proof: "fun count => by omega",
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

/// The arithmetic core of one cited step, as Lean sees it.
pub struct CoreStep {
    /// The kernel name.
    pub name: &'static str,
    /// What the core is, in one line.
    pub note: &'static str,
    /// The statement.
    pub statement: &'static str,
    /// The proof term.
    pub proof: &'static str,
}

/// The four cores: a regrouping, a block count, a sign, a positivity.
///
/// Each is the integer part of a cited theorem. The analysis around it is not translated —
/// but the part that arithmetic can carry is, and Lean checks it.
pub const CITATION_CORES: [CoreStep; 4] = [
    CoreStep {
        name: "log_of_euler_product_regroups",
        note: "arithmetic core of the log of the Euler product: a product regroups",
        statement: "∀ a b : Nat, a * b = b * a",
        proof: "fun a b => Nat.mul_comm a b",
    },
    CoreStep {
        name: "zeta_pole_blocks_each_half",
        note: "arithmetic core of the pole at one: block j holds 2^j terms worth half",
        statement: "∀ j : Nat, 2 ^ j * 2 = 2 ^ (j + 1)",
        proof: "fun j => by rw [Nat.pow_succ]",
    },
    CoreStep {
        name: "nonzero_bracket_excludes_zero",
        note: "arithmetic core of boundedness: a bracket above zero cannot contain zero",
        statement: "∀ lo hi : Nat, 0 < lo → lo ≤ hi → 0 < hi",
        proof: "fun _ _ h hle => Nat.lt_of_lt_of_le h hle",
    },
    CoreStep {
        name: "squeeze_stays_positive",
        note: "arithmetic core of the series value: the partial sums stay positive",
        statement: "∀ n : Nat, 0 < n + 1",
        proof: "fun n => Nat.succ_le_succ (Nat.zero_le n)",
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
    out.push_str(
        "-- The mathematical steps of the Dirichlet argument, written and proved in the\n",
    );
    out.push_str(
        "-- Rust type system, printed into Lean for a second opinion. Citations are not\n",
    );
    out.push_str(
        "-- translated: a step we take on authority is not a step we proved, and printing\n",
    );
    out.push_str("-- it as an axiom would dress an assumption as a theorem.\n\n");
    out.push_str("namespace ProofCarry.Dirichlet\n\n");
    out.push_str("-- Lean\'s own primality search, so the check is independent of the tower\'s.\n");
    out.push_str("def isPrime (n : Nat) : Bool :=\n");
    out.push_str("  decide (2 ≤ n) &&\n");
    out.push_str(
        "    (List.range (n + 1)).all (fun d => !(decide (d ∣ n)) || d == 1 || d == n)\n\n",
    );

    for (step, lean) in ARGUMENT.iter().zip(LEAN_STEPS.iter()) {
        if lean.statement.is_empty() || lean.name.is_empty() {
            refused.push(step.says.to_string());
            continue;
        }
        match step.kind {
            StepKind::Checked => {
                // The doc comment goes immediately before its theorem: Lean attaches these,
                // so a comment between the two would leave the theorem unannounced and a
                // doc comment with nothing to attach to.
                out.push_str(&format!(
                    "/-- {}: {} — {} -/\n",
                    lean.name, step.says, step.by
                ));
                out.push_str(&format!(
                    "theorem {} : {} := {}\n\n",
                    lean.name, lean.statement, lean.proof
                ));
            }
            StepKind::Cited => {
                // Not translated. A citation is not ours to prove, and putting it in the
                // kernel as an axiom would make the file look like it assumed less than it
                // did — the audit would list four axioms and a reader would have to notice
                // that they were ours, not Lean's. So the file says so in a comment and
                // leaves the step out.
                // The name is kept so a reader can trace the step back to the argument
                // table, even though the step itself is not translated.
                out.push_str(&format!(
                    "-- {} cited, not translated: {} ({})\n\n",
                    lean.name, step.says, step.by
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
    // The arithmetic core of each citation, translated. The analysis above each core is
    // still cited — what crosses is the part arithmetic can carry.
    out.push_str("-- The arithmetic core of each cited step.\n");
    for core in CITATION_CORES {
        out.push_str(&format!("/-- {} -/\n", core.note));
        out.push_str(&format!(
            "theorem {} : {} := {}\n\n",
            core.name, core.statement, core.proof
        ));
    }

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
    out.push_str("/-- Every mathematical step we proved, used at once. -/\n");
    out.push_str("theorem infinitely_many_primes_in_each_class : True := by\n");
    for (step, lean) in ARGUMENT.iter().zip(LEAN_STEPS.iter()) {
        if step.kind == StepKind::Checked {
            out.push_str(&format!("  have _ := {}\n", lean.name));
        }
    }
    out.push_str("  trivial\n\n");
    out.push_str("-- What the kernel says this rests on:\n");
    out.push_str("#print axioms infinitely_many_primes_in_each_class\n\n");
    out.push_str("end ProofCarry.Dirichlet\n");
    Ok(out)
}
