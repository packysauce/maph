//! Every Hopf claim, taken from **outside** the crate.
//!
//! The `witness()` bodies already run at build time through the `#[maph]` macro; this file is the second
//! evaluation, and the only check that these `pub` paths are reachable.

use maph::quaternion::{Magnitude, Quaternion};
use maph::structure::hopf::{
    TheFibreIsAQuarterTurn, TheFibreLatticeCountsTheSplitPrimes, TheFibresAreLinkedOnce,
    TheImageLandsOnASphere, TheUnitLatticeSeesTwoPointsOfTheSphere, crossings_of_the_disc, image,
    point, points_on_the_circle,
};

/// The claims, taken from outside the crate.
#[test]
fn every_hopf_claim_is_evaluated() {
    let _ = (
        TheImageLandsOnASphere::witness(),
        TheFibreIsAQuarterTurn::witness(),
        TheUnitLatticeSeesTwoPointsOfTheSphere::witness(),
    );
}

/// One named instance: `3 + 4i` has norm `25`, so its image has squared length `625`.
#[test]
fn the_named_instance_holds() {
    let q = point(3, 4, 0, 0);
    let f = image(&q);
    assert!(f.re().is_zero());
    assert_eq!(q.norm_squared().magnitude(), Magnitude::new(25, 1));
    assert_eq!(f.norm_squared().magnitude(), Magnitude::new(625, 1));
}

/// The base sphere is reached in exactly two places by the eight units.
#[test]
fn the_unit_lattice_sees_two_points() {
    assert_eq!(TheUnitLatticeSeesTwoPointsOfTheSphere::points_reached(), 2);
}

/// The two fibres, linked once: one crossing inside the disc, two in the plane, and they cancel.
#[test]
fn the_fibres_are_linked_once() {
    let _ = TheFibresAreLinkedOnce::witness();
    let (inside, signed_inside, total, signed_total) = crossings_of_the_disc();
    assert_eq!(inside, 1, "the disc catches one crossing");
    assert_eq!(total, 2, "the plane sees two");
    assert_eq!(signed_total, 0, "and the plane's two cancel");
    assert_eq!(signed_inside.abs(), 1);
    assert_eq!(TheFibresAreLinkedOnce::linking(), 1);
}

/// The lattice points on a fibre are the split primes counted, and an inert prime changes nothing.
#[test]
fn the_fibre_lattice_counts_the_split_primes() {
    let _ = TheFibreLatticeCountsTheSplitPrimes::witness();
    assert_eq!(points_on_the_circle(65), 36);
    assert_eq!(points_on_the_circle(195), points_on_the_circle(65));
    assert!(TheFibreLatticeCountsTheSplitPrimes::is_split(13));
    assert!(TheFibreLatticeCountsTheSplitPrimes::is_inert(3));
}

/// Right multiplication by `i` moves the point and not the image: that is the fibre.
#[test]
fn right_multiplication_by_i_moves_the_point_but_not_the_image() {
    let q = point(1, 2, 3, 4);
    let turned = q.mul(&Quaternion::i());
    assert!(turned.same_value(&q) == false);
    assert!(image(&turned).same_value(&image(&q)));
}
