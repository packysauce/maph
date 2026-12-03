//! A starting point for the generalized Riemann hypothesis.
//!
//! **Statement.** Every nontrivial zero of every Dirichlet L-function has real
//! part one half.
//!
//! **Source.** Reported proved by Alpoge and Claude (2026). This crate cites
//! that source and proves nothing itself.
//!
//! The tower reaches arithmetic today, not analysis, so the argument is built
//! from the top down: the root is cited, the immediate consequences are wired,
//! and the deeper steps are named **blanks**. A blank is not a failure; it is a
//! type that says exactly what has to exist next. Fill one, and the compiler
//! tells you what it unlocked.
//!
//! The least-prime blank already carries its bound as a type: log base two is the
//! constructor count, so `(log q)^2` is `Times<BitLength<Q>, BitLength<Q>>`. The
//! existence of the prime is still blank; the arithmetic around it is checked.
//!
//! The claim language is deliberately closed — only the one-sitting core can
//! mint a `Claim` — so an assumption needs its own carrier rather than a new
//! claim type:
//!
//! ```compile_fail
//! use proofcarry::claims::Claim;
//!
//! struct RiemannHypothesis;
//! impl Claim for RiemannHypothesis {}
//! ```

#![forbid(unsafe_code)]

use proofcarry::binary::{AtMost, BitLength, Shape, Times};
use proofcarry::typed::{ProofView, Tree};

/// The citation this argument stands on.
pub const SOURCE: &str = "Alpoge & Claude (2026)";

/// The blanks still to be filled, top down.
pub const BLANKS: [&str; 2] = [
    "needs the explicit formula and its square-root error",
    "needs a prime in the residue class below the squared bit length",
];

/// The square of a number's bit length, as a type.
///
/// This is the `(log q)^2` in the least-prime bound, with log base two measured
/// by the constructor count.
pub trait SquaredBitLength {
    type Output;
}

impl<Q> SquaredBitLength for Q
where
    Q: BitLength,
    <Q as BitLength>::Output: Times<<Q as BitLength>::Output>,
{
    type Output = <<Q as BitLength>::Output as Times<<Q as BitLength>::Output>>::Output;
}

/// The squared bit length, as a number you can print.
pub const fn bound<Q>() -> usize
where
    Q: SquaredBitLength,
    <Q as SquaredBitLength>::Output: Shape,
{
    <<Q as SquaredBitLength>::Output as Shape>::COUNT
}

/// The bound is never larger than the square itself.
///
/// `bits(q) <= q`, so `bits(q)^2 <= q^2`. This is the arithmetic half of the
/// least-prime blank, and it is checked rather than asserted.
pub trait BoundIsBelowSquare {}
impl<Q> BoundIsBelowSquare for Q
where
    Q: Times<Q> + SquaredBitLength,
    <Q as SquaredBitLength>::Output: AtMost<<Q as Times<Q>>::Output>,
{
}

/// A sentence taken on trust, with the source that said it.
#[derive(ProofView)]
pub struct Assumed {
    #[detail]
    pub source: &'static str,
    #[detail]
    pub statement: &'static str,
}

/// The generalized Riemann hypothesis, as the root of this argument.
#[derive(ProofView)]
pub struct RiemannHypothesis {
    #[step]
    pub assumed: Assumed,
}

/// Every nontrivial zero of every Dirichlet L-function lies on the line.
#[derive(ProofView)]
pub struct ZerosOnTheLine {
    #[step]
    pub grh: RiemannHypothesis,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The zero-free region widens to the line.
#[derive(ProofView)]
pub struct WiderZeroFreeRegion {
    #[step]
    pub zeros: ZerosOnTheLine,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The explicit formula gains a square-root error term.
#[derive(ProofView)]
pub struct SquareRootErrorTerm {
    #[step]
    pub region: WiderZeroFreeRegion,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The least prime in an arithmetic progression is small.
#[derive(ProofView)]
pub struct LeastPrimeIsSmall {
    #[step]
    pub error: SquareRootErrorTerm,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The whole argument: one citation, two wired steps, two blanks.
pub const fn proof() -> LeastPrimeIsSmall {
    LeastPrimeIsSmall {
        error: SquareRootErrorTerm {
            region: WiderZeroFreeRegion {
                zeros: ZerosOnTheLine {
                    grh: RiemannHypothesis {
                        assumed: Assumed {
                            source: SOURCE,
                            statement: "every nontrivial zero has real part one half",
                        },
                    },
                    status: "cited",
                    note: "GRH, restated",
                },
                status: "cited",
                note: "a zero-free region up to the line follows",
            },
            status: "blank",
            note: "needs the explicit formula and its square-root error",
        },
        status: "blank",
        note: "needs a prime in the residue class below the squared bit length",
    }
}

/// Draw the argument, blanks and all.
///
/// The value walk carries the notes; the type walk would show only shapes.
pub fn tree() -> String {
    proof().value_view(&mut Tree).tree()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proofcarry::binary::number;

    #[test]
    fn the_tree_names_its_source() {
        let tree = tree();
        assert!(tree.contains(SOURCE), "source missing from the tree");
        assert!(
            tree.contains("real part one half"),
            "statement missing from the tree"
        );
    }

    #[test]
    fn every_step_is_a_node() {
        let tree = tree();
        for step in [
            "RiemannHypothesis",
            "ZerosOnTheLine",
            "WiderZeroFreeRegion",
            "SquareRootErrorTerm",
            "LeastPrimeIsSmall",
        ] {
            assert!(tree.contains(step), "missing {step}");
        }
    }

    #[test]
    fn the_bound_is_the_square_of_the_bit_length() {
        assert_eq!(bound::<number!(0)>(), 0);
        assert_eq!(bound::<number!(1)>(), 1);
        assert_eq!(bound::<number!(2)>(), 4);
        assert_eq!(bound::<number!(127)>(), 49);
        assert_eq!(bound::<number!(255)>(), 64);
        assert_eq!(bound::<number!(256)>(), 81);
        assert_eq!(bound::<number!(65535)>(), 256);
    }

    #[test]
    fn the_bound_is_below_the_square() {
        fn claim<Q: BoundIsBelowSquare>() {}
        claim::<number!(0)>();
        claim::<number!(1)>();
        claim::<number!(8)>();
        claim::<number!(255)>();
        claim::<number!(65535)>();
    }

    #[test]
    fn the_blanks_are_named_in_the_tree() {
        let tree = tree();
        assert_eq!(tree.matches("status = \"blank\"").count(), BLANKS.len());
        for blank in BLANKS {
            assert!(tree.contains(blank), "missing blank: {blank}");
        }
    }
}
