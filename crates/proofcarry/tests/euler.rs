//! The Euler product: the sum and the product collect the same numbers, once each.

use proofcarry::euler::{
    Coefficient, DEPTH, PRIMES, TheLocalFactorTelescopes, TheProductCollectsEachNumberOnce,
    exponents_of, from_exponents, local_partial, local_value, series_value,
};
use proofcarry::lemniscate::Frac;

const COLLECTS: TheProductCollectsEachNumberOnce = TheProductCollectsEachNumberOnce::witness();
const TELESCOPES: TheLocalFactorTelescopes = TheLocalFactorTelescopes::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (COLLECTS, TELESCOPES);
}

#[test]
fn the_window_and_the_factoring_agree_both_ways() {
    // the number and its exponent vector determine one another
    for a in 0..=2usize {
        for b in 0..=2usize {
            let powers = [a, b, 0, 0];
            let n = from_exponents(powers);
            assert_eq!(exponents_of(n), Some(powers));
        }
    }
    // and a prime outside the window is refused rather than guessed at
    assert_eq!(exponents_of(11), None);
    assert_eq!(exponents_of(13 * 2), None);
}

#[test]
fn the_two_algorithms_agree_at_every_number_in_the_window() {
    let mut checked = 0usize;
    let mut a = 0usize;
    while a <= DEPTH {
        let mut b = 0usize;
        while b <= DEPTH {
            let mut c = 0usize;
            while c <= DEPTH {
                let mut d = 0usize;
                while d <= DEPTH {
                    let powers = [a, b, c, d];
                    let n = from_exponents(powers);
                    // counting prime factors, against multiplying the local values
                    assert_eq!(
                        series_value(Coefficient::One, n),
                        local_value(Coefficient::One, powers)
                    );
                    assert_eq!(
                        series_value(Coefficient::Liouville, n),
                        local_value(Coefficient::Liouville, powers),
                        "the product and the sum disagreed at {n}"
                    );
                    checked += 1;
                    d += 1;
                }
                c += 1;
            }
            b += 1;
        }
        a += 1;
    }
    assert_eq!(checked, (DEPTH + 1).pow(4));
}

#[test]
fn liouville_is_completely_multiplicative_where_it_is_checked() {
    // the coefficient that is not constantly one, so the agreement above is not a check of 1 == 1
    assert_eq!(Coefficient::Liouville.apply(1), 1);
    assert_eq!(Coefficient::Liouville.apply(2), -1);
    assert_eq!(Coefficient::Liouville.apply(4), 1);
    assert_eq!(Coefficient::Liouville.apply(6), 1);
    assert_eq!(Coefficient::Liouville.apply(8), -1);
    // and a prime power is the power of the prime's value
    assert_eq!(
        Coefficient::Liouville.at_power(2, 5),
        Coefficient::Liouville.apply(32)
    );
}

#[test]
fn the_local_factor_telescopes_without_taking_a_limit() {
    // (1 - Ax) * (1 + Ax + ... + A^2 x^2) = 1 - A^3 x^3, at x = 1/2 and a = 1
    let x = Frac::new(1, 2);
    let partial = local_partial(Coefficient::One, 2, x, 3);
    assert_eq!((partial.numerator(), partial.denominator()), (7, 4));
    let left = Frac::one().sub(&x);
    let product = left.mul(&partial);
    // 1 - x^3 = 7/8
    assert_eq!((product.numerator(), product.denominator()), (7, 8));
}

#[test]
fn the_window_is_the_whole_window() {
    // four primes at three exponents each is 256 numbers
    assert_eq!((DEPTH + 1).pow(4), 256);
    assert_eq!(PRIMES.len(), 4);
    // and the largest one is the product of the largest prime powers
    assert_eq!(
        from_exponents([3, 3, 3, 3]),
        2 * 2 * 2 * 3 * 3 * 3 * 5 * 5 * 5 * 7 * 7 * 7
    );
}
