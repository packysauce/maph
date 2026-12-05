//! The fuzz-o-matic for edges: arithmetic says which products should be named, the **impls** say which are.

use proofcarry::physics::{TheKilogramIsFinallyUsed, collisions, holes, marker, markers, refusals};
use proofcarry::units::{multiply, same};

#[test]
fn the_claim_evaluates_at_compile_time() {
    let _ = TheKilogramIsFinallyUsed::witness();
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

/// Every **implemented** product agrees with the exponent arithmetic, which is the half a mistyped impl cannot survive.
///
/// The rows come from the impls now -- `#[math]` on each `Multiply` -- so this is no longer a test of a table against
/// arithmetic. It is a test of the crate's own multiplication against the exponent algebra, which is the thing that
/// would actually be wrong if the registry drifted.
#[test]
fn every_implemented_product_agrees_with_the_arithmetic() {
    for product in proofcarry::registry::products() {
        let (left, right, output) = (product.left, product.right, product.output);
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
    for (left, right, lands_on) in refusals() {
        let left_dim = marker(left).unwrap_or_else(|| panic!("{left} is not a marker"));
        let right_dim = marker(right).unwrap_or_else(|| panic!("{right} is not a marker"));
        let target = marker(lands_on).unwrap_or_else(|| panic!("{lands_on} is not a marker"));
        assert!(
            same(multiply(left_dim, right_dim), target),
            "{left} x {right} does not compose into {lands_on}, so it refuses nothing"
        );
    }
}

/// A refusal is a statement about **naming**, not about multiplication.
///
/// `Metres * Radian` has an impl -- it is metres, which is the whole point of the radian being the identity -- and it
/// is refused because the crate will not give that product a second name. So the invariant is not "implemented and
/// refused do not overlap"; it is "the overlap lands where the refusal says it does".
#[test]
fn every_refusal_still_multiplies_where_it_says() {
    for (refused_left, refused_right, lands_on) in refusals() {
        let (refused_left, refused_right) = (refused_left, refused_right);
        // A refusal need not have an impl -- refusing something twice is allowed -- but where one exists it must
        // land where the refusal says, or the refusal is describing a product nobody has.
        if let Some(product) = proofcarry::registry::products()
            .find(|product| product.left == refused_left && product.right == refused_right)
        {
            assert_eq!(
                product.output, lands_on,
                "{refused_left} x {refused_right} refuses as {lands_on} but multiplies to {}",
                product.output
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

/// The three theorems the detector found on its first run are implemented.
#[test]
fn the_edges_the_detector_found_are_declared() {
    let has = |left: &str, right: &str| {
        proofcarry::registry::products()
            .any(|product| product.left == left && product.right == right)
    };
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

/// Every unit that exists is findable by the name it was written with.
///
/// `MARKERS` used to be a table this compared against; the census now *is* the list, so what is worth checking is that
/// the two directions agree -- a `MarkerSpec` by name resolves, and the marker names do not collide.
#[test]
fn every_unit_is_findable_by_its_own_name() {
    let all = markers();
    assert!(all.len() >= 15, "the marker census lost most of its units");
    for (name, dim) in &all {
        assert_eq!(
            marker(name),
            Some(*dim),
            "{name} is not findable by its name"
        );
    }
    let unique: std::collections::BTreeSet<&str> = all.iter().map(|(name, _)| *name).collect();
    assert_eq!(unique.len(), all.len(), "two units share a name");
}
