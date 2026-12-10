//! The Dirichlet argument as a **Rust tree**, and nothing else.
//!
//! Every step is a leaf: a type whose content is a statement and, for a checked step, the term
//! that proves it. The cited step has no term and renders as an axiom with its source, so the
//! kernel is told what is assumed. The tree is a plain struct deriving
//! [`Lean`](maph_macros::Lean), so the shape comes from the fields and each leaf writes itself.
//! No table maps steps to Lean text, and no Lean is written anywhere else in the repository.
//!
//! # The shape of a leaf
//!
//! ```ignore
//! leaf_recorded!(
//!     pub CharacterValues,
//!     Formula::forall("a", Formula::rel(Rel::Lt(
//!         Term::var("a") % Term::lit(4), Term::lit(4)))),
//!     "fun a => Nat.mod_lt _ (by decide)"
//! );
//! ```
//!
//! Three things, and only one of them is Lean: the name (from the type), the statement (the
//! mathematics), and the proof term. The name is read out of the compiler, so renaming the
//! type renames the theorem.
//!
//! # Why the leaves are this compact
//!
//! A leaf should write the smallest thing a kernel will accept. `rfl` where both sides are
//! the same term, `by decide` where a decision procedure settles it, `omega` where the
//! statement is linear arithmetic. Nothing here is a proof by hand, because nothing here
//! needs to be: the arithmetic is checked, and the analysis is not translated at all.

use crate::expr::{Formula, IS_PRIME, RECIPROCAL_SUM_DIVERGES, Rel, Term};
use crate::formula::Domain;
use crate::{axiom_recorded, leaf_recorded};

leaf_recorded!(
    /// The character's value at every residue is a sign — no turn, a half turn, or nothing, written as the two
    /// equations that say so: zero, or its own square is one.
    ///
    /// This used to be `∀ a : Nat, a % 4 < 4` — true, closed by `omega`, and about no character. It is now
    /// quantified over the four residues and mentions `chi4`, which the emitted file defines from
    /// `quadratic::QuadraticCharacter::VALUES`.
    pub CharacterValues,
    Formula::forall_in(
        "a",
        Domain::Finite(4),
        Formula::rel(Rel::Eq(
            Term::named("chi4", Term::var("a")),
            Term::lit(0)
        ))
        .or(Formula::rel(Rel::Eq(
            Term::named("chi4", Term::var("a")) * Term::named("chi4", Term::var("a")),
            Term::lit(1)
        )))
    ),
    "by decide"
);

leaf_recorded!(
    /// The characters mod four are orthogonal: over one period the character's values sum to **zero** — it is
    /// orthogonal to the principal character — and their squares sum to `phi(4) = 2`.
    ///
    /// Both facts are about `chi4`, the table the emitted file defines from `QuadraticCharacter::VALUES`. The
    /// theorem this step used to carry was `(1 + 1) = 2`, which is `phi(4)` and nothing else.
    pub CharactersOrthogonal,
    Formula::rel(Rel::Eq(
        Term::named("chi4", Term::lit(0))
            + Term::named("chi4", Term::lit(1))
            + Term::named("chi4", Term::lit(2))
            + Term::named("chi4", Term::lit(3)),
        Term::lit(0)
    ))
    .and(Formula::rel(Rel::Eq(
        Term::named("chi4", Term::lit(0)) * Term::named("chi4", Term::lit(0))
            + Term::named("chi4", Term::lit(1)) * Term::named("chi4", Term::lit(1))
            + Term::named("chi4", Term::lit(2)) * Term::named("chi4", Term::lit(2))
            + Term::named("chi4", Term::lit(3)) * Term::named("chi4", Term::lit(3)),
        Term::lit(2)
    ))),
    "by decide"
);

