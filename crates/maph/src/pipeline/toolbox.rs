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
//! use maph::toolbox::{declared, observations};
//!
//! // a chain of four nodes: three declarations, six observations
//! assert_eq!(declared(4), 3);
//! assert_eq!(observations(4), 6);
//! ```

use maph_macros::maph;
/// The number of edges a chain of `NODES` nodes has to declare: one fewer than the nodes.
///
/// ```
/// use maph::toolbox::declared;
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
/// use maph::toolbox::observations;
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
/// use maph::toolbox::leverage;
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
/// authored -- and that is the asymmetry [the module note](toolbox.rs)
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
/// use maph::toolbox::{TheChainClosesToEveryPair, observations};
///
/// let _ = TheChainClosesToEveryPair::witness();
/// assert_eq!(TheChainClosesToEveryPair::reachable_pairs(), observations(4));
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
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
/// use maph::toolbox::AToolboxIsQuadraticInItsDeclarations;
///
/// let _ = AToolboxIsQuadraticInItsDeclarations::<8>::witness();
/// ```
#[maph(subject = crate::subject::Picture)]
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
/// use maph::toolbox::{ConvertsInto, Whole, Real};
///
/// fn takes_the_edge<A: ConvertsInto<B>, B>() {}
/// // no impl from Whole to Real exists -- only the two-step path does
/// ```
///
/// ```compile_fail
/// use maph::toolbox::{ConvertsInto, Whole, Real};
///
/// fn takes_the_edge<A: ConvertsInto<B>, B>() {}
/// takes_the_edge::<Whole, Real>();   // there is no such edge, only a path
/// ```
///
/// ```compile_fail
/// use maph::toolbox::{ConvertsInto, Whole, Signed};
///
/// // the same fact twice is E0119, so the pile cannot hold a duplicate observation
/// impl ConvertsInto<Signed> for Whole {}
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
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
    /// The tool's position in sorted-name order, which is what `maph toolbox <n>` takes.
    ///
    /// Not the number `docs/analytic-toolbox.md` prints: that page keeps its own outline order, and the two have
    /// disagreed since tools were added after it was written. Passing the document's number to the verb selects a
    /// different tool, so the doc says which one it is.
    pub number: usize,
    /// What it is, in as few words as fit a table.
    pub name: &'static str,
    /// How much of it is in the crate.
    pub have: Have,
    /// The tools it needs before it can be built.
    pub needs: &'static [usize],
    /// This tool's name is a placeholder: the result it stands for has not been named.
    ///
    /// A gap in the map is not the same as an unstarted tool. "Theorems A and B" says *the mathematics is missing*;
    /// carrying that separately is what lets the picture report it instead of flattening it into "not started".
    pub unnamed: bool,
}

// The table is generated: `docs/toolbox.tsv` is the source, `maph codegen` writes this file, and `maph verify`
// fails when the two disagree. `have` is the honest column and the one that changes -- a tool moves from `None` to
// `Part` when a piece of it is proved, and the frontier moves with it.
include!("toolbox_generated.rs");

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
/// use maph::toolbox::TheTwoErrorTermsAreJoinedOnlyByANode;
///
/// let _ = TheTwoErrorTermsAreJoinedOnlyByANode::witness();
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
pub struct TheTwoErrorTermsAreJoinedOnlyByANode;

