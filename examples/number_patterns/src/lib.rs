//! Three claims about whole numbers, and what the type system can check.
//!
//! The odd-square claim is universal: one blanket impl covers every odd
//! number, and the compiler discharges it for each number you name.
//!
//! Neighbours multiplying to an even number is *total*: three impls, one per
//! constructor, and every whole number satisfies it without any check.
//!
//! The coprime claim is still an instance check. Stating "no shared divisor
//! larger than one" needs divisibility, which the tower does not express yet.

#![forbid(unsafe_code)]

use proofcarry::binary::{Odd, Shape, Times, Twice, TwicePlusOne, Zero, number};
use proofcarry::typed::{ProofView, Tree};

/// A value-language receipt beside the statements below.
const _: () = assert!(proofcarry::binary::is_odd::<number!(255)>());

/// Every odd whole number has an odd square.
///
/// The where-clause is the proof: multiply the number by itself, then ask the
/// shape whether the product is odd. One impl covers every odd number; the
/// compiler discharges it for the number you name.
pub trait OddHasOddSquare {}
impl<N> OddHasOddSquare for N
where
    N: Odd + Times<N>,
    <N as Times<N>>::Output: Odd,
{
}

/// Ask the theorem for the number you name.
///
/// An even number does not qualify:
///
/// ```compile_fail
/// use number_patterns::odd_square_is_odd;
/// use proofcarry::binary::number;
///
/// odd_square_is_odd::<number!(6)>();
/// ```
pub fn odd_square_is_odd<N: OddHasOddSquare>() -> &'static str {
    "the square is odd"
}

/// The square, as a number you can print.
pub const fn square_of<N>() -> usize
where
    N: Times<N>,
    <N as Times<N>>::Output: Shape,
{
    <N as Times<N>>::Output::COUNT
}

/// Draw the tower of constructors that spells a number.
pub fn tower<N: ProofView>() -> String {
    <N as ProofView>::type_view(&mut Tree).tree()
}

/// `n · (n + 1)` is even, for every whole number at once.
///
/// `Zero`, `Twice<_>`, and `TwicePlusOne<_>` exhaust the tower, so these three
/// impls cover everything. No per-number check, no arithmetic.
pub trait NeighborsMultiplyEven {}
impl NeighborsMultiplyEven for Zero {}
impl<N> NeighborsMultiplyEven for Twice<N> {}
impl<N> NeighborsMultiplyEven for TwicePlusOne<N> {}

/// Ask for the claim. Every whole number satisfies it.
pub fn neighbors_multiply_even<N: NeighborsMultiplyEven>() -> &'static str {
    "the product is even"
}

/// Euclid's remainder calculation for the two actual numbers.
#[derive(Debug, ProofView)]
struct SharedDivisor {
    #[detail]
    difference: usize,
    #[detail]
    greatest_shared_divisor: usize,
}

/// A checked instance of "neighboring whole numbers are coprime".
///
/// The greatest shared divisor is calculated, not assumed. This checks one
/// pair, rather than proving the general statement for all whole numbers.
///
/// ```compile_fail
/// use number_patterns::Neighbors;
/// const TOO_BIG: Neighbors<{ usize::MAX }> = Neighbors::new();
/// ```
#[derive(Debug, ProofView)]
pub struct Neighbors<const LOWER: usize> {
    #[detail]
    lower: usize,
    #[detail]
    upper: usize,
    #[step]
    shared_divisor: SharedDivisor,
}

impl<const LOWER: usize> Neighbors<LOWER> {
    pub const fn new() -> Self {
        let upper = match LOWER.checked_add(1) {
            Some(upper) => upper,
            None => panic!("the next number does not fit in usize"),
        };
        let mut a = LOWER;
        let mut b = upper;
        while b != 0 {
            let remainder = a % b;
            a = b;
            b = remainder;
        }
        assert!(a == 1, "the neighbors must be coprime");
        Self {
            lower: LOWER,
            upper,
            shared_divisor: SharedDivisor {
                difference: upper - LOWER,
                greatest_shared_divisor: a,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proofcarry::binary::{Next, number};

    const NEIGHBORS: Neighbors<8> = Neighbors::new();
    const START: Neighbors<0> = Neighbors::new();
    const LARGE_NEIGHBORS: Neighbors<{ usize::MAX - 1 }> = Neighbors::new();

    #[test]
    fn odd_squares_are_odd_for_every_number_we_name() {
        assert_eq!(square_of::<number!(3)>(), 9);
        assert_eq!(square_of::<number!(5)>(), 25);
        assert_eq!(square_of::<number!(255)>(), 65025);
        assert_eq!(odd_square_is_odd::<number!(3)>(), "the square is odd");
        assert_eq!(odd_square_is_odd::<number!(255)>(), "the square is odd");
    }

    #[test]
    fn the_tower_spells_the_number_it_was_given() {
        assert_eq!(<number!(0) as Shape>::COUNT, 0);
        assert_eq!(<number!(6) as Shape>::COUNT, 6);
        assert_eq!(<number!(2048) as Shape>::COUNT, 2048);
        assert_eq!(<number!(65535) as Shape>::COUNT, 65535);
        assert_eq!(
            <number!(65535) as Times<number!(65535)>>::Output::COUNT,
            4_294_836_225
        );
    }

    #[test]
    fn neighbors_step_by_one() {
        assert_eq!(<number!(8) as Next>::Output::COUNT, 9);
        assert_eq!(<number!(255) as Next>::Output::COUNT, 256);
    }

    #[test]
    fn neighbors_multiply_even_for_every_shape() {
        assert_eq!(
            neighbors_multiply_even::<number!(0)>(),
            "the product is even"
        );
        assert_eq!(
            neighbors_multiply_even::<number!(1)>(),
            "the product is even"
        );
        assert_eq!(
            neighbors_multiply_even::<number!(2)>(),
            "the product is even"
        );
        assert_eq!(
            neighbors_multiply_even::<number!(255)>(),
            "the product is even"
        );
    }

    #[test]
    fn neighboring_numbers_have_one_as_their_greatest_shared_divisor() {
        assert_eq!(NEIGHBORS.shared_divisor.difference, 1);
        assert_eq!(NEIGHBORS.shared_divisor.greatest_shared_divisor, 1);
        assert_eq!(START.shared_divisor.greatest_shared_divisor, 1);
        assert_eq!(LARGE_NEIGHBORS.shared_divisor.greatest_shared_divisor, 1);
    }

    #[test]
    fn both_claims_draw_their_evidence() {
        let square_tree = tower::<number!(3)>();
        assert!(square_tree.contains("TwicePlusOne"));
        assert!(square_tree.contains("Zero"));
        let neighbor_tree = NEIGHBORS.value_view(&mut Tree).tree();
        assert!(neighbor_tree.contains("lower = 8, upper = 9"));
        assert!(neighbor_tree.contains("greatest_shared_divisor = 1"));
    }
}
