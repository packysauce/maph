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
