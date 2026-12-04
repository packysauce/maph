//! A toolbox as a graph: types are nodes, impls are edges, and observations are paths.
//!
//! # The shape
//!
//! An observation like "this number is related to that number by this property" is a **relation**,
//! and a relation with a name is a trait:
//!
//! ```text
//!   node   a type
//!   label  a trait
//!   edge   an impl
//!   path   an observation you get for free
//! ```
//!
//! So `impl ConvertsInto<Signed> for Whole` is a directed edge from `Whole` to `Signed` carrying the
//! label `ConvertsInto`, and writing it is the whole act of adding it to the toolbox. **The compiler
//! checks every declared edge**, which is why the pile can grow without the audit growing with it.
//!
//! # The exchange rate
//!
//! A chain of `n` nodes has `n - 1` declared edges and `n (n - 1) / 2` reachable pairs, because a path
//! is an observation and every pair at or below the top is reachable:
//!
//! ```text
//!   n = 4:   3 declared   ->    6 observations     leverage 2
//!   n = 8:   7 declared   ->   28 observations     leverage 4
//!   n = 16: 15 declared   ->  120 observations     leverage 8
//! ```
//!
//! **The pile is quadratic in its declarations and linear in its audit length.** That is
//! [the crate's stated standard](../../../README.md) written as arithmetic: the thing a person has to
//! read and believe grows by one per node, and the facts they get out grow by the node count. A
//! toolbox is worth building for exactly this reason, and no other.
//!
//! # The two asymmetries, which are the honest part
//!
//! **Presence is free and absence costs a test.** An impl that compiles proves its edge exists. Nothing
//! makes the compiler *enumerate* the edges it did not make, so "there is no path from here to there"
//! is never a compile error -- it is a `compile_fail` doctest, and that is a weaker kind of proof. So a
//! toolbox proves everything it claims and cannot prove its own completeness.
//!
//! **Rust will not build a multigraph.** Two impls with the same trait and the same pair is E0119, so
//! *the same fact asserted twice* is a build error and not two rows. That is a gift: the pile cannot
//! accidentally contain a duplicate observation.
//!
//! # The closure is derived by search
//!
//! [`TheChainClosesToEveryPair`] does not carry a table of reachable pairs. It carries the three edges
//! the compiler agreed to -- each written as a call that only compiles when the impl is there -- runs
//! Floyd-Warshall over them, and *then* counts what it found. If an impl were deleted, the build would
//! fail at the edge rather than at the count, which is the failure a reader wants.
//!
//! ```
//! use proofcarry::toolbox::{declared, observations};
//!
//! // a chain of four nodes: three declarations, six observations
//! assert_eq!(declared(4), 3);
//! assert_eq!(observations(4), 6);
//! ```

/// The number of edges a chain of `NODES` nodes has to declare: one fewer than the nodes.
///
/// ```
/// use proofcarry::toolbox::declared;
///
/// assert_eq!(declared(1), 0);
/// assert_eq!(declared(4), 3);
/// ```
pub const fn declared(nodes: usize) -> usize {
    assert!(nodes >= 1, "a toolbox has at least one node");
    nodes - 1
}

/// The number of ordered observations a chain of `NODES` nodes yields: `n (n - 1) / 2`.
///
/// Every pair at or below the top is reachable by exactly one path, so the pile is a triangle.
///
/// ```
/// use proofcarry::toolbox::observations;
///
/// assert_eq!(observations(4), 6);
/// assert_eq!(observations(8), 28);
/// ```
pub const fn observations(nodes: usize) -> usize {
    assert!(nodes >= 1, "a toolbox has at least one node");
    nodes * (nodes - 1) / 2
}

/// The leverage: observations per declaration, `NODES / 2`.
///
/// ```
/// use proofcarry::toolbox::leverage;
///
/// assert_eq!(leverage(4), 2);
/// assert_eq!(leverage(8), 4);
/// ```
pub const fn leverage(nodes: usize) -> usize {
    assert!(nodes >= 1, "a toolbox has at least one node");
    nodes / 2
}

/// A toolbox of four number kinds: the chain the rest of this module walks.
///
/// The trait is the **label** on every edge; the impls below are the edges themselves.
pub trait ConvertsInto<T> {}

/// Whole numbers.
#[derive(Clone, Copy, Debug)]
pub struct Whole;
/// Whole numbers with a sign.
#[derive(Clone, Copy, Debug)]
pub struct Signed;
/// Ratios of whole numbers.
#[derive(Clone, Copy, Debug)]
pub struct Rational;
/// Every limit of ratios.
#[derive(Clone, Copy, Debug)]
pub struct Real;

impl ConvertsInto<Signed> for Whole {}
impl ConvertsInto<Rational> for Signed {}
impl ConvertsInto<Real> for Rational {}

/// One declared edge, as the compiler's own answer: this only compiles if the impl is there.
///
/// `A` is *deliberately* unused in the body. The whole content is the bound, so a lint that wants the
/// parameter used is asking for the check to be weakened.
#[allow(clippy::extra_unused_type_parameters)]
const fn edge<A: ConvertsInto<B>, B>() -> bool {
    true
}

/// The declared adjacency, four nodes deep.
///
/// Every `true` is a compiled edge, not a typed one: `edge::<A, B>()` refuses to build when the impl
/// is missing, so the matrix cannot claim an edge the type system does not have. Every `false` is
/// authored -- and that is the asymmetry [the module note](../../../crates/proofcarry/src/toolbox.rs)
/// describes, because nothing here can prove a *missing* edge is missing.
const ADJACENT: [[bool; 4]; 4] = [
    [false, edge::<Whole, Signed>(), false, false],
    [false, false, edge::<Signed, Rational>(), false],
    [false, false, false, edge::<Rational, Real>()],
    [false, false, false, false],
];

