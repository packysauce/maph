//! The slider: a monotone stairstep, a theorem it cannot break, and a guess it can.

use proofcarry::demo::{
    FAMILIES, TheSliderBreaksTheGuessAndNotTheTheorem, TheSliderIsAStairstep, jump_size,
    loose_guess_holds, theorem_holds,
};

const STAIRSTEP: TheSliderIsAStairstep = TheSliderIsAStairstep::witness();
const CONTRAST: TheSliderBreaksTheGuessAndNotTheTheorem =
    TheSliderBreaksTheGuessAndNotTheTheorem::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (STAIRSTEP, CONTRAST);
}

#[test]
fn the_count_is_monotone_non_increasing_in_the_threshold() {
    for family in FAMILIES {
        let mut previous = i64::MAX;
        for threshold in 0..=13 {
            let here = proofcarry::moment::count_at_least(family, threshold);
            assert!(here <= previous, "{family:?} rose at t={threshold}");
            previous = here;
        }
    }
}

#[test]
fn the_jump_is_exactly_the_multiplicity_and_it_sums_to_the_family() {
    for family in FAMILIES {
        let mut total = 0usize;
        for (index, member) in family.iter().enumerate() {
            let magnitude = member.unsigned_abs();
            let count = family
                .iter()
                .filter(|other| other.unsigned_abs() == magnitude)
                .count();
            if family
                .iter()
                .take(index)
                .any(|earlier| earlier.unsigned_abs() == magnitude)
            {
                continue;
            }
            assert_eq!(
                jump_size(family, magnitude as i64),
                Some(count),
                "{family:?} at magnitude {magnitude}"
            );
            total += count;
        }
        assert_eq!(
            total,
            family.len(),
            "the jumps did not account for every member"
        );
    }
}

#[test]
fn the_theorem_survives_the_whole_travel_and_the_guess_does_not() {
    for family in FAMILIES {
        for threshold in 0..=13 {
            assert!(
                theorem_holds(family, threshold),
                "{family:?} at {threshold}"
            );
        }
    }
    // and the guess breaks for at least one family, at an exact threshold
    let family = FAMILIES[0];
    let first_broken = (0..=13)
        .find(|threshold| !loose_guess_holds(family, *threshold))
        .expect("the guess never broke");
    assert!(
        first_broken == 0 || loose_guess_holds(family, first_broken - 1),
        "the break had no clean edge"
    );
}

#[test]
fn a_flat_family_never_breaks_the_guess_so_the_contrast_is_real() {
    let flat = [1i64, 1, 1, 1, 1, 1];
    for threshold in 0..=13 {
        assert!(
            loose_guess_holds(flat, threshold),
            "the flat family broke at {threshold}, so there is no never-breaking case"
        );
    }
}
