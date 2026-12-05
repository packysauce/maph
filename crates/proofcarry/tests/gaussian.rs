//! The Gaussian integer claims, evaluated.

use proofcarry::gaussian::{
    AnInertPrimeDividesBothParts, TheNormIsMultiplicative, TheSplitPrimesAreTheSumsOfTwoSquares,
    Zig, sqrt_of_minus_one, sum_of_two_squares,
};

#[test]
fn every_gaussian_claim_is_evaluated() {
    let _ = (
        TheSplitPrimesAreTheSumsOfTwoSquares::witness(),
        AnInertPrimeDividesBothParts::witness(),
        TheNormIsMultiplicative::witness(),
    );
}

/// The classification, stated on the primes a person would name.
#[test]
fn five_is_a_sum_of_two_squares_and_seven_is_not() {
    assert_eq!(sum_of_two_squares(5), Some((1, 2)));
    assert_eq!(sum_of_two_squares(13), Some((2, 3)));
    assert_eq!(sum_of_two_squares(7), None);
    assert_eq!(sum_of_two_squares(11), None);

    assert_eq!(sqrt_of_minus_one(5), Some(2)); // 2^2 = 4 = -1 mod 5
    assert_eq!(sqrt_of_minus_one(13), Some(5)); // 5^2 = 25 = -1 mod 13
    assert_eq!(sqrt_of_minus_one(7), None);

    // and the norm of (1 + 2i) is 5: the pair *is* the factorisation
    assert_eq!(Zig::new(1, 2).norm(), 5);
    assert_eq!(TheSplitPrimesAreTheSumsOfTwoSquares::checked(), 29);
}
