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

use proofcarry::typed::{ProofView, Tree};

/// The citation this argument stands on.
pub const SOURCE: &str = "Alpoge & Claude (2026)";

/// The blanks still to be filled, top down.
pub const BLANKS: [&str; 2] = [
    "needs the explicit formula and its square-root error",
    "needs the least prime below (log q)^2",
];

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
        note: "needs the least prime below (log q)^2",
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
    fn the_blanks_are_named_in_the_tree() {
        let tree = tree();
        assert_eq!(tree.matches("status = \"blank\"").count(), BLANKS.len());
        for blank in BLANKS {
            assert!(tree.contains(blank), "missing blank: {blank}");
        }
    }
}
