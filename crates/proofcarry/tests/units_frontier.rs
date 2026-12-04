//! The fuzz-o-matic for edges: arithmetic says which products should be named, the table says which are.

use proofcarry::physics::{
    DECLARED, MARKERS, REFUSED, TheKilogramIsFinallyUsed, TheProductTableHasNoSilentHoles,
    collisions, holes, marker,
};
use proofcarry::units::{multiply, same};

const NO_HOLES: TheProductTableHasNoSilentHoles = TheProductTableHasNoSilentHoles::witness();

#[test]
fn the_claim_evaluates_at_compile_time() {
    let _ = (NO_HOLES, TheKilogramIsFinallyUsed::witness());
}

/// The finding this detector exists to produce. It must stay at zero, and the test says so in the same words.
#[test]
fn there_are_no_silent_holes() {
    let found = holes();
    assert!(
        found.is_empty(),
        "pairs that compose into a named unit with no edge and no refusal: {}",
        found
            .iter()
            .map(|hole| format!("{} x {} -> {}", hole.left, hole.right, hole.lands_on))
            .collect::<Vec<_>>()
            .join(", ")
    );
}

/// Every declared row agrees with the exponent arithmetic, which is the half a mistyped impl cannot survive.
#[test]
fn every_declared_row_agrees_with_the_arithmetic() {
    for (left, right, output) in DECLARED {
        let left_dim = marker(left).unwrap_or_else(|| panic!("{left} is not a marker"));
        let right_dim = marker(right).unwrap_or_else(|| panic!("{right} is not a marker"));
        let output_dim = marker(output).unwrap_or_else(|| panic!("{output} is not a marker"));
        assert!(
            same(multiply(left_dim, right_dim), output_dim),
            "{left} x {right} was declared as {output}, but the exponents disagree"
        );
    }
}

/// And every refusal refuses something real: its two sides really do compose into the unit it names.
#[test]
fn every_refusal_is_a_real_refusal() {
    for (left, right, lands_on) in REFUSED {
        let left_dim = marker(left).unwrap_or_else(|| panic!("{left} is not a marker"));
        let right_dim = marker(right).unwrap_or_else(|| panic!("{right} is not a marker"));
        let target = marker(lands_on).unwrap_or_else(|| panic!("{lands_on} is not a marker"));
        assert!(
            same(multiply(left_dim, right_dim), target),
            "{left} x {right} does not compose into {lands_on}, so it refuses nothing"
        );
    }
}

/// A declared pair and a refused pair never overlap, or the refusal means nothing.
#[test]
fn nothing_is_both_declared_and_refused() {
    for (left, right, _) in DECLARED {
        for (refused_left, refused_right, _) in REFUSED {
            assert!(
                !(left == refused_left && right == refused_right),
                "{left} x {right} is both declared and refused"
            );
        }
    }
}

/// The names the arithmetic cannot separate are reported, and `Radian` versus `Dimensionless` is the one that matters.
#[test]
fn the_collisions_are_named() {
    let found = collisions();
    assert!(
        !found.is_empty(),
        "the radian collides with the identity and that is the finding"
    );
    let radian = found.iter().any(|collision| {
        (collision.left == "Radian" && collision.right == "Dimensionless")
            || (collision.left == "Dimensionless" && collision.right == "Radian")
    });
    assert!(
        radian,
        "the radian was not reported as colliding with the identity, so the units bug is invisible here"
    );
}

/// The three theorems the detector found on its first run are in the table.
#[test]
fn the_edges_the_detector_found_are_declared() {
    let has = |left: &str, right: &str| DECLARED.iter().any(|(a, b, _)| *a == left && *b == right);
    assert!(has("Newtons", "Seconds"), "impulse F t = p is missing");
    assert!(
        has("Newtons", "Velocity"),
        "mechanical power F v = P is missing"
    );
    assert!(
        has("Momentum", "PerSecond"),
        "Newton's second law dp/dt = F is missing"
    );
    assert!(has("Acceleration", "Momentum"), "a p = P is missing");
}

/// The marker drawer and the arithmetic agree on its size, so a unit cannot be added to one and not the other.
#[test]
fn the_drawer_is_what_the_claim_says() {
    assert!(MARKERS.len() >= 15);
    for (name, dim) in MARKERS {
        assert_eq!(
            marker(name),
            Some(dim),
            "{name} is not findable by its own name"
        );
    }
}
