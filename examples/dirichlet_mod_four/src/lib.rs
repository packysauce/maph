//! Dirichlet's theorem, modulus four, as an argument that can be inspected.
//!
//! **Theorem.** There are infinitely many primes congruent to `1` and to `3` modulo
//! `4`. The case is Euler's; the method is Dirichlet's, and this crate separates the two
//! halves of it: the arithmetic that can be checked, and the one divergence that has to
//! be cited.
//!
//! The shape of the argument, in one line: the two classes are told apart by a
//! character, the character's series converges to something that is **not zero**, and
//! that nonzero value is what stops the primes in either class from running out.
//!
//! ```text
//!   chi has values 1, 0, -1, 0                    checked
//!   the characters are orthogonal                 checked
//!   the series' pairs shrink                      checked
//!   every partial sum stays above a half          checked
//!   a prime of each class turns up above N        checked, per N
//!   the series sums to pi/4                       cited  (Madhava, Leibniz)
//!   the series over n is a product over primes    cited  (Dirichlet)
//!   the reciprocals in each class diverge         cited  (Euler, Dirichlet)
//! ```
//!
//! The interesting part is which node carries the weight. `pi/4` is not decoration: it
//! is the *reason* the character's series does not vanish, and a vanishing series would
//! let the primes in one class run out.

use proofcarry::ledger::{Graph, Kind, NodeId};
use proofcarry::typed::{ProofView, Tree};

/// Who proved it.
pub const SOURCE: &str = "Dirichlet (1837), general modulus; Euler's case q = 4 is older";

/// The theorem, in one sentence.
pub const STATEMENT: &str = "there are infinitely many primes congruent to 1 and to 3 modulo 4";

/// What the citation actually gives us, so a reader can judge it.
pub const SOURCE_CHECK: &str = "Dirichlet's 1837 memoir, and Euler's 1748 letter on the \
alternating odd series. For q = 4 the nonvanishing is explicit: the series sums to pi/4, \
which no amount of analysis can make zero.";

/// The two things a proof would still have to supply to stand on arithmetic alone.
pub const BLANKS: [&str; 2] = [
    "assemble the three cited steps: the log of the Euler product, the pole at one, and the boundedness at a nonzero value",
    "then run the arithmetic already here: orthogonality to isolate the class, FreeTermMust to name the divergent term, FiniteClassIsBounded to close it",
];

/// What the second blank needs, and what it cannot use.
///
/// It needs a *logarithm with values*: `log L(1, chi)` is finite because `L(1, chi)` is a
/// finite nonzero number, and a finite bound on the logarithm is what stops the sum over
/// the class from diverging inside that class alone. `symbol::Log` now carries the two
/// rules that step needs — finiteness at nonzero arguments, and `log(1/x) = -log x`.
///
/// What remains is not a gap in the argument but a short list of citations:
/// [`progression::CITATIONS`](proofcarry::progression::CITATIONS) holds the three, and
/// every other step is arithmetic that is already here.
///
/// What it cannot use is counting. `progression::CountingCeiling` is that limit stated as
/// a claim: every exact lower bound a counter can produce is capped at one, and a million
/// numbers give a bound of about a fortieth where the truth is already past one. So the
/// blank is not a gap in effort; it is the place where arithmetic runs out.

// --- the consequence tree, as types ---------------------------------------

/// A cited statement: something taken on authority, with the authority named.
#[derive(ProofView)]
pub struct Cited {
    #[detail]
    pub source: &'static str,
    #[detail]
    pub statement: &'static str,
}

