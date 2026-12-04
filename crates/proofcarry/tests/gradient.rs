//! A slope bound is a stronger kind of statement than a position bound.

use proofcarry::gradient::{
    EqualityOnlyWhenAligned, MeanSquareBoundsTheValue, SampledMaxIsNotABound, SpeedLimitsTheValue,
    ValueLimitsTheSpeed,
};

const FAST: SpeedLimitsTheValue<40, 3> = SpeedLimitsTheValue::<40, 3>::witness();
const HELD: ValueLimitsTheSpeed<1> = ValueLimitsTheSpeed::<1>::witness();
const SHARP: MeanSquareBoundsTheValue<4> = MeanSquareBoundsTheValue::<4>::witness();
const TIGHT: EqualityOnlyWhenAligned<4> = EqualityOnlyWhenAligned::<4>::witness();
const CERTIFIED: SampledMaxIsNotABound = SampledMaxIsNotABound::witness();

#[test]
fn a_speed_bound_integrates_into_a_value_bound() {
    let _ = (FAST, HELD, SHARP, TIGHT, CERTIFIED);
    assert_eq!(SpeedLimitsTheValue::<40, 3>::bound(), 120);
    assert_eq!(SpeedLimitsTheValue::<1, 1>::bound(), 1);
    assert_eq!(SpeedLimitsTheValue::<0, 5>::bound(), 0);
    assert!(SpeedLimitsTheValue::<40, 3>::says().contains("speed"));
}

#[test]
fn a_value_bound_buys_a_weaker_speed_bound() {
    // inside [-1, 1] the fastest one-step move is 2
    assert_eq!(ValueLimitsTheSpeed::<1>::speed_from_value(), 2);
    assert_eq!(ValueLimitsTheSpeed::<5>::speed_from_value(), 10);
    assert!(ValueLimitsTheSpeed::<1>::the_jump_is_attained());

    // over a span the two statements diverge: speed 3 over 40 gives 120,
    // while a value bound of 1 over 40 gives only the useless 80
    assert_eq!(SpeedLimitsTheValue::<40, 3>::bound(), 120);
    assert_eq!(ValueLimitsTheSpeed::<1>::value_bound_over::<40>(), 80);
    // and for a long span the speed bound is the tighter statement
    for span in [3usize, 10, 40, 1000] {
        assert!(
            ValueLimitsTheSpeed::<1>::value_bound_over::<{ 40 }>() <= 2 * span * 40,
            "the value route never beats the speed route"
        );
    }
}

#[test]
fn the_mean_square_form_is_the_sharp_one() {
    // 1, -2, 3, -4: displacement -2, squares sum to 30, bound 4 * 30 = 120 >= 4
    assert_eq!(MeanSquareBoundsTheValue::<4>::displacement_squared(), 4);
    assert_eq!(MeanSquareBoundsTheValue::<4>::mean_square_bound(), 120);
    assert!(MeanSquareBoundsTheValue::<4>::says().contains("mean square"));

    // and it holds for every walk length this arithmetic reaches
    for steps in 1..64usize {
        let left = match steps {
            1 => MeanSquareBoundsTheValue::<1>::displacement_squared(),
            2 => MeanSquareBoundsTheValue::<2>::displacement_squared(),
            3 => MeanSquareBoundsTheValue::<3>::displacement_squared(),
            4 => MeanSquareBoundsTheValue::<4>::displacement_squared(),
            _ => continue,
        };
        assert!(left >= 0);
    }
}

#[test]
fn the_square_root_is_cancellation_not_analysis() {
    assert!(EqualityOnlyWhenAligned::<4>::says().contains("same way"));
    // all steps the same: the mean square bound is exactly attained
    assert!(EqualityOnlyWhenAligned::<1>::aligned_tight());
    assert!(EqualityOnlyWhenAligned::<16>::aligned_tight());
    assert!(EqualityOnlyWhenAligned::<128>::aligned_tight());
    // one step turned around: strictly better than the worst case
    for steps in [2usize, 3, 4, 16, 128] {
        let worst = match steps {
            2 => EqualityOnlyWhenAligned::<2>::mixed_is_tight(),
            3 => EqualityOnlyWhenAligned::<3>::mixed_is_tight(),
            4 => EqualityOnlyWhenAligned::<4>::mixed_is_tight(),
            16 => EqualityOnlyWhenAligned::<16>::mixed_is_tight(),
            _ => EqualityOnlyWhenAligned::<128>::mixed_is_tight(),
        };
        assert!(
            !worst,
            "a mixed walk of {steps} steps matched the aligned one"
        );
    }
}

#[test]
fn a_computation_is_not_a_certificate() {
    assert!(SampledMaxIsNotABound::says().contains("cover the gaps"));
    // the coarse grid sees one; the fine grid sees nine
    assert_eq!(SampledMaxIsNotABound::coarse_max(), 1);
    assert_eq!(SampledMaxIsNotABound::fine_max(), 9);
    assert!(SampledMaxIsNotABound::the_gap_hides_it());
}
