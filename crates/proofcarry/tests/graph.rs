//! A graph owes one check per loop, and the plane triangle's loop does not close flat.

use proofcarry::graph::{
    ATreeProvesOnceAndEachLoopOwesACheck, ThePlaneTriangleIsCurvedByOneSign, loops,
};
use proofcarry::quaternion::Quaternion;

const TREE: ATreeProvesOnceAndEachLoopOwesACheck<4, 3> =
    ATreeProvesOnceAndEachLoopOwesACheck::<4, 3>::witness();
const SQUARE: ATreeProvesOnceAndEachLoopOwesACheck<4, 4> =
    ATreeProvesOnceAndEachLoopOwesACheck::<4, 4>::witness();
const DENSE: ATreeProvesOnceAndEachLoopOwesACheck<6, 9> =
    ATreeProvesOnceAndEachLoopOwesACheck::<6, 9>::witness();
const SINGLE: ATreeProvesOnceAndEachLoopOwesACheck<1, 0> =
    ATreeProvesOnceAndEachLoopOwesACheck::<1, 0>::witness();
const CURVED: ThePlaneTriangleIsCurvedByOneSign = ThePlaneTriangleIsCurvedByOneSign::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (TREE, SQUARE, DENSE, SINGLE, CURVED);
}

#[test]
fn the_loop_count_is_edges_minus_nodes_plus_one() {
    assert_eq!(loops(1, 0), 0);
    assert_eq!(loops(2, 1), 0);
    assert_eq!(loops(4, 3), 0);
    assert_eq!(loops(4, 4), 1);
    assert_eq!(loops(3, 3), 1);
    assert_eq!(loops(6, 9), 4);
    // a tree owes nothing, and every edge past one is one more obligation
    for nodes in 1..=8usize {
        assert_eq!(loops(nodes, nodes - 1), 0);
        for extra in 0..4usize {
            assert_eq!(loops(nodes, nodes - 1 + extra), extra);
        }
    }
}

#[test]
fn the_obligations_are_the_sum_of_two_trees() {
    // two spanning trees sharing an edge: nine edges over six nodes is four obligations
    assert_eq!(
        ATreeProvesOnceAndEachLoopOwesACheck::<6, 9>::obligations(),
        4
    );
    assert_eq!(
        ATreeProvesOnceAndEachLoopOwesACheck::<4, 3>::obligations(),
        0
    );
}

#[test]
fn the_plane_triangles_loop_is_minus_one() {
    // i * j * k = -1, and i * k * j = +1
    assert!(
        ThePlaneTriangleIsCurvedByOneSign::one_way().same_value(&Quaternion::one().negate_all())
    );
    assert!(ThePlaneTriangleIsCurvedByOneSign::the_other_way().same_value(&Quaternion::one()));
    // both products are real, so the curvature is a sign and not a plane
    assert!(ThePlaneTriangleIsCurvedByOneSign::one_way().is_real());
    assert!(ThePlaneTriangleIsCurvedByOneSign::the_other_way().is_real());
    // and they differ, which is the whole reason the order of i and j matters
    assert!(
        !ThePlaneTriangleIsCurvedByOneSign::one_way()
            .same_value(&ThePlaneTriangleIsCurvedByOneSign::the_other_way())
    );
}
