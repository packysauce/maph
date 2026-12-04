//! A tube's round trip: the truncation is the turning point, and the length needed is log T.

use proofcarry::lemniscate::Frac;
use proofcarry::tube::{
    TheTruncationKeepsOneOfEachReflection, TheTubeLengthIsTheErrorBound, reflection,
};

const ROUND_TRIP: TheTruncationKeepsOneOfEachReflection<144, 4> =
    TheTruncationKeepsOneOfEachReflection::<144, 4>::witness();
const TIGHT: TheTruncationKeepsOneOfEachReflection<36, 6> =
    TheTruncationKeepsOneOfEachReflection::<36, 6>::witness();
const SHORT: TheTubeLengthIsTheErrorBound<3, 6> = TheTubeLengthIsTheErrorBound::<3, 6>::witness();
const LONGER: TheTubeLengthIsTheErrorBound<5, 6> = TheTubeLengthIsTheErrorBound::<5, 6>::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (ROUND_TRIP, TIGHT, SHORT, LONGER);
}

#[test]
fn the_product_is_constant_so_the_pairing_is_a_reflection() {
    // n * reflection(n) is the round-trip constant, for every n
    let round_trip = Frac::new(120, 6);
    for n in 1..=12usize {
        let there = Frac::new(n as i128, 1);
        let back = reflection(120, 6, n);
        let product = there.mul(&back);
        assert_eq!(product.numerator(), round_trip.numerator());
        assert_eq!(product.denominator(), round_trip.denominator());
    }
    // and the fixed point is the square root, which is the truncation
    assert_eq!(
        TheTruncationKeepsOneOfEachReflection::<144, 4>::turning_point(),
        6
    );
    assert_eq!(
        TheTruncationKeepsOneOfEachReflection::<36, 6>::turning_point(),
        2
    );
}

#[test]
fn keeping_the_terms_below_the_turning_point_keeps_one_of_each_pair() {
    // every term below the turning point reflects to a term above it
    for height in [36usize, 100, 144, 400] {
        let turning = proofcarry::error::isqrt(height / 4);
        for n in 1..turning {
            let back = reflection(height, 4, n);
            assert!(
                back.numerator() > (turning as i128) * back.denominator(),
                "a term below the turning point reflected below it"
            );
        }
    }
}

#[test]
fn the_length_a_tube_would_need_grows_with_the_height() {
    // at a height of two to the thirty-seventh the level count is thirty-seven
    assert_eq!(
        TheTubeLengthIsTheErrorBound::<3, 6>::levels(137_438_953_472),
        37
    );
    // so the length needed at that height is 37 / 12, which is the three it has to beat
    assert_eq!(
        TheTubeLengthIsTheErrorBound::<3, 6>::length_needed(137_438_953_472),
        3
    );
    // and it never comes back down
    let mut height = 1usize;
    let mut previous = 0usize;
    for _ in 0..20 {
        let needed = TheTubeLengthIsTheErrorBound::<3, 6>::length_needed(height);
        assert!(needed >= previous);
        previous = needed;
        height *= 2;
    }
    // a longer tube needs a higher height to be beaten, which is the same statement backwards
    assert!(
        TheTubeLengthIsTheErrorBound::<5, 6>::height_that_beats_the_tube()
            > TheTubeLengthIsTheErrorBound::<3, 6>::height_that_beats_the_tube()
    );
}
