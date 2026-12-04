//! Circulation counts zeros; a circulation-free region holds none.

use proofcarry::circulation::{
    CirculationFreeHoldsNoZeros, HornIsCirculationFree, WindingsAdd, WindsNTimes, turns_of_power,
};
use proofcarry::sheaf::Winding;

// Every claim is a `const fn`, so these are the compiler's checks.
const ONE: WindsNTimes<1> = WindsNTimes::<1>::witness();
const THREE: WindsNTimes<3> = WindsNTimes::<3>::witness();
const ADDED: WindingsAdd<1, 2> = WindingsAdd::<1, 2>::witness();
const FREE: CirculationFreeHoldsNoZeros = CirculationFreeHoldsNoZeros::witness();
const HORN: HornIsCirculationFree<2> = HornIsCirculationFree::<2>::witness();

#[test]
fn the_turn_count_is_the_zero_count() {
    let _ = (ONE, THREE, ADDED, FREE, HORN);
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
