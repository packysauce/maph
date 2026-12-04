//! The curve widget: its knots must be a function, and its extrapolation is a stated choice.

use proofcarry::preview::{
    Extend, Knot, TheCurveWidgetRefusesARelation, curve_admissible, curve_is_drawable, is_a_graph,
};

const FUNCTION_ONLY: TheCurveWidgetRefusesARelation = TheCurveWidgetRefusesARelation::witness();

#[test]
fn the_claim_evaluates_at_compile_time() {
    let _ = FUNCTION_ONLY;
}

#[test]
fn a_curve_may_go_up_and_down_but_never_back() {
    let wave = [
        Knot { x: 0, y: 0 },
        Knot { x: 2, y: 5 },
        Knot { x: 4, y: -3 },
        Knot { x: 9, y: 1 },
    ];
    assert!(curve_admissible(&wave), "a wavy function was refused");
    for window in wave.windows(2) {
        assert!(window[0].x < window[1].x);
    }
}

#[test]
fn any_pair_of_distinct_x_is_a_curve_whatever_the_heights() {
    for left in -3i64..=3 {
        for right in (left + 1)..=4 {
            for ya in -2i64..=2 {
                for yb in -2i64..=2 {
                    let pair = [Knot { x: left, y: ya }, Knot { x: right, y: yb }];
                    assert!(curve_admissible(&pair), "{pair:?}");
                }
            }
        }
    }
}

#[test]
fn the_extension_changes_the_meaning_and_never_the_admissibility() {
    let good = [Knot { x: 0, y: 1 }, Knot { x: 1, y: 1 }];
    let bad = [Knot { x: 1, y: 1 }, Knot { x: 1, y: 2 }];
    for extension in [Extend::Horizontal, Extend::Extrapolated] {
        assert!(curve_is_drawable(&good, extension));
        assert!(!curve_is_drawable(&bad, extension));
    }
}

#[test]
fn is_a_graph_is_the_only_rule_and_it_is_strict() {
    assert!(is_a_graph(&[Knot { x: 0, y: 0 }, Knot { x: 1, y: 9 }]));
    // equal x is not strictly increasing
    assert!(!is_a_graph(&[Knot { x: 1, y: 0 }, Knot { x: 1, y: 9 }]));
    // and neither is a step back
    assert!(!is_a_graph(&[Knot { x: 2, y: 0 }, Knot { x: 1, y: 9 }]));
    // but a single knot is a graph, even though it is not a curve
    assert!(is_a_graph(&[Knot { x: 7, y: 7 }]));
    assert!(!curve_admissible(&[Knot { x: 7, y: 7 }]));
}