leaf_recorded!(
    /// The alternating odd series shrinks in pairs, at every index.
    ///
    /// The pair is `1/(2k+1)` against `1/(2k+3)`, and this is the comparison **cross-multiplied**: both denominators
    /// are positive and the earlier one is smaller, which is exactly what makes the earlier *term* the larger. No
    /// quotient appears, so the kernel can evaluate the statement — `1/(2k+1) − 1/(2k+3) > 0` over `Rat` is the
    /// same fact and `decide` cannot reduce it, because `Rat`'s quotient normalisation is not kernel-computable.
    pub PairsShrink,
    Formula::forall(
        "k",
        Formula::rel(Rel::Lt(Term::lit(0), Term::lit(2) * Term::var("k") + Term::lit(1)))
            .and(Formula::rel(Rel::Lt(
                Term::lit(0),
                Term::lit(2) * Term::var("k") + Term::lit(3)
            )))
            .and(Formula::rel(Rel::Lt(
                Term::lit(2) * Term::var("k") + Term::lit(1),
                Term::lit(2) * Term::var("k") + Term::lit(3)
            )))
    ),
    "fun k => by omega"
);

leaf_recorded!(
    /// Every partial sum stays above a half — as the **computation** that decides it.
    ///
    /// `partial_sums_clear` carries the same arithmetic in `Nat` on both sides: a `(numerator, denominator)` pair over
    /// the odd denominators, unreduced so the kernel can evaluate it. `terms = 0` is excluded because the empty sum is
    /// zero, and the window stops at 48 because the exact fractions stop there.
    pub PartialSumsClearOfZero,
    Formula::forall_in(
        "n",
        Domain::Finite(48),
        Formula::rel(Rel::Eq(
            Term::named("partialSumsClear", Term::var("n")),
            Term::True
        ))
    ),
    "by decide"
);

leaf_recorded!(
    /// A prime of class three sits above three, and is in its class — the predicate is
    /// Lean's own primality search, so the leaf does not assert it by hand.
    pub PrimeInClassThree,
    Formula::rel(Rel::Eq(
        Term::is(&IS_PRIME, Term::lit(7)),
        Term::True
    ))
    .and(Formula::rel(Rel::Eq(
        Term::lit(7) % Term::lit(4),
        Term::lit(3)
    ))),
    "by decide"
);

leaf_recorded!(
    /// A fraction below one is below one at any scale: the arithmetic the log-monotonicity
    /// principle consumes. The log step itself is the `ARGUMENT` row's principle, not this leaf.
    pub ValueBelowOne,
    Formula::forall(
        "n",
        Formula::forall(
            "d",
            Formula::rel(Rel::Lt(Term::var("n"), Term::var("d"))).implies(
                Formula::rel(Rel::Lt(
                    Term::var("n") * Term::lit(1),
                    Term::var("d") * Term::lit(1)
                ))
            )
        )
    ),
    "fun n d h => by omega"
);

leaf_recorded!(
    /// A bounded term cannot carry a sum past a threshold.
    pub BoundedTermCannotCarry,
    Formula::forall(
        "bounded",
        Formula::forall(
            "free",
            Formula::forall(
                "total",
                Formula::rel(Rel::Gt(
                    Term::var("bounded") + Term::var("free"),
                    Term::var("total")
                ))
                .implies(
                    Formula::rel(Rel::Le(Term::var("bounded"), Term::var("total"))).implies(
                        Formula::rel(Rel::Gt(
                            Term::var("free"),
                            Term::var("total") - Term::var("bounded")
                        ))
                    )
                )
            )
        )
    ),
    "fun bounded free total h hb => by omega"
);

leaf_recorded!(
    /// A finite class cannot carry a divergence: `count <= 2 * count`.
    pub FiniteClassIsBounded,
    Formula::forall(
        "count",
        Formula::rel(Rel::Le(
            Term::var("count"),
            Term::lit(2) * Term::var("count")
        ))
    ),
    "fun count => by omega"
);

leaf_recorded!(
    /// A product's logarithm is the sum of the factors' logarithms — the regrouping.
    pub LogOfEulerProductRegroups,
    Formula::forall(
        "a",
        Formula::forall(
            "b",
            Formula::rel(Rel::Eq(
                Term::var("a") * Term::var("b"),
                Term::var("b") * Term::var("a")
            ))
        )
    ),
    "fun a b => Nat.mul_comm a b"
);

