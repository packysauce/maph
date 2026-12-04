//! Three verdicts: held, broken, and not about this run.

use proofcarry::domain::{
    ADivisionByZeroIsNotACounterexample, Quotient, TheRendererCannotChangeTheVerdict, Verdict,
    verdict, verdict_with_render,
};

const ZERO: ADivisionByZeroIsNotACounterexample = ADivisionByZeroIsNotACounterexample::witness();
const RENDERER: TheRendererCannotChangeTheVerdict = TheRendererCannotChangeTheVerdict::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (ZERO, RENDERER);
}

#[test]
fn a_zero_denominator_produces_out_of_domain_and_never_broken() {
    for numerator in [-100i64, -1, 0, 1, 100] {
        let quotient = Quotient {
            numerator,
            denominator: 0,
        };
        assert!(!quotient.inside());
        assert!(quotient.value().is_none());
        for claim in [true, false] {
            assert_eq!(verdict(0, claim), Verdict::OutOfDomain);
            assert!(!verdict(0, claim).is_a_counterexample());
        }
    }
}

#[test]
fn inside_the_domain_the_verdict_is_exactly_the_claim() {
    for denominator in [-7i64, -1, 1, 2, 9] {
        assert_eq!(verdict(denominator, true), Verdict::Held);
        assert_eq!(verdict(denominator, false), Verdict::Broken);
        assert!(verdict(denominator, false).is_a_counterexample());
        assert!(!verdict(denominator, true).is_a_counterexample());
    }
}

#[test]
fn the_render_is_a_parameter_and_not_an_input() {
    // same site, wildly different renders, identical verdicts
    for denominator in [0i64, 1, -1, i64::MAX, i64::MIN] {
        for claim in [true, false] {
            let reference = verdict_with_render(denominator, claim, 0);
            for render in [1i64, -1, i64::MAX, i64::MIN, 12345] {
                assert_eq!(
                    verdict_with_render(denominator, claim, render).rank(),
                    reference.rank(),
                    "render {render} changed the verdict at denominator {denominator}"
                );
            }
        }
    }
}

#[test]
fn only_three_outcomes_exist_and_none_is_an_alias() {
    let mut ranks: Vec<u8> = Verdict::ALL.iter().map(|v| v.rank()).collect();
    ranks.sort_unstable();
    ranks.dedup();
    assert_eq!(ranks.len(), 3, "two verdicts share a rank");
    assert_eq!(Verdict::ALL.len(), 3);
}

#[test]
fn a_quotient_never_approximates_a_division_by_zero() {
    // the value is refused, not clamped and not infinite
    assert_eq!(
        Quotient {
            numerator: 1,
            denominator: 0
        }
        .value(),
        None
    );
    // while an ordinary one is exact
    assert_eq!(
        Quotient {
            numerator: -9,
            denominator: 3
        }
        .value(),
        Some(-3)
    );
}

use proofcarry::domain::{
    NON_VALUE, NoAnswer, OneNumberCannotHoldThreeSentences, TheSentinelCanBeForgedByARealAnswer,
    sentinel_of, sentinel_quotient,
};

const FORGED: TheSentinelCanBeForgedByARealAnswer = TheSentinelCanBeForgedByARealAnswer::witness();
const SENTENCES: OneNumberCannotHoldThreeSentences = OneNumberCannotHoldThreeSentences::witness();

#[test]
fn the_sentinel_claims_evaluate_and_are_distinct_from_the_earlier_ones() {
    let _ = (FORGED, SENTENCES, ZERO, RENDERER);
}

#[test]
fn a_real_answer_wears_the_sentinel_and_no_caller_can_tell() {
    // every one of these is -1, and three of them are legitimate answers
    assert_eq!(sentinel_quotient(-3, 3), NON_VALUE);
    assert_eq!(sentinel_quotient(-7, 7), NON_VALUE);
    assert_eq!(sentinel_quotient(5, -5), NON_VALUE);
    // and this one is the refusal
    assert_eq!(sentinel_quotient(5, 0), NON_VALUE);
    // so counting the sentinel counts refusals and answers together
    let inputs = [(-3i64, 3i64), (-7, 7), (5, -5), (5, 0)];
    let sentinel_hits = inputs
        .iter()
        .filter(|(n, d)| sentinel_quotient(*n, *d) == NON_VALUE)
        .count();
    assert_eq!(sentinel_hits, 4, "the sentinel did not swallow every case");
    let real_answers = inputs
        .iter()
        .filter(|(n, d)| {
            Quotient {
                numerator: *n,
                denominator: *d,
            }
            .value()
            .is_some()
        })
        .count();
    assert_eq!(
        real_answers, 3,
        "the typed version should keep three of the four"
    );
}

#[test]
fn three_sentences_really_do_collapse_to_one_number() {
    let values: Vec<i64> = NoAnswer::ALL.iter().map(|k| sentinel_of(*k)).collect();
    assert_eq!(values.len(), 3);
    assert!(values.iter().all(|v| *v == NON_VALUE));
    let mut unique = values.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 1, "the sentinel distinguished two kinds");
}

#[test]
fn the_typed_refusal_keeps_what_the_sentinel_drops() {
    // the four-way distinction the sentinel cannot make is the one the enum can
    let kinds = NoAnswer::ALL;
    for left in 0..kinds.len() {
        for right in (left + 1)..kinds.len() {
            assert_ne!(
                kinds[left], kinds[right],
                "the no-answer kinds are not distinguishable as values"
            );
            // while their sentinels are identical
            assert_eq!(sentinel_of(kinds[left]), sentinel_of(kinds[right]));
        }
    }
}
