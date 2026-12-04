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

// --- the analytic toolbox as a dependency graph ------------------------------------------------

use proofcarry::toolbox::{
    Have, TOOLS, TheFrontierIsWhatHasNothingMissing, frontier_size, is_blocked, is_built,
    is_partial, is_startable, on_the_frontier, reachable_after,
};

const FRONTIER: TheFrontierIsWhatHasNothingMissing = TheFrontierIsWhatHasNothingMissing::witness();

#[test]
fn the_toolbox_claim_evaluates_at_compile_time() {
    let _ = FRONTIER;
}

#[test]
fn the_table_is_the_document() {
    assert_eq!(
        TOOLS.len(),
        proofcarry::toolbox::COUNT,
        "the table and its named size disagree"
    );
    for (index, tool) in TOOLS.iter().enumerate() {
        assert_eq!(
            tool.number,
            index + 1,
            "the tools are not numbered in order"
        );
    }
    let whole = TOOLS.iter().filter(|tool| is_built(tool)).count();
    let part = TOOLS.iter().filter(|tool| is_partial(tool)).count();
    assert_eq!(
        (whole, part),
        (8, 19),
        "the state counts drifted from the document"
    );
}

#[test]
fn every_missing_tool_is_either_startable_or_waiting() {
    for tool in TOOLS.iter() {
        if is_built(tool) {
            assert!(!is_startable(tool));
            continue;
        }
        assert_ne!(
            is_startable(tool),
            is_blocked(tool),
            "{} is neither startable nor blocked",
            tool.name
        );
    }
    // and the frontier is the unstarted ones with nothing unmet -- which is now empty: node 7 was the last
    // root, so every unstarted tool waits on another one
    assert_eq!(frontier_size(), 0);
}

#[test]
fn the_leverage_moved_off_the_euler_product_when_it_was_built() {
    // it is on the map now, so it brings nothing further by being finished again
    assert_eq!(reachable_after(1), 0);
    // and limits now carries the most: it was a root with no outgoing edge at all
    // poisson was worth one while limits was unbuilt; with limits in hand it is worth three
    assert_eq!(reachable_after(18), 3);
    // limits is whole now too, so it buys nothing further by being finished again
    assert_eq!(reachable_after(10), 0);
    // contour is the biggest lever now that limits is whole: finishing it carries four tools
    assert_eq!(reachable_after(7), 4);
    // nothing outranks it, which is what the advice table is sorted by -- and the sweep covers the table,
    // not a number that was true when this was written
    let best = reachable_after(7);
    for tool in TOOLS {
        assert!(
            reachable_after(tool.number) <= best,
            "a tool unlocked more than the best lever, so the advice table needs rereading"
        );
    }
}

#[test]
fn the_roots_have_no_prerequisites() {
    let roots: Vec<usize> = TOOLS
        .iter()
        .filter(|tool| tool.needs.is_empty())
        .map(|tool| tool.number)
        .collect();
    for number in [1usize, 7, 10, 18] {
        assert!(
            roots.contains(&number),
            "tool {number} stopped being a root"
        );
    }
    // and a blocked tool always has at least one need: nothing else can block it
    for tool in TOOLS.iter().filter(|tool| is_blocked(tool)) {
        assert!(
            !tool.needs.is_empty(),
            "{} is blocked with nothing to wait on",
            tool.name
        );
    }
}

#[test]
fn the_states_are_the_three_this_table_allows() {
    for tool in TOOLS.iter() {
        let state = (is_built(tool), is_partial(tool), on_the_frontier(tool));
        let valid = state == (true, false, false)
            || state == (false, true, false)
            || state == (false, false, true)
            || (tool.have == Have::None && !on_the_frontier(tool));
        assert!(valid, "{} is in no state the table allows", tool.name);
    }
}

// --- the rate encoding, and the nodes it found ---------------------------------------------------

use proofcarry::rate::{Shape, TheRateChainIsOrderedInWindows, ordered_at, ordered_heights_below};
use proofcarry::toolbox::TheTwoErrorTermsAreJoinedOnlyByANode;

