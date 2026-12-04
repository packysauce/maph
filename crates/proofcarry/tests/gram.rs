//! Hadamard above, an integer below: the sandwich the 2026 proof squeezes.

use proofcarry::gram::{Hadamard, IntegerVolume, det_squared, hadamard_bound};

const TIGHT: Hadamard<4> = Hadamard::<4>::witness();
const VOLUME: IntegerVolume<4> = IntegerVolume::<4>::witness();

#[test]
fn hadamard_holds_and_is_tight_exactly_for_perpendicular_rows() {
    let _ = (TIGHT, VOLUME);
    // a square: bound attained
    let square = [[4, 0], [0, 4]];
    assert_eq!(det_squared(square), 256);
    assert_eq!(hadamard_bound(square), 256);
    // a shear: strictly inside
    let shear = [[4, 4], [4, 0]];
    assert!(det_squared(shear) < hadamard_bound(shear));
    assert!(Hadamard::<4>::tight_when_perpendicular());
    assert!(!Hadamard::<4>::tight_when_slanted());
}

#[test]
fn an_integer_volume_is_at_least_one_or_zero() {
    // unimodular: exactly one, so no smaller positive volume exists
    assert_eq!(det_squared([[1, 0], [0, 1]]), 1);
    assert_eq!(det_squared([[0, 1], [1, 0]]), 1);
    // determinant minus one: still one when squared, which is why we square
    assert_eq!(det_squared([[0, -1], [1, 0]]), 1);
    // dependent: zero, and not a lattice
    assert_eq!(det_squared([[2, 4], [1, 2]]), 0);
    assert!(!IntegerVolume::<4>::well_formed([[2, 4], [1, 2]]));
    assert!(IntegerVolume::<4>::well_formed([[2, 1], [1, 3]]));
}

#[test]
fn the_two_halves_bracket_a_volume_from_both_sides() {
    // for a family of integer vectors the squared volume sits in [1, product of lengths]
    let families = [
        [[1i64, 0], [0, 1]],
        [[2, 1], [1, 3]],
        [[3, 4], [4, 3]],
        [[5, 0], [1, 1]],
    ];
    for family in families {
        let volume = det_squared(family);
        let bound = hadamard_bound(family);
        assert!(volume <= bound, "the sandwich broke");
        if volume != 0 {
            assert!(volume >= 1, "a nonzero integer volume fell below one");
        }
    }
}