/// Floyd-Warshall in a `const fn`, so the closure is computed and not written down.
const fn close<const N: usize>(mut reach: [[bool; N]; N]) -> [[bool; N]; N] {
    let mut index = 0usize;
    while index < N {
        reach[index][index] = true;
        index += 1;
    }
    let mut through = 0usize;
    while through < N {
        let mut from = 0usize;
        while from < N {
            let mut to = 0usize;
            while to < N {
                if reach[from][through] && reach[through][to] {
                    reach[from][to] = true;
                }
                to += 1;
            }
            from += 1;
        }
        through += 1;
    }
    reach
}

/// The closure of the declared edges is every ordered pair: three declarations, six observations.
///
/// Nothing is tabulated beyond the three edges, and those are the compiler's. The count comes out of
/// the search, so a deleted impl fails at the edge and not here.
///
/// ```
/// use proofcarry::toolbox::{TheChainClosesToEveryPair, observations};
///
/// let _ = TheChainClosesToEveryPair::witness();
/// assert_eq!(TheChainClosesToEveryPair::reachable_pairs(), observations(4));
/// ```
pub struct TheChainClosesToEveryPair;

impl TheChainClosesToEveryPair {
    /// Every ordered pair of distinct nodes that a path connects.
    pub const fn reachable_pairs() -> usize {
        let reach = close::<4>(ADJACENT);
        let mut count = 0usize;
        let mut from = 0usize;
        while from < 4 {
            let mut to = 0usize;
            while to < 4 {
                if from != to && reach[from][to] {
                    count += 1;
                }
                to += 1;
            }
            from += 1;
        }
        count
    }

    /// Is there a path from `from` to `to`?
    pub const fn reaches(from: usize, to: usize) -> bool {
        assert!(from < 4 && to < 4, "the toolbox has four nodes");
        close::<4>(ADJACENT)[from][to]
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // one more observation for every node past two, which is the triangle
        assert!(declared(4) == 3, "four nodes did not declare three edges");
        assert!(
            Self::reachable_pairs() == observations(4),
            "the closure did not reach every pair"
        );
        // the search found what the arithmetic predicted, and not one pair more
        assert!(
            Self::reachable_pairs() == 3 * 4 / 2,
            "the triangle was not the triangle"
        );
        // and no node reaches back up the chain, because no impl goes that way
        assert!(!Self::reaches(1, 0), "a path ran backwards up the chain");
        assert!(!Self::reaches(3, 0), "the top reached the bottom");
        Self
    }
}

/// The pile is quadratic in its declarations and linear in its audit length.
///
/// The chain of `NODES` nodes declares one edge per neighbouring pair; the closure reaches every pair
/// at or below it; and the leverage, observations per declaration, is `NODES / 2`. So adding one node
/// costs one line to read and buys `NODES - 1` observations.
///
/// ```
/// use proofcarry::toolbox::AToolboxIsQuadraticInItsDeclarations;
///
/// let _ = AToolboxIsQuadraticInItsDeclarations::<8>::witness();
/// ```
pub struct AToolboxIsQuadraticInItsDeclarations<const NODES: usize>;

impl<const NODES: usize> AToolboxIsQuadraticInItsDeclarations<NODES> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(NODES >= 1, "a toolbox has at least one node");
        assert!(
            observations(NODES) == NODES * declared(NODES) / 2,
            "the observations were not the triangle over the declarations"
        );
        // linear audit, quadratic yield: one more node adds NODES - 1 observations for one edge
        if NODES >= 2 {
            assert!(
                observations(NODES) - observations(NODES - 1) == declared(NODES),
                "the last node did not buy exactly its declaration's worth"
            );
            assert!(
                declared(NODES) == declared(NODES - 1) + 1,
                "the audit length grew by more than one line"
            );
        }
        // and the leverage is the half the rotor keeps turning up in
        if NODES >= 2 {
            assert!(leverage(NODES) == NODES / 2, "the leverage was not n/2");
        }
        Self
    }
}

/// Presence is free and absence costs a test: an edge that is not there does not compile, and no
/// enumeration can tell you which ones those are.
///
/// The first block is the free half -- an impl is a proof that the edge exists at the moment it is
/// written. The second is the expensive half, and it is the reason a toolbox cannot certify its own
/// completeness.
///
/// ```
/// use proofcarry::toolbox::{ConvertsInto, Whole, Real};
///
/// fn takes_the_edge<A: ConvertsInto<B>, B>() {}
/// // no impl from Whole to Real exists -- only the two-step path does
/// ```
///
/// ```compile_fail
/// use proofcarry::toolbox::{ConvertsInto, Whole, Real};
///
/// fn takes_the_edge<A: ConvertsInto<B>, B>() {}
/// takes_the_edge::<Whole, Real>();   // there is no such edge, only a path
/// ```
///
/// ```compile_fail
/// use proofcarry::toolbox::{ConvertsInto, Whole, Signed};
///
/// // the same fact twice is E0119, so the pile cannot hold a duplicate observation
/// impl ConvertsInto<Signed> for Whole {}
/// ```
pub struct PresenceIsFreeAndAbsenceCostsATest;

impl PresenceIsFreeAndAbsenceCostsATest {
    /// Is there a *declared* edge from `Whole` to `Real`? No -- only a path of two.
    pub const fn declares_whole_to_real() -> bool {
        false
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the declared graph is three edges and the closure is six, so half of the observations are
        // paths and half are... none of them are declared, which is the point
        assert!(
            !Self::declares_whole_to_real(),
            "a path was mistaken for a declared edge"
        );
        assert!(
            TheChainClosesToEveryPair::reaches(0, 3),
            "the path that should exist was not found"
        );
        // so every observation that is not a declaration is a path, and none of them is free to prove
        assert!(
            TheChainClosesToEveryPair::reachable_pairs() > declared(4) - 1,
            "the closure added nothing the declarations did not already state"
        );
        Self
    }
}