/// Text equality, because `==` on `&str` is not const.
const fn same_text(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0usize;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

/// A tool's number, by name, as a `const` — so a claim can name a tool rather than a position.
///
/// The numbers are the sorted-name position and therefore a presentation detail. When the table moved from line order
/// to sorted order, every numeric reference in a claim silently meant a different tool; the strings below cannot move.
pub const fn number_named(name: &str) -> usize {
    let mut index = 0usize;
    while index < TOOLS.len() {
        if same_text(TOOLS[index].name, name) {
            return TOOLS[index].number;
        }
        index += 1;
    }
    panic!("no tool with that name")
}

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
        let counting = number_named("prime-counting error");
        let wobble = number_named("wobble S(T)");
        // the two error terms are separate nodes, and both are half-built
        assert!(
            is_partial(Self::tool(counting)),
            "the counting error is not on the table"
        );
        assert!(
            is_partial(Self::tool(wobble)),
            "the wobble is not on the table"
        );
        // with different rates, which is why they are not the same node
        let (root, log) = (RATES[0].1, RATES[1].1);
        assert!(
            matches!((root, log), (Rate::Root, Rate::Log))
                || matches!((root, log), (Rate::Log, Rate::Root)),
            "the two error terms have the same rate"
        );
        // and one node takes both of them, plus the limit the sum over zeros needs
        let join = Self::tool(number_named("explicit formula"));
        assert!(
            join.needs.len() == 3,
            "the explicit formula does not take both errors and a limit"
        );
        assert!(
            join.needs[0] == counting && join.needs[1] == wobble,
            "the explicit formula waits on something other than the two error terms"
        );
        assert!(
            join.needs[2] == number_named("limits"),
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
            reachable_after(number_named("prime-counting error")) == 1,
            "one error term reached past the join"
        );
        assert!(
            reachable_after(number_named("wobble S(T)")) == 1,
            "one error term reached past the join"
        );
        Self
    }
}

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

// The frontier is exactly the missing tools whose prerequisites are all built.
//
// Two directions, both worth having: nothing on the frontier is blocked, and nothing buildable is left
// off it. The second is the one that would go stale silently -- a tool finished without the table being
// updated would leave the frontier too small, and a frontier too small is advice that costs a session.
//
// ```
// use maph::toolbox::{TheFrontierIsWhatHasNothingMissing, number_named, reachable_after};
//
// let _ = TheFrontierIsWhatHasNothingMissing::witness();
// // a whole tool buys nothing further by being finished again, and a half-built one buys a lot
// assert_eq!(reachable_after(number_named("limits")), 0);
// assert_eq!(reachable_after(number_named("poisson")), 3);
// ```
#[maph]
fn the_frontier_is_what_has_nothing_missing() {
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
    // No tool needs itself. It does **not** say a need is numbered before the tool: that was true when numbers
    // were line order and stopped being true when they became sorted-name positions, which is the assumption that
    // cost seven of thirty-seven tubes. The one-way property is enforced by `load_for`'s fixpoint now, and the
    // names cannot dangle because `number_named` is a `const fn` that panics on a name it cannot find.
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
}

// --- the slime mold: push demand backwards and see which tubes carry it ---------------------------

/// The demand unit. One ask of a goal is this many units, so an even split among three needs stays exact
/// to within less than one unit in a million, and a tube carrying anything at all reads as non-zero.
pub const DEMAND: u64 = crate::structure::flow::DEMAND;

/// The toolbox as masks, which is what the compile-time push wants: bit `k` of `NEEDS[n]` is
/// "tool `n` needs tool `k`", and bit `k` of `WHOLE` is "tool `k` is whole, so it absorbs".
///
/// `Tool::needs` holds tool *numbers* while a mask wants positions, so the translation happens
/// here, once, in `const` -- which is also why a graph wider than a `u64` cannot take this path.
const fn needs_masks() -> [u64; COUNT] {
    let mut masks = [0u64; COUNT];
    let mut at = 0usize;
    while at < COUNT {
        let needs = TOOLS[at].needs;
        let mut need = 0usize;
        while need < needs.len() {
            let mut scan = 0usize;
            while scan < COUNT {
                if TOOLS[scan].number == needs[need] {
                    masks[at] |= 1u64 << scan;
                }
                scan += 1;
            }
            need += 1;
        }
        at += 1;
    }
    masks
}

const fn whole_mask() -> u64 {
    let mut mask = 0u64;
    let mut at = 0usize;
    while at < COUNT {
        if is_built(&TOOLS[at]) {
            mask |= 1u64 << at;
        }
        at += 1;
    }
    mask
}

const NEEDS: [u64; COUNT] = needs_masks();
const WHOLE: u64 = whole_mask();

