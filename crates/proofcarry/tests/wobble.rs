//! The wobble's three sizes stay in order, at every height a caller names.

use proofcarry::error::{WobbleLadder, wobble_if_hypothesis, wobble_known, wobble_typical};

const LADDER: WobbleLadder<20> = WobbleLadder::<20>::witness();
const DEEP: WobbleLadder<64> = WobbleLadder::<64>::witness();

#[test]
fn the_three_rungs_stay_in_order() {
    let _ = (LADDER, DEEP);
    for levels in 1..=64usize {
        let typical = wobble_typical(levels);
        let hypothesis = wobble_if_hypothesis(levels);
        let known = wobble_known(levels);
        assert!(typical <= hypothesis, "at {levels} levels");
        assert!(hypothesis <= known, "at {levels} levels");
        assert_eq!(known, levels);
    }
}

#[test]
fn the_hypothesis_rung_is_strictly_below_what_is_known() {
    // from four levels up, dividing by log log T costs at least one level
    for levels in 4..=64usize {
        assert!(
            wobble_if_hypothesis(levels) < wobble_known(levels),
            "at {levels} levels the equivalence bought nothing"
        );
    }
    // the numbers a reader actually meets: a million is twenty levels
    assert_eq!(wobble_known(20), 20);
    assert_eq!(wobble_if_hypothesis(20), 16);
    assert_eq!(wobble_typical(20), 2);
}

#[test]
fn the_bottom_of_the_ladder_is_still_a_ladder() {
    assert_eq!(wobble_typical(1), 0);
    assert_eq!(wobble_if_hypothesis(1), 1);
    assert_eq!(wobble_known(1), 1);
    assert!(WobbleLadder::<20>::says().contains("typical"));
}