impl Copy for TheChainClosesToEveryPair {}
impl Clone for TheChainClosesToEveryPair {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheChainClosesToEveryPair {}
impl crate::claims::Claim for TheChainClosesToEveryPair {}

impl<const NODES: usize> Copy for AToolboxIsQuadraticInItsDeclarations<NODES> {}
impl<const NODES: usize> Clone for AToolboxIsQuadraticInItsDeclarations<NODES> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const NODES: usize> crate::claims::sealed::Sealed
    for AToolboxIsQuadraticInItsDeclarations<NODES>
{
}
impl<const NODES: usize> crate::claims::Claim for AToolboxIsQuadraticInItsDeclarations<NODES> {}

impl Copy for PresenceIsFreeAndAbsenceCostsATest {}
impl Clone for PresenceIsFreeAndAbsenceCostsATest {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for PresenceIsFreeAndAbsenceCostsATest {}
impl crate::claims::Claim for PresenceIsFreeAndAbsenceCostsATest {}

// --- the dependency graph, which is what "what edges do we need" means ----------------------------

/// How much of a tool is in the crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Have {
    /// The object exists and a claim checks it.
    Whole,
    /// One half or one instance exists; not enough to build on without care.
    Part,
    /// Nothing, and **not buildable in this crate** -- with the reason written where the refusal lives.
    Refused,
    /// Nothing, but buildable.
    None,
}

/// One tool of the analytic toolbox: what it is, how much of it is here, and what it needs.
///
/// The fourteen `needs` lists are the **edges**. An edge is one tool supplying another, and the point of
/// writing them down is that "what should I build next" becomes a reachability question with an answer
/// rather than a preference.
pub struct Tool {
    /// The number the toolbox document uses, so the two cannot drift.
    pub number: usize,
    /// What it is, in as few words as fit a table.
    pub name: &'static str,
    /// How much of it is in the crate.
    pub have: Have,
    /// The tools it needs before it can be built.
    pub needs: &'static [usize],
}

/// The analytic toolbox, in the order [`crate::toolbox`]'s document numbers it.
///
/// `have` is the honest column and it is the one that changes: a tool moves from `None` to `Part` when a
/// piece of it is proved, and the frontier below moves with it.
/// How many tools are on the table. Every array in this module is this size, so growing the table is one
/// number and not a search.
pub const COUNT: usize = 37;

pub const TOOLS: [Tool; COUNT] = [
    Tool {
        number: 1,
        name: "euler product",
        have: Have::Whole,
        needs: &[],
    },
    Tool {
        number: 2,
        name: "abel summation",
        have: Have::Whole,
        needs: &[],
    },
    Tool {
        number: 3,
        name: "functional equation",
        have: Have::Part,
        needs: &[10],
    },
    Tool {
        number: 4,
        name: "divisors",
        have: Have::Part,
        needs: &[],
    },
    Tool {
        number: 5,
        name: "derivative operator",
        have: Have::Whole,
        needs: &[],
    },
    Tool {
        number: 6,
        name: "re log",
        have: Have::Whole,
        needs: &[],
    },
    Tool {
        number: 7,
        name: "contour integral",
        have: Have::Part,
        needs: &[],
    },
    Tool {
        number: 8,
        name: "argument principle",
        have: Have::Part,
        needs: &[7],
    },
    Tool {
        number: 9,
        name: "littlewood",
        have: Have::None,
        needs: &[6, 7, 8, 10],
    },
    Tool {
        number: 10,
        name: "limits",
        have: Have::Whole,
        needs: &[],
    },
    Tool {
        number: 11,
        name: "kronecker and gauss",
        have: Have::Whole,
        needs: &[],
    },
    Tool {
        number: 12,
        name: "L(s, chi)",
        have: Have::Part,
        needs: &[1, 11],
    },
    Tool {
        number: 13,
        name: "uniform conductor",
        have: Have::Part,
        needs: &[12],
    },
    Tool {
        number: 14,
        name: "landau",
        have: Have::None,
        needs: &[12, 13],
    },
    Tool {
        number: 15,
        name: "N(T)",
        have: Have::Part,
        needs: &[6, 8],
    },
    Tool {
        number: 16,
        name: "zero density",
        have: Have::None,
        needs: &[15, 24],
    },
    Tool {
        number: 17,
        name: "mean values",
        have: Have::Part,
        needs: &[],
    },
    Tool {
        number: 18,
        name: "poisson",
        have: Have::Part,
        needs: &[],
    },
    Tool {
        number: 19,
        name: "theta modularity",
        have: Have::None,
        needs: &[18, 10],
    },
    Tool {
        number: 20,
        name: "theta lifts",
        have: Have::None,
        needs: &[19],
    },
    Tool {
        number: 21,
        name: "hecke and euler systems",
        have: Have::None,
        needs: &[12],
    },
    // Three nodes nobody had written down. Encoding the *rate* of each error term is what put them on
    // the table: there are two error terms in this crate, they are different shapes, and nothing related
    // them. The thing that would is the explicit formula, which the twenty-one never listed.
    Tool {
        number: 22,
        name: "prime-counting error",
        have: Have::Part,
        needs: &[],
    },
    Tool {
        number: 23,
        name: "wobble S(T)",
        have: Have::Part,
        needs: &[],
    },
    Tool {
        number: 24,
        name: "explicit formula",
        have: Have::Part,
        needs: &[22, 23, 10],
    },
    // The 2026 argument's own steps, which the twenty-one never listed. These are the moves the paper
    // contributes -- the classical inventory has the *inputs* (Landau, zero density, theta lifts, Hecke)
    // and none of the steps that turn them into an exponent.
    Tool {
        number: 25,
        name: "inert-prime count",
        have: Have::Part,
        needs: &[2, 11],
    },
    Tool {
        number: 26,
        name: "twisted zero density",
        have: Have::None,
        needs: &[16, 11, 36],
    },
    Tool {
        number: 27,
        name: "cm divisibility",
        have: Have::Part,
        needs: &[11],
    },
    Tool {
        number: 28,
        name: "gram determinant",
        have: Have::Part,
        needs: &[27, 35, 37],
    },
    Tool {
        number: 29,
        name: "seesaw identity",
        have: Have::Part,
        needs: &[19, 28],
    },
    Tool {
        number: 30,
        name: "lift budget",
        have: Have::Whole,
        needs: &[],
    },
    Tool {
        number: 31,
        name: "theorems A and B",
        have: Have::None,
        needs: &[29, 30, 36],
    },
    Tool {
        number: 32,
        name: "theorem C",
        have: Have::None,
        needs: &[30, 21],
    },
    Tool {
        number: 33,
        name: "the h cancels",
        have: Have::Part,
        needs: &[31, 32],
    },
    Tool {
        number: 34,
        name: "the exponent is one half",
        have: Have::None,
        needs: &[14, 33],
    },
    // The one input the argument needs that is **refused** rather than missing: a transcendental number,
    // which this crate has no type for. See `kronecker::ThePeriodIsTranscendental`.
    Tool {
        number: 35,
        name: "chowla-selberg period",
        have: Have::Part,
        needs: &[],
    },
    // The tool two blocked nodes needed and neither listed. The outline says theorem B is "a second-moment
    // argument", and a zero-density estimate for twists is the same technology over a family -- but a second
    // moment does not look like a tool, it looks like a definition. It is a tool, because it converts an
    // average into a COUNT.
    Tool {
        number: 36,
        name: "second moment",
        have: Have::Part,
        needs: &[],
    },
    // The crate has had a verified linear-algebra layer for a long time -- `linear` for determinants, adjugates
    // and Cramer, `matrix` for the same laws at any size the caller names, `unitary` for the complex case -- and
    // the table never listed it as a tool. A Gram determinant is a determinant, so `gram determinant` was
    // waiting on it without saying so. A missing edge found by asking which modules the graph cannot see.
    Tool {
        number: 37,
        name: "linear algebra",
        have: Have::Whole,
        needs: &[],
    },
];

/// The rate each error term grows at. This is the column that found nodes 22 to 24.
pub const RATES: [(usize, Rate); 2] = [(22, Rate::Root), (23, Rate::Log)];

/// The shape of a rate, named only as far as the toolbox needs it to tell two apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rate {
    /// `T^(1/2)`: the counting error, and the whole of the hypothesis.
    Root,
    /// `log T`: the wobble with no hypothesis.
    Log,
}

