//! How many curves one widget holds, and what a derivative ladder loses when it fills them.

use proofcarry::preview::{
    CURVES_PER_WIDGET, Channel, TheConstantIsTheOneThingACurveCannotShow,
    TheFourCurvesAreChannelsNotRungs, constants_lost, constants_shown, ladder_fits,
};

const CHANNELS: TheFourCurvesAreChannelsNotRungs = TheFourCurvesAreChannelsNotRungs::witness();
const CONSTANT: TheConstantIsTheOneThingACurveCannotShow =
    TheConstantIsTheOneThingACurveCannotShow::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (CHANNELS, CONSTANT);
}

#[test]
fn four_function_nodes_hold_one_three_and_four_curves() {
    // read off a live bpy: FloatCurve 1, VectorCurve 3, RGBCurve 4, so four is the whole budget
    assert_eq!(CURVES_PER_WIDGET, 4);
    assert_eq!(Channel::ALL.len(), CURVES_PER_WIDGET);
}

#[test]
fn the_ladder_fits_exactly_as_deep_as_the_curves() {
    for depth in 0..=CURVES_PER_WIDGET {
        assert!(ladder_fits(depth), "depth {depth} should fit");
    }
    for depth in (CURVES_PER_WIDGET + 1)..=(CURVES_PER_WIDGET + 8) {
        assert!(!ladder_fits(depth), "depth {depth} should not fit");
    }
}

#[test]
fn the_four_channels_are_distinguishable_and_unordered() {
    let mut colours: Vec<&str> = Channel::ALL.iter().map(|c| c.colour()).collect();
    colours.sort();
    colours.dedup();
    assert_eq!(colours.len(), 4, "two channels share a colour");
    for channel in Channel::ALL {
        assert!(channel.rank().is_none(), "{channel:?} claimed an order");
    }
}

#[test]
fn integration_loses_a_constant_per_step_and_the_widget_shows_none_of_them() {
    for steps in 1..=20usize {
        assert_eq!(constants_lost(steps), steps);
        assert_eq!(constants_shown(steps), 0);
    }
    // so no number of curves closes the gap: the loss outgrows the widget at five
    assert!(constants_lost(CURVES_PER_WIDGET + 1) > CURVES_PER_WIDGET);
}
