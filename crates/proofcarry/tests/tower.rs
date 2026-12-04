//! Interleaving keeps both fields; Gaussian packing does not keep their product.

use proofcarry::tower::{
    GaussianPackingMixesTheSlots, SplitComplexRestores, TupleSurvivesTheTower, coefficient_has_bit,
    coefficient_of, exponent_has_bit, exponent_of, gaussian_product, interleave, the_split_tower,
};

const TOWER: TupleSurvivesTheTower = TupleSurvivesTheTower::witness();
const MIXES: GaussianPackingMixesTheSlots = GaussianPackingMixesTheSlots::witness();
const SPLIT: SplitComplexRestores = SplitComplexRestores::witness();

#[test]
fn two_fields_fit_in_one_word() {
    let _ = (TOWER, MIXES, SPLIT);
    for (coefficient, exponent) in [(0u32, 0u32), (5, 9), (0xFFFF, 0x1234), (u32::MAX, u32::MAX)] {
        let word = interleave(coefficient, exponent);
        assert_eq!(coefficient_of(word), coefficient);
        assert_eq!(exponent_of(word), exponent);
    }
    // and the fields really do not touch: changing one leaves the other's bits alone
    let word = interleave(0b1011_0101, 0b0000_0110);
    assert!(coefficient_has_bit(word, 0));
    assert!(coefficient_has_bit(word, 2));
    assert!(!coefficient_has_bit(word, 1));
    assert!(!exponent_has_bit(word, 0));
    assert!(exponent_has_bit(word, 1));
    assert!(exponent_has_bit(word, 2));
}

#[test]
fn the_gaussian_product_mixes_the_slots() {
    // (2 + i)(3 + i) = 5 + 5i
    assert_eq!(gaussian_product((2, 1), (3, 1)), (5, 5));
    // which is neither 6 nor 1, the componentwise answer
    assert_eq!(GaussianPackingMixesTheSlots::componentwise(), (6, 1));
    assert_eq!(GaussianPackingMixesTheSlots::the_product(), (5, 5));
    assert!(GaussianPackingMixesTheSlots::says().contains("loses"));
}

#[test]
fn the_split_tower_restores_the_componentwise_product() {
    // (1 + 2j)(3 + 4j) = 11 + 10j with j^2 = 1
    assert_eq!(the_split_tower((1, 2), (3, 4)), (11, 10));
    // and the idempotent pair {a+b, a-b} multiplies componentwise
    assert_eq!((1 + 2) * (3 + 4), 21);
    assert_eq!((1 - 2) * (3 - 4), 1);
    assert_eq!((11 + 10, 11 - 10), (21, 1));
    assert!(SplitComplexRestores::says().contains("halves"));
}

#[test]
fn the_tower_does_not_widen_the_word() {
    // both fields are 32 bits, and the packed word is 64: no savings, no loss
    let word = interleave(u32::MAX, u32::MAX);
    assert_eq!(word, u64::MAX);
    assert_eq!(coefficient_of(word), u32::MAX);
    assert_eq!(exponent_of(word), u32::MAX);
}