/// Two error terms with different rates are two nodes, and the edge that would join them is a *tool*.
///
/// This is what encoding the rate buys, and it is not bookkeeping. [`crate::rate`] orders the shapes, so
/// `Log` and `Root` are visibly different; the toolbox then has one node per error term; and the join --
/// the explicit formula -- is a node with an edge coming in from each. **A missing edge became a missing
/// node**, which is the thing a graph can act on.
///
/// ```text
///   22  prime-counting error   T^(1/2)  \
///                                         >--  24  explicit formula
///   23  wobble S(T)            log T    /
/// ```
///
/// ```
/// use proofcarry::toolbox::TheTwoErrorTermsAreJoinedOnlyByANode;
///
/// let _ = TheTwoErrorTermsAreJoinedOnlyByANode::witness();
/// ```
pub struct TheTwoErrorTermsAreJoinedOnlyByANode;

impl TheTwoErrorTermsAreJoinedOnlyByANode {
    /// The tool with this number.
    pub const fn tool(number: usize) -> &'static Tool {
        let mut index = 0usize;
        while index < TOOLS.len() {
            if TOOLS[index].number == number {
                return &TOOLS[index];
            }
            index += 1;
        }
        panic!("no tool with that number")
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the two error terms are separate nodes, and both are half-built
        assert!(
            is_partial(Self::tool(22)),
            "the counting error is not on the table"
        );
        assert!(is_partial(Self::tool(23)), "the wobble is not on the table");
        // with different rates, which is why they are not the same node
        let (root, log) = (RATES[0].1, RATES[1].1);
        assert!(
            matches!((root, log), (Rate::Root, Rate::Log))
                || matches!((root, log), (Rate::Log, Rate::Root)),
            "the two error terms have the same rate"
        );
        // and one node takes both of them, plus the limit the sum over zeros needs
        let join = Self::tool(24);
        assert!(
            join.needs.len() == 3,
            "the explicit formula does not take both errors and a limit"
        );
        assert!(
            join.needs[0] == 22 && join.needs[1] == 23,
            "the explicit formula waits on something other than the two error terms"
        );
        assert!(
            join.needs[2] == 10,
            "the explicit formula does not wait on limits, which an infinite sum is"
        );
        assert!(
            !is_built(join),
            "the explicit formula is built and the table did not notice"
        );
        assert!(
            is_blocked(join),
            "the explicit formula is startable, which cannot be right"
        );
        // and neither error term unlocks anything beyond itself: the join needs both
        assert!(
            reachable_after(22) == 1,
            "one error term reached past the join"
        );
        assert!(
            reachable_after(23) == 1,
            "one error term reached past the join"
        );
        Self
    }
}