const WINDOWS: TheRateChainIsOrderedInWindows = TheRateChainIsOrderedInWindows::witness();
const JOIN: TheTwoErrorTermsAreJoinedOnlyByANode = TheTwoErrorTermsAreJoinedOnlyByANode::witness();

#[test]
fn the_rate_claims_evaluate_at_compile_time() {
    let _ = (WINDOWS, JOIN);
}

#[test]
fn the_rate_shapes_are_ordered_in_windows_not_eventually() {
    // a window where the whole chain is in order, and its neighbours where it is not
    assert!(ordered_at(64));
    assert!(!ordered_at(32));
    assert!(!ordered_at(128));
    // so most heights are not ordered even though the functions are
    assert!(ordered_heights_below(256) > 0);
    assert!(ordered_heights_below(256) < 256);
}

#[test]
fn the_two_error_terms_are_different_shapes() {
    // log T is seven bits at a height of 64; T^(1/2) is thirty-two
    assert_eq!(Shape::Log.bits(64), 7);
    assert_eq!(Shape::Root.bits(64), 32);
    // and the chain from nothing to the main term
    assert_eq!(Shape::Constant.bits(64), 0);
    assert_eq!(Shape::Linear.bits(64), 64);
}

#[test]
fn the_join_is_a_node_with_two_prerequisites() {
    // the two error terms are on the table and half-built
    assert!(proofcarry::toolbox::is_partial(
        TheTwoErrorTermsAreJoinedOnlyByANode::tool(22)
    ));
    assert!(proofcarry::toolbox::is_partial(
        TheTwoErrorTermsAreJoinedOnlyByANode::tool(23)
    ));
    // the explicit formula waits on exactly those two
    let join = TheTwoErrorTermsAreJoinedOnlyByANode::tool(24);
    assert_eq!(join.needs, &[22, 23, 10]);
    assert!(!proofcarry::toolbox::is_built(join));
    // and one side alone is not enough to reach it: each brings only itself
    assert_eq!(proofcarry::toolbox::reachable_after(22), 1);
    assert_eq!(proofcarry::toolbox::reachable_after(23), 1);
}

// --- the slime mold: demand pushed backwards through the needs edges ------------------------------

use proofcarry::toolbox::{
    DEMAND, TheCongestionMovedToTheL, TheFlowIsConserved, dead_tubes, heaviest_startable, load_of,
};

const CONSERVED: TheFlowIsConserved = TheFlowIsConserved::witness();
const CONGESTION: TheCongestionMovedToTheL = TheCongestionMovedToTheL::witness();

#[test]
fn the_flow_claims_evaluate_at_compile_time() {
    let _ = (CONSERVED, CONGESTION);
}

#[test]
fn demand_is_conserved_through_the_graph() {
    // the whole ask lands on the goal, and leaves an unbuilt tool through its needs
    assert_eq!(load_of(14, 14), DEMAND);
    assert_eq!(load_of(14, 1) + load_of(14, 11), load_of(14, 12));
    // a built tool absorbs: it receives and passes on nothing
    assert!(load_of(14, 11) > 0);
    assert_eq!(load_of(14, 5), 0);
}

#[test]
fn the_congestion_moved_to_the_l_function() {
    // the tube carrying the whole unit is startable now, because Euler landed
    assert_eq!(heaviest_startable(14), Some(12));
    assert_eq!(load_of(14, 12), DEMAND);
    // and the Euler product absorbs its share instead of passing it on
    assert_eq!(load_of(14, 1) * 2, load_of(14, 12));
}

#[test]
fn most_tubes_carry_nothing_and_would_die() {
    // the mold prunes everything off the goal's ancestry
    assert!(dead_tubes(14) > 10);
    // and a goal near a root prunes almost everything
    assert!(dead_tubes(7) > dead_tubes(14));
    // while the goal itself is never pruned
    assert!(load_of(14, 14) > 0);
}
