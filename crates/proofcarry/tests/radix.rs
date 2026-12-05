//! The beano in any base: a bracket always, a polynomial only when you evaluate digits.

#![allow(clippy::needless_range_loop)] // the index is the digit position under test
use proofcarry::radix::{
    BracketHoldsInEveryBase, DigitsRoundTrip, digits, digits_of, power, value_of,
};

const ROUND: DigitsRoundTrip<512, 20> = DigitsRoundTrip::<512, 20>::witness();
const BRACKET: BracketHoldsInEveryBase<256, 16> = BracketHoldsInEveryBase::<256, 16>::witness();

#[test]
fn the_digit_count_brackets_the_logarithm_in_every_base() {
    let _ = (ROUND, BRACKET);
    for base in 2..=16u64 {
        for n in [1u64, 7, 63, 64, 255] {
            let d = digits(n, base);
            assert!(power(base, d - 1) <= n, "base {base}, n {n}, d {d}");
            assert!(n < power(base, d), "base {base}, n {n}, d {d}");
        }
    }
    // the edges are powers: one past a power of the base gains a digit
    assert_eq!(digits(power(10, 3) - 1, 10), 3);
    assert_eq!(digits(power(10, 3), 10), 4);
    assert_eq!(digits(power(2, 10) - 1, 2), 10);
    assert_eq!(digits(power(2, 10), 2), 11);
    assert_eq!(BracketHoldsInEveryBase::<256, 16>::edge_of(4, 10), 10_000);
}

#[test]
fn digits_round_trip_in_every_base() {
    assert!(DigitsRoundTrip::<512, 20>::holds_everywhere());
    for base in [2u64, 3, 7, 10, 16] {
        let (count, buffer) = digits_of::<64>(1234, base);
        assert_eq!(count, digits(1234, base));
        // read them back, least significant first
        let mut value = 0u64;
        let mut place = 1u64;
        for index in 0..count as usize {
            value += (buffer[index] as u64) * place;
            place *= base;
        }
        assert_eq!(value, 1234, "base {base}");
    }
}

#[test]
fn a_digit_string_is_a_polynomial_in_the_base() {
    // the same string, three bases: 1 + 0*beta + 0*beta^2 + 1*beta^3
    let string = [1u64, 0, 0, 1];
    assert_eq!(value_of(&string, 2), 9); // 1001 in binary
    assert_eq!(value_of(&string, 10), 1001);
    assert_eq!(value_of(&string, 7), 344); // 1 + 343
    // and the degree is the length minus one, in any base
    assert!(value_of(&string, 10) >= power(10, 3));
}

#[test]
fn the_staircase_is_not_a_polynomial() {
    // digits(n, beta) as a function of beta is a step function, not a polynomial:
    // between the edges it is constant, and it falls by one at each root of beta^d = n
    let n = 1000u64;
    assert_eq!(digits(n, 10), 4);
    assert_eq!(digits(n, 11), 3);
    assert_eq!(digits(n, 31), 3); // 31^2 = 961 <= 1000
    assert_eq!(digits(n, 32), 2); // 32^2 = 1024 > 1000
    // the edges are exactly the powers, so the boundaries are roots of beta^d = n
    for d in 2..5u32 {
        let edge = power(31, d - 1);
        if edge <= n {
            assert!(digits(n, 31) >= d);
        }
    }
}