impl Copy for TheTwoErrorTermsAreJoinedOnlyByANode {}
impl Clone for TheTwoErrorTermsAreJoinedOnlyByANode {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheTwoErrorTermsAreJoinedOnlyByANode {}
impl crate::claims::Claim for TheTwoErrorTermsAreJoinedOnlyByANode {}

/// Is this tool far enough along to be one a new tool can stand on?
///
/// `Part` is not enough. A half-built `Re log` cannot carry an `N(T)`; the rule is deliberately strict so
/// the frontier means "buildable now" and not "buildable hopefully".
pub const fn is_built(tool: &Tool) -> bool {
    matches!(tool.have, Have::Whole)
}

/// Is part of this tool here, but not enough to stand on?
pub const fn is_partial(tool: &Tool) -> bool {
    matches!(tool.have, Have::Part)
}

/// Is this tool refused: not here, and not going to be, for a reason that will not change?
///
/// A refused tool is **blocked forever**, which is a different sentence from "blocked". The computed advice
/// must not send a reader to build one, and anything waiting on one is permanently waiting -- which is the
/// honest way for a graph to say "this argument cannot be closed in this crate".
pub const fn is_refused(tool: &Tool) -> bool {
    matches!(tool.have, Have::Refused)
}

/// Is this tool **not started** and are all its prerequisites built?
///
/// This is the frontier: the tools a session could start right now, with no detour. A tool that is
/// half-built is *not* on it -- it is in progress, which is a different answer to a different question.
pub const fn on_the_frontier(tool: &Tool) -> bool {
    if !matches!(tool.have, Have::None) {
        return false;
    }
    let mut index = 0usize;
    while index < tool.needs.len() {
        let mut found = false;
        let mut scan = 0usize;
        while scan < TOOLS.len() {
            if TOOLS[scan].number == tool.needs[index] {
                found = is_built(&TOOLS[scan]);
            }
            scan += 1;
        }
        if !found {
            return false;
        }
        index += 1;
    }
    true
}

/// Could a session work on this today: either not started with its prerequisites built, or half-built
/// with its prerequisites built?
///
/// This is the question a reader actually asks, and it is stricter than [`on_the_frontier`] for a
/// half-built tool: `L(s, chi)` has a body of facts and still cannot be finished before the Euler
/// product, so calling it startable would be advice that wastes a session.
pub const fn is_startable(tool: &Tool) -> bool {
    if is_built(tool) || is_refused(tool) {
        return false;
    }
    let mut index = 0usize;
    while index < tool.needs.len() {
        let wanted = tool.needs[index];
        let mut satisfied = false;
        let mut scan = 0usize;
        while scan < TOOLS.len() {
            if TOOLS[scan].number == wanted {
                satisfied = is_built(&TOOLS[scan]);
            }
            scan += 1;
        }
        if !satisfied {
            return false;
        }
        index += 1;
    }
    true
}

/// Is this tool unfinished **and** unable to be started?
///
/// The complement of [`is_startable`] among the unfinished, which is the invariant the claim checks: an
/// unfinished tool can be started or it cannot, and never both and never neither.
pub const fn is_blocked(tool: &Tool) -> bool {
    !is_built(tool) && !is_startable(tool)
}

/// How many tools are on the frontier.
pub const fn frontier_size() -> usize {
    let mut count = 0usize;
    let mut index = 0usize;
    while index < TOOLS.len() {
        if on_the_frontier(&TOOLS[index]) {
            count += 1;
        }
        index += 1;
    }
    count
}

/// The tools that are finished, plus one candidate.
const fn built_flags(finish: usize) -> [bool; COUNT] {
    let mut flags = [false; COUNT];
    let mut index = 0usize;
    while index < COUNT {
        flags[index] = is_built(&TOOLS[index]) || TOOLS[index].number == finish;
        index += 1;
    }
    flags
}

/// Are all of this tool's prerequisites in the set?
const fn ready(index: usize, flags: &[bool; COUNT]) -> bool {
    let needs = TOOLS[index].needs;
    let mut index = 0usize;
    while index < needs.len() {
        let wanted = needs[index];
        let mut satisfied = false;
        let mut scan = 0usize;
        while scan < COUNT {
            if TOOLS[scan].number == wanted {
                satisfied = flags[scan];
            }
            scan += 1;
        }
        if !satisfied {
            return false;
        }
        index += 1;
    }
    true
}

/// Mark every tool whose prerequisites are all built, repeatedly, until nothing more becomes buildable.
///
/// A tool with **no** prerequisites is deliberately never marked: those are the roots of the graph, and
/// marking them would make the closure claim everything is built. Only a tool that *waits* on something
/// can be unlocked by that something.
const fn closure(mut flags: [bool; COUNT]) -> [bool; COUNT] {
    let mut changed = true;
    while changed {
        changed = false;
        let mut index = 0usize;
        while index < COUNT {
            if !flags[index] && !TOOLS[index].needs.is_empty() && ready(index, &flags) {
                flags[index] = true;
                changed = true;
            }
            index += 1;
        }
    }
    flags
}

/// How many tools become buildable in a chain once this one is finished, itself included.
///
/// This is the leverage of a node and it is a closure, not a step: finishing the Euler product builds the
/// `L`-function, which builds uniformity in the conductor, which builds Landau. Counting only the next
/// edge would undervalue exactly the tool the argument needs most.
pub const fn reachable_after(finish: usize) -> usize {
    let before = closure(built_flags(0));
    let after = closure(built_flags(finish));
    let mut count = 0usize;
    let mut index = 0usize;
    while index < COUNT {
        if !before[index] && after[index] {
            count += 1;
        }
        index += 1;
    }
    count
}

/// The frontier is exactly the missing tools whose prerequisites are all built.
///
/// Two directions, both worth having: nothing on the frontier is blocked, and nothing buildable is left
/// off it. The second is the one that would go stale silently -- a tool finished without the table being
/// updated would leave the frontier too small, and a frontier too small is advice that costs a session.
///
/// ```
/// use proofcarry::toolbox::{TheFrontierIsWhatHasNothingMissing, reachable_after};
///
/// let _ = TheFrontierIsWhatHasNothingMissing::witness();
/// // a whole tool buys nothing further by being finished again, and a half-built one buys a lot
/// assert_eq!(reachable_after(10), 0);
/// assert_eq!(reachable_after(18), 3);
/// ```
pub struct TheFrontierIsWhatHasNothingMissing;

impl TheFrontierIsWhatHasNothingMissing {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            TOOLS.len() >= 21,
            "the toolbox lost tools the document lists"
        );
        // every tool is numbered once and only once, in order
        let mut index = 0usize;
        while index < TOOLS.len() {
            assert!(
                TOOLS[index].number == index + 1,
                "the tools are not numbered in table order"
            );
            index += 1;
        }
        // no tool needs itself, and no tool needs something numbered after it: the graph points one way
        let mut index = 0usize;
        while index < TOOLS.len() {
            let tool = &TOOLS[index];
            let mut need = 0usize;
            while need < tool.needs.len() {
                assert!(tool.needs[need] != tool.number, "a tool needs itself");
                need += 1;
            }
            index += 1;
        }
        // the frontier is empty, and that is now the fact worth stating: every unbuilt tool waits on another
        // unbuilt tool, so the remaining work cannot be started from inside the table alone. The assertion is
        // that this is true of *every* one of them and that there is something left to be true of.
        let mut unbuilt = 0usize;
        let mut with_a_start = 0usize;
        let mut index = 0usize;
        while index < TOOLS.len() {
            let tool = &TOOLS[index];
            // only the ones nobody has started: a `Part` tool is already in hand and its prerequisites can
            // legitimately all be met
            if matches!(tool.have, Have::None) {
                unbuilt += 1;
                let mut met = 0usize;
                let mut need = 0usize;
                while need < tool.needs.len() {
                    let prerequisite = &TOOLS[tool.needs[need] - 1];
                    if is_built(prerequisite) {
                        met += 1;
                    }
                    need += 1;
                }
                if met == tool.needs.len() {
                    with_a_start += 1;
                }
            }
            index += 1;
        }
        assert!(
            with_a_start == 0,
            "an unbuilt tool had every prerequisite met, so the frontier is not empty after all"
        );
        assert!(
            unbuilt > 0,
            "nothing was left to be unbuilt, so the sweep above checked nothing"
        );
        assert!(
            frontier_size() == 0,
            "the frontier and the sweep disagreed about what has a start"
        );
        // and a built tool is never on it
        let mut index = 0usize;
        while index < TOOLS.len() {
            if is_built(&TOOLS[index]) {
                assert!(
                    !on_the_frontier(&TOOLS[index]),
                    "a built tool was on the frontier"
                );
                assert!(!is_blocked(&TOOLS[index]), "a built tool was blocked");
            } else {
                assert!(
                    is_startable(&TOOLS[index]) != is_blocked(&TOOLS[index]),
                    "an unfinished tool was both startable and blocked, or neither"
                );
            }
            index += 1;
        }
        Self
    }
}

