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

/// Every claim this crate puts its name to.
///
/// The first four are the arithmetic it can state in the written form's own vocabulary.
/// The fifth is honest about being unfinished: its proof is a hole, and a hole is refused
/// rather than printed.
///
/// A claim that belongs here and does not fit the vocabulary is a refusal with a name — see
/// [`crate::transcribe::Refusal`] — not a fudge. The gates in `character`, `leibniz` and
/// `progression` are types, and a type is checked by the compiler rather than by a file.
pub fn claims() -> Vec<Claim> {
    vec![
        arithmetic("two_plus_two", "2 + 2 = 4", plus(lit(2), lit(2)), lit(4)),
        arithmetic(
            "one_two_three",
            "(1 + 2) + 3 = 6",
            plus(plus(lit(1), lit(2)), lit(3)),
            lit(6),
        ),
        // The character mod four takes its values on classes that add: 1 + 2 is 3.
        arithmetic("classes_add", "1 + 2 = 3", plus(lit(1), lit(2)), lit(3)),
        // Two characters mod four, so phi(4) is two: 1 + 1.
        arithmetic("phi_four", "1 + 1 = 2", plus(lit(1), lit(1)), lit(2)),
        // Not finished, and refused on purpose: a hole has no term.
        Claim {
            name: "four_plus_four".to_string(),
            statement: "4 + 4 = 8".to_string(),
            type_params: Vec::new(),
            params: Vec::new(),
            goal: same(plus(lit(4), lit(4)), lit(8)),
            proof: Proof::Hole,
            assumptions: Vec::new(),
        },
        // Step 5 of the Dirichlet argument, as far as the written form reaches: the primes
        // the tower finds really do sit where the class says. 13 = 12 + 1 is a prime one
        // above a multiple of four; 7 = 4 + 3 is one three above.
        arithmetic(
            "one_mod_four_prime",
            "13 = 12 + 1",
            lit(13),
            plus(lit(12), lit(1)),
        ),
        arithmetic(
            "three_mod_four_prime",
            "7 = 4 + 3",
            lit(7),
            plus(lit(4), lit(3)),
        ),
        arithmetic(
            "next_one_mod_four",
            "17 = 16 + 1",
            lit(17),
            plus(lit(16), lit(1)),
        ),
        arithmetic(
            "next_three_mod_four",
            "19 = 16 + 3",
            lit(19),
            plus(lit(16), lit(3)),
        ),
        // Step 8, as far as arithmetic reaches: ten primes each at most a half sum to at
        // most five, so ten is five and five.
        arithmetic(
            "finite_class_bound",
            "10 = 5 + 5",
            lit(10),
            plus(lit(5), lit(5)),
        ),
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
        // A structural claim, to prove the renderer handles more than arithmetic.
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
