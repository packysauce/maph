//! A starting point for the generalized Riemann hypothesis.
//!
//! **Statement.** Every nontrivial zero of every Dirichlet L-function has real
//! part one half.
//!
//! **Source.** Proved by Alpoge and Claude (2026), announced 20 November and
//! released as a Lean development: 175,187 modules, about 17 million lines,
//! five theorems depending on Lean's three standard axioms. Rubinstein's
//! record of the check reports every module compiling, a kernel replay
//! accepting all 175,187, and the `nanoda` kernel verifying the 1,484,729
//! declarations the theorems depend on, with no typechecker errors.
//!
//! That matters to this crate in one way: the root of the argument is a
//! **citation to a machine-checked proof**, not to a claim in a paper. We prove
//! nothing here; we say what the proof stands on.
//!
//! **The picture.** The familiar image is a domain coloring of zeta: the
//! argument of the function mapped to hue, zeros where every hue meets, all on
//! the critical line `Re(s) = 1/2`. A picture is evidence, not proof.
//!
//! Encoding "this point lies on that line" is definitional: `OnLine(rho)` *is*
//! `Re(rho) = 1/2`, so `Zero(rho) -> OnLine(rho)` is the hypothesis restated and
//! the encoding adds nothing. What carries content here is the explicit formula —
//! the bridge between zeros and primes — and the arithmetic checked around it.
//!
//! Two trees meet at the same statement, and at the same **hinge**:
//!
//! - ⬇️ Consequences: cited root, wired steps, two blanks.
//! - ⬆️ Proving: the statement, the classical ingredients, the source's sharp
//!   error term, and the pinning step, which is the rate arithmetic.
//!
//! The hinge is [`ExplicitFormula`]. Going down it converts zeros into primes;
//! going up it is the tool whose error term the source sharpened. One type, two
//! premises — that is the connection between the directions.
//!
//! Three pieces of arithmetic around the blanks are already typed:
//!
//! - `(log q)^2` for the least-prime bound, via `BitLength` and `Times`.
//! - `x · (log x)^4` for the error term, which is the square-root inequality with
//!   both sides squared, so no square root appears.
//! - the rate `R` in `x^R`: `maph::ratio::TheRatePinsTheLine` checks that the two
//!   bounds at rate `1/2` meet only at `Re rho = 1/2`, and refuses any other rate.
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
//! use maph::claims::Claim;
//!
//! struct RiemannHypothesis;
//! impl Claim for RiemannHypothesis {}
//! ```

#![forbid(unsafe_code)]

use maph::binary::{AtMost, BitLength, Shape, Times};
use maph::ledger::{Graph, Kind, NodeId};
use maph::typed::{ProofView, Tree};

/// Where the margin meets the bound.
///
/// The error term's *shape* is decided by how far the zeros sit from the pole:
/// a margin `m` leaves each term decaying like `x^(1 - m)`. A margin of one half
/// is the square-root case, which is the shape this argument already compares
/// against by squaring — see `maph::ratio::RootBound`, where the margin is
/// checked to be one half and nothing is ever evaluated.
pub const MARGIN_TO_BOUND: &str = "margin 1/2 -> exponent 1/2 -> compare squares, no roots needed";

/// The citation this argument stands on.
pub const SOURCE: &str = "Alpoge & Claude (2026)";

/// What the citation is worth: the verification, not the assertion.
pub const SOURCE_CHECK: &str =
    "Lean: 175,187 modules, five theorems, three standard axioms, nanoda-verified";

/// The blanks on the consequence side, top down.
pub const BLANKS: [&str; 2] = [
    "needs psi(x), the sum over primes, and the sum over zeros — tools: psi(x), prime sum, zero sum",
    "needs a prime in the residue class below the squared bit length — tools: least prime in a progression, residue class",
];

/// The square of a number's bit length, as a type.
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

/// `(log x)^4`, as a type: the log factor in the error term.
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
/// The error under GRH is `sqrt(x) · (log x)^2`. Squaring both sides removes the
/// square root and leaves only multiplication:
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
pub trait BoundIsBelowSquare {}
impl<Q> BoundIsBelowSquare for Q
where
    Q: Times<Q> + SquaredBitLength,
    <Q as SquaredBitLength>::Output: AtMost<<Q as Times<Q>>::Output>,
{
}

/// The error term is at least the main term.
pub trait ErrorAtLeastMain {}
impl<Q> ErrorAtLeastMain for Q
where
    Q: ExplicitErrorTerm,
    Q: AtMost<<Q as ExplicitErrorTerm>::Output>,
{
}

