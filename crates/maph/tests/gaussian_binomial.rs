//! The Gaussian-binomial period of OEIS A392059, computed exactly.

use maph::gaussian_binomial::{
    LIMIT, TheProductIsNotAPeriod, TwiceTheProductIsTheLeastPeriod, a, is_period, modulus,
    no_proper_divisor_is_a_period,
};

const NOT_A_PERIOD: TheProductIsNotAPeriod = TheProductIsNotAPeriod::witness();
const LEAST: TwiceTheProductIsTheLeastPeriod = TwiceTheProductIsTheLeastPeriod::witness();

#[test]
fn every_gaussian_binomial_claim_is_evaluated() {
    let _ = (NOT_A_PERIOD, LEAST);
}

/// `a(n)` against the published values, and the least period against the claim that it doubles.
#[test]
fn the_sequence_and_its_period() {
    // OEIS A392059: 1, 2, 6, 12, 12, 12, 84, 168
    let published = [1i64, 2, 6, 12, 12, 12, 84, 168];
    for (index, expected) in published.iter().enumerate() {
        let n = (index + 1) as i64;
        assert_eq!(a(n), *expected, "a({n})");
    }
    // the least period, found by search rather than by the divisor trick
    for n in 1..=LIMIT {
        let m = modulus(n);
        let least = (1..=2 * a(n)).find(|k| is_period(n, *k, &m)).unwrap();
        assert_eq!(least, 2 * a(n), "least period for n = {n}");
    }
}

/// The n = 1 case spelled out: the shift by i is not a symmetry, the shift by 2i is.
#[test]
fn the_smallest_counterexample() {
    let m = modulus(1); // 1 + i
    assert!(!is_period(1, 1, &m), "k = 1 = a(1) must not be a period");
    assert!(is_period(1, 2, &m), "k = 2 must be a period");
    // and no proper divisor of 2 is a period
    assert!(no_proper_divisor_is_a_period(1, 2, &m));
    // the modulus really is 1 + i, and it does not divide i
    assert_eq!((m.a, m.b), (1, 1));
}
