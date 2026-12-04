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