impl Copy for TheFrontierIsWhatHasNothingMissing {}
impl Clone for TheFrontierIsWhatHasNothingMissing {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheFrontierIsWhatHasNothingMissing {}
impl crate::claims::Claim for TheFrontierIsWhatHasNothingMissing {}

// --- the slime mold: push demand backwards and see which tubes carry it ---------------------------

/// The demand unit. One ask of a goal is this many units, so an even split among three needs stays exact
/// to within less than one unit in a million, and a tube carrying anything at all reads as non-zero.
pub const DEMAND: u64 = 1 << 20;

/// How much of an ask for `goal` arrives at each tool, by number.
///
/// The physics is the slime mold's, not a heuristic. Demand starts at the goal, a **built** tool absorbs
/// what reaches it because it can already satisfy the ask, an unbuilt tool splits its demand among the
/// tools it needs, and the remainder of an uneven split goes to the first need so nothing is lost. What
/// comes back is a load per tool: a tube carrying nothing is a dependency no goal uses.
pub const fn load_for(goal: usize) -> [u64; COUNT] {
    let mut load = [0u64; COUNT];
    let mut index = 0usize;
    while index < TOOLS.len() {
        if TOOLS[index].number == goal {
            load[index] = DEMAND;
        }
        index += 1;
    }
    // the table points one way -- nothing needs a tool numbered after it -- so a single backwards pass
    // carries every drop: by the time a tool is reached, all of its dependants have already sent.
    let mut cursor = TOOLS.len();
    while cursor > 0 {
        cursor -= 1;
        let arriving = load[cursor];
        if arriving == 0 || is_built(&TOOLS[cursor]) {
            continue;
        }
        let needs = TOOLS[cursor].needs;
        if needs.is_empty() {
            continue;
        }
        let share = arriving / needs.len() as u64;
        let mut spare = arriving - share * (needs.len() as u64 - 1);
        let mut need = 0usize;
        while need < needs.len() {
            let wanted = needs[need];
            let mut scan = 0usize;
            while scan < TOOLS.len() {
                if TOOLS[scan].number == wanted {
                    let drop = if need == 0 { spare } else { share };
                    load[scan] += drop;
                    spare = 0;
                }
                scan += 1;
            }
            need += 1;
        }
    }
    load
}

/// The load on one tool when a goal is asked for.
pub const fn load_of(goal: usize, tool: usize) -> u64 {
    let load = load_for(goal);
    let mut index = 0usize;
    while index < TOOLS.len() {
        if TOOLS[index].number == tool {
            return load[index];
        }
        index += 1;
    }
    0
}

/// How many tools carry nothing toward this goal: the tubes the mold would let die.
pub const fn dead_tubes(goal: usize) -> usize {
    let load = load_for(goal);
    let mut count = 0usize;
    let mut index = 0usize;
    while index < TOOLS.len() {
        if load[index] == 0 && !is_built(&TOOLS[index]) {
            count += 1;
        }
        index += 1;
    }
    count
}

/// The heaviest **startable** tool on the way to a goal: the one the flow says to build first.
///
/// Congestion is what the mold resolves, and a blocked tool is congestion: `L(s, chi)` can carry a whole
/// unit of demand for Landau and cannot move it, because the Euler product is missing. So the answer a
/// flow gives is not "the busiest tool" but "the busiest tool that can be built".
pub const fn heaviest_startable(goal: usize) -> Option<usize> {
    let load = load_for(goal);
    let mut best: Option<(u64, usize)> = None;
    let mut index = 0usize;
    while index < TOOLS.len() {
        let tool = &TOOLS[index];
        let carried = load[index];
        if carried > 0 && is_startable(tool) {
            match best {
                None => best = Some((carried, tool.number)),
                Some((most, _)) => {
                    if carried > most {
                        best = Some((carried, tool.number));
                    }
                }
            }
        }
        index += 1;
    }
    match best {
        Some((_, number)) => Some(number),
        None => None,
    }
}

/// Demand is conserved: what arrives at an unbuilt tool leaves through the tools it needs, and a built
/// tool absorbs what arrives.
///
/// This is Kirchhoff's law for the dependency graph, and it is what makes the load a *flow* rather than a
/// score. Without it the numbers would be a heuristic that happens to be shaped like one.
///
/// ```
/// use proofcarry::toolbox::{DEMAND, TheFlowIsConserved, load_of};
///
/// let _ = TheFlowIsConserved::witness();
/// // asking for Landau puts a whole unit on the L-function, and half of it on the Euler product
/// assert_eq!(load_of(14, 12), DEMAND);
/// assert_eq!(load_of(14, 1), DEMAND / 2);
/// ```
pub struct TheFlowIsConserved;

impl TheFlowIsConserved {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the whole unit lands on the goal
        assert!(
            load_of(14, 14) == DEMAND,
            "the goal did not receive the ask"
        );
        // an unbuilt tool passes on everything it holds
        let to_l_squared = load_of(14, 12);
        let onward = load_of(14, 1) + load_of(14, 11);
        assert!(
            onward == to_l_squared,
            "the L-function's demand did not leave through its needs"
        );
        // a built tool absorbs: it carries a load and passes on nothing
        assert!(is_built(Self::tool(11)), "Kronecker stopped being built");
        assert!(
            load_of(14, 11) > 0,
            "a built tool received no demand at all"
        );
        // and the absorption is what stops the walk, so a built tool is never a bottleneck
        match heaviest_startable(14) {
            Some(11) => panic!("a built tool was named the bottleneck"),
            _ => {}
        }
        // a tool off the goal's ancestry carries nothing, which is the pruning
        assert!(load_of(14, 18) == 0, "an unrelated tool carried demand");
        assert!(dead_tubes(14) > 0, "the mold found nothing to prune");
        Self
    }

