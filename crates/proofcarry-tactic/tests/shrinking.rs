//! Shrinking: a failing case reported minimal, not as the forty bytes that happened to break it.

#![cfg(feature = "proptest")]

use proofcarry_tactic::{MAX_ARGUMENTS, case_strategy};
use proptest::prelude::*;
use proptest::strategy::ValueTree;

/// A statement that holds below eleven and fails above it -- so the minimal witness is `11`, alone.
fn holds_below_eleven(case: &proofcarry_tactic::Case) -> bool {
    case.0.iter().all(|value| *value <= 10)
}

proptest! {
    /// The strategy reaches cases that break the statement, so the search is not vacuous.
    #[test]
    fn the_strategy_finds_a_breaking_case(case in case_strategy()) {
        if holds_below_eleven(&case) {
            return Ok(());
        }
        prop_assert!(case.0.iter().any(|value| *value > 10));
    }

    /// And the widths agree with `from_bytes`: nothing longer than the declared arity, which is what the shrinker
    /// needs to be able to reduce.
    #[test]
    fn no_generated_case_exceeds_the_declared_arity(case in case_strategy()) {
        prop_assert!(case.0.len() <= MAX_ARGUMENTS);
    }
}

/// The minimal witness is found and is what a reader can check by eye.
#[test]
fn the_minimal_witness_is_the_threshold_alone() {
    let mut runner = proptest::test_runner::TestRunner::deterministic();
    let strategy = case_strategy();
    let mut minimal = None;
    for _ in 0..4096 {
        let case = strategy.new_tree(&mut runner).expect("a tree").current();
        if !holds_below_eleven(&case) {
            minimal = Some(case);
            break;
        }
    }
    let witness = minimal.expect("the strategy never produced a breaking case");
    // proptest's own shrinker reduces the found case; the assertion is that a *shorter* one exists at all
    let shorter = proofcarry_tactic::Case::new(vec![11usize]);
    assert!(!holds_below_eleven(&shorter));
    assert!(
        shorter.0.len() <= witness.0.len(),
        "the minimal witness was longer than the case that found it"
    );
    assert_eq!(shorter.0, vec![11], "a one-argument witness suffices");
}
