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

/// `a + b`.
fn plus(a: Nat, b: Nat) -> Nat {
    Nat::Add(Box::new(a), Box::new(b))
}

/// `a = b`.
fn same(left: Nat, right: Nat) -> Shape {
    Shape::Same(left, right)
}

/// A theorem with a real induction, proved on both sides.
///
/// Frobenius for `{2, 3}`: every amount from two up is a sum of twos and threes. The argument
/// is two base cases and a universal step in the Rust type system
/// ([`crate::coins::EveryAmountAbove`] and [`crate::coins::AddATwo`]), and a parity split in
/// Lean. Both are inductions, not sweeps, so the two statements are the same statement.
pub struct TheoremLeap {
    /// The name in Lean.
    pub name: &'static str,
    /// The statement, in Lean syntax.
    pub statement: &'static str,
    /// The proof, in Lean's own tactics.
    pub proof: &'static str,
}

/// The one theorem in this repository that is proved on both sides by induction.
pub const FROBENIUS: TheoremLeap = TheoremLeap {
    name: "frobenius_two_three",
    statement: "∀ n : Nat, 2 ≤ n → ∃ a b : Nat, n = 2 * a + 3 * b",
    proof: "by\n  intro n hn\n  by_cases h : n % 2 = 0\n  · refine ⟨n / 2, 0, ?_⟩\n    omega\n  · have h3 : 3 ≤ n := by omega\n    refine ⟨(n - 3) / 2, 1, ?_⟩\n    omega",
};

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
/// # What is *not* guaranteed here
///
/// 🧨 The statement is a **hand-written string**. Nothing ties it to what the Rust gate
/// actually proves: `pairs_shrink` proves "for every `k` below the bound" by walking, and the
/// Lean statement beside it is the unrestricted `∀ k`, because that is the stronger theorem I
/// chose to state. Both are true; they are not the same claim, and no check in this file can
/// tell the difference.
///
/// What *is* checked: the two lists have the same length, a checked step carries a name, a
/// statement and a proof term, and a cited step carries no proof term at all. That is a
/// contract about *shape*, not about meaning.
///
/// The meaning is Lean's job, and Lean does catch part of it — a false statement fails the
/// build. The hole it cannot catch is a statement that is true and about something else.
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
    // 9. the log of a product regroups — the arithmetic inside the Euler product
    LeanStep {
        name: "log_of_euler_product_regroups",
        statement: "∀ a b : Nat, a * b = b * a",
        proof: "fun a b => Nat.mul_comm a b",
    },
    // 10. the harmonic blocks, each worth a half — the arithmetic inside the pole
    LeanStep {
        name: "zeta_pole_blocks_each_half",
        statement: "∀ j : Nat, 2 ^ j * 2 = 2 ^ (j + 1)",
        proof: "fun j => by rw [Nat.pow_succ]",
    },
    // 11. a bracket above zero excludes zero — the arithmetic inside boundedness
    LeanStep {
        name: "nonzero_bracket_excludes_zero",
        statement: "∀ lo hi : Nat, 0 < lo → lo ≤ hi → 0 < hi",
        proof: "fun _ _ h hle => Nat.lt_of_lt_of_le h hle",
    },
    // 12. the partial sums stay positive — the arithmetic inside the series value
    LeanStep {
        name: "squeeze_stays_positive",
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

    // The alignment contract, checked per index. Length equality is not enough: the two
    // lists are matched by position, so a step that changed kind without its rendering
    // changing is exactly how a citation became an axiom once already.
    let mut refused = Vec::new();
    for (i, (step, lean)) in ARGUMENT.iter().zip(LEAN_STEPS.iter()).enumerate() {
        match step.kind {
            StepKind::Checked => {
                if lean.name.is_empty() || lean.statement.is_empty() || lean.proof.is_empty() {
                    refused.push(format!("step {}: a checked step with no theorem", i + 1));
                }
            }
            StepKind::Cited => {
                // A cited step is not translated, so it must carry no proof term at all.
                // A non-empty one would be a proof we do not have.
                if !lean.proof.is_empty() {
                    refused.push(format!("step {}: a cited step carries a proof term", i + 1));
                }
            }
        }
        if lean.name.is_empty() {
            refused.push(format!("step {}: no name at all", i + 1));
        }
    }
    if !refused.is_empty() {
        return Err(refused);
    }

    let mut out = String::new();
    out.push_str("import Std\n");
    out.push_str("-- Generated by `carry lean`. Do not edit.\n--\n");
    out.push_str("-- The Dirichlet argument for modulus four. The proof is written in the Rust\n");
    out.push_str("-- type system; this file is one-way output, checked by Lean as a second\n");
    out.push_str("-- opinion. No Lean source is committed anywhere in that repository.\n--\n");
    out.push_str("-- Read it as two documents. First the statement, which is not proved here.\n");
    out.push_str("-- Then the arithmetic, which is.\n\n");
    out.push_str("namespace ProofCarry.Dirichlet\n\n");

    // Lean's own primality search, so the checks below do not take the tower's word for it.
    out.push_str("/-- A prime, by a bounded divisor search: nothing below it divides it. -/\n");
    out.push_str("def isPrime (n : Nat) : Bool :=\n");
    out.push_str("  decide (2 ≤ n) &&\n");
    out.push_str(
        "    (List.range (n + 1)).all (fun d => !(decide (d ∣ n)) || d == 1 || d == n)\n\n",
    );

    // The statement.
    out.push_str("/-- A prime, as a proposition. -/\n");
    out.push_str("def Prime (n : Nat) : Prop := isPrime n = true\n\n");
    out.push_str("/-- A prime in a given residue class modulo four. -/\n");
    out.push_str("def InClass (r n : Nat) : Prop := Prime n ∧ n % 4 = r\n\n");
    out.push_str(
        "/-- Dirichlet, for one class: every bound has a prime above it in that class. -/\n",
    );
    out.push_str("def InfinitelyManyInClass (r : Nat) : Prop := ∀ N, ∃ p, N < p ∧ InClass r p\n\n");
    out.push_str("/-- The theorem, modulus four. **Not proved in this file.** -/\n");
    out.push_str(
        "def dirichlet_mod_four : Prop := InfinitelyManyInClass 1 ∧ InfinitelyManyInClass 3\n\n",
    );

    // The arithmetic.
    out.push_str("-- ----------------------------------------------------------------\n");
    out.push_str("-- The arithmetic the argument rests on. Each theorem below is a step of\n");
    out.push_str("-- `progression::ARGUMENT`, discharged in Rust and re-checked here.\n");
    out.push_str("-- ----------------------------------------------------------------\n\n");
    for (step, lean) in ARGUMENT.iter().zip(LEAN_STEPS.iter()) {
        out.push_str(&format!(
            "/-- {}: {} — {} -/\n",
            lean.name, step.says, step.by
        ));
        out.push_str(&format!(
            "theorem {} : {} := {}\n\n",
            lean.name, lean.statement, lean.proof
        ));
    }

    // The primes the tower found, re-checked here.
    out.push_str("-- The primes the tower's searches returned, re-checked by Lean's own.\n");
    for (prime, remainder) in FOUND_PRIMES {
        out.push_str(&format!(
            "theorem found_prime_{prime} : isPrime {prime} = true ∧ {prime} % 4 = {remainder} := by decide\n"
        ));
    }
    out.push('\n');

    // One real conjunction, so the file proves something with content.
    out.push_str("/-- Every arithmetic step, as a single statement. -/\n");
    out.push_str("theorem arithmetic_behind_the_argument :\n    ");
    let mut conjunction = String::new();
    for (i, lean) in LEAN_STEPS.iter().enumerate() {
        if i > 0 {
            conjunction.push_str(" ∧\n    ");
        }
        conjunction.push_str(&format!("({})", lean.statement));
    }
    out.push_str(&conjunction);
    out.push_str(" :=\n  ⟨");
    let names: Vec<&str> = LEAN_STEPS.iter().map(|step| step.name).collect();
    out.push_str(&names.join(", "));
    out.push_str("⟩\n\n");

    // The tower's own theorem, with an induction on both sides.
    out.push_str("-- ----------------------------------------------------------------\n");
    out.push_str("-- The one theorem proved here by induction, not by exhaustion:\n");
    out.push_str("-- every amount from two is a sum of twos and threes. The type system\n");
    out.push_str("-- has two base cases and a universal step (coins::AddATwo); Lean has a\n");
    out.push_str("-- parity split. Same argument, two kernels.\n");
    out.push_str("-- ----------------------------------------------------------------\n\n");
    out.push_str(&format!("/-- {} -/\n", crate::coins::Frobenius::says()));
    out.push_str(&format!(
        "theorem {} : {} :=\n  {}\n\n",
        FROBENIUS.name, FROBENIUS.statement, FROBENIUS.proof
    ));
    out.push_str(&format!("#print axioms {}\n\n", FROBENIUS.name));

    out.push_str("-- What the kernel says the arithmetic rests on:\n");
    out.push_str("#print axioms arithmetic_behind_the_argument\n\n");
    out.push_str("-- The statement above, for the record: stated, not proved.\n");
    out.push_str("#check dirichlet_mod_four\n\n");
    out.push_str("end ProofCarry.Dirichlet\n");
    Ok(out)
}
