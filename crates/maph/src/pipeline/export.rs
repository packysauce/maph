//! The claims, owned by Rust, and the one-way trip to Lean.
//!
//! There is no Lean in this repository. Nothing here reads Lean source, and no Lean
//! declaration is checked in: the direction is one way, `rust -> lean`, and Lean is used for
//! exactly one thing — a second kernel agreeing that what Rust emits is true.
//!
//! # One list per fact
//!
//! The claims live in [`claims`]. The argument lives in [`crate::progression::ARGUMENT`],
//! and each step carries its own kernel statement, so there is no second table to keep in
//! the same order. The primes Lean re-checks are computed from the same search the tower
//! runs — [`FOUND`] is a `const` built by calling it, not a list of numbers typed by hand.
//!
//! That is the rule this file follows and the reason it is short: anything that could be
//! derived is derived, and anything that cannot is checked by Lean being unable to prove it.

use crate::lean::Lean;
use crate::sheet::{Claim, Nat, Param, Proof, Shape, Sheet};

// --- the receipts ---------------------------------------------------------

/// `a + b`.
fn plus(a: Nat, b: Nat) -> Nat {
    Nat::Add(Box::new(a), Box::new(b))
}

/// `a = b`.
const fn same(left: Nat, right: Nat) -> Shape {
    Shape::Same(left, right)
}

/// The twelve discriminants are pairwise distinct — and the list is the crate's own constant, not a copy.
///
/// This is the claim `Proof::Decide` exists for. `kronecker::D_VALUES` is twelve integers and the claim is *about
/// those twelve*, so nothing is approximated by a window: `decide` enumerates the same list the Rust side checks and
/// the kernel verifies the term. The numbers travel as data from the constant through `Shape::Nodup` into the
/// statement, so a discriminant cannot be wrong in Lean and right in Rust.
fn discriminants_are_distinct() -> Claim {
    let values: Vec<i64> = crate::kronecker::D_VALUES.to_vec();
    Claim {
        name: "discriminants_are_distinct".to_string(),
        statement: "the twelve discriminants are pairwise distinct".to_string(),
        type_params: Vec::new(),
        params: Vec::new(),
        goal: Shape::Nodup(values),
        proof: Proof::Decide,
        assumptions: Vec::new(),
    }
}

/// Every fundamental discriminant is `0` or `1 mod 4` — checked over the crate's twelve, and about them.
///
/// A second shape for a second property, which is the point: `#[derive]`ing new mathematics into Lean is a *shape*
/// per kind of finite claim, not a tactic per claim. The modulus and the allowed residues travel as data too, so the
/// statement cannot say something the Rust side is not checking.
fn discriminants_are_fundamental_residues() -> Claim {
    Claim {
        name: "discriminants_are_fundamental_residues".to_string(),
        statement: "every discriminant is 0 or 1 mod 4".to_string(),
        type_params: Vec::new(),
        params: Vec::new(),
        goal: Shape::Residues {
            values: crate::kronecker::D_VALUES.to_vec(),
            modulus: 4,
            allowed: vec![0, 1],
        },
        proof: Proof::Decide,
        assumptions: Vec::new(),
    }
}

/// Every claim this crate puts its name to as a *receipt* — one generated crate each.
///
/// Two, because two is what survives the harness. Everything else tried here was decoration:
/// a bare equality between two literal sums has no step to forget, so no mutation could fail
/// it, and `maph all` reported it toothless.
pub fn claims() -> Vec<Claim> {
    let all = vec![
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
        discriminants_are_distinct(),
        discriminants_are_fundamental_residues(),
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
    ];
    all
}

/// The claims as one sheet, for the transcriber and the renderer.
pub fn sheet() -> Sheet {
    Sheet {
        source: "crates/maph/src/pipeline/export.rs".to_string(),
        format: crate::sheet::FORMAT,
        claims: claims(),
    }
}

// --- the theorem with an induction on both sides --------------------------

/// A theorem proved by induction in both kernels.
///
/// # This is the weakest kind of leaf, and it says so
///
/// Both halves are **string literals**: the statement is Lean syntax typed here, and the proof is Lean tactics typed
/// here. So the kernel checks the proof against the statement, and nothing checks that the statement is the theorem
/// the Rust side proves. That gap is the whole reason [`leaf_recorded!`](crate::lean) exists — a recorded leaf builds
/// its statement from a [`crate::expr::Formula`] tree, so the statement is generated rather than retyped and can only
/// be wrong if the tree is.
///
/// A leap is justified only where no tree can express the statement yet — an induction over a parity split, which is
/// not a finite check and so has no `decide` — and it should shrink as `Shape` learns to say more. The honest count
/// of them is a number worth keeping low.
pub struct TheoremLeap {
    /// The name Lean knows it by.
    pub name: &'static str,
    /// The statement, in Lean syntax. **Typed, not derived** — see the note above.
    pub statement: &'static str,
    /// The proof, in Lean's own tactics. **Typed, not derived.**
    pub proof: &'static str,
}