/// The hinge: the explicit formula, used in both directions.
///
/// Going down, it turns a zero-free region into a statement about primes.
/// Going up, it is the tool whose error term the source sharpened. The same type
/// takes either premise.
#[derive(ProofView)]
pub struct ExplicitFormula<Premise> {
    #[step]
    pub premise: Premise,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The error term stays inside a growth cone: `bits(error) ≤ k · bits(x)`.
///
/// Growth bounds live in log coordinates, and the bit length is this tower's
/// logarithm. A fixed *linear* slope cannot hold — `error / x` grows like
/// `log⁴ x` — which is why the cone is measured in bits.
///
/// ```
/// use generalized_riemann_hypothesis::assert_error_in_growth_cone;
/// use maph::binary::number;
///
/// // x = 255: 8 bits; error = 1044480: 21 bits; and 21 <= 3 * 8.
/// assert_error_in_growth_cone::<number!(255), number!(3)>();
/// ```
///
/// Slope two is too tight at this size:
///
/// ```compile_fail
/// use generalized_riemann_hypothesis::assert_error_in_growth_cone;
/// use maph::binary::number;
///
/// assert_error_in_growth_cone::<number!(255), number!(2)>();
/// ```
pub trait ErrorWithinGrowthCone<K> {}

impl<X, K> ErrorWithinGrowthCone<K> for X
where
    X: ExplicitErrorTerm + BitLength,
    <X as ExplicitErrorTerm>::Output: BitLength,
    K: Times<<X as BitLength>::Output>,
    <<X as ExplicitErrorTerm>::Output as BitLength>::Output:
        AtMost<<K as Times<<X as BitLength>::Output>>::Output>,
{
}

/// Ask whether the error term stays inside a growth cone.
pub const fn assert_error_in_growth_cone<X, K>()
where
    X: ErrorWithinGrowthCone<K>,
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

/// The generalized Riemann hypothesis, as the root of the consequence tree.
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
pub struct SquareRootErrorTerm<Premise> {
    #[step]
    pub formula: Premise,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The least prime in an arithmetic progression is small.
#[derive(ProofView)]
pub struct LeastPrimeIsSmall {
    #[step]
    pub error: SquareRootErrorTerm<ExplicitFormula<WiderZeroFreeRegion>>,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The consequence direction: cited root, wired steps, two blanks.
pub const fn proof() -> LeastPrimeIsSmall {
    LeastPrimeIsSmall {
        error: SquareRootErrorTerm {
            formula: ExplicitFormula {
                premise: WiderZeroFreeRegion {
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

/// Draw the consequence direction.
pub fn tree() -> String {
    proof().value_view(&mut Tree).tree()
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

/// The source's contribution: a square-root error term, sharp enough to pin zeros.
#[derive(ProofView)]
pub struct StrongErrorTerm<Premise> {
    #[step]
    pub formula: Premise,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The step from a sharp error term to every zero being pinned on the line.
///
/// This is no longer a blank: the explicit formula is the cited bridge that turns
/// the error rate into a zero bound, and [`maph::ratio::TheRatePinsTheLine`] checks
/// the arithmetic — the two bounds at rate one half meet only at `Re rho = 1/2`.
#[derive(ProofView)]
pub struct ZeroPinning<Premise> {
    #[step]
    pub error: Premise,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The proving direction: statement, classical ingredients, source error, gap.
pub const fn proving_grh() -> ZeroPinning<StrongErrorTerm<ExplicitFormula<ZeroFreeRegion>>> {
    ZeroPinning {
        error: StrongErrorTerm {
            formula: ExplicitFormula {
                premise: ZeroFreeRegion {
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
                status: "cited",
                note: "the same hinge, now as the tool the source sharpened",
            },
            status: "cited",
            note: "the source's square-root error term",
        },
        status: "checked",
        note: "the two rate bounds at one half meet on the line — ratio::TheRatePinsTheLine; the explicit formula is the cited bridge",
    }
}

/// Draw the proving direction.
pub fn obligations() -> String {
    proving_grh().value_view(&mut Tree).tree()
}

/// The same argument as a DAG: shared premises, two directions, three leaf kinds.
pub type ArgumentGraph = Graph<10, 12>;

/// The ledger plus the ids a reader is most likely to ask about.
pub struct Argument {
    pub graph: ArgumentGraph,
    pub statement: NodeId,
    pub pinning: NodeId,
    pub least: NodeId,
}

/// Build the argument by recording what each step needs and provides.
pub const fn build_argument() -> Argument {
    let mut graph = Graph::new();

    let statement = graph.node(
        Kind::Claim,
        "every nontrivial zero of every Dirichlet L-function has real part one half",
    );
    let functional = graph.node(
        Kind::Cited,
        "analytic continuation and the functional equation",
    );
    let region = graph.node(Kind::Cited, "a zero-free region short of the line");
    let formula = graph.node(Kind::Cited, "the explicit formula");
    let strong = graph.node(Kind::Cited, "the source's square-root error term");
    let pinning = graph.node(
        Kind::Checked,
        "the two rate bounds at one half meet on the line",
    );
    let zeros = graph.node(Kind::Claim, "zeros on the line");
    let least = graph.node(
        Kind::Blank,
        "a prime in the residue class below the squared bit length",
    );
    let bits = graph.node(Kind::Checked, "bits(q)^2 <= q^2");
    let error = graph.node(Kind::Checked, "x <= x * (log x)^4");

    graph.depends_on(functional, statement);
    graph.depends_on(region, functional);
    graph.depends_on(formula, functional);
    graph.depends_on(strong, formula);
    graph.depends_on(strong, error);
    graph.depends_on(pinning, strong);
    graph.depends_on(pinning, region);
    graph.depends_on(zeros, pinning);
    graph.depends_on(least, zeros);
    graph.depends_on(least, formula);
    graph.depends_on(least, bits);

    Argument {
        graph,
        statement,
        pinning,
        least,
    }
}

/// The argument, built while compiling.
pub const ARGUMENT: Argument = build_argument();

/// The argument as an indented ledger.
pub fn argument_ledger() -> String {
    ARGUMENT.graph.ledger()
}

/// The argument as Mermaid, for a graph viewer.
pub fn argument_mermaid() -> String {
    ARGUMENT.graph.mermaid()
}

#[cfg(test)]
mod tests {
    use super::*;
    use maph::binary::number;

    #[test]
    fn the_argument_is_a_dag_with_three_leaf_kinds() {
        let graph = &ARGUMENT.graph;
        assert_eq!(graph.len(), 10);
        assert_eq!(graph.edge_count(), 11);
        assert_eq!(graph.count(Kind::Claim), 2);
        assert_eq!(graph.count(Kind::Cited), 4);
        assert_eq!(graph.count(Kind::Blank), 1);
        assert_eq!(graph.count(Kind::Checked), 3);
        assert_eq!(graph.in_degree(ARGUMENT.statement), 0);
        assert_eq!(graph.in_degree(ARGUMENT.pinning), 2);
        assert_eq!(graph.in_degree(ARGUMENT.least), 3);
    }

    #[test]
    fn the_ledger_and_the_mermaid_agree() {
        let ledger = argument_ledger();
        assert_eq!(
            ledger
                .lines()
                .filter(|line| line.starts_with("[blank]"))
                .count(),
            1
        );
        assert_eq!(
            ledger
                .lines()
                .filter(|line| line.starts_with("[checked]"))
                .count(),
            3
        );
        let mermaid = argument_mermaid();
        assert!(mermaid.starts_with("graph TD"));
        assert_eq!(mermaid.matches("-->").count(), 11);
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
    fn the_proving_tree_ends_at_the_rate() {
        let tree = obligations();
        for step in [
            "FunctionalEquation",
            "ZeroFreeRegion",
            "StrongErrorTerm",
            "ExplicitFormula",
            "ZeroPinning",
        ] {
            assert!(tree.contains(step), "missing {step}");
        }
        assert_eq!(
            tree.matches("status = \"blank\"").count(),
            0,
            "the proving side still has a blank"
        );
        assert_eq!(tree.matches("status = \"checked\"").count(), 1);
        assert!(
            tree.contains("TheRatePinsTheLine"),
            "the rate witness is not named"
        );
    }

    #[test]
    fn the_pinning_is_a_rate_witness() {
        let _ = maph::ratio::TheRatePinsTheLine::<1, 2, 1, 2>::witness();
    }

    #[test]
    fn the_explicit_formula_is_the_hinge() {
        assert!(tree().contains("ExplicitFormula"));
        assert!(obligations().contains("ExplicitFormula"));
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
    fn the_error_stays_inside_a_growth_cone() {
        fn cone<X, K>()
        where
            X: ErrorWithinGrowthCone<K>,
        {
        }
        cone::<number!(255), number!(3)>();
        cone::<number!(65535), number!(2)>();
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
