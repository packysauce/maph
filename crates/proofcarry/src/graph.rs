//! Values as nodes, transformations as edges, and the two numbers a graph knows that a tree does not.
//!
//! # The shape
//!
//! A proof written as a tree repeats shared work: every use of a premise is another leaf. Written as
//! a **graph**, a premise is one node with several outgoing edges, and the question "is this the same
//! fact?" becomes "is this the same node?" -- which is a graph question and not a tree question.
//!
//! ```text
//!   node   a value in a context            a position
//!   edge   a transformation                a typestate traversal
//!   path   a proof                         a composition of traversals
//!   loop   a consistency obligation        a check that the paths agree
//! ```
//!
//! # The first number: how many loops
//!
//! For one connected component,
//!
//! ```text
//!   loops  =  E - V + 1
//! ```
//!
//! which is the first Betti number and needs no geometry. A tree has `E = V - 1`, so it has **no
//! loops** and every fact is proved exactly once. Every extra edge is a loop, and **[`a loop is an
//! obligation`](ATreeProvesOnceAndEachLoopOwesACheck)**: you must show that going round it returns
//! you to the same node. So a graph does not make a proof cheaper. It makes it *shorter and more
//! checked*, and `E - V + 1` is the exchange rate between the two.
//!
//! # The second number: whether the loops close
//!
//! A loop is only an obligation if it might fail. If every composition of edges depended only on the
//! endpoints, the graph would be **flat** and the obligations would all be free. [`crate::planes`] is
//! the cheapest graph that is not flat:
//!
//! ```text
//!   Yz * Zx * Xy  =  -1          one way round the triangle
//!   Yz * Xy * Zx  =  +1          the other way
//! ```
//!
//! Same three nodes, same three edges, two answers differing by a sign. That sign is the **curvature**
//! of the graph, in exactly the sense that a cone's holonomy is the curvature of a surface: walking a
//! loop and coming back turned. And it is the same [`crate::quaternion::Flip::Plane`] the cone's odd
//! order carries, because both are the same minus.
//!
//! **Non-commutativity is the curvature of a typestate graph.** A commutative graph has every loop
//! product equal to the identity and proves its paths once; the quaternions are off by one sign, which
//! is as close to flat as a curved graph can be.
//!
//! ```
//! use proofcarry::graph::{ATreeProvesOnceAndEachLoopOwesACheck, loops};
//!
//! let _ = ATreeProvesOnceAndEachLoopOwesACheck::<4, 3>::witness();
//! // a tree has no loops, and a square has one
//! assert_eq!(loops(4, 3), 0);
//! assert_eq!(loops(4, 4), 1);
//! ```

use crate::planes::Signed;

/// The number of independent loops in one connected component: `E - V + 1`, and never negative.
///
/// ```
/// use proofcarry::graph::loops;
///
/// assert_eq!(loops(1, 0), 0);    // a single node, no edges
/// assert_eq!(loops(3, 2), 0);    // a path
/// assert_eq!(loops(3, 3), 1);    // the triangle we will curve
/// assert_eq!(loops(5, 9), 5);
/// ```
pub const fn loops(nodes: usize, edges: usize) -> usize {
    assert!(nodes >= 1, "a component has at least one node");
    assert!(
        edges + 1 >= nodes,
        "a connected graph needs at least one fewer edge than nodes"
    );
    edges + 1 - nodes
}

/// A tree proves once; a graph owes one check per loop.
///
/// The loop count is the count of obligations, and it is the same number: `E - V + 1`. Nothing is
/// claimed about *whether* the checks pass -- [`ThePlaneTriangleIsCurvedByOneSign`] is the case where
/// one does not -- only that a graph with loops has to answer for them.
///
/// ```
/// use proofcarry::graph::ATreeProvesOnceAndEachLoopOwesACheck;
///
/// let _ = ATreeProvesOnceAndEachLoopOwesACheck::<6, 9>::witness();
/// ```
pub struct ATreeProvesOnceAndEachLoopOwesACheck<const NODES: usize, const EDGES: usize>;

