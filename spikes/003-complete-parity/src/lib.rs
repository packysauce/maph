//! Spike 003: a claim that holds for *every* whole number, proven by case
//! analysis on constructor shape rather than by computing a value.

#![forbid(unsafe_code)]

use proofcarry::binary::{Twice, TwicePlusOne, Zero};

/// `n · (n + 1)` is even, for every whole number.
///
/// Three impls, one per constructor. Each names the factor that is even.
pub trait NeighborsMultiplyEven {}

impl NeighborsMultiplyEven for Zero {} // 0 · 1 = 0
impl<A> NeighborsMultiplyEven for Twice<A> {} // n is even
impl<A> NeighborsMultiplyEven for TwicePlusOne<A> {} // n + 1 is even

/// Ask for the claim with only the bound — no knowledge of the number.
pub fn neighbors_multiply_even<N: NeighborsMultiplyEven>() -> &'static str {
    "the product is even"
}

#[cfg(test)]
mod tests {
    use super::*;
    use proofcarry::binary::number;

    #[test]
    fn every_shape_qualifies() {
        for expected in ["the product is even"; 4] {
            assert_eq!(neighbors_multiply_even::<number!(0)>(), expected);
            assert_eq!(neighbors_multiply_even::<number!(1)>(), expected);
            assert_eq!(neighbors_multiply_even::<number!(2)>(), expected);
            assert_eq!(neighbors_multiply_even::<number!(255)>(), expected);
        }
    }

    #[test]
    fn a_generic_caller_needs_only_the_bound() {
        fn use_it<N: NeighborsMultiplyEven>() -> &'static str {
            neighbors_multiply_even::<N>()
        }
        assert_eq!(use_it::<number!(2048)>(), "the product is even");
        assert_eq!(use_it::<number!(65535)>(), "the product is even");
    }
}
