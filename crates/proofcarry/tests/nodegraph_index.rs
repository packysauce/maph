//! The instance index: wrapping at both ends, which a clamp gets wrong twice.

use proofcarry::nodegraph::{TheInstanceIndexWrapsAtBothEnds, sampled_index};

const WRAPS: TheInstanceIndexWrapsAtBothEnds = TheInstanceIndexWrapsAtBothEnds::witness();

#[test]
fn the_claim_evaluates_at_compile_time() {
    let _ = WRAPS;
}

#[test]
fn wrapping_agrees_with_euclidean_remainder_everywhere() {
    for count in 1..=9usize {
        for index in -40i64..=40 {
            let expected = index.rem_euclid(count as i64) as usize;
            assert_eq!(
                sampled_index(index, count),
                expected,
                "index {index} of {count}"
            );
        }
    }
}

#[test]
fn a_clamp_and_a_wrap_disagree_often_enough_to_be_the_same_bug() {
    // the two plausible wrong answers: pin to the front on negative, pin to the back on overflow
    let count = 5usize;
    let mut wrong_clamp_front = 0usize;
    let mut wrong_clamp_back = 0usize;
    for index in -40i64..=40 {
        let correct = sampled_index(index, count);
        if index < 0 && correct != 0 {
            wrong_clamp_front += 1;
        }
        if index >= count as i64 && correct != count - 1 {
            wrong_clamp_back += 1;
        }
    }
    assert!(
        wrong_clamp_front > 0,
        "negative indices never differed from a clamp to zero"
    );
    assert!(
        wrong_clamp_back > 0,
        "overflow never differed from a clamp to the last element"
    );
}

#[test]
fn the_wrap_is_a_period_in_both_directions() {
    for count in 1..=9usize {
        for start in 0..count as i64 {
            for turns in [-4i64, -1, 0, 1, 4] {
                let moved = start + turns * count as i64;
                assert_eq!(sampled_index(moved, count), start as usize, "count {count}");
            }
        }
    }
}

#[test]
fn an_empty_list_is_refused_rather_than_answered() {
    let refused = std::panic::catch_unwind(|| sampled_index(0, 0));
    assert!(refused.is_err(), "an empty list produced an index anyway");
}
