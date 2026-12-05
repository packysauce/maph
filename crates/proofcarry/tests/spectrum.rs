//! The DFT of a bit sequence, exactly: a set bit is a monomial per frequency.

use proofcarry::gauss::Root;
use proofcarry::spectrum::{ParsevalForBits, TheFrequencyIsAMonomial, dft, popcount};

const FOUR: ParsevalForBits<Root<4>, 0b1011, 4> = ParsevalForBits::<Root<4>, 0b1011, 4>::witness();
const FIVE: ParsevalForBits<Root<5>, 0b10101, 5> =
    ParsevalForBits::<Root<5>, 0b10101, 5>::witness();
const EIGHT: ParsevalForBits<Root<8>, 0b1100_1100, 8> =
    ParsevalForBits::<Root<8>, 0b1100_1100, 8>::witness();
const MONOMIAL: TheFrequencyIsAMonomial = TheFrequencyIsAMonomial::witness();

#[test]
fn parseval_holds_for_bits_in_every_length_tested() {
    let _ = (FOUR, FIVE, EIGHT, MONOMIAL);
    // 0b1011 over four points: 4 * 3 = 12
    assert_eq!(ParsevalForBits::<Root<4>, 0b1011, 4>::energy(), Some(12));
    // three bits over five points: 5 * 3 = 15
    assert_eq!(ParsevalForBits::<Root<5>, 0b10101, 5>::energy(), Some(15));
    // four bits over eight points: 8 * 4 = 32
    assert_eq!(
        ParsevalForBits::<Root<8>, 0b1100_1100, 8>::energy(),
        Some(32)
    );
    // and the empty mask has no energy at all
    assert_eq!(ParsevalForBits::<Root<4>, 0, 4>::energy(), Some(0));
}

#[test]
fn the_zeroth_frequency_counts_the_bits() {
    for (mask, size) in [(0b1011u64, 4usize), (0b0001, 4), (0b1111, 4)] {
        let spectrum = dft::<Root<4>>(mask, size);
        assert_eq!(spectrum[0].as_rational(), Some(popcount(mask, size) as i64));
    }
}

#[test]
fn one_bit_is_one_monomial_per_frequency() {
    // a single bit at position two over eight points: frequencies are 8th roots of unity
    let single = dft::<Root<8>>(0b0000_0100, 8);
    assert_eq!(single[0].as_rational(), Some(1));
    // frequency two is zeta_8^4 = -1
    assert_eq!(single[2].as_rational(), Some(-1));
    // frequency four is zeta_8^8 = 1
    assert_eq!(single[4].as_rational(), Some(1));
    // and every other frequency is a genuine non-rational cyclotomic integer
    assert!(single[1].as_rational().is_none());
    assert!(single[3].as_rational().is_none());
}

#[test]
fn a_character_table_transforms_to_its_gauss_sum() {
    // the second component of the mod-four character is -1, so this is not a bitmask, but its
    // absolute spectrum is a bitmask: the set of residues where the character is nonzero
    let support = 0b1010u64; // positions 1 and 3
    let spectrum = dft::<Root<4>>(support, 4);
    // position 1 contributes i^k and position 3 contributes i^(3k)
    assert_eq!(spectrum[0].as_rational(), Some(2));
    assert_eq!(spectrum[2].as_rational(), Some(-2));
    // and Parseval checks: 4 * 2 = 8 = 4 + 0 + 4 + 0
    assert_eq!(ParsevalForBits::<Root<4>, 0b1010, 4>::energy(), Some(8));
}
