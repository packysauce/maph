//! Gauss–Bonnet for polygons: turn at every corner, total exactly one turn.

use proofcarry::gon::{ClosesUp, Euler, Regular, TurningNumber};

#[test]
fn a_polygons_corners_turn_exactly_one_full_turn() {
    // three, four, five, six: the exterior angles are 1/n each, and n of them is one
    assert_eq!(Regular::<3>::exterior(), (1, 3));
    assert_eq!(Regular::<4>::exterior(), (1, 4));
    assert_eq!(Regular::<5>::exterior(), (1, 5));
    assert_eq!(Regular::<6>::exterior(), (1, 6));

    let _ = ClosesUp::<3>::witness();
    let _ = ClosesUp::<4>::witness();
    let _ = ClosesUp::<5>::witness();
    let _ = ClosesUp::<6>::witness();
    for _ in 0..1 {
        assert_eq!(ClosesUp::<3>::total_turn(), (1, 1));
        assert_eq!(ClosesUp::<99>::total_turn(), (1, 1));
    }

    // and the interior angles total (n - 2)/2 turns: a half for a triangle, one for a square
    assert_eq!(ClosesUp::<3>::total_interior(), (1, 2));
    assert_eq!(ClosesUp::<4>::total_interior(), (1, 1));
    assert_eq!(ClosesUp::<5>::total_interior(), (3, 2));
    assert_eq!(ClosesUp::<6>::total_interior(), (2, 1));

    // interior plus exterior is half a turn at every corner, for every polygon. Compared
    // cross-multiplied, because the sum is not reduced and two equal fractions have many
    // spellings.
    fn half_a_turn(interior: (usize, usize), exterior: (usize, usize)) -> bool {
        let (i, d) = interior;
        let (e, f) = exterior;
        2 * (i * f + e * d) == d * f
    }
    for _ in 0..1 {
        assert!(
            half_a_turn(Regular::<3>::interior(), Regular::<3>::exterior()),
            "triangle"
        );
        assert!(
            half_a_turn(Regular::<4>::interior(), Regular::<4>::exterior()),
            "square"
        );
        assert!(
            half_a_turn(Regular::<7>::interior(), Regular::<7>::exterior()),
            "heptagon"
        );
        assert!(
            half_a_turn(Regular::<99>::interior(), Regular::<99>::exterior()),
            "99-gon"
        );
    }
}

#[test]
fn the_turning_number_is_one_and_the_inside_is_a_disc() {
    let _ = TurningNumber::<5>::witness();
    assert_eq!(TurningNumber::<5>::value(), 1);
    assert_eq!(TurningNumber::<5>::winds(), 1);

    let _ = Euler::<6>::witness();
    assert_eq!(Euler::<6>::boundary(), 0, "a closed loop has V - E = 0");
    assert_eq!(Euler::<6>::inside(), 1, "a polygon bounds a disc");
    assert_eq!(Euler::<6>::polygon_sum(), 4);
}

#[test]
fn a_point_and_a_line_are_not_polygons() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn refuses(body: impl FnOnce()) -> bool {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let answer = catch_unwind(AssertUnwindSafe(body)).is_err();
        std::panic::set_hook(previous);
        answer
    }

    assert!(refuses(|| {
        let _ = Regular::<2>::exterior();
    }));
    assert!(refuses(|| {
        let _ = Regular::<1>::interior();
    }));
    assert!(refuses(|| {
        let _ = ClosesUp::<2>::witness();
    }));
    assert!(!refuses(|| {
        let _ = ClosesUp::<3>::witness();
    }));
}
