//! The braid word and the link it closes into, taken from outside the crate.

use maph::braid::{TheExponentSumIsTheLinking, components, exponent_sum, linking, ones};
use maph::link::{TheLinkNumberScalesWithTheWord, TheTwoCrossingsCloseToTheLink};

const SUM: TheExponentSumIsTheLinking = TheExponentSumIsTheLinking::witness();
const CROSS: TheTwoCrossingsCloseToTheLink = TheTwoCrossingsCloseToTheLink::witness();
const SCALES: TheLinkNumberScalesWithTheWord = TheLinkNumberScalesWithTheWord::witness();

#[test]
fn the_exponent_sum_is_the_linking_number() {
    let _ = SUM;
    // σ₁σ₁: two crossings one way
    assert_eq!(exponent_sum(2, 0b00), 2);
    assert_eq!(linking(2, 0b00), Some(1));
    // its mirror, two the other way
    assert_eq!(exponent_sum(2, 0b11), -2);
    assert_eq!(linking(2, 0b11), Some(-1));
    // four crossings one way wind twice
    assert_eq!(linking(4, 0b0000), Some(2));
    // a cancelled pair is unlinked, not refused
    assert_eq!(linking(2, 0b01), Some(0));
}

#[test]
fn an_odd_word_is_not_a_link() {
    // one crossing closes to a single strand: no linking number at all
    assert_eq!(exponent_sum(1, 0b0), 1);
    assert_eq!(linking(1, 0b0), None);
    assert_eq!(components(1, 0b0), 1);
    assert!(TheExponentSumIsTheLinking::one_crossing_is_not_a_link());
    // three crossings either way are still odd
    assert_eq!(linking(3, 0b010), None);
    assert_eq!(components(3, 0b010), 1);
}

#[test]
fn ones_counts_the_mirrored_crossings() {
    assert_eq!(ones(4, 0b0000), 0);
    assert_eq!(ones(4, 0b1111), 4);
    assert_eq!(ones(4, 0b0101), 2);
    // the sum is the length minus twice the mirrored ones, so they cancel in pairs
    assert_eq!(exponent_sum(4, 0b1001), 0);
}

#[test]
fn the_word_and_the_geometry_agree() {
    let _ = CROSS;
    assert_eq!(TheTwoCrossingsCloseToTheLink::from_the_word(), 1);
    let geometry = TheTwoCrossingsCloseToTheLink::from_the_geometry();
    assert_eq!(geometry.abs(), 1);
    // the two-crossing word is the square Hopf link, so the number is the same from both sides
    assert_eq!(
        geometry.abs(),
        TheTwoCrossingsCloseToTheLink::from_the_word()
    );
}

#[test]
fn the_link_number_scales_with_the_word() {
    let _ = SCALES;
    // four crossings one way wind twice, where two wind once
    assert_eq!(TheLinkNumberScalesWithTheWord::from_the_word(), 2);
    assert_eq!(linking(2, 0b00), Some(1));
    assert_eq!(linking(6, 0b000000), Some(3));
    // and the doubled geometry counts two in every view that can count at all
    assert!(TheLinkNumberScalesWithTheWord::count_views(2, true) >= 1);
    assert!(TheLinkNumberScalesWithTheWord::count_views(1, false) >= 1);
}