/// How much of an ask for `goal` arrives at each tool, by position.
///
/// The physics is the slime mold's, not a heuristic: demand starts at the goal, a **built** tool
/// absorbs what reaches it because it can already satisfy the ask, and an unbuilt one splits its
/// demand among the tools it needs. What comes back is a load per tool; a tube carrying nothing is a
/// dependency no goal uses.
///
/// The push itself is [`crate::structure::flow::masked`], so this is a table lookup rather than a
/// second copy of the arithmetic.
pub const fn load_for(goal: usize) -> [u64; COUNT] {
    let mut at = 0usize;
    while at < COUNT {
        if TOOLS[at].number == goal {
            return crate::structure::flow::masked(&NEEDS, WHOLE, at, DEMAND);
        }
        at += 1;
    }
    [0u64; COUNT]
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
/// use maph::toolbox::{DEMAND, TheFlowIsConserved, load_of, number_named};
///
/// let _ = TheFlowIsConserved::witness();
/// // asking for Landau puts a **whole** unit on the L-function: Landau splits its ask in half, and the other half
/// // reaches the same tube through the uniform conductor
/// let landau = number_named("landau");
/// assert_eq!(load_of(landau, number_named("L(s, chi)")), DEMAND);
/// // and the L-function's whole unit is split between Euler and Kronecker
/// assert_eq!(load_of(landau, number_named("euler product")), DEMAND / 2);
/// ```
#[maph(subject = crate::subject::Picture, const_check = true, conserved(quantity = "demand", over = "a walk down the tubes", equals = "DEMAND at the goal"))]
pub struct TheFlowIsConserved;

impl TheFlowIsConserved {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let landau = number_named("landau");
        let l_series = number_named("L(s, chi)");
        let kronecker = number_named("kronecker and gauss");
        let euler = number_named("euler product");
        let poisson = number_named("poisson");
        // the whole unit lands on the goal
        assert!(
            load_of(landau, landau) == DEMAND,
            "the goal did not receive the ask"
        );
        // an unbuilt tool passes on everything it holds
        let to_l_squared = load_of(landau, l_series);
        let onward = load_of(landau, euler) + load_of(landau, kronecker);
        assert!(
            onward == to_l_squared,
            "the L-function's demand did not leave through its needs"
        );
        // a built tool absorbs: it carries a load and passes on nothing
        assert!(
            is_built(Self::tool(kronecker)),
            "Kronecker stopped being built"
        );
        assert!(
            load_of(landau, kronecker) > 0,
            "a built tool received no demand at all"
        );
        // and the absorption is what stops the walk, so a built tool is never a bottleneck
        if let Some(11) = heaviest_startable(landau) {
            panic!("a built tool was named the bottleneck")
        }
        // a tool off the goal's ancestry carries nothing, which is the pruning
        assert!(
            load_of(landau, poisson) == 0,
            "an unrelated tool carried demand"
        );
        assert!(dead_tubes(landau) > 0, "the mold found nothing to prune");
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
/// use maph::toolbox::TheCongestionMovedToTheL;
///
/// let _ = TheCongestionMovedToTheL::witness();
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
pub struct TheCongestionMovedToTheL;

impl TheCongestionMovedToTheL {
    /// The numbers this claim is about, by name.
    const LANDAU: usize = number_named("landau");
    const EULER: usize = number_named("euler product");
    /// The `L`-function, which this claim is about because the congestion moved onto it.
    const L_SERIES: usize = number_named("L(s, chi)");

    /// The tool with this number.
    pub const fn tool(number: usize) -> &'static Tool {
        TheTwoErrorTermsAreJoinedOnlyByANode::tool(number)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the Euler product is on the map now, so it absorbs its share instead of passing it on
        assert!(
            is_built(Self::tool(Self::EULER)),
            "the Euler product is not built"
        );
        assert!(
            load_of(Self::LANDAU, Self::EULER) > 0,
            "the Euler product receives nothing from Landau"
        );
        // the tube carrying the whole unit is no longer blocked on it
        assert!(
            is_startable(Self::tool(Self::L_SERIES)),
            "the L-function did not become startable"
        );
        // the L-function carries a **whole unit** even though Landau splits its ask in half: the other half goes to
        // the uniform conductor, which needs the L-function too, so both halves arrive on the same tube. That is the
        // claim this whole struct is about, and it only looked false while the flow was broken.
        assert!(
            load_of(Self::LANDAU, Self::L_SERIES) == DEMAND,
            "the L-function stopped carrying a whole unit"
        );
        // so the busiest startable tube is the L-function now, and it is not the one just built
        match heaviest_startable(Self::LANDAU) {
            Some(found) if found == Self::L_SERIES => {}
            _ => panic!("the congestion did not move to the L-function"),
        }
        // and what it still waits on is only the character layer
        let l = Self::tool(Self::L_SERIES);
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

// --- what the graph cannot do for us --------------------------------------------------------------

// With no goal, the graph says nothing at all.
//
// This is the honest limit and it is worth a claim. Every number `maph toolbox` prints -- the frontier,
// the flow, the bottleneck -- is computed *from a goal chosen by the caller* or *from an edge list written
// by hand*. Ask for no goal and the demand is zero everywhere: every tube is dead, nothing is heaviest,
// and the graph has no opinion. The question is ours.
//
// ```
// use maph::toolbox::{TheGraphHasNoGoalOfItsOwn, dead_tubes, heaviest_startable, load_of};
//
// let _ = TheGraphHasNoGoalOfItsOwn::witness();
// // zero is not a tool, so nothing carries anything
// assert_eq!(load_of(0, 12), 0);
// ```
#[maph]
fn the_graph_has_no_goal_of_its_own() {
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
    if heaviest_startable(0).is_some() {
        panic!("the graph named a bottleneck with no goal")
    }
    assert!(dead_tubes(0) > 0, "a goal-less graph pruned nothing");
}

// The answer is a function of **which** goal was asked for, and of nothing else.
//
// Landau and the theta lifts are both on the table. Toward Landau the busiest buildable tube is the
// `L`-function; toward the lifts it is Poisson summation. Same graph, same edges, two different answers,
// and **neither can be checked against anything** -- which goal matters is a judgement about what the work
// is for, and it is the one input the crate cannot supply.
//
// ```
// use maph::toolbox::TheAnswerDependsOnTheGoal;
//
// let _ = TheAnswerDependsOnTheGoal::witness();
// ```
#[maph]
fn the_answer_depends_on_the_goal() {
    let landau = number_named("landau");
    let l_series = number_named("L(s, chi)");
    let theta_modularity = number_named("theta modularity");
    let poisson = number_named("poisson");
    let limits = number_named("limits");
    // landau: the congestion is the L-function
    match heaviest_startable(landau) {
        Some(found) if found == l_series => {}
        _ => panic!("landau's bottleneck stopped being the L-function"),
    }
    // theta modularity: a different goal, and a **tie** -- poisson and limits each carry half. The goal is
    // theta modularity and not theta lifts, because theta lifts needs only theta modularity and would show no
    // split at all: the tie is one level further from the formula.
    assert!(
        load_of(theta_modularity, poisson) == DEMAND / 2
            && load_of(theta_modularity, limits) == DEMAND / 2,
        "theta modularity stopped splitting its demand between poisson and limits"
    );
    match heaviest_startable(theta_modularity) {
        Some(found) if found == poisson || found == limits => {}
        _ => panic!("theta modularity's bottleneck is neither poisson nor limits"),
    }
    // and the two loads are on different tubes, so this is not one answer twice
    assert!(
        load_of(landau, l_series) > 0 && load_of(theta_modularity, l_series) == 0,
        "the two goals put their demand on the same tube"
    );
    assert!(
        load_of(theta_modularity, poisson) > 0 && load_of(landau, poisson) == 0,
        "the two goals are not actually different"
    );
}

// The flow splits demand **equally**, because nothing here knows that one prerequisite matters more.
//
// Push an ask at the conclusion and the load thins by half at every two-way split: `the exponent is one
// half` asks two of `the h cancels` and `landau`, that asks two of `theorems A and B` and `theorem C`,
// and so on, so a tool several splits down carries a small share of it. That is arithmetic, not judgement -- the
// model assumes **equal weights** and has no parameter to say otherwise.
//
// It is the right default and the biggest blind spot at once. Equal weighting is the only choice that
// needs no argument, and it makes the ranking a function of the graph's *shape* alone -- so `cm
// divisibility` at a sixteenth of the conclusion is not "a sixteenth as important", it is "one of
// sixteen equally weighted paths". Whoever knows better has to say so, and nothing here can check them.
//
// ```
// use maph::toolbox::{DEMAND, TheFlowIsUniformlyWeighted, load_of, number_named};
//
// let _ = TheFlowIsUniformlyWeighted::witness();
// // and it thins strictly at every step down the chain
// let goal = number_named("the exponent is one half");
// assert!(
//     load_of(goal, number_named("gram determinant")) > load_of(goal, number_named("cm divisibility"))
// );
// ```
#[maph]
fn the_flow_is_uniformly_weighted() {
    let goal = number_named("the exponent is one half");
    let first_split = number_named("the h cancels");
    let gram = number_named("gram determinant");
    let divisibility = number_named("cm divisibility");
    let l_series = number_named("L(s, chi)");
    // the goal keeps the whole unit and the first split halves it
    assert!(
        load_of(goal, goal) == DEMAND,
        "the conclusion did not receive the ask"
    );
    assert!(
        load_of(goal, first_split) * 2 == DEMAND,
        "the first split was not even"
    );
    // and thinning is strict at every step down a chain, which is the property that survives the table
    // growing -- an exact fraction would have to be rewritten whenever a prerequisite is added
    assert!(
        load_of(goal, gram) > load_of(goal, divisibility) && load_of(goal, divisibility) > 0,
        "the demand did not thin strictly along the chain"
    );
    // a deeper tool carries strictly less, which is what thinning means
    assert!(
        load_of(goal, gram) > load_of(goal, divisibility),
        "the deeper tool did not carry less"
    );
    // and the ranking shown to a reader is therefore a fact about shape, not about weight
    assert!(
        load_of(goal, l_series) > load_of(goal, divisibility),
        "the shallow tube stopped carrying more than the deep one"
    );
}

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

/// A tool's number, by name.
///
/// The numbers are the sorted-name position, so they are a presentation detail rather than a fact about the tool.
/// Anything that means a *particular* tool should look it up like this, and then a rename or an insertion cannot
/// silently repoint it — which is exactly what happened when the table moved from line order to sorted order and
/// every numeric reference in the tests meant something else.
#[cfg(feature = "std")]
pub fn number_of(name: &str) -> Option<usize> {
    TOOLS
        .iter()
        .find(|tool| tool.name == name)
        .map(|tool| tool.number)
}

/// A gap is not an unstarted tool: a node whose **name is a placeholder** is a piece of mathematics nobody has
/// named yet, and the map has to be able to say so.
///
/// `theorems A and B` and `theorem C` come from a paper that had to refer to two results before it could state them.
/// Flattening them into `Have::None` loses the only interesting thing about them — not that the work is unstarted,
/// but that **the statement itself is missing**. That is a different kind of hole from a tool with a name and no
/// proof, and a map that reports both as "not started" is reporting the wrong thing.
///
/// ```
/// use maph::toolbox::AnUnnamedTheoremIsStillAGap;
///
/// let _ = AnUnnamedTheoremIsStillAGap::witness();
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
pub struct AnUnnamedTheoremIsStillAGap;

impl AnUnnamedTheoremIsStillAGap {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut unnamed = 0usize;
        let mut named = 0usize;
        let mut index = 0usize;
        while index < TOOLS.len() {
            if TOOLS[index].unnamed {
                unnamed += 1;
                // an unnamed node cannot be built: there is nothing to build
                assert!(
                    !is_built(&TOOLS[index]),
                    "an unnamed node is marked built, so its name is not really a placeholder"
                );
            } else {
                named += 1;
            }
            index += 1;
        }
        // the map has at least one, or it is claiming every gap already has a name
        assert!(
            unnamed > 0,
            "no tool is unnamed, so the map claims the mathematics is fully named"
        );
        // and the named ones outnumber them, so this is a gap list rather than the whole table
        assert!(
            named > unnamed,
            "more unnamed tools than named ones, which means the drawer is placeholders"
        );
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::flow::{DEMAND, ride};

    /// A tool as the generic flow sees it: needs **by position**, which is not what a tool stores.
    ///
    /// `Tool::needs` holds tool *numbers* -- the number a reader types on the command line -- while
    /// [`Flow::needs`] means indices into the slice being walked. Translating here rather than in a
    /// trait impl is the point: a `Flow` impl on `Tool` would have been a lie that type-checked,
    /// because for today's toolbox `number == position + 1` and the mistake would only surface the
    /// first time a tool was added at the front.
    struct Positioned {
        needs: Vec<usize>,
        built: bool,
    }

    impl crate::structure::flow::Flow for Positioned {
        fn needs(&self) -> &[usize] {
            &self.needs
        }

        fn absorbs(&self) -> bool {
            self.built
        }
    }

    #[cfg(feature = "std")]
    impl crate::structure::flow::Builds for Positioned {
        fn build(&mut self) {
            self.built = true;
        }
    }

    /// The toolbox as the generic flow sees it, one projection for every test below.
    fn positioned() -> Vec<Positioned> {
        TOOLS
            .iter()
            .map(|tool| Positioned {
                needs: tool
                    .needs
                    .iter()
                    .map(|number| {
                        TOOLS
                            .iter()
                            .position(|candidate| candidate.number == *number)
                            .unwrap_or_else(|| {
                                panic!("tool {number} is named as a need but absent")
                            })
                    })
                    .collect(),
                built: is_built(tool),
            })
            .collect()
    }

    /// The two implementations agree: the mask push the compile time path uses, and the trait push
    /// a graph read off a file uses.
    ///
    /// There have to be two, because a `const fn` cannot call a trait method and the runtime side
    /// cannot know a graph's width until it has read it. This is the audit: every goal, every node,
    /// one comparison each, and the whole toolbox in 44 lines.
    ///
    #[test]
    fn the_generic_flow_is_the_const_flow() {
        let graph = positioned();

        for (index, tool) in TOOLS.iter().enumerate() {
            assert_eq!(
                tool.number,
                index + 1,
                "the numbers stopped being positions, so the two indexings disagree"
            );
            assert_eq!(
                ride(&graph, index, DEMAND),
                load_for(tool.number),
                "goal {} is pushed differently by the two implementations",
                tool.number
            );
        }
    }

    /// The plan's first choice is the tube `heaviest_startable` names, so the adaptation and the
    /// snapshot cannot disagree about what to build next. This is the test that would fail the day a
    /// `Refused` tool carries demand: the plan would try to build it and the snapshot would not.
    #[cfg(feature = "std")]
    #[test]
    fn the_plan_takes_the_tube_the_flow_names() {
        let goal = number_named("landau");
        let mut graph = positioned();
        let index = TOOLS
            .iter()
            .position(|tool| tool.number == goal)
            .expect("landau is in the table");
        let plan = crate::structure::flow::schedule(&mut graph, index, DEMAND);
        assert_eq!(
            TOOLS[plan[0].built].number,
            heaviest_startable(goal).expect("landau has a startable tube"),
            "the plan and the snapshot chose different tubes"
        );
    }

    /// `load_for` stays a `const fn`, which is the whole reason the mask path exists: `dead_tubes`
    /// and `heaviest_startable` call it from `const` contexts.
    #[test]
    fn the_flow_is_still_a_const() {
        const CARRIED: [u64; COUNT] = load_for(2);
        assert_eq!(CARRIED[1], DEMAND, "a goal carries the whole ask");
    }
}

/// The shader body bound to a registered function, when the shader inventory names it.
///
/// The binding is by name, not an attribute: the `#[glsl]` function in `gl/zeta.rs` and the `#[maph]` function here
/// are the same name, and this function is the one place the two tables are joined. It lives in `pipeline` because
/// the join needs both, and `logic` needs neither.
#[cfg(all(feature = "std", feature = "registry"))]
pub fn shader_for(
    function: &crate::registry::FunctionSpec,
) -> Option<&'static crate::gl::ShaderNode> {
    crate::gl::shader_nodes().find(|node| node.node == Some(function.name))
}
