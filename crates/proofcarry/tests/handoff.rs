//! The round trip: structure comes home, values are spent, and a folded loop is refused.

use proofcarry::handoff::{
    AHandoffIsExactBelowTheMantissa, AReEvaluationIsExact, Currency,
    OnlyTheSameLoopCountMayComeBack, TheHandoffCarriesStructureAndSpendsValues, carries_both_ways,
    exactly_representable_up_to, may_replace, spacing,
};

const SPLIT: TheHandoffCarriesStructureAndSpendsValues =
    TheHandoffCarriesStructureAndSpendsValues::witness();
const EXACT: AReEvaluationIsExact = AReEvaluationIsExact::witness();
const GUARD: OnlyTheSameLoopCountMayComeBack = OnlyTheSameLoopCountMayComeBack::witness();
const MANTISSA: AHandoffIsExactBelowTheMantissa<24> =
    AHandoffIsExactBelowTheMantissa::<24>::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (SPLIT, EXACT, GUARD, MANTISSA);
}

#[test]
fn the_structure_comes_home_and_the_value_does_not() {
    assert!(carries_both_ways(Currency::Structure));
    assert!(!carries_both_ways(Currency::Value));
}

#[test]
fn the_spent_value_loses_a_bounded_amount() {
    // f32 is exact to sixteen million and skips every other integer after
    assert_eq!(exactly_representable_up_to(24), 16_777_216);
    assert_eq!(spacing(23, 24), 1);
    assert_eq!(spacing(24, 24), 2);
    // each exponent past the line doubles the gap
    assert_eq!(spacing(25, 24), 4);
    assert_eq!(spacing(26, 24), 8);
    // f64 is exact to nine quadrillion
    assert_eq!(exactly_representable_up_to(53), 9_007_199_254_740_992);
    assert_eq!(spacing(53, 53), 2);
}

#[test]
fn a_fold_outside_a_loop_is_allowed_and_a_fold_inside_one_is_not() {
    // a chain shortened: no loops before, none after, so the proof is intact
    assert!(may_replace(4, 3, 3, 2));
    assert!(may_replace(6, 5, 4, 3));
    // a loop closed: the obligation is gone
    assert!(!may_replace(3, 3, 2, 1));
    assert!(!may_replace(6, 9, 5, 7));
    // a tree that comes back dangling is refused outright
    assert!(!may_replace(4, 3, 4, 0));
}

#[test]
fn the_guard_reads_loops_not_node_counts() {
    for before in 2..=8usize {
        for edges in (before - 1)..=(before + 4) {
            for after in 1..=8usize {
                for kept in 0..=(after + 3) {
                    let allowed = may_replace(before, edges, after, kept);
                    // whatever the numbers, a refusal always means fewer loops
                    if !allowed && after >= 1 && kept + 1 >= after {
                        assert!(
                            proofcarry::graph::loops(after, kept)
                                < proofcarry::graph::loops(before, edges),
                            "a refusal that did not come from the loop count"
                        );
                    }
                }
            }
        }
    }
}