/// Frobenius for `{2, 3}`: every amount from two up is a sum of twos and threes.
///
/// The argument is two base cases and a universal step in the Rust type system
/// ([`crate::coins::EveryAmountAbove`], [`crate::coins::AddATwo`]), and a parity split in
/// Lean. Both are inductions, so the two statements are the same statement.
pub const FROBENIUS: TheoremLeap = TheoremLeap {
    name: "frobenius_two_three",
    statement: "∀ n : Nat, 2 ≤ n → ∃ a b : Nat, n = 2 * a + 3 * b",
    proof: "by\n  intro n hn\n  by_cases h : n % 2 = 0\n  · refine ⟨n / 2, 0, ?_⟩\n    omega\n  · have h3 : 3 ≤ n := by omega\n    refine ⟨(n - 3) / 2, 1, ?_⟩\n    omega",
};

/// The primes the tower's searches return, computed by running them — not typed in.
///
/// Both classes, above two bounds each. The class is `p % 4`, so a typo cannot survive: the
/// number and its class agree because the class is read off the number.
pub const FOUND: [usize; 4] = {
    let raw = [
        crate::progression::next_prime_in_class::<1>(10),
        crate::progression::next_prime_in_class::<1>(100),
        crate::progression::next_prime_in_class::<3>(10),
        crate::progression::next_prime_in_class::<3>(100),
    ];
    // four numbers, sorted so the file reads in order
    let mut out = raw;
    let mut i = 0;
    while i < out.len() {
        let mut j = i + 1;
        while j < out.len() {
            if out[j] < out[i] {
                out.swap(i, j);
            }
            j += 1;
        }
        i += 1;
    }
    out
};

// --- the module -----------------------------------------------------------

