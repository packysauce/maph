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

/// The slab: the diagonal through the unit cube enters at (1,1,1) and leaves at (3,3,3).
#[test]
fn a_diagonal_ray_crosses_a_block_on_its_faces() {
    use maph::ray::{Block, slab};
    let block = Block::new([1, 1, 1], [3, 3, 3]);
    let ray = Ray::new([0, 0, 0], [1, 1, 1]);
    let [enter, exit] = slab(&ray, &block).expect("the ray crosses the box");
    assert!(enter.same(&Frac::new(1, 1)));
    assert!(exit.same(&Frac::new(3, 1)));
    assert!(block.on_face(&ray.at(&enter)));
    assert!(block.holds(&ray.at(&Frac::new(2, 1))));
}

/// A ray parallel to a slab and outside it misses with the axis as its certificate.
#[test]
fn a_parallel_miss_names_its_axis() {
    use maph::ray::{Block, Miss, slab};
    let block = Block::new([1, 1, 1], [3, 3, 3]);
    let ray = Ray::new([0, 0, 0], [1, 0, 0]);
    match slab(&ray, &block) {
        Err(Miss::Parallel { axis }) => assert_eq!(axis, 1),
        other => panic!("expected a parallel miss on y, got {other:?}"),
    }
}

/// A ray that passes the block on two axes enters after it has already left: a disjoint certificate.
#[test]
fn a_disjoint_miss_carries_the_entry_and_exit() {
    use maph::ray::{Block, Miss, slab};
    // t in [1, 2] on x and [3, 4] on y: the y entry (3) is after the x exit (2)
    let block = Block::new([1, 3, -5], [2, 4, 5]);
    let ray = Ray::new([0, 0, 0], [1, 1, 0]);
    match slab(&ray, &block) {
        Err(Miss::Disjoint {
            enter_axis,
            exit_axis,
            enter,
            exit,
        }) => {
            assert_eq!(enter_axis, 1);
            assert_eq!(exit_axis, 0);
            assert!(enter.same(&Frac::new(3, 1)));
            assert!(exit.same(&Frac::new(2, 1)));
        }
        other => panic!("expected a disjoint miss, got {other:?}"),
    }
}

/// A triangle hit from either side: the parameter is the plane's root, the weights are the barycentrics, and
/// the front flag follows the winding. Swapping two vertices keeps the hit and flips the flag.
#[test]
fn a_ray_hits_a_triangle_from_either_side() {
    use maph::ray::Triangle;
    let tri = Triangle::new(point(0, 0, 0), point(3, 0, 0), point(0, 3, 0));
    let from_front = tri
        .hit(&Ray::new([1, 1, 5], [0, 0, -1]))
        .expect("a front hit");
    assert!(from_front.t().same(&Frac::new(5, 1)));
    assert!(from_front.front());
    assert!(from_front.weights()[0].same(&Frac::new(1, 3)));
    assert!(from_front.weights()[1].same(&Frac::new(1, 3)));
    assert!(from_front.weights()[2].same(&Frac::new(1, 3)));
    let from_back = tri
        .hit(&Ray::new([1, 1, -5], [0, 0, 1]))
        .expect("a back hit");
    assert!(from_back.t().same(&Frac::new(5, 1)));
    assert!(!from_back.front());
    assert!(from_back.weights()[0].same(&Frac::new(1, 3)));
    let flipped = Triangle::new(point(0, 0, 0), point(0, 3, 0), point(3, 0, 0));
    let h = flipped
        .hit(&Ray::new([1, 1, 5], [0, 0, -1]))
        .expect("a hit");
    assert!(h.t().same(&Frac::new(5, 1)));
    assert!(!h.front());
    assert!(h.weights()[0].same(&Frac::new(1, 3)));
    assert!(h.weights()[1].same(&Frac::new(1, 3)));
}

/// The five refusals: an edge, a vertex, a parallel ray, a hit behind the origin, and a collinear triple.
#[test]
fn a_ray_that_misses_the_triangle_returns_none() {
    use maph::ray::Triangle;
    let tri = Triangle::new(point(0, 0, 0), point(3, 0, 0), point(0, 3, 0));
    assert!(
        tri.hit(&Ray::new([1, 2, 5], [0, 0, -1])).is_none(),
        "a point on the hypotenuse is not a hit"
    );
    assert!(
        tri.hit(&Ray::new([0, 0, 5], [0, 0, -1])).is_none(),
        "a vertex is not a hit"
    );
    assert!(
        tri.hit(&Ray::new([1, 1, 1], [1, 0, 0])).is_none(),
        "a parallel ray is not a hit"
    );
    assert!(
        tri.hit(&Ray::new([1, 1, 5], [0, 0, 1])).is_none(),
        "a hit behind the origin is not a hit"
    );
    let flat = Triangle::new(point(0, 0, 0), point(1, 0, 0), point(2, 0, 0));
    assert!(
        flat.hit(&Ray::new([1, 0, 5], [0, 0, -1])).is_none(),
        "a collinear triangle is not a hit"
    );
}

/// The triangle claim holds.
#[test]
fn the_triangle_claim_holds() {
    maph::ray::the_triangle_hit_lies_on_the_ray_inside_and_faces_with_the_winding();
}