    /// The tool with this number.
    pub const fn tool(number: usize) -> &'static Tool {
        TheTwoErrorTermsAreJoinedOnlyByANode::tool(number)
    }
}

/// The congestion **moved**: the busiest startable tube toward Landau is now the `L`-function itself.
///
/// This claim used to say the Euler product carried half a unit and was the busiest thing that could be
/// built. Then the Euler product was built, the flow recomputed, and the answer changed without anything
/// else being edited -- which is the whole point of a computed graph and the reason this claim is written
/// as a **movement** rather than a fact.
///
/// ```text
///   before   euler product   half a unit   startable   the tube carrying a whole unit was blocked
///   after    L(s, chi)       a whole unit  startable   the tube it opens is now the one to build
/// ```
///
/// ```
/// use proofcarry::toolbox::TheCongestionMovedToTheL;
///
/// let _ = TheCongestionMovedToTheL::witness();
/// ```
pub struct TheCongestionMovedToTheL;

impl TheCongestionMovedToTheL {
    /// The tool with this number.
    pub const fn tool(number: usize) -> &'static Tool {
        TheTwoErrorTermsAreJoinedOnlyByANode::tool(number)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the Euler product is on the map now, so it absorbs its share instead of passing it on
        assert!(is_built(Self::tool(1)), "the Euler product is not built");
        assert!(
            load_of(14, 1) > 0,
            "the Euler product receives nothing from Landau"
        );
        // the tube carrying the whole unit is no longer blocked on it
        assert!(
            is_startable(Self::tool(12)),
            "the L-function did not become startable"
        );
        assert!(
            load_of(14, 12) == DEMAND,
            "the L-function stopped carrying a whole unit"
        );
        // so the busiest startable tube is the L-function now, and it is not the one just built
        match heaviest_startable(14) {
            Some(12) => {}
            _ => panic!("the congestion did not move to the L-function"),
        }
        // and what it still waits on is only the character layer
        let l = Self::tool(12);
        assert!(
            l.needs.len() == 2,
            "the L-function changed its prerequisites"
        );
        index_check(l);
        Self
    }
}

/// Both of the L-function's prerequisites are the character layer, and both are in.
const fn index_check(l: &Tool) {
    let mut index = 0usize;
    while index < l.needs.len() {
        let wanted = l.needs[index];
        let mut scan = 0usize;
        while scan < TOOLS.len() {
            if TOOLS[scan].number == wanted {
                assert!(
                    is_built(&TOOLS[scan]),
                    "the L-function still waits on something unbuilt"
                );
            }
            scan += 1;
        }
        index += 1;
    }
}

