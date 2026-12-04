//! Circulation counts zeros; a circulation-free region holds none.

use proofcarry::circulation::{
    AZeroIsACone, CirculationFreeHoldsNoZeros, CountSplitsIntoMirrorAndWobble,
    HornIsCirculationFree, TwinPairCountsTwo, WindingsAdd, WindsNTimes, turns_of_power,
};
use proofcarry::sheaf::Winding;

// Every claim is a `const fn`, so these are the compiler's checks.
const ONE: WindsNTimes<1> = WindsNTimes::<1>::witness();
const THREE: WindsNTimes<3> = WindsNTimes::<3>::witness();
const ADDED: WindingsAdd<1, 2> = WindingsAdd::<1, 2>::witness();
const FREE: CirculationFreeHoldsNoZeros = CirculationFreeHoldsNoZeros::witness();
const HORN: HornIsCirculationFree<2> = HornIsCirculationFree::<2>::witness();
const TWINS: TwinPairCountsTwo = TwinPairCountsTwo::witness();
const CONE: AZeroIsACone<1> = AZeroIsACone::<1>::witness();
const DOUBLE_CONE: AZeroIsACone<2> = AZeroIsACone::<2>::witness();
const SPLIT: CountSplitsIntoMirrorAndWobble<20, 1> =
    CountSplitsIntoMirrorAndWobble::<20, 1>::witness();

#[test]
fn the_turn_count_is_the_zero_count() {
    let _ = (
        ONE,
        THREE,
        ADDED,
        FREE,
        HORN,
        TWINS,
        SPLIT,
        CONE,
        DOUBLE_CONE,
    );
    assert_eq!(WindsNTimes::<1>::turns(), 1);
    assert_eq!(WindsNTimes::<3>::turns(), 3);
    assert!(WindsNTimes::<3>::says().contains("additive"));
}

#[test]
fn the_count_does_not_depend_on_how_finely_the_loop_is_walked() {
    // one turn, sampled coarsely and finely
    assert_eq!(turns_of_power::<1, 4>(), (4, 4));
    assert_eq!(turns_of_power::<1, 40>(), (40, 40));
    // and four zeros' worth, the same way round
    assert_eq!(turns_of_power::<4, 4>(), (16, 4));
    assert_eq!(turns_of_power::<4, 40>(), (160, 40));
    // the two samplings agree as fractions
    assert_eq!(16 * 40, 160 * 4);
}

#[test]
fn turns_add_where_zeros_add() {
    assert_eq!(WindingsAdd::<1, 2>::total(), 3);
    assert_eq!(WindingsAdd::<2, 2>::total(), 4);
    assert_eq!(WindingsAdd::<0, 3>::total(), 3);
    // a product with one zero-free factor keeps the other factor's count
    assert_eq!(WindingsAdd::<0, 5>::total(), WindsNTimes::<5>::turns());
}

#[test]
fn a_loop_with_no_circulation_holds_no_zeros() {
    assert_eq!(CirculationFreeHoldsNoZeros::zeros_inside(), 0);
    // and the same fact in the sheaf module's words: a closed walk does not obstruct gluing
    assert!(!Winding::<0>::is_obstructed());
    assert!(Winding::<1>::is_obstructed());
    assert_eq!(Winding::<4>::shift(), (4, 1));
}

#[test]
fn the_horn_is_a_circulation_free_region() {
    assert_eq!(HornIsCirculationFree::<2>::turns(), 0);
    assert_eq!(HornIsCirculationFree::<5>::turns(), 0);
}

#[test]
fn a_count_says_how_many_never_where() {
    assert!(TwinPairCountsTwo::says().contains("never where"));
    assert_eq!(TwinPairCountsTwo::around_one(), 1);
    assert_eq!(TwinPairCountsTwo::around_both(), 2);
    // a loop around both twins reads exactly like a loop around two zeros on the line
    assert_eq!(
        TwinPairCountsTwo::around_both(),
        TwinPairCountsTwo::two_on_the_line()
    );
}

#[test]
fn the_count_splits_into_mirror_and_wobble() {
    assert_eq!(CountSplitsIntoMirrorAndWobble::<20, 1>::total(), 21);
    assert_eq!(CountSplitsIntoMirrorAndWobble::<100, 7>::total(), 107);
    // a small wobble certifies the list; a large one does not
    assert!(CountSplitsIntoMirrorAndWobble::<20, 1>::certified_when::<2>());
    assert!(!CountSplitsIntoMirrorAndWobble::<20, 5>::certified_when::<2>());
    assert!(CountSplitsIntoMirrorAndWobble::<20, 5>::certified_when::<5>());
}

#[test]
fn a_zero_is_a_cone_with_one_wreath_per_order() {
    assert!(AZeroIsACone::<1>::says().contains("cone"));
    assert_eq!(AZeroIsACone::<1>::wreaths(), 1);
    assert_eq!(AZeroIsACone::<2>::wreaths(), 2);
    assert_eq!(AZeroIsACone::<3>::wreaths(), 3);
    // straight sides: the height is proportional to the distance, at every distance
    assert!(AZeroIsACone::<1>::doubling_doubles_the_height());
    assert!(AZeroIsACone::<7>::doubling_doubles_the_height());
}
