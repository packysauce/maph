//! A proof of `P ∧ (Q ∨ R) → (P ∧ Q) ∨ (P ∧ R)`.
//!
//! The proof is one Rust value whose nested types describe the proof. Rust
//! checks the connections between the steps through `Evaluate`.

use std::marker::PhantomData;

use proofcarry::claims::{And, Claim, Or};
use proofcarry::typed::{
    Cases, ChooseLeft, ChooseRight, Evaluate, Given, Lean, Local, Outer, Pair, ProofView,
    TakeFirst, TakeSecond, Tree,
};

type GivenP = TakeFirst<Outer<Given>>;
type PairCase = Pair<GivenP, Local>;
/// The proof's type chain, including both branches.
pub type Proof<P, Q, R> =
    Cases<TakeSecond<Given>, ChooseLeft<PairCase, And<P, R>>, ChooseRight<PairCase, And<P, Q>>>;

/// One value of the proof type. The names are for display and Lean output.
pub const fn proof<P, Q, R>() -> Proof<P, Q, R> {
    Cases {
        choice: TakeSecond {
            step: Given { name: "h" },
        },
        left_name: "hq",
        left: ChooseLeft {
            step: Pair {
                left: TakeFirst {
                    step: Outer {
                        step: Given { name: "h" },
                    },
                },
                right: Local { name: "hq" },
            },
            other: PhantomData,
        },
        right_name: "hr",
        right: ChooseRight {
            step: Pair {
                left: TakeFirst {
                    step: Outer {
                        step: Given { name: "h" },
                    },
                },
                right: Local { name: "hr" },
            },
            other: PhantomData,
        },
    }
}

/// Rust checks that this proof works for every set of claims.
pub fn and_or_distrib<P: Claim, Q: Claim, R: Claim>(
    given: And<P, Or<Q, R>>,
) -> Or<And<P, Q>, And<P, R>> {
    proof::<P, Q, R>().evaluate(given)
}

/// Render the structure of the type without constructing the proof.
pub fn type_tree<P, Q, R>() -> String {
    <Proof<P, Q, R> as ProofView>::type_view(&mut Tree).tree()
}

/// Render the actual proof value, including its names.
pub fn value_tree<P, Q, R>(proof: &Proof<P, Q, R>) -> String {
    proof.value_view(&mut Tree).tree()
}

/// A Lean term from the same proof value, independently checked in tests.
pub fn lean() -> String {
    let term =
        proof::<proofcarry::claims::True, proofcarry::claims::True, proofcarry::claims::True>()
            .lean();
    format!(
        "theorem and_or_distrib {{P Q R : Prop}} (h : P ∧ (Q ∨ R)) : (P ∧ Q) ∨ (P ∧ R) :=\n  {term}\n"
    )
}
