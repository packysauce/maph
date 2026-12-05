//! A toolbox is a graph: impls are edges, and the closure is quadratic in the declarations.

use proofcarry::toolbox::{
    AToolboxIsQuadraticInItsDeclarations, PresenceIsFreeAndAbsenceCostsATest,
    TheChainClosesToEveryPair, declared, leverage, number_of, observations,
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

/// The table is well-formed and every tool is in exactly one state.
///
/// It used to be called `the_table_is_the_document` and assert `(8, 21)`, a pair typed here that the document it
/// named had stopped stating. Nothing in this test reads that document, and nothing should: it is hand-written prose
/// whose tool rows are not keyed by tool number. That is why it holds no counts -- a count there can only go stale.
#[test]
fn the_table_is_well_formed() {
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
    // The counts used to be asserted against a pair typed here, which is a *memory* of a number rather than a check
    // of anything: the document stopped stating counts, and the pair went stale the moment a tool moved. What is
    // checkable is that every tool is in exactly one state, and that the states are read from the table.
    let mut seen = 0usize;
    for tool in TOOLS.iter() {
        let states = [
            is_built(tool),
            is_partial(tool),
            matches!(tool.have, Have::None),
            matches!(tool.have, Have::Refused),
        ];
        assert_eq!(
            states.iter().filter(|held| **held).count(),
            1,
            "a tool is in no state, or in two"
        );
        seen += 1;
    }
    assert_eq!(seen, TOOLS.len(), "the states were not all read");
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
    assert_eq!(reachable_after(number_of("euler product").unwrap()), 0);
    // and limits now carries the most: it was a root with no outgoing edge at all
    // poisson was worth one while limits was unbuilt; with limits in hand it is worth three
    assert_eq!(reachable_after(number_of("poisson").unwrap()), 3);
    // limits is whole now too, so it buys nothing further by being finished again
    assert_eq!(reachable_after(number_of("limits").unwrap()), 0);
    // contour is the biggest lever now that limits is whole: finishing it carries four tools
    assert_eq!(reachable_after(number_of("contour integral").unwrap()), 4);
    // nothing outranks it, which is what the advice table is sorted by -- and the sweep covers the table,
    // not a number that was true when this was written
    let best = reachable_after(number_of("contour integral").unwrap());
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
    // by name: the numbers are the sorted-name position, so a literal here means a different tool after a rename
    for name in ["euler product", "contour integral", "limits", "poisson"] {
        let number = number_of(name).expect("on the table");
        assert!(roots.contains(&number), "`{name}` stopped being a root");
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
        TheTwoErrorTermsAreJoinedOnlyByANode::tool(number_of("prime-counting error").unwrap())
    ));
    assert!(proofcarry::toolbox::is_partial(
        TheTwoErrorTermsAreJoinedOnlyByANode::tool(number_of("wobble S(T)").unwrap())
    ));
    // the explicit formula waits on exactly those two
    let join = TheTwoErrorTermsAreJoinedOnlyByANode::tool(number_of("explicit formula").unwrap());
    // by name: the numbers are the sorted-name position and move when a tool is added
    let counting = number_of("prime-counting error").unwrap();
    let wobble = number_of("wobble S(T)").unwrap();
    let limits = number_of("limits").unwrap();
    assert_eq!(join.needs, &[counting, wobble, limits]);
    assert!(!proofcarry::toolbox::is_built(join));
    // and one side alone is not enough to reach it: each brings only itself
    assert_eq!(
        proofcarry::toolbox::reachable_after(number_of("prime-counting error").unwrap()),
        1
    );
    assert_eq!(
        proofcarry::toolbox::reachable_after(number_of("wobble S(T)").unwrap()),
        1
    );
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
    // the whole ask lands on the goal, and an unbuilt tool passes on exactly what it holds
    let landau = number_of("landau").unwrap();
    let l_series = number_of("L(s, chi)").unwrap();
    assert_eq!(load_of(landau, landau), DEMAND);
    assert_eq!(
        load_of(landau, number_of("euler product").unwrap())
            + load_of(landau, number_of("kronecker and gauss").unwrap()),
        load_of(landau, l_series)
    );
    // a built tool absorbs: it receives and passes on nothing
    assert!(load_of(landau, number_of("kronecker and gauss").unwrap()) > 0);
    assert_eq!(
        load_of(landau, number_of("derivative operator").unwrap()),
        0
    );
}

#[test]
fn the_congestion_moved_to_the_l_function() {
    let landau = number_of("landau").unwrap();
    let l_series = number_of("L(s, chi)").unwrap();
    let euler = number_of("euler product").unwrap();
    let kronecker = number_of("kronecker and gauss").unwrap();
    // the tube carrying a share is startable now, because Euler landed
    assert_eq!(heaviest_startable(landau), Some(l_series));
    // the L-function carries the **whole** unit: Landau splits its ask in half, but the other half reaches the same
    // tube through the uniform conductor, which needs the L-function as well
    assert_eq!(load_of(landau, l_series), DEMAND);
    // and that whole unit is split between Euler and Kronecker, both of which are built and so absorb it
    assert_eq!(load_of(landau, euler), DEMAND / 2);
    assert_eq!(load_of(landau, kronecker), DEMAND / 2);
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
