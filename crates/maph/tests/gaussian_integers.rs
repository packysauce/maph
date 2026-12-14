//! The Gaussian integer claims, evaluated.

use maph::gaussian_integers::{
    AnInertPrimeDividesBothParts, DoublingScalesTheGcd, TheDescentIsTightOnlyAtTheHalf,
    TheGreatestCommonDivisorIsACombination, TheSplitPrimesAreTheSumsOfTwoSquares, Zig,
    sqrt_of_minus_one, sum_of_two_squares,
};

// the claim evaluated at const time, so the sweep in the witness runs in the compiler and not in the test binary
const GCD: TheGreatestCommonDivisorIsACombination =
    TheGreatestCommonDivisorIsACombination::witness();
// the beano pair: the tower that extends the sweep's reach, and the boundary that says where the sweep is sharp
const TOWER: DoublingScalesTheGcd = DoublingScalesTheGcd::witness();
const SHARP: TheDescentIsTightOnlyAtTheHalf = TheDescentIsTightOnlyAtTheHalf::witness();

#[test]
fn every_gaussian_claim_is_evaluated() {
    let _ = (
        TheSplitPrimesAreTheSumsOfTwoSquares::witness(),
        AnInertPrimeDividesBothParts::witness(),
        TheGreatestCommonDivisorIsACombination::witness(),
        DoublingScalesTheGcd::witness(),
        TheDescentIsTightOnlyAtTheHalf::witness(),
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

/// The descent on the norm, and the two places it says something the integers do not.
#[test]
fn the_gcd_is_a_combination() {
    let _ = GCD;
    // 2 and 1+i: a prime of Z and a Gaussian integer that is not coprime to it, because 2 = -i (1+i)^2
    let g = Zig::new(2, 0).gcd(&Zig::new(1, 1));
    assert_eq!(g.norm(), 2);
    assert!(g.divides(&Zig::new(2, 0)) && g.divides(&Zig::new(1, 1)));
    // the certificate: x*2 + y*(1+i) = g
    let (from_combination, x, y) = Zig::new(2, 0).combination(&Zig::new(1, 1));
    let combined = x.times(&Zig::new(2, 0)).add(&y.times(&Zig::new(1, 1)));
    assert!(combined.same(&from_combination) && from_combination.same(&g));
    // over the integers the descent is the integer gcd
    assert_eq!(Zig::new(12, 0).gcd(&Zig::new(18, 0)).norm(), 36);
    // the division rounds both parts, which is what makes the norm descend: (5+4i)/3 = 1.67 + 1.33i -> 2 + i
    assert_eq!(rounding_of(Zig::new(5, 4), Zig::new(3, 0)), Zig::new(2, 1));
    // a tie stays with the truncated quotient, which is still within a half: (7+3i)/2 = 3.5 + 1.5i -> 3 + i
    assert_eq!(rounding_of(Zig::new(7, 3), Zig::new(2, 0)), Zig::new(3, 1));
    // four units, so a gcd is only ever a class of four associates
    assert_eq!(TheGreatestCommonDivisorIsACombination::unit_count(), 4);
}

fn rounding_of(z: Zig, w: Zig) -> Zig {
    z.nearest_quotient(&w)
}