impl<const NODES: usize, const EDGES: usize> ATreeProvesOnceAndEachLoopOwesACheck<NODES, EDGES> {
    /// The obligations this shape owes.
    pub const fn obligations() -> usize {
        loops(NODES, EDGES)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(NODES >= 1, "a component has at least one node");
        // a tree is exactly the shape with no obligations
        if EDGES + 1 == NODES {
            assert!(Self::obligations() == 0, "a tree owed a loop check");
        }
        // and every edge past the tree is one more obligation, no more and no fewer
        assert!(
            Self::obligations() == EDGES - (NODES - 1),
            "the obligation count was not the number of edges past a tree"
        );
        // taking an edge away never adds an obligation
        if EDGES >= NODES {
            assert!(
                loops(NODES, EDGES - 1) < Self::obligations(),
                "removing an edge did not remove an obligation"
            );
        }
        Self
    }
}

/// The plane triangle's loop product is `-1` one way round and `+1` the other: the graph is curved.
///
/// Three nodes, three edges, **one** loop -- and it does not close flat. That sign is the curvature,
/// and it is the smallest nonzero one there is. It is also why `i * j` and `j * i` cannot be the same
/// type: they are two paths between the same endpoints, and they disagree by exactly the loop product.
///
/// ```
/// use proofcarry::graph::ThePlaneTriangleIsCurvedByOneSign;
///
/// let _ = ThePlaneTriangleIsCurvedByOneSign::witness();
/// ```
pub struct ThePlaneTriangleIsCurvedByOneSign;

impl ThePlaneTriangleIsCurvedByOneSign {
    /// The loop product one way round.
    pub const fn one_way() -> crate::quaternion::Quaternion {
        crate::planes::Yz::UNIT
            .mul(&crate::planes::Zx::UNIT)
            .mul(&crate::planes::Xy::UNIT)
    }

    /// The loop product the other way.
    pub const fn the_other_way() -> crate::quaternion::Quaternion {
        crate::planes::Yz::UNIT
            .mul(&crate::planes::Xy::UNIT)
            .mul(&crate::planes::Zx::UNIT)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // three nodes and three edges, so exactly one loop
        assert!(loops(3, 3) == 1, "the triangle did not have one loop");
        let one_way = Self::one_way();
        let the_other_way = Self::the_other_way();
        // the loop products are the two values of the real line, and they are not the same
        assert!(
            one_way.same_value(&crate::quaternion::Quaternion::one().negate_all()),
            "one way round the triangle was not minus one"
        );
        assert!(
            the_other_way.same_value(&crate::quaternion::Quaternion::one()),
            "the other way round the triangle was not plus one"
        );
        assert!(
            !one_way.same_value(&the_other_way),
            "the loop closed flat, so the graph was commutative after all"
        );
        // the curvature is real and not a plane: both products land on the line
        assert!(one_way.is_real() && the_other_way.is_real());
        // and the difference is exactly one sign, which is the smallest non-zero curvature there is
        assert!(
            one_way.norm_squared().magnitude().numerator()
                == the_other_way.norm_squared().magnitude().numerator(),
            "the two orientations had different magnitudes"
        );
        Self
    }
}

impl<const NODES: usize, const EDGES: usize> Copy
    for ATreeProvesOnceAndEachLoopOwesACheck<NODES, EDGES>
{
}
impl<const NODES: usize, const EDGES: usize> Clone
    for ATreeProvesOnceAndEachLoopOwesACheck<NODES, EDGES>
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<const NODES: usize, const EDGES: usize> crate::claims::sealed::Sealed
    for ATreeProvesOnceAndEachLoopOwesACheck<NODES, EDGES>
{
}
impl<const NODES: usize, const EDGES: usize> crate::claims::Claim
    for ATreeProvesOnceAndEachLoopOwesACheck<NODES, EDGES>
{
}

impl Copy for ThePlaneTriangleIsCurvedByOneSign {}
impl Clone for ThePlaneTriangleIsCurvedByOneSign {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ThePlaneTriangleIsCurvedByOneSign {}
impl crate::claims::Claim for ThePlaneTriangleIsCurvedByOneSign {}
