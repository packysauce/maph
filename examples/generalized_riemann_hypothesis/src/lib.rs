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
//! Two pieces of arithmetic around the blanks are already typed:
//!
//! - `(log q)^2` for the least-prime bound, via [`BitLength`] and `Times`.
//! - `x · (log x)^4` for the explicit formula's error term, which is the
//!   square-root inequality with both sides squared, so no square root appears.
//!
//! The logarithms are bit lengths, which is log base two. The base change is a
//! constant factor, and that constant belongs to the blank, not to this
//! arithmetic.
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
    "needs psi(x), the sum over primes, and the sum over zeros",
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

/// `(log x)^4`, as a type: the log factor in the explicit formula's error term.
pub trait FourthBitLength {
    type Output;
}

impl<Q> FourthBitLength for Q
where
    Q: SquaredBitLength,
    <Q as SquaredBitLength>::Output: Times<<Q as SquaredBitLength>::Output>,
{
    type Output =
        <<Q as SquaredBitLength>::Output as Times<<Q as SquaredBitLength>::Output>>::Output;
}

/// `x · (log x)^4`, as a type.
///
/// The explicit formula's error under GRH is `sqrt(x) · (log x)^2`. Squaring
/// both sides removes the square root and leaves only multiplication:
/// `(psi(x) - x)^2 <= x · (log x)^4`.
pub trait ExplicitErrorTerm {
    type Output;
}

impl<Q> ExplicitErrorTerm for Q
where
    Q: FourthBitLength,
    Q: Times<<Q as FourthBitLength>::Output>,
{
    type Output = <Q as Times<<Q as FourthBitLength>::Output>>::Output;
}

/// The explicit error term, as a number you can print.
pub const fn explicit_error<Q>() -> usize
where
    Q: ExplicitErrorTerm,
    <Q as ExplicitErrorTerm>::Output: Shape,
{
    <<Q as ExplicitErrorTerm>::Output as Shape>::COUNT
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

/// The error term is at least the main term.
///
/// `x · (log x)^4 >= x` because the log factor is at least one for every
/// representable `x`. A degenerate error term would make the blank meaningless.
pub trait ErrorAtLeastMain {}
impl<Q> ErrorAtLeastMain for Q
where
    Q: ExplicitErrorTerm,
    Q: AtMost<<Q as ExplicitErrorTerm>::Output>,
{
}

/// What proving GRH would have to start from.
#[derive(ProofView)]
pub struct Statement {
    #[detail]
    pub text: &'static str,
}

/// Classical: L-functions continue and satisfy a functional equation.
#[derive(ProofView)]
pub struct FunctionalEquation {
    #[step]
    pub statement: Statement,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// Classical: a zero-free region that reaches partway to the line.
#[derive(ProofView)]
pub struct ZeroFreeRegion {
    #[step]
    pub functional_equation: FunctionalEquation,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The gap: a positivity statement that pushes every zero onto the line.
///
/// A zero-free region, however wide, never closes the last strip. What closes it
/// is a positivity argument — Li's numbers, a Weil functional, or whatever the
/// source used. This crate does not reproduce it.
#[derive(ProofView)]
pub struct PositivityCriterion {
    #[step]
    pub region: ZeroFreeRegion,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The blanks on the proving side.
pub const PROOF_BLANKS: [&str; 1] =
    ["needs the source's positivity argument, which this crate does not reproduce"];

/// The proving direction: statement, classical ingredients, then the gap.
pub const fn proving_grh() -> PositivityCriterion {
    PositivityCriterion {
        region: ZeroFreeRegion {
            functional_equation: FunctionalEquation {
                statement: Statement {
                    text: "every nontrivial zero of every Dirichlet L-function has real part one half",
                },
                status: "cited",
                note: "analytic continuation and the functional equation are classical",
            },
            status: "cited",
            note: "a zero-free region short of the line is classical",
        },
        status: "blank",
        note: PROOF_BLANKS[0],
    }
}

/// Draw the proving direction.
pub fn obligations() -> String {
    proving_grh().value_view(&mut Tree).tree()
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

/// The explicit formula, which turns zeros into a statement about primes.
#[derive(ProofView)]
pub struct ExplicitFormula {
    #[step]
    pub region: WiderZeroFreeRegion,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The explicit formula gains a square-root error term.
#[derive(ProofView)]
pub struct SquareRootErrorTerm {
    #[step]
    pub formula: ExplicitFormula,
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

/// The whole argument: one citation, three wired steps, two blanks.
pub const fn proof() -> LeastPrimeIsSmall {
    LeastPrimeIsSmall {
        error: SquareRootErrorTerm {
            formula: ExplicitFormula {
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
                note: BLANKS[0],
            },
            status: "cited",
            note: "the error term becomes square-root sized, once the formula is in hand",
        },
        status: "blank",
        note: BLANKS[1],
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
    fn the_proving_tree_ends_in_the_positivity_gap() {
        let tree = obligations();
        assert!(tree.contains("FunctionalEquation"));
        assert!(tree.contains("ZeroFreeRegion"));
        assert!(tree.contains("PositivityCriterion"));
        assert_eq!(tree.matches("status = \"blank\"").count(), 1);
        for blank in PROOF_BLANKS {
            assert!(tree.contains(blank), "missing proof blank: {blank}");
        }
    }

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
            "ExplicitFormula",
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
    fn the_explicit_error_is_x_times_the_fourth_power_of_the_bit_length() {
        assert_eq!(explicit_error::<number!(0)>(), 0);
        assert_eq!(explicit_error::<number!(1)>(), 1);
        assert_eq!(explicit_error::<number!(255)>(), 255 * 4096);
        assert_eq!(explicit_error::<number!(65535)>(), 65535 * 65536);
    }

    #[test]
    fn the_error_is_at_least_the_main_term() {
        fn claim<Q: ErrorAtLeastMain>() {}
        claim::<number!(0)>();
        claim::<number!(1)>();
        claim::<number!(255)>();
        claim::<number!(65535)>();
    }
}