/// The argument as one Lean module, or the names of the steps that could not be written.
///
/// Refuses a tree whose leaf count does not match the argument's rows: one leaf per row, and
/// a row per leaf. Whether a leaf is a theorem or an axiom comes from its own type —
/// [`crate::leaf_recorded!`] writes a theorem and [`crate::axiom_recorded!`] writes an axiom —
/// so the count is the only wiring that could drift.
pub fn lean_module() -> Result<String, Vec<String>> {
    use crate::progression::ARGUMENT;

    // One leaf per row, cited rows included: the cited leaf is an axiom, not a filter.
    let mut counter = crate::lean::LeafCount::default();
    crate::argument::DirichletArgument::new()
        .walk(&mut counter)
        .expect("counting a tree cannot fail");
    let leaves = counter.count;
    let mut refused = Vec::new();
    if leaves != ARGUMENT.len() {
        refused.push(format!(
            "the tree has {leaves} leaves and the argument has {} steps",
            ARGUMENT.len()
        ));
    }
    if !refused.is_empty() {
        return Err(refused);
    }

    // The caller writes the import: Lean wants them at the top of the file, and this
    // module is one section of it.
    let mut out = String::new();
    out.push_str("-- Generated by `maph lean`. Do not edit.\n--\n");
    out.push_str("-- The Dirichlet argument for modulus four. The proof is written in the Rust\n");
    out.push_str("-- type system; this file is one-way output, checked by Lean as a second\n");
    out.push_str("-- opinion. No Lean source is committed anywhere in that repository.\n--\n");
    out.push_str("-- Read it as two documents. First the statement, which is not proved here.\n");
    out.push_str("-- Then the arithmetic, which is — twelve theorems. The one citation is an\n");
    out.push_str(
        "-- `axiom`, and `#print axioms` names it rather than hiding it among the proofs.\n\n",
    );
    // The character tables come first: the argument's opening step is a statement *about* one of them, and a
    // definition has to exist before nothing but Lean's own order will let it be used.
    out.push_str(&gauss_lean());

    out.push_str("namespace ProofCarry.Dirichlet\n\n");
    out.push_str("-- the character tables the argument's first step is about\n");
    out.push_str("open ProofCarry.Gauss\n\n");

    // Lean's own primality search, so nothing below takes the tower's word for it.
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
    out.push_str("/-- The reciprocal sum over the primes of a class, at a finite bound. -/\n");
    out.push_str("def reciprocalSumInClass (r N : Nat) : Rat :=\n");
    out.push_str("  ((List.range (N + 1)).filter (fun p => isPrime p && p % 4 == r)).foldl\n");
    out.push_str("    (fun (acc : Rat) (p : Nat) => acc + (1 : Rat) / (p : Rat)) 0\n\n");
    out.push_str("/-- A class's reciprocal sum diverges: it passes every rational bound. -/\n");
    out.push_str("def ReciprocalSumDiverges (r : Nat) : Prop :=\n");
    out.push_str("  ∀ b : Rat, ∃ N : Nat, b < reciprocalSumInClass r N\n\n");
    out.push_str("/-- The theorem, modulus four. **Not proved in this file.** -/\n");
    out.push_str(
        "def dirichlet_mod_four : Prop := InfinitelyManyInClass 1 ∧ InfinitelyManyInClass 3\n\n",
    );

    // The arithmetic: a walk over the derived tree. Each leaf writes itself; nothing here
    // knows what any of the statements say.
    out.push_str("-- ----------------------------------------------------------------\n");
    out.push_str("-- The arithmetic the argument rests on. Each theorem is a leaf of\n");
    out.push_str("-- `argument::DirichletArgument`, which derives Lean and renders itself.\n");
    out.push_str("-- ----------------------------------------------------------------\n\n");
    // The visitor accumulates the text; the tree only knows how to walk itself.
    let mut emitter = crate::lean::Emitter::default();
    crate::argument::DirichletArgument::new()
        .walk(&mut emitter)
        .expect("emitting a tree cannot fail");
    out.push_str(&emitter.text);

    // The primes the tower found, re-checked here.
    out.push_str("-- The primes the tower's searches returned, re-checked by Lean's own.\n");
    for prime in FOUND {
        out.push_str(&format!(
            "theorem found_prime_{prime} : isPrime {prime} = true ∧ {prime} % 4 = {} := by decide\n",
            prime % 4
        ));
    }
    out.push('\n');

    // The conjunction of the steps is no longer built here: `DirichletArgument` is the tree, and the
    // emitter writes a node as its conjunction. Eighteen lines of string assembly became the tree
    // stating itself, so the theorem's shape and the struct's shape cannot disagree.

    // What we actually prove about Dirichlet, stated as the restriction it is.
    out.push_str(
        "-- The finite restriction: every bound below the last prime found has its prime\n",
    );
    out.push_str(
        "-- in the class. This is the fragment of the theorem that is proved, and it is\n",
    );
    out.push_str("-- separate from the statement above on purpose.\n");
    for (remainder, label) in [(1usize, "one"), (3usize, "three")] {
        // The option goes first: a doc comment has to sit directly above the declaration it
        // documents, and `set_option ... in` is not one.
        out.push_str("set_option maxRecDepth 2000000 in\n");
        out.push_str(&format!(
            "/-- Every bound below 103 has a prime `= {remainder} mod 4` above it, and the\nsearch below 200 finds one. -/\n"
        ));
        out.push_str(&format!(
            "theorem restriction_class_{label} :\n    (List.range 103).all (fun N =>\n      (List.range 200).any (fun p => decide (N < p ∧ isPrime p ∧ p % 4 = {remainder}))) = true := by\n  decide\n\n"
        ));
    }

    out.push_str("-- What the kernel says the arithmetic rests on:\n");
    out.push_str("#print axioms DirichletArgument\n\n");
    out.push_str("-- The statement above, for the record: stated, not proved.\n");
    out.push_str("#check dirichlet_mod_four\n\n");
    out.push_str("end ProofCarry.Dirichlet\n\n");

    // The coins theorem, in its own namespace: it is not part of the argument above.
    out.push_str("namespace ProofCarry.Coins\n\n");
    out.push_str("-- ----------------------------------------------------------------\n");
    out.push_str("-- The theorem with an induction on both sides.\n");
    out.push_str("-- The one theorem proved here by induction, not by exhaustion:\n");
    out.push_str("-- every amount from two is a sum of twos and threes. The type system\n");
    out.push_str("-- has two base cases and a universal step (coins::AddATwo); Lean has a\n");
    out.push_str("-- parity split. Same argument, two kernels.\n");
    out.push_str("-- ----------------------------------------------------------------\n\n");
    out.push_str("-- the sentence the claim carries, lifted from its own doc comment\n");
    out.push_str("/-- every amount from two up is a sum of twos and threes -/\n");
    out.push_str(&format!(
        "theorem {} : {} :=\n  {}\n\n",
        FROBENIUS.name, FROBENIUS.statement, FROBENIUS.proof
    ));

    out.push_str("-- What the kernel says this rests on:\n");
    out.push_str(&format!("#print axioms {}\n\n", FROBENIUS.name));
    out.push_str("end ProofCarry.Coins\n\n");
    Ok(out)
}