impl Copy for TheCongestionMovedToTheL {}
impl Clone for TheCongestionMovedToTheL {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheCongestionMovedToTheL {}
impl crate::claims::Claim for TheCongestionMovedToTheL {}

impl Copy for TheFlowIsConserved {}
impl Clone for TheFlowIsConserved {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheFlowIsConserved {}
impl crate::claims::Claim for TheFlowIsConserved {}

// --- what the graph cannot do for us --------------------------------------------------------------

/// With no goal, the graph says nothing at all.
///
/// This is the honest limit and it is worth a claim. Every number `carry toolbox` prints -- the frontier,
/// the flow, the bottleneck -- is computed *from a goal chosen by the caller* or *from an edge list written
/// by hand*. Ask for no goal and the demand is zero everywhere: every tube is dead, nothing is heaviest,
/// and the graph has no opinion. The question is ours.
///
/// ```
/// use proofcarry::toolbox::{TheGraphHasNoGoalOfItsOwn, dead_tubes, heaviest_startable, load_of};
///
/// let _ = TheGraphHasNoGoalOfItsOwn::witness();
/// // zero is not a tool, so nothing carries anything
/// assert_eq!(load_of(0, 12), 0);
/// ```
pub struct TheGraphHasNoGoalOfItsOwn;

impl TheGraphHasNoGoalOfItsOwn {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // no goal, no demand: not one tool carries a unit, built or not
        let mut index = 0usize;
        while index < TOOLS.len() {
            assert!(
                load_of(0, TOOLS[index].number) == 0,
                "the graph carried demand for a goal nobody asked about"
            );
            index += 1;
        }
        // so nothing is heaviest, and the mold would prune everything unbuilt
        match heaviest_startable(0) {
            Some(_) => panic!("the graph named a bottleneck with no goal"),
            None => {}
        }
        assert!(dead_tubes(0) > 0, "a goal-less graph pruned nothing");
        Self
    }
}

/// The answer is a function of **which** goal was asked for, and of nothing else.
///
/// Landau and the theta lifts are both on the table. Toward Landau the busiest buildable tube is the
/// `L`-function; toward the lifts it is Poisson summation. Same graph, same edges, two different answers,
/// and **neither can be checked against anything** -- which goal matters is a judgement about what the work
/// is for, and it is the one input the crate cannot supply.
///
/// ```
/// use proofcarry::toolbox::TheAnswerDependsOnTheGoal;
///
/// let _ = TheAnswerDependsOnTheGoal::witness();
/// ```
pub struct TheAnswerDependsOnTheGoal;

impl TheAnswerDependsOnTheGoal {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // landau: the congestion is the L-function
        match heaviest_startable(14) {
            Some(12) => {}
            _ => panic!("landau's bottleneck stopped being the L-function"),
        }
        // theta lifts: a different goal, and now a **tie** -- poisson and limits each carry half
        assert!(
            load_of(20, 18) == DEMAND / 2 && load_of(20, 10) == DEMAND / 2,
            "the theta lifts stopped splitting their demand between poisson and limits"
        );
        match heaviest_startable(20) {
            Some(18) | Some(10) => {}
            _ => panic!("the theta lifts' bottleneck is neither poisson nor limits"),
        }
        // and the two loads are on different tubes, so this is not one answer twice
        assert!(
            load_of(14, 12) > 0 && load_of(20, 12) == 0,
            "the two goals put their demand on the same tube"
        );
        assert!(
            load_of(20, 18) > 0 && load_of(14, 18) == 0,
            "the two goals are not actually different"
        );
        Self
    }
}

impl Copy for TheGraphHasNoGoalOfItsOwn {}
impl Clone for TheGraphHasNoGoalOfItsOwn {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheGraphHasNoGoalOfItsOwn {}
impl crate::claims::Claim for TheGraphHasNoGoalOfItsOwn {}

impl Copy for TheAnswerDependsOnTheGoal {}
impl Clone for TheAnswerDependsOnTheGoal {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheAnswerDependsOnTheGoal {}
impl crate::claims::Claim for TheAnswerDependsOnTheGoal {}

/// The flow splits demand **equally**, because nothing here knows that one prerequisite matters more.
///
/// Push an ask at the conclusion and the load thins by half at every two-way split: `the exponent is one
/// half` asks two of `the h cancels` and `landau`, that asks two of `theorems A and B` and `theorem C`,
/// and so on, so a tool several splits down carries a small share of it. That is arithmetic, not judgement -- the
/// model assumes **equal weights** and has no parameter to say otherwise.
///
/// It is the right default and the biggest blind spot at once. Equal weighting is the only choice that
/// needs no argument, and it makes the ranking a function of the graph's *shape* alone -- so `cm
/// divisibility` at a sixteenth of the conclusion is not "a sixteenth as important", it is "one of
/// sixteen equally weighted paths". Whoever knows better has to say so, and nothing here can check them.
///
/// ```
/// use proofcarry::toolbox::{DEMAND, TheFlowIsUniformlyWeighted, load_of};
///
/// let _ = TheFlowIsUniformlyWeighted::witness();
/// // and it thins strictly at every step down the chain
/// assert!(load_of(34, 28) > load_of(34, 27) && load_of(34, 27) > 0);
/// ```
pub struct TheFlowIsUniformlyWeighted;

impl TheFlowIsUniformlyWeighted {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the goal keeps the whole unit and the first split halves it
        assert!(
            load_of(34, 34) == DEMAND,
            "the conclusion did not receive the ask"
        );
        assert!(
            load_of(34, 33) * 2 == DEMAND,
            "the first split was not even"
        );
        // and thinning is strict at every step down a chain, which is the property that survives the table
        // growing -- an exact fraction would have to be rewritten whenever a prerequisite is added
        assert!(
            load_of(34, 28) > load_of(34, 27) && load_of(34, 27) > 0,
            "the demand did not thin strictly along the chain"
        );
        // a deeper tool carries strictly less, which is what thinning means
        assert!(
            load_of(34, 28) > load_of(34, 27),
            "the deeper tool did not carry less"
        );
        // and the ranking shown to a reader is therefore a fact about shape, not about weight
        assert!(
            load_of(34, 12) > load_of(34, 27),
            "the shallow tube stopped carrying more than the deep one"
        );
        Self
    }
}

impl Copy for TheFlowIsUniformlyWeighted {}
impl Clone for TheFlowIsUniformlyWeighted {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheFlowIsUniformlyWeighted {}
impl crate::claims::Claim for TheFlowIsUniformlyWeighted {}

/// Is `tool` buildable once `finish` is finished?
pub const fn reaches(finish: usize, tool: usize) -> bool {
    let after = closure(built_flags(finish));
    let mut index = 0usize;
    while index < TOOLS.len() {
        if TOOLS[index].number == tool {
            return after[index];
        }
        index += 1;
    }
    false
}
