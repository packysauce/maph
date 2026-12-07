//! Hadamard above, an integer below: the sandwich the 2026 proof squeezes.

use maph::gram::{
    AnIntegerVolumeIsAtLeastOne, Hadamard, HadamardHolds, IntegerVolume, det_squared,
    hadamard_bound, signed_matrix,
};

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
    assert!(Hadamard::<4>::slack_when_slanted());
}

/// The statement's hard work is a predicate over entries, so it runs over a **window** of matrices rather than at one
/// scale: every signed entry in `-6 ..= 6` with every sign word, and the equality case is reached inside it.
#[test]
fn the_hadamard_predicate_holds_over_a_window_of_matrices() {
    let (_, sound) = HadamardHolds::VARIANTS[0];
    let mut attained = 0usize;
    for a in 0usize..=6 {
        for b in 0usize..=6 {
            for c in 0usize..=6 {
                for d in 0usize..=6 {
                    for signs in 0usize..16 {
                        let matrix = signed_matrix(a, b, c, d, signs);
                        assert!(sound(a, b, c, d, signs), "Hadamard failed on {matrix:?}");
                        if det_squared(matrix) == hadamard_bound(matrix) && det_squared(matrix) > 0
                        {
                            attained += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(
        attained > 0,
        "no matrix in the window attained the bound, so the equality case was never exercised"
    );

    // and the extremes a byte can name, where a wrapped product would show: every entry 0, 255 and the sign words
    for a in [0usize, 1, 2, 127, 128, 255] {
        for b in [0usize, 1, 2, 127, 128, 255] {
            for c in [0usize, 1, 2, 127, 128, 255] {
                for d in [0usize, 1, 2, 127, 128, 255] {
                    for signs in 0usize..16 {
                        let matrix = signed_matrix(a, b, c, d, signs);
                        assert!(
                            sound(a, b, c, d, signs),
                            "Hadamard failed at the byte extremes on {matrix:?}"
                        );
                    }
                }
            }
        }
    }
}

/// The mutated sibling has to die somewhere, or the statement does not separate it from the one-row slip.
#[test]
fn the_hadamard_fault_dies() {
    let (_, sound) = HadamardHolds::VARIANTS[0];
    let (label, fault) = HadamardHolds::VARIANTS[1];
    let mut killed = 0usize;
    for a in 0usize..=6 {
        for b in 0usize..=6 {
            for c in 0usize..=6 {
                for d in 0usize..=6 {
                    if sound(a, b, c, d, 0) && !fault(a, b, c, d, 0) {
                        killed += 1;
                    }
                }
            }
        }
    }
    assert!(killed > 0, "the fault `{label}` survived the window");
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

/// The volume's predicate over the same window, and the determinant slip that it has to kill.
#[test]
fn the_volume_predicate_holds_over_a_window_and_its_fault_dies() {
    let (_, sound) = AnIntegerVolumeIsAtLeastOne::VARIANTS[0];
    let (label, fault) = AnIntegerVolumeIsAtLeastOne::VARIANTS[1];
    let mut killed = 0usize;
    for a in 0usize..=6 {
        for b in 0usize..=6 {
            for c in 0usize..=6 {
                for d in 0usize..=6 {
                    for signs in 0usize..16 {
                        let matrix = signed_matrix(a, b, c, d, signs);
                        assert!(
                            sound(a, b, c, d, signs),
                            "an integer volume was neither zero nor at least one on {matrix:?}"
                        );
                        if sound(a, b, c, d, signs) && !fault(a, b, c, d, signs) {
                            killed += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(killed > 0, "the fault `{label}` survived the window");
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
