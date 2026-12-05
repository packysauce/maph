//! The Riemann hypothesis, as a statement about bit lengths.
//!
//! `psi(x) - x` is `O(sqrt(x) log^2 x)` under the hypothesis. Take bit lengths and the whole
//! thing collapses to one sentence: the error has **half** the bit length of the range, plus
//! a few bits for the log factor.

use maph::binary::bit_length;
use maph::error::{HalfTheBitsWithin, HalvingHolds, READING, isqrt, log_squared_bits, root_bits};

#[test]
fn a_square_root_halves_the_bit_length_to_within_one_bit() {
    // the claim proper: every bit length, which is every number a machine word can hold
    assert_eq!(HalvingHolds::<64>::checked(), 64);
    let _ = HalvingHolds::<64>::witness();

    // and the bridge, measured past the window the statement uses: the bracket against the root
    let mut worst = 0isize;
    let mut at = 0usize;
    for x in 1..200_000usize {
        assert_eq!(
            root_bits(x),
            bit_length(isqrt(x)),
            "the bracket disagreed with the root at {x}"
        );
        let gap = 2 * bit_length(isqrt(x)) as isize - bit_length(x) as isize;
        if gap.abs() > worst.abs() {
            worst = gap;
            at = x;
        }
    }
    assert!(
        worst.abs() <= 1,
        "the gap reached {worst} at x = {at}, so one bit of slack is not enough"
    );

    // and the gate on both sides of the line
    let _ = HalfTheBitsWithin::<16, 1>::witness();
    assert_eq!(HalfTheBitsWithin::<16, 1>::error_bits(), 3);
    assert_eq!(HalfTheBitsWithin::<16, 1>::range_bits(), 5);
    assert_eq!(HalfTheBitsWithin::<1_000_000, 0>::error_bits() * 2, 20);
}

#[test]
fn the_error_is_half_the_bits_and_the_log_factor_is_noise() {
    // one sentence, and the same sentence in numbers
    assert!(READING.contains("half the bit length"));

    // at a million: twenty bits of range, ten bits of error
    assert_eq!(HalfTheBitsWithin::<1_000_000, 0>::range_bits(), 20);
    assert_eq!(HalfTheBitsWithin::<1_000_000, 0>::error_bits(), 10);

    // The log-squared factor is only noise *asymptotically*. At eight bits it costs as
    // much as the range itself, so the sentence "half the bits" is about large ranges, not
    // small ones — which is worth pinning rather than glossing.
    assert_eq!(
        log_squared_bits(8),
        8,
        "at eight bits the log factor costs everything"
    );
    for bits in [32usize, 64, 128, 256] {
        let cost = log_squared_bits(bits);
        assert!(
            cost <= bits / 2,
            "past 32 bits the log factor should be under half the range: {cost} at {bits}"
        );
        assert!(cost <= 2 * bit_length(bits));
    }

    // and the integer square root is the real one
    assert_eq!(isqrt(0), 0);
    assert_eq!(isqrt(1), 1);
    assert_eq!(isqrt(15), 3);
    assert_eq!(isqrt(16), 4);
    assert_eq!(isqrt(1_000_000), 1_000);
    for x in 1..2_000usize {
        let r = isqrt(x);
        assert!(r * r <= x, "too big at {x}");
        assert!((r + 1) * (r + 1) > x, "too small at {x}");
    }
}