/// The pairs of the alternating odd series shrink.
#[derive(ProofView)]
pub struct ShrinkingPairs {
    #[step]
    pub cited: Cited,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The series sums to `pi/4`, which is not zero.
#[derive(ProofView)]
pub struct PiOverFour {
    #[step]
    pub pairs: ShrinkingPairs,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// `L(1, chi)` does not vanish, which is the whole analytic input.
#[derive(ProofView)]
pub struct NonVanishing {
    #[step]
    pub value: PiOverFour,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The reciprocals of the primes in each class diverge.
#[derive(ProofView)]
pub struct ReciprocalsDiverge {
    #[step]
    pub nonvanishing: NonVanishing,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// Infinitely many primes in each of the two odd classes.
#[derive(ProofView)]
pub struct InfinitelyManyInEachClass {
    #[step]
    pub diverge: ReciprocalsDiverge,
    #[detail]
    pub status: &'static str,
    #[detail]
    pub note: &'static str,
}

/// The consequence direction, built while compiling.
pub const fn conclusion() -> InfinitelyManyInEachClass {
    InfinitelyManyInEachClass {
        diverge: ReciprocalsDiverge {
            nonvanishing: NonVanishing {
                value: PiOverFour {
                    pairs: ShrinkingPairs {
                        cited: Cited {
                            source: "the alternating odd series",
                            statement: "1 - 1/3 + 1/5 - 1/7 + ... converges",
                        },
                        status: "checked",
                        note: "consecutive pairs differ by more than they shrink",
                    },
                    status: "cited",
                    note: "the limit is a quarter of a turn; this is where pi enters",
                },
                status: "checked around, cited at the value",
                note: "every partial sum stays above a half, so the limit is not zero",
            },
            status: "cited",
            note: BLANKS[0],
        },
        status: "claim",
        note: BLANKS[1],
    }
}

/// The consequence tree, drawn.
pub fn tree() -> String {
    conclusion().value_view(&mut Tree).tree()
}

// --- the argument as a graph ----------------------------------------------

/// Eleven nodes, eleven edges.
pub type ArgumentGraph = Graph<11, 11>;

/// The graph, plus the ids a reader is most likely to ask about.
pub struct Argument {
    pub graph: ArgumentGraph,
    pub statement: NodeId,
    pub nonvanishing: NodeId,
    pub diverge: NodeId,
}

/// Record what each step needs and provides.
pub const fn build_argument() -> Argument {
    let mut graph = Graph::new();

    let statement = graph.node(
        Kind::Claim,
        "there are infinitely many primes congruent to 1 and to 3 modulo 4",
    );
    let diverge = graph.node(
        Kind::Cited,
        "the reciprocals of the primes in each class diverge",
    );
    let product = graph.node(
        Kind::Cited,
        "the series over n is a product over the primes",
    );
    let nonvanishing = graph.node(Kind::Claim, "L(1, chi) is not zero");
    let value = graph.node(Kind::Cited, "the alternating odd series sums to pi/4");
    let shrink = graph.node(Kind::Checked, "the pairs 1/(2k+1) - 1/(2k+3) shrink");
    let clear = graph.node(Kind::Checked, "every partial sum stays above a half");
    let orthogonal = graph.node(
        Kind::Checked,
        "the characters mod 4 sum to phi(4) at the identity",
    );
    let values = graph.node(Kind::Checked, "chi takes the values 1, 0, -1, 0");
    let progress = graph.node(
        Kind::Checked,
        "a prime of each class turns up above every bound tried",
    );
    let logarithm = graph.node(
        Kind::Blank,
        "the logarithm that turns a diverging sum into infinitely many primes",
    );

    graph.depends_on(diverge, product);
    graph.depends_on(diverge, nonvanishing);
    graph.depends_on(nonvanishing, value);
    graph.depends_on(nonvanishing, clear);
    graph.depends_on(value, shrink);
    graph.depends_on(statement, diverge);
    graph.depends_on(statement, orthogonal);
    graph.depends_on(statement, values);
    graph.depends_on(statement, progress);
    graph.depends_on(logarithm, diverge);
    graph.depends_on(statement, logarithm);

    Argument {
        graph,
        statement,
        nonvanishing,
        diverge,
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

    #[test]
    fn the_argument_has_the_shape_it_claims() {
        let graph = &ARGUMENT.graph;
        assert_eq!(graph.len(), 11);
        assert_eq!(graph.edge_count(), 11);
        assert_eq!(graph.count(Kind::Claim), 2);
        assert_eq!(graph.count(Kind::Cited), 3);
        assert_eq!(graph.count(Kind::Checked), 5);
        assert_eq!(
            graph.count(Kind::Blank),
            1,
            "one step is named but not supplied"
        );
        // in-degree is how many premises a node rests on: the conclusion rests on five
        // — divergence, orthogonality, the character's values, the sampled prime, and
        // the logarithm that is still missing.
        assert_eq!(graph.in_degree(ARGUMENT.statement), 5);
        // the nonvanishing is what carries the weight, so two things feed it
        assert_eq!(graph.in_degree(ARGUMENT.nonvanishing), 2);
        assert_eq!(graph.in_degree(ARGUMENT.diverge), 2);
    }

    #[test]
    fn the_tree_names_every_step() {
        let drawn = tree();
        for name in [
            "InfinitelyManyInEachClass",
            "ReciprocalsDiverge",
            "NonVanishing",
            "PiOverFour",
        ] {
            assert!(drawn.contains(name), "{name} is missing from the tree");
        }
    }

    #[test]
    fn the_citation_says_what_it_is_worth() {
        assert!(SOURCE.contains("Dirichlet"));
        assert!(
            SOURCE_CHECK.contains("pi/4"),
            "the check should name the value"
        );
        assert_eq!(BLANKS.len(), 2);
        assert!(BLANKS[0].contains("Euler product"));
    }
}
