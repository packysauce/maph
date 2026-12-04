//! epsilons and N: the definition, counted, with the witness handed over.

use proofcarry::converge::{
    ABOVE_ONE, ADroppedTermChangesNothing, ALTERNATING, AlternatingNeverSettles,
    NEGATED_RECIPROCAL, RECIPROCAL, Scale, Target, TheConstantSequenceConverges,
    TheReciprocalBeatsEveryEpsilon, TheSqueezeHolds, TwoLimitsAgree, converges, settle, within,
};

const CONSTANT: TheConstantSequenceConverges = TheConstantSequenceConverges::witness();
const RECIPROCAL_CLAIM: TheReciprocalBeatsEveryEpsilon = TheReciprocalBeatsEveryEpsilon::witness();
const ALTERNATING_CLAIM: AlternatingNeverSettles = AlternatingNeverSettles::witness();
const CROPPING: ADroppedTermChangesNothing = ADroppedTermChangesNothing::witness();
const SQUEEZE: TheSqueezeHolds = TheSqueezeHolds::witness();
const UNIQUE: TwoLimitsAgree = TwoLimitsAgree::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (
        CONSTANT,
        RECIPROCAL_CLAIM,
        ALTERNATING_CLAIM,
        CROPPING,
        SQUEEZE,
        UNIQUE,
    );
}

#[test]
fn the_witness_is_the_whole_tail_and_not_merely_a_term() {
    // the bound is one past the last failure, so every term from it on really does qualify
    for k in 1..=8i64 {
        let bound = converges(RECIPROCAL, Target::ZERO, k).expect("1/n converges to zero");
        for n in bound..=10 {
            assert!(
                within(RECIPROCAL.values[n - 1], RECIPROCAL.scale, Target::ZERO, k),
                "term {n} at k {k} was not inside the band"
            );
        }
        // and one below the bound really does fail, or the bound was not the smallest
        if bound > 1 {
            assert!(
                !within(
                    RECIPROCAL.values[bound - 2],
                    RECIPROCAL.scale,
                    Target::ZERO,
                    k
                ),
                "term {} at k {k} was inside the band, so the bound was late",
                bound - 1
            );
        }
    }
}

#[test]
fn the_band_shrinks_monotonically_with_k() {
    let mut previous = 0usize;
    for k in 1..=8i64 {
        let bound = converges(RECIPROCAL, Target::ZERO, k).expect("converges");
        assert!(
            bound >= previous,
            "a smaller epsilon settled sooner, which cannot be"
        );
        previous = bound;
    }
}

#[test]
fn the_reciprocal_is_exactly_one_over_n() {
    for n in 1..=10usize {
        assert_eq!(RECIPROCAL.values[n - 1] * n as i64, RECIPROCAL.scale);
        assert_eq!(NEGATED_RECIPROCAL.values[n - 1], -RECIPROCAL.values[n - 1]);
    }
    for n in 1..=10usize {
        assert_eq!(
            ABOVE_ONE.values[n - 1],
            ABOVE_ONE.scale + RECIPROCAL.values[n - 1]
        );
    }
}

#[test]
fn alternating_has_no_rate_at_all() {
    for k in 1..=6i64 {
        assert!(
            converges(ALTERNATING, Target::ZERO, k).is_none(),
            "alternating claimed to converge to zero at k={k}"
        );
    }
}

#[test]
fn settle_is_the_same_function_under_another_name() {
    for k in 1..=6i64 {
        assert_eq!(
            settle(RECIPROCAL, Target::ZERO, k),
            converges(RECIPROCAL, Target::ZERO, k)
        );
    }
}

#[test]
fn a_sequence_that_never_settles_has_no_bound() {
    let stub = Scale::new([3, 3, 3], 1);
    assert_eq!(converges(stub, Target::new(3, 1), 1), Some(1));
    assert_eq!(converges(stub, Target::new(4, 1), 1), None);
}
