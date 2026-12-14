//! The double-description enumerator, checked against what is known.

use maph::Frac;
use maph::local_polytope;
use maph::search::facets::{affine_coordinates, behaviours, enumerate};

/// `n . x + c`, the affine form a ray carries: its last entry is the constant.
fn value_at(ray: &[i128], point: &[Frac]) -> Frac {
    let mut total = Frac::new(*ray.last().unwrap(), 1);
    for (n, x) in ray[..point.len()].iter().zip(point.iter()) {
        total = total.add(&Frac::new(*n, 1).mul(x));
    }
    total
}

#[test]
fn the_small_polytope_agrees_with_the_generated_family() {
    let run = enumerate(2, 2, 2, 2);
    assert_eq!(run.vertex_count, 16);
    assert_eq!(run.affine_dimension, 8);
    assert_eq!(
        run.facets.len(),
        24,
        "the (2,2,2,2) local polytope has 24 facets"
    );

    let vertices = behaviours(2, 2, 2, 2);
    let (coordinates, dimension) = affine_coordinates(&vertices);
    assert_eq!(dimension, 8);

    let mut masks: Vec<u16> = Vec::new();
    for ray in &run.facets {
        // valid everywhere and tight somewhere
        let mut mask = 0u16;
        for (i, point) in coordinates.iter().enumerate() {
            let side = value_at(ray, point);
            let n = side.numerator();
            assert!(n >= 0, "an enumerated ray was violated by a vertex");
            if n == 0 {
                mask |= 1u16 << i;
            }
        }
        assert!(mask != 0, "a ray touched no vertex");
        masks.push(mask);
    }
    masks.sort_unstable();
    let mut rule: Vec<u16> = local_polytope::facets().to_vec();
    rule.sort_unstable();
    assert_eq!(
        masks, rule,
        "the enumerated facets are not the rule-generated facets"
    );
}

/// The next rung up from (2,2,2,2): Alice 2 settings 2 outcomes, Bob 3 settings 2 outcomes.
/// Ground truth from an independent exact double-description run in Python: 32 vertices, dim 11, 48 facets.
#[test]
fn the_next_rung() {
    let run = enumerate(2, 2, 3, 2);
    assert_eq!(run.vertex_count, 32);
    assert_eq!(run.affine_dimension, 11);
    assert_eq!(run.facets.len(), 48);
}

/// One step wider in the outcome direction: Alice 2 settings 3 outcomes, Bob 2 settings 2 outcomes.
#[test]
fn the_third_rung() {
    let run = enumerate(2, 3, 2, 2);
    println!(
        "rung: vertices {} dim {} facets {}",
        run.vertex_count,
        run.affine_dimension,
        run.facets.len()
    );
    assert_eq!(run.vertex_count, 36);
    assert_eq!(run.affine_dimension, 14);
}
