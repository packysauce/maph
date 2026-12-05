//! The second moment: an average converted into a count.

use proofcarry::moment::{
    ASecondMomentBoundsACount, FAMILIES, ParsevalIsTheSecondMomentComputedTwoWays, SEQUENCES,
    count_at_least, second_moment, total,
};

const BOUNDS: ASecondMomentBoundsACount = ASecondMomentBoundsACount::witness();
const PARSEVAL: ParsevalIsTheSecondMomentComputedTwoWays =
    ParsevalIsTheSecondMomentComputedTwoWays::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (BOUNDS, PARSEVAL);
}

#[test]
fn a_second_moment_bounds_a_count_at_every_threshold() {
    for family in FAMILIES {
        let moment = second_moment(family);
        for threshold in 1..=12i64 {
            assert!(
                count_at_least(family, threshold) * threshold * threshold <= moment,
                "{family:?} at {threshold}"
            );
        }
    }
}

#[test]
fn the_bound_is_attained_by_a_single_spike() {
    // one member at the threshold and nothing else: equality, so the inequality is not vacuous
    let spike = [5, 0, 0, 0];
    assert_eq!(count_at_least(spike, 5) * 25, second_moment(spike));
    // and a flat family has no large members at all, which is the useful direction
    assert_eq!(count_at_least([1, 1, 1, 1], 2), 0);
    assert_eq!(second_moment([1, 1, 1, 1]), 4);
}

#[test]
fn the_first_moment_does_not_determine_the_second() {
    // both sum to nine
    let flat = [1, 1, 1, 6];
    let even = [3, 2, 2, 2];
    assert_eq!(total(flat), total(even));
    // and the second moments are 39 and 21: a different fact, not a refinement
    assert_eq!(second_moment(flat), 39);
    assert_eq!(second_moment(even), 21);
    // so the count of large members differs for the same mean: at four, one family has a member that big
    // and the other does not
    assert_eq!(count_at_least(flat, 4), 1);
    assert_eq!(count_at_least(even, 4), 0);
}

#[test]
fn parseval_is_the_same_number_counted_twice() {
    for sequence in SEQUENCES {
        let spectrum = proofcarry::unitary::dft::<proofcarry::gauss::Root<4>, 4>(sequence);
        let spectral: i64 = spectrum
            .iter()
            .map(|entry| entry.squared_modulus().expect("a whole modulus"))
            .sum();
        assert_eq!(spectral, 4 * second_moment(sequence), "{sequence:?}");
    }
}

#[test]
fn the_negative_entries_are_counted_by_magnitude() {
    // a family straddling zero: the magnitude is what the moment and the count both use
    assert_eq!(count_at_least([-7, 2, 0, 7], 7), 2);
    // 49 + 4 + 0 + 49, and the magnitude is why the two sevens both count
    assert_eq!(second_moment([-7, 2, 0, 7]), 102);
    assert!(count_at_least([-7, 2, 0, 7], 7) * 49 <= 102);
}
