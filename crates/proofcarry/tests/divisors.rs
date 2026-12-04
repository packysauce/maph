//! Bits for the exponent, and a competition memory that does not survive.

use proofcarry::divisors::{
    AtMostTwoIsFalse, DegreeIsThePrimeCount, bits, divisor_count, multiplications, popcount,
    pow_by_squaring,
};

const DEGREE: DegreeIsThePrimeCount = DegreeIsThePrimeCount::witness();
const COUNTER: AtMostTwoIsFalse = AtMostTwoIsFalse::witness();

#[test]
fn squaring_reads_the_exponent_as_bits() {
    let _ = (DEGREE, COUNTER);
    // 2^10, 3^13, and the edge cases
    assert_eq!(pow_by_squaring(2, 10), 1024);
    assert_eq!(pow_by_squaring(3, 13), 1_594_323);
    assert_eq!(pow_by_squaring(7, 1), 7);
    assert_eq!(pow_by_squaring(9, 0), 1);
    // and the cost is bits plus popcount, minus the top bit twice
    for exponent in [1u64, 2, 3, 13, 255, 4096] {
        assert_eq!(
            multiplications(exponent),
            bits(exponent) + popcount(exponent) - 2,
            "exponent {exponent}"
        );
    }
    assert_eq!(multiplications(1), 0);
    assert_eq!(multiplications(4096), 12);
    assert_eq!(bits(255), 8);
    assert_eq!(popcount(255), 8);
}

#[test]
fn the_divisor_polynomial_has_the_prime_count_as_its_degree() {
    // degree one: a constant first difference
    let one = [5u32];
    let values: Vec<u64> = (0..4).map(|b| divisor_count(&one, b)).collect();
    let diffs: Vec<u64> = values.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(diffs.windows(2).all(|w| w[0] == w[1]), "{diffs:?}");

    // degree two: a constant second difference
    let two = [2u32, 3];
    let v: Vec<u64> = (0..5).map(|b| divisor_count(&two, b)).collect();
    let d1: Vec<u64> = v.windows(2).map(|w| w[1] - w[0]).collect();
    let d2: Vec<u64> = d1.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(d2.windows(2).all(|w| w[0] == w[1]), "{d2:?} var");

    assert_eq!(DegreeIsThePrimeCount::degree_of(&[2, 3]), 2);
    assert_eq!(DegreeIsThePrimeCount::leading_of(&[2, 3]), 6);
    assert_eq!(DegreeIsThePrimeCount::degree_of(&[1, 1, 1, 1]), 4);
}

#[test]
fn at_most_two_is_false_and_three_witnesses_it() {
    // all three share d(N^3) = 256
    assert_eq!(divisor_count(&[1, 1, 1, 1], 3), 256);
    assert_eq!(divisor_count(&[1, 1, 5], 3), 256);
    assert_eq!(divisor_count(&[5, 5], 3), 256);
    assert_eq!(AtMostTwoIsFalse::shared_power_count(), 256);

    // and give three different d(N)
    assert_eq!(AtMostTwoIsFalse::the_three(), [16, 24, 36]);
    assert_eq!(AtMostTwoIsFalse::distinct_counts(), 3);
    assert!(AtMostTwoIsFalse::says().contains("three is enough"));
}

#[test]
fn the_remembered_two_is_still_true_for_the_power_of_two() {
    // for a single prime power d(N^k) = a k + 1 determines a, hence d(N)
    for exponent in 1..40u32 {
        let d2 = divisor_count(&[exponent], 2);
        let recovered = (d2 - 1) / 2;
        assert_eq!(recovered as u32, exponent);
        assert_eq!(divisor_count(&[recovered as u32], 1), exponent as u64 + 1);
    }
}