/// The quadratic characters in Lean, generated from the tables the Rust side computed.
///
/// Nothing below is typed by hand: each table is written out from
/// [`crate::quadratic::QuadraticCharacter::VALUES`], and each theorem walks two periods of it, so
/// Lean re-checks multiplicativity and the coprimality law against the same data the Rust witness
/// checked.
///
/// The Gauss sum itself is **not** here, and the comment says why rather than pretending: the
/// identity `tau * conj(tau) = q` lives in `Z[zeta_q]`, and Lean core has no cyclotomic integers.
/// That one is checked on the Rust side, in exact integer arithmetic, and this file points at it.
pub fn gauss_lean() -> String {
    use crate::quadratic::{Character, Chi, Quadratic};

    let mut out = String::new();
    out.push_str("namespace ProofCarry.Gauss\n\n");
    out.push_str("-- ----------------------------------------------------------------\n");
    out.push_str("-- The quadratic characters, and the laws the family states once.\n");
    out.push_str("-- The tables are the Rust side's own: written out from\n");
    out.push_str("-- `quadratic::QuadraticCharacter::VALUES`, never typed here.\n");
    out.push_str("-- ----------------------------------------------------------------\n\n");

    // (name, period, table) for the four members of the family.
    let members: [(&str, usize, [i8; 8]); 4] = [
        ("chi3", 3, <Chi<3> as Character<Quadratic>>::VALUES),
        ("chi4", 4, <Chi<4> as Character<Quadratic>>::VALUES),
        ("chi5", 5, <Chi<5> as Character<Quadratic>>::VALUES),
        ("chi8", 8, <Chi<8> as Character<Quadratic>>::VALUES),
    ];

    for (name, period, table) in members {
        let values: Vec<String> = table[..period]
            .iter()
            .map(|value| format!("{value}"))
            .collect();
        out.push_str(&format!(
            "/-- The values of the character modulo {period} over one period. -/\n"
        ));
        out.push_str(&format!(
            "def {}Table : List Int := [{}]\n\n",
            name,
            values.join(", ")
        ));
        out.push_str(&format!(
            "def {name} (n : Nat) : Int := ({}Table.getD (n % {period}) 0)\n\n",
            name
        ));
        // multiplicativity, over two periods in each argument
        let span = 2 * period;
        out.push_str("/-- Multiplicative, checked over two periods in each argument. -/\n");
        out.push_str(&format!("theorem {name}_multiplicative :\n"));
        out.push_str(&format!("    (List.range {span}).all (fun a =>\n"));
        out.push_str(&format!(
            "      (List.range {span}).all (fun b => {name} (a * b) == {name} a * {name} b)) = true := by\n"
        ));
        out.push_str("  decide\n\n");
        // zero exactly on the residues sharing a factor
        out.push_str("/-- Zero exactly on the residues that share a factor with the modulus. -/\n");
        out.push_str(&format!("theorem {name}_zero_iff_shared :\n"));
        out.push_str(&format!(
            "    (List.range {span}).all (fun a => ({name} a == 0) == (Nat.gcd a {period} != 1)) = true := by\n"
        ));
        out.push_str("  decide\n\n");
    }

    out.push_str("-- The Gauss sum's squared modulus is the modulus. **Not proved in this\n");
    out.push_str(
        "-- file**, and not statable in it: the sum lives in `Z[zeta_q]`, and Lean core\n",
    );
    out.push_str("-- has no cyclotomic integers. It is proved on the Rust side, exactly, in\n");
    out.push_str("-- `gauss::SquaredModulusIsTheModulus` -- for all four characters.\n\n");
    out.push_str("-- The characters above are the input to that sum, and they are checked here.\n");
    out.push_str("end ProofCarry.Gauss\n");
    out.push_str(&split_lean());
    out
}

/// The N ≡ 1 (mod 8) total-split receipt for `Phi_8 = x^4 + 1`:
/// `Z[zeta_8]/(N) = F_N^4` iff `x^4 + 1` has four roots mod `N` (for prime `N` this is `N ≡ 1 mod 8`).
/// Lean re-checks the root lists at the two pinned total-split moduli, 17 and 137.
pub fn split_lean() -> String {
    let mut out = String::new();
    out.push_str("namespace ProofCarry.Split\n\n");
    out.push_str(
        "-- The N mod 8 fork of Phi_8 = x^4 + 1: one machine for N == 2 (ramified), two for\n",
    );
    out.push_str(
        "-- N == 3, 5, 7, and four for N == 1 (mod 8). The roots at the two pinned moduli are\n",
    );
    out.push_str("-- checked here by Lean's own kernel.\n\n");
    out.push_str("def splitRoots (p : Nat) : List Nat :=\n");
    out.push_str("  (List.range p).filter (fun r => (r ^ 4 + 1) % p == 0)\n\n");
    out.push_str("theorem split_roots_17 : splitRoots 17 = [2, 8, 9, 15] := by decide\n\n");
    out.push_str("theorem split_roots_137 : splitRoots 137 = [10, 41, 96, 127] := by decide\n\n");
    out.push_str("end ProofCarry.Split\n");
    out
}
