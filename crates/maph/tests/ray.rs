//! Rays, plane meets and barycentric weights, reached from outside the crate.

use maph::frac::Frac;
use maph::pga::{homogeneous, plane, point};
use maph::ray::{Ray, barycentric, coordinates, inside};

#[test]
fn the_ray_claims_hold() {
    maph::ray::the_meet_lands_at_the_rays_parameter();
    maph::ray::the_barycentric_weights_reconstruct_the_point();
}

/// A ray through a triangle meets its plane at a rational point with rational weights.
#[test]
fn a_ray_through_a_triangle_lands_inside_it() {
    let p0 = point(0, 0, 0);
    let p1 = point(4, 0, 0);
    let p2 = point(0, 4, 0);
    // from (1, 1, 1) straight down: t = 1, hit (1, 1, 0)
    let ray = Ray::new([1, 1, 1], [0, 0, -1]);
    let wall = plane(0, 0, 1, 0);
    let hit = ray.meet_plane(&wall);
    let t = ray.parameter(&hit).expect("a finite hit");
    assert!(t.same(&Frac::new(1, 1)));
    assert!(hit.proportional(&homogeneous(1, 1, 0, 1)));
    let weights = barycentric(&p0, &p1, &p2, &hit).expect("weights");
    assert!(weights[0].same(&Frac::new(1, 2)));
    assert!(weights[1].same(&Frac::new(1, 4)));
    assert!(weights[2].same(&Frac::new(1, 4)));
    assert!(inside(&weights));
}

/// The ray through the corner (2, 2, 0) from above is on the edge of the triangle: one weight is zero.
#[test]
fn a_ray_past_the_edge_is_outside() {
    let p0 = point(0, 0, 0);
    let p1 = point(4, 0, 0);
    let p2 = point(0, 4, 0);
    let ray = Ray::new([2, 2, 1], [0, 0, -1]);
    let wall = plane(0, 0, 1, 0);
    let hit = ray.meet_plane(&wall);
    let weights = barycentric(&p0, &p1, &p2, &hit).expect("weights");
    assert!(weights[0].is_zero(), "the point is on the hypotenuse");
    assert!(!inside(&weights));
}

/// A ray parallel to the wall meets it at the direction's ideal point: no finite parameter.
#[test]
fn a_parallel_ray_meets_at_infinity_and_has_no_parameter() {
    let ray = Ray::new([0, 0, 1], [1, 0, 0]);
    let wall = plane(0, 0, 1, 0);
    let hit = ray.meet_plane(&wall);
    assert!(hit.is_grade(3), "the parallel meet is a trivector");
    assert!(
        hit.proportional(&maph::pga::direction(1, 0, 0)),
        "the parallel meet is not the direction's ideal point"
    );
    assert!(ray.parameter(&hit).is_none());
}

/// The homogeneous coordinates round-trip: `coordinates(homogeneous(x,y,z,w)) == [x,y,z,w]`.
#[test]
fn coordinates_round_trip_the_point_constructor() {
    let at = homogeneous(3, -4, 5, 2);
    assert_eq!(coordinates(&at), [3, -4, 5, 2]);
    assert_eq!(coordinates(&point(1, 2, 3)), [1, 2, 3, 1]);
}
