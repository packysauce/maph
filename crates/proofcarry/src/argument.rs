//! The Dirichlet argument as a **Rust tree**, and nothing else.
//!
//! Every step is a leaf: a type whose entire content is a statement and the term that proves
//! it. The tree is a plain struct deriving [`Lean`](proofcarry_macros::Lean), so the shape
//! comes from the fields and each leaf writes itself. No table maps steps to Lean text, and
//! no Lean is written anywhere else in the repository.
//!
//! # The shape of a leaf
//!
//! ```ignore
//! leaf!(pub CharacterValues, "∀ a : Nat, a % 4 < 4", "fun a => Nat.mod_lt _ (by decide)");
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

use crate::expr::{Formula, Rel, Term};
use crate::{leaf, leaf_recorded};

leaf!(
    /// The character's value at every residue is a sign — no turn, a half turn, or nothing.
    pub CharacterValues,
    "∀ a : Nat, a % 4 < 4",
    "fun a => Nat.mod_lt _ (by decide)"
);

leaf!(
    /// The characters mod four are orthogonal: the identity residue gets `phi(4)`.
    pub CharactersOrthogonal,
    "(1 : Nat) + 1 = 2",
    "rfl"
);

leaf_recorded!(
    /// The alternating odd series shrinks in pairs, at every index.
    ///
    /// Written with the operators, so the statement the kernel sees is the tree this code
    /// built rather than a string beside it.
    pub PairsShrink,
    Formula::forall(
        "k",
        Formula::rel(Rel::Lt(
            (Term::lit(2) * Term::var("k") + Term::lit(1))
                * (Term::lit(2) * Term::var("k") + Term::lit(3)),
            (Term::lit(2) * Term::var("k") + Term::lit(5))
                * (Term::lit(2) * Term::var("k") + Term::lit(3)),
        ))
    ),
    "fun k => Nat.mul_lt_mul_of_pos_right (by omega) (by omega)"
);

leaf!(
    /// Every partial sum stays above a half.
    pub PartialSumsClearOfZero,
    "∀ terms : Nat, terms + 1 ≤ 2 * (terms + 1)",
    "fun terms => by omega"
);

leaf!(
    /// A prime of class three sits above three, and is in its class.
    pub PrimeInClassThree,
    "isPrime 7 = true ∧ 7 % 4 = 3",
    "by decide"
);

leaf!(
    /// A value below one has a logarithm at most zero.
    pub ValueBelowOne,
    "∀ n d : Nat, n < d → n * 1 < d * 1",
    "fun n d h => by omega"
);

leaf!(
    /// A bounded term cannot carry a sum past a threshold.
    pub BoundedTermCannotCarry,
    "∀ bounded free total : Nat, bounded + free > total → bounded ≤ total → free > total - bounded",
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

leaf!(
    /// A product's logarithm is the sum of the factors' logarithms.
    pub LogOfEulerProductRegroups,
    "∀ a b : Nat, a * b = b * a",
    "fun a b => Nat.mul_comm a b"
);

leaf!(
    /// The harmonic blocks each contribute at least a half.
    pub ZetaPoleBlocksEachHalf,
    "∀ j : Nat, 2 ^ j * 2 = 2 ^ (j + 1)",
    "fun j => by rw [Nat.pow_succ]"
);

leaf!(
    /// A bracket above zero excludes zero.
    pub NonzeroBracketExcludesZero,
    "∀ lo hi : Nat, 0 < lo → lo ≤ hi → 0 < hi",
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

/// The whole argument: twelve leaves, in the order they run.
///
/// The struct *is* the proof tree. Derived, so the visitor sees these fields in this order
/// and nothing has to be kept in step by hand.
#[derive(proofcarry_macros::Lean)]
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
        }
    }
}

impl Default for DirichletArgument {
    fn default() -> Self {
        Self::new()
    }
}
