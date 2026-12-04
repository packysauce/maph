//! A camera in types: an exact ray, an exact distance, a wall that really is nearest.

use proofcarry::camera::{CORRIDOR, Camera, Grid, NearestWallIsCertified, Sight};

const CERTIFIED: NearestWallIsCertified = NearestWallIsCertified::witness();

#[test]
fn the_ray_hits_the_spur_first() {
    let _ = CERTIFIED;
    let grid = Grid::<8, 8>::new(CORRIDOR);
    let camera = Camera::new(1, 1, 3, 4);
    let sight = Sight::<8, 8>::look(&grid, camera);

    assert_eq!(sight.wall(), (4, 5));
    assert_eq!(sight.numerator(), 25);
    assert_eq!(sight.norm(), 5);
    // distance 25/5 = 5, in sixteenths 80
    assert_eq!(sight.distance_in_sixteenths(), 80);
    // and the wall really is on the ray's line, ahead of the camera
    assert_eq!(camera.cross_to(4, 5), 0);
    assert!(camera.dot_to(4, 5) > 0);
}

#[test]
fn a_pillar_stops_the_ray_before_the_far_wall() {
    // looking straight along (1, 0) from (1, 3) hits the pillar at (3, 3), not the wall at (7, 3)
    let grid = Grid::<8, 8>::new(CORRIDOR);
    let camera = Camera::new(1, 3, 1, 0);
    let sight = Sight::<8, 8>::look(&grid, camera);
    assert_eq!(sight.wall(), (3, 3));
    assert_eq!(sight.numerator(), 2);
    assert_eq!(sight.norm(), 1);
    assert_eq!(sight.distance_in_sixteenths(), 32);
}

#[test]
fn the_height_is_a_bracket_not_a_float() {
    let grid = Grid::<8, 8>::new(CORRIDOR);
    let camera = Camera::new(1, 1, 3, 4);
    let sight = Sight::<8, 8>::look(&grid, camera);

    // at scale 96 the height is 96 * 5 / 25, which is 96/5: above 19 and below 20
    let (numerator, denominator) = sight.height_at(96);
    assert_eq!((numerator, denominator), (480, 25));
    assert!(sight.height_within(96, 19, 1, 20, 1));
    assert!(!sight.height_within(96, 20, 1, 21, 1));
}

#[test]
fn a_second_viewpoint_sees_a_different_wall() {
    // along the row: from (1, 1) looking (1, 0) the right-hand wall is at (7, 1)
    let grid = Grid::<8, 8>::new(CORRIDOR);
    let along = Sight::<8, 8>::look(&grid, Camera::new(1, 1, 1, 0));
    let across = Sight::<8, 8>::look(&grid, Camera::new(1, 1, 3, 4));
    assert_eq!(along.wall(), (7, 1));
    assert_eq!(across.wall(), (4, 5));
    assert_ne!(along.wall(), across.wall());
    // both directions are Pythagorean, so both norms are integers
    assert_eq!(along.norm(), 1);
    assert_eq!(across.norm(), 5);
}

#[test]
fn lattice_rays_are_a_sparse_fan() {
    // (4, 3) from (1, 1) reaches (5, 4) and then (9, 7), which is outside the grid: the ray
    // escapes between lattice points, and a sight that sees nothing is a refusal, not a zero.
    let camera = Camera::new(1, 1, 4, 3);
    assert_eq!(camera.cross_to(5, 4), 0);
    assert_eq!(camera.cross_to(9, 7), 0);
    // (5, 4) is open floor, so this direction has nothing to see inside the world
    let grid = Grid::<8, 8>::new(CORRIDOR);
    assert!(!grid.wall(5, 4));
}
