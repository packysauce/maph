//! A camera in types: an exact ray, an exact distance, a wall that really is nearest — in `N` dimensions.

use maph::camera::{
    BresenhamSlipsThroughCorners, CORRIDOR, Camera, DIAGONAL_GAP, Grid, NearestWallIsCertified,
    Room, Sight, TWO_LAYERS, TheCastIsTheSameInFourDimensions, look_bresenham, look_supercover,
    wall_at,
};

const CERTIFIED: NearestWallIsCertified = NearestWallIsCertified::witness();
const FOUR_D: TheCastIsTheSameInFourDimensions = TheCastIsTheSameInFourDimensions::witness();

#[test]
fn the_ray_hits_the_spur_first() {
    let _ = CERTIFIED;
    let grid = Grid::<8, 8>::new(CORRIDOR);
    let camera = Camera::new([1, 1], [3, 4]);
    let sight = Sight::<2>::look_grid(&grid, camera);

    assert_eq!(sight.wall(), (4, 5));
    assert_eq!(sight.numerator(), 25);
    assert_eq!(sight.norm(), 5);
    // distance 25/5 = 5, in sixteenths 80
    assert_eq!(sight.distance_in_sixteenths(), 80);
    // and the wall really is on the ray's line, ahead of the camera
    assert_eq!(camera.cross_to([4, 5]), 0);
    assert!(camera.dot_to([4, 5]) > 0);
}

#[test]
fn a_pillar_stops_the_ray_before_the_far_wall() {
    // looking straight along (1, 0) from (1, 3) hits the pillar at (3, 3), not the wall at (7, 3)
    let grid = Grid::<8, 8>::new(CORRIDOR);
    let camera = Camera::new([1, 3], [1, 0]);
    let sight = Sight::<2>::look_grid(&grid, camera);
    assert_eq!(sight.wall(), (3, 3));
    assert_eq!(sight.numerator(), 2);
    assert_eq!(sight.norm(), 1);
    assert_eq!(sight.distance_in_sixteenths(), 32);
}

#[test]
fn the_height_is_a_bracket_not_a_float() {
    let grid = Grid::<8, 8>::new(CORRIDOR);
    let camera = Camera::new([1, 1], [3, 4]);
    let sight = Sight::<2>::look_grid(&grid, camera);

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
    let along = Sight::<2>::look_grid(&grid, Camera::new([1, 1], [1, 0]));
    let across = Sight::<2>::look_grid(&grid, Camera::new([1, 1], [3, 4]));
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
    let camera = Camera::new([1, 1], [4, 3]);
    assert_eq!(camera.cross_to([5, 4]), 0);
    assert_eq!(camera.cross_to([9, 7]), 0);
    // (5, 4) is open floor, so this direction has nothing to see inside the world
    let grid = Grid::<8, 8>::new(CORRIDOR);
    assert!(!grid.wall(5, 4));
}

#[test]
fn the_brute_scan_examines_the_whole_world() {
    // the scan is O(width x height) whatever the direction, and says so
    assert_eq!(Sight::<2>::cells_examined::<8, 8>(), 64);
    assert_eq!(Sight::<2>::cells_examined::<4, 4>(), 16);
}

#[test]
fn bresenham_and_supercover_disagree_exactly_at_corners() {
    let _ = BresenhamSlipsThroughCorners::witness();
    // Bresenham sails through the diagonal gap and leaves the world
    assert_eq!(BresenhamSlipsThroughCorners::bresenham_stops_at(), (4, 4));
    // supercover stops at the wall beside the corner it crossed
    assert_eq!(BresenhamSlipsThroughCorners::supercover_stops_at(), (2, 1));
    // and the walls really are the diagonal pair
    assert!(wall_at(DIAGONAL_GAP, 4, 4, 2, 1));
    assert!(wall_at(DIAGONAL_GAP, 4, 4, 1, 2));
}

#[test]
fn both_marches_agree_when_there_is_no_corner() {
    // along a row there are no corners to cross, so the two algorithms must land in the same place
    let grid = Grid::<8, 8>::new(CORRIDOR);
    let camera = Camera::new([1, 1], [1, 0]);
    let line = look_bresenham(&grid, camera, 32).unwrap();
    let cover = look_supercover(&grid, camera, 32).unwrap();
    assert_eq!(line.cell, cover.cell);
    assert_eq!(line.cell, (7, 1));
    // and the step counts are the six columns it crossed
    assert_eq!(line.steps, 6);
    assert_eq!(cover.steps, 6);
}

#[test]
fn the_march_is_shorter_than_the_scan() {
    // the corridor is 8x8 = 64 cells; a march along a row costs 6 steps
    let grid = Grid::<8, 8>::new(CORRIDOR);
    let stop = look_supercover(&grid, Camera::new([1, 1], [1, 0]), 32).unwrap();
    assert!(stop.steps < Sight::<2>::cells_examined::<8, 8>());
}

#[test]
fn the_four_dimensional_cast_agrees_with_the_two_dimensional_one() {
    let _ = FOUR_D;
    // the same numbers from the general cast as from the plane one
    assert_eq!(TheCastIsTheSameInFourDimensions::nearest(), [4, 5, 0, 0]);
    assert_eq!(TheCastIsTheSameInFourDimensions::numerator(), 25);
    assert_eq!(
        TheCastIsTheSameInFourDimensions::numerator(),
        NearestWallIsCertified::numerator()
    );
    // both layers are solid, so only the ray's own layer is ever seen
    assert!(TheCastIsTheSameInFourDimensions::room().solid([4, 5, 0, 0]));
    assert!(TheCastIsTheSameInFourDimensions::room().solid([4, 5, 1, 0]));
}

#[test]
fn a_room_and_a_grid_are_the_same_room() {
    // the courtyard ray as a four-dimensional room, one layer deep
    const WALLS: [[i64; 4]; 1] = [[4, 5, 0, 0]];
    let room = Room::<4>::new([8, 8, 1, 1], &WALLS);
    let camera = Camera::<4>::new([1, 1, 0, 0], [3, 4, 0, 0]);
    let sight = Sight::<4>::cast(&room, camera);
    assert_eq!(sight.cell(), [4, 5, 0, 0]);
    assert_eq!(sight.numerator(), 25);
    assert_eq!(sight.norm(), 5);
    // and the box is closed: a cell outside the extent is solid, so the ray cannot escape
    assert!(room.solid([8, 0, 0, 0]));
    assert!(room.solid([0, 0, 0, 1]));
    // the layer two list agrees with the claim's room about the layer that is populated
    assert!(TWO_LAYERS[0] == [4, 5, 0, 0]);
}

#[test]
fn the_gram_determinant_is_a_square_and_the_cross_product_is_not() {
    // in two dimensions the Gram determinant is the square of the signed area
    let camera = Camera::<2>::new([1, 1], [3, 4]);
    assert_eq!(camera.cross_to([4, 5]), 0);
    assert_eq!(camera.area_squared_to([4, 5]), 0);
    let off = camera.cross_to([5, 4]);
    assert_eq!(camera.area_squared_to([5, 4]), off * off);

    // in three dimensions there is no signed area at all, only its square
    let camera = Camera::<3>::new([1, 1, 0], [3, 4, 0]);
    assert_eq!(camera.area_squared_to([4, 5, 0]), 0);
    assert!(camera.area_squared_to([4, 5, 1]) > 0);
    assert_eq!(camera.area_squared_to([4, 5, 9]) > 0, true);
}