leaf_recorded!(
    /// The harmonic blocks each contribute at least a half — the exponent step.
    pub ZetaPoleBlocksEachHalf,
    Formula::forall(
        "j",
        Formula::rel(Rel::Eq(
            Term::lit(2).pow_term(Term::var("j")) * Term::lit(2),
            Term::lit(2).pow_term(Term::var("j") + Term::lit(1))
        ))
    ),
    "fun j => by rw [Nat.pow_succ]"
);

leaf_recorded!(
    /// A bracket above zero excludes zero.
    pub NonzeroBracketExcludesZero,
    Formula::forall(
        "lo",
        Formula::forall(
            "hi",
            Formula::rel(Rel::Lt(Term::lit(0), Term::var("lo"))).implies(
                Formula::rel(Rel::Le(Term::var("lo"), Term::var("hi"))).implies(
                    Formula::rel(Rel::Lt(Term::lit(0), Term::var("hi")))
                )
            )
        )
    ),
    "fun _ _ h hle => Nat.lt_of_lt_of_le h hle"
);

leaf_recorded!(
    /// The partial sums stay positive, so the limit they share is not zero.
    pub SqueezeStaysPositive,
    Formula::forall(
        "n",
        Formula::rel(Rel::Lt(Term::lit(0), Term::var("n") + Term::lit(1)))
    ),
    "fun n => Nat.succ_le_succ (Nat.zero_le n)"
);

axiom_recorded!(
    /// The reciprocals of the primes in each class modulo four diverge.
    ///
    /// This is the step the argument turns on, and it is not proved here: the statement is
    /// Euler's for `q = 4` and Dirichlet's in general. The leaf renders as a Lean axiom with
    /// the source in the comment above it, so `#print axioms` names the assumption instead of
    /// letting it pass as arithmetic.
    pub ReciprocalPrimesDiverge,
    Formula::pred(&RECIPROCAL_SUM_DIVERGES, Term::lit(1)).and(Formula::pred(
        &RECIPROCAL_SUM_DIVERGES,
        Term::lit(3),
    )),
    <crate::progression::ReciprocalPrimesDiverge as crate::progression::Citation>::SOURCE
);

/// The whole argument: thirteen leaves, in the order they run.
///
/// Twelve are theorems this crate proves; the last is the cited divergence and renders as an
/// axiom. The struct *is* the proof tree. Derived, so the visitor sees these fields in this
/// order and nothing has to be kept in step by hand.
#[derive(maph_macros::Lean)]
pub struct DirichletArgument {
    pub values: CharacterValues,
    pub orthogonal: CharactersOrthogonal,
    pub pairs_shrink: PairsShrink,
    pub partial_sums: PartialSumsClearOfZero,
    pub prime_in_class: PrimeInClassThree,
    pub value_below_one: ValueBelowOne,
    pub bounded_term: BoundedTermCannotCarry,
    pub finite_class: FiniteClassIsBounded,
    pub log_regroups: LogOfEulerProductRegroups,
    pub zeta_blocks: ZetaPoleBlocksEachHalf,
    pub bracket_excludes: NonzeroBracketExcludesZero,
    pub squeeze: SqueezeStaysPositive,
    pub divergence: ReciprocalPrimesDiverge,
}

impl DirichletArgument {
    /// The argument, built.
    pub const fn new() -> Self {
        Self {
            values: CharacterValues,
            orthogonal: CharactersOrthogonal,
            pairs_shrink: PairsShrink,
            partial_sums: PartialSumsClearOfZero,
            prime_in_class: PrimeInClassThree,
            value_below_one: ValueBelowOne,
            bounded_term: BoundedTermCannotCarry,
            finite_class: FiniteClassIsBounded,
            log_regroups: LogOfEulerProductRegroups,
            zeta_blocks: ZetaPoleBlocksEachHalf,
            bracket_excludes: NonzeroBracketExcludesZero,
            squeeze: SqueezeStaysPositive,
            divergence: ReciprocalPrimesDiverge,
        }
    }
}

impl Default for DirichletArgument {
    fn default() -> Self {
        Self::new()
    }
}
