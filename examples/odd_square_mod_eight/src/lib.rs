//! Eight divides `n² − 1` whenever `n` is odd.
//!
//! Write `n = 2a + 1`. Then `n² − 1 = 4a(a + 1)`, and `a(a + 1)` is even, so
//! `n² − 1` is a multiple of eight. This crate checks the computation in the
//! tower instead of restating the algebra.

#![forbid(unsafe_code)]

use proofcarry::binary::{DivisibleByEight, Minus, Odd, Shape, Times, number};

/// Eight divides `N² − 1`, for every odd `N`.
///
/// In the tower the low bits *are* the residue mod 2^k, so "divisible by eight"
/// is a shape: three zero bits at the bottom.
pub trait EightDividesOddSquareMinusOne {}
impl<N> EightDividesOddSquareMinusOne for N
where
    N: Odd + Times<N>,
    <N as Times<N>>::Output: Minus<number!(1)>,
    <<N as Times<N>>::Output as Minus<number!(1)>>::Output: DivisibleByEight,
{
}

/// Ask the claim for a number you name.
///
/// An even number does not qualify:
///
/// ```compile_fail
/// use odd_square_mod_eight::odd_square_leaves_one;
/// use proofcarry::binary::number;
///
/// odd_square_leaves_one::<number!(4)>();
/// ```
pub fn odd_square_leaves_one<N: EightDividesOddSquareMinusOne>() -> &'static str {
    "n² − 1 is a multiple of eight"
}

/// `N² − 1`, as a number you can print.
pub const fn square_minus_one<N>() -> usize
where
    N: Times<N>,
    <N as Times<N>>::Output: Minus<number!(1)>,
    <<N as Times<N>>::Output as Minus<number!(1)>>::Output: Shape,
{
    <<<N as Times<N>>::Output as Minus<number!(1)>>::Output as Shape>::COUNT
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim<N: EightDividesOddSquareMinusOne>() {}

    #[test]
    fn odd_squares_leave_one_modulo_eight() {
        claim::<number!(1)>();
        claim::<number!(3)>();
        claim::<number!(5)>();
        claim::<number!(9)>();
        claim::<number!(255)>();
    }

    #[test]
    fn the_values_match_the_algebra() {
        assert_eq!(square_minus_one::<number!(1)>(), 0);
        assert_eq!(square_minus_one::<number!(3)>(), 8);
        assert_eq!(square_minus_one::<number!(5)>(), 24);
        assert_eq!(square_minus_one::<number!(9)>(), 80);
        assert_eq!(square_minus_one::<number!(255)>(), 65024);
    }
}
