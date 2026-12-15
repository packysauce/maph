//! Projective geometric algebra, reached from outside the crate.

use maph::pga::{Blade, Pga, direction, homogeneous, plane, point};

#[test]
fn the_pga_claims_hold() {
    maph::pga::the_side_of_a_plane_is_its_pseudoscalar();
    maph::pga::the_meet_of_a_line_and_a_plane_lands_on_the_ray();
    maph::pga::the_join_of_two_points_holds_them();
    maph::pga::the_plane_through_three_points_holds_them();
    maph::pga::the_geometric_product_is_associative();
    maph::pga::the_dual_pairs_a_blade_with_the_pseudoscalar();
    maph::pga::the_reverse_is_a_sign_of_the_grade();
}

/// A ray from the origin through `(3, 0, 6)` meets `z = 5` at `t = 5/6`: the point `(5/2, 0, 5)`.
#[test]
fn a_ray_hits_a_wall_at_a_rational_point() {
    let eye = point(0, 0, 0);
    let target = point(3, 0, 6);
    let ray = eye.join(&target);
    let wall = plane(0, 0, 1, -5);
    let hit = ray.wedge(&wall);
    assert!(hit.is_grade(3));
    assert!(hit.proportional(&homogeneous(5, 0, 10, 2)));
    assert!(wall.wedge(&hit).is_zero(), "the hit is off the plane");
    assert!(
        hit.dual().wedge(&ray.dual()).is_zero(),
        "the hit is off the line"
    );
    // the facing: the plane's equation read on the direction is 6, the side the ray enters from
    assert_eq!(
        wall.wedge(&direction(3, 0, 6))
            .coefficient(Blade::PSEUDOSCALAR),
        6
    );
}

/// The plane through the three unit points is `x + y + z = 1`.
#[test]
fn the_plane_through_three_unit_points_closes_as_expected() {
    let face = point(1, 0, 0).join(&point(0, 1, 0)).join(&point(0, 0, 1));
    assert!(face.is_grade(1));
    assert!(face.proportional(&plane(1, 1, 1, -1)));
}

/// The side is the equation, and its sign flips with the side of the plane.
#[test]
fn the_side_is_the_equation_and_its_sign_flips() {
    let wall = plane(1, 0, 0, 0);
    assert_eq!(
        wall.wedge(&point(3, 2, 1)).coefficient(Blade::PSEUDOSCALAR),
        3
    );
    assert_eq!(
        wall.wedge(&point(-3, 2, 1))
            .coefficient(Blade::PSEUDOSCALAR),
        -3
    );
    assert!(wall.wedge(&point(0, 7, 7)).is_zero());
}

/// The mask table: `e1 e2 = e12`, `e2 e1 = -e12`, `e0² = 0`.
#[test]
fn the_masks_name_the_blades_they_say() {
    let e0 = Pga::basis(Blade::E0);
    let e1 = Pga::basis(Blade::E1);
    let e2 = Pga::basis(Blade::E2);
    let e12 = Pga::basis(Blade::E1.union(Blade::E2));
    assert_eq!(e12.coefficient(Blade::E1.union(Blade::E2)), 1);
    assert!(e1.mul(&e2).same(&e12));
    assert!(e2.mul(&e1).same(&e12.scale(-1)));
    assert!(e0.mul(&e0).is_zero());
    // and `e1 ∧ e2` is the line, while `e1 · e2` is the zero scalar
    assert!(e1.wedge(&e2).same(&e12));
    assert_eq!(e1.inner(&e1).scalar_part(), 1);
    assert_eq!(e1.inner(&e2).scalar_part(), 0);
}
