//! A toolbox is a graph: impls are edges, and the closure is quadratic in the declarations.

use proofcarry::toolbox::{
    AToolboxIsQuadraticInItsDeclarations, PresenceIsFreeAndAbsenceCostsATest,
    TheChainClosesToEveryPair, declared, leverage, observations,
};

const CHAIN: TheChainClosesToEveryPair = TheChainClosesToEveryPair::witness();
const QUADRATIC: AToolboxIsQuadraticInItsDeclarations<8> =
    AToolboxIsQuadraticInItsDeclarations::<8>::witness();
const SMALL: AToolboxIsQuadraticInItsDeclarations<2> =
    AToolboxIsQuadraticInItsDeclarations::<2>::witness();
const ASYMMETRY: PresenceIsFreeAndAbsenceCostsATest = PresenceIsFreeAndAbsenceCostsATest::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (CHAIN, QUADRATIC, SMALL, ASYMMETRY);
}

#[test]
fn one_declaration_per_node_and_a_triangle_of_observations() {
    for nodes in 1..=16usize {
        assert_eq!(declared(nodes), nodes - 1);
        assert_eq!(observations(nodes), nodes * (nodes - 1) / 2);
        assert_eq!(leverage(nodes), nodes / 2);
    }
    // the leverage is the node count over two, so it doubles when the toolbox does
    assert_eq!(leverage(4), 2);
    assert_eq!(leverage(8), 4);
    assert_eq!(leverage(16), 8);
}

#[test]
fn the_chain_reaches_every_pair_at_or_below_it() {
    // four nodes, six ordered pairs, and each one has exactly one path
    assert_eq!(TheChainClosesToEveryPair::reachable_pairs(), 6);
    for from in 0..4usize {
        for to in 0..4usize {
            if from == to {
                continue;
            }
            // down the chain is a path; up it is not
            assert_eq!(
                TheChainClosesToEveryPair::reaches(from, to),
                from < to,
                "the path direction came out wrong"
            );
        }
    }
}

#[test]
fn the_pile_is_quadratic_and_the_audit_is_not() {
    // eight nodes: seven lines to read, twenty-eight observations for free
    assert_eq!(declared(8), 7);
    assert_eq!(observations(8), 28);
    // and the growth per node is linear, which is the whole claim
    assert_eq!(observations(8) - observations(7), 7);
    assert_eq!(declared(8) - declared(7), 1);
}
