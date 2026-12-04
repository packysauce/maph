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
    ARefusalIsNotAnAbsence, Axis, KINDS, NoAnswer, Status, ThreeSentencesNeedThreeCarriers,
};

const REFUSAL: ARefusalIsNotAnAbsence = ARefusalIsNotAnAbsence::witness();
const THREE: ThreeSentencesNeedThreeCarriers = ThreeSentencesNeedThreeCarriers::witness();

#[test]
fn the_symbolic_claims_evaluate_alongside_the_earlier_ones() {
    let _ = (REFUSAL, THREE, ZERO, RENDERER);
}

#[test]
fn nothing_here_is_a_raw_minus_one() {
    // three distinct values, and none of them is a number standing in for an idea
    let elsewhere = NoAnswer::Elsewhere { axis: Axis::I };
    let out = NoAnswer::OutOfModel {
        model: "the rationals",
    };
    let forbidden = NoAnswer::Forbidden;
    assert_ne!(elsewhere, out);
    assert_ne!(out, forbidden);
    assert_ne!(elsewhere, forbidden);
    // and the absence carries nothing, while the other two carry what they have
    assert!(!forbidden.carries_something());
    assert!(elsewhere.carries_something());
    assert!(out.carries_something());
}

#[test]
fn an_elsewhere_keeps_its_object() {
    // the root of minus one is refused as a real and retained as a unit
    let root = NoAnswer::Elsewhere { axis: Axis::I };
    assert_eq!(root.modulus_squared(), Some(1));
    // and a modulus of three is three, not a sentinel
    let triple = NoAnswer::Elsewhere { axis: Axis::K };
    // the shadow of an axis is always the unit, whichever axis it is
    assert_eq!(triple.modulus_squared(), Some(1));
    // while the absence answers with nothing at all
    assert_eq!(NoAnswer::Forbidden.modulus_squared(), None);
}

#[test]
fn the_status_says_who_vouched_for_the_refusal() {
    assert_eq!(
        NoAnswer::Elsewhere { axis: Axis::I }.status(),
        Status::Forced
    );
    assert_eq!(NoAnswer::Forbidden.status(), Status::Forced);
    assert_eq!(
        NoAnswer::OutOfModel {
            model: "the rationals"
        }
        .status(),
        Status::Chosen,
        "calling a zero denominator outside the model is a choice and should say so"
    );
}

#[test]
fn every_axis_squares_to_the_same_shadow_so_the_shadow_cannot_name_the_axis() {
    // the thesis: -1 is where the exit lands, not a null
    for axis in [Axis::I, Axis::J, Axis::K] {
        assert_eq!(
            axis.squared(),
            -1,
            "{axis:?} did not square to the sentinel"
        );
    }
    // and the axes are three distinct directions, recoverable only from the axis itself
    let mut ranks: Vec<u8> = [Axis::I, Axis::J, Axis::K]
        .iter()
        .map(|a| a.rank())
        .collect();
    ranks.sort_unstable();
    ranks.dedup();
    assert_eq!(ranks.len(), 3, "the axes were not three directions");
    // so the sentinel is a projection that forgets which dimension the answer went into
    let shapes: Vec<i64> = [Axis::I, Axis::J, Axis::K]
        .iter()
        .map(|a| a.squared())
        .collect();
    let mut unique = shapes.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 1, "the sentinel distinguished two axes");
}

#[test]
fn the_three_kinds_are_distinct_in_the_table() {
    assert_eq!(KINDS.len(), 3);
    let mut ranks: Vec<u8> = KINDS
        .iter()
        .map(|kind| match kind {
            NoAnswer::Elsewhere { .. } => 0,
            NoAnswer::OutOfModel { .. } => 1,
            NoAnswer::Forbidden => 2,
        })
        .collect();
    ranks.sort_unstable();
    ranks.dedup();
    assert_eq!(ranks.len(), 3, "two kinds collapsed");
}
