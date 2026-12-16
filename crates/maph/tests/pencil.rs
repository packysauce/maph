//! The pencil through the diagonal: normals perpendicular to 1, the side of a plane, and the lune a finite
//! pencil always leaves open.

use maph::pencil::{
    EveryPencilNormalIsPerpendicularToOne, PENCIL_NORMALS, TheCrowdedPencilLeavesALune, dot, ones,
    perpendicular_to_one, side,
};

#[test]
fn the_pencil_normals_are_perpendicular_to_the_diagonal() {
    let axis: [i64; 3] = ones();
    assert_eq!(axis, [1, 1, 1]);
    for normal in PENCIL_NORMALS {
        assert_eq!(dot(normal, axis), 0, "a normal was not perpendicular to 1");
        assert!(perpendicular_to_one(normal));
    }
    let _ = EveryPencilNormalIsPerpendicularToOne::witness();
}

#[test]
fn the_side_is_the_sign_of_the_normal_dot_the_offset() {
    // the plane n·x = 0 with n = (1, -1, 0) contains the diagonal; (1, 0, 0) is on the + side
    assert_eq!(side([1, -1, 0], [0, 0, 0], [1, 0, 0]), 1);
    assert_eq!(side([1, -1, 0], [0, 0, 0], [0, 1, 0]), -1);
    assert_eq!(side([1, -1, 0], [0, 0, 0], [1, 1, 0]), 0);
}

#[test]
fn a_finite_pencil_leaves_a_lune_open() {
    let _ = TheCrowdedPencilLeavesALune::<3>::witness();
}
