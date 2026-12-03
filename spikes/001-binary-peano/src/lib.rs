//! A binary tower of natural numbers: little-endian bits as nested types.
//!
//! The least-significant bit is the outermost constructor, so "is this odd?"
//! is answered by shape alone, with no arithmetic.

#![forbid(unsafe_code)]

/// Zero.
pub struct Zero;

/// Append a 0 bit: `2n`. Always even.
pub struct Twice<N>(pub N);

/// Append a 1 bit: `2n + 1`. Always odd.
pub struct TwicePlusOne<N>(pub N);

/// Numbers with their lowest bit set to 1.
pub trait Odd {}

/// Numbers with their lowest bit set to 0 (or no bits at all).
pub trait Even {}

impl Even for Zero {}

impl<N> Even for Twice<N> {}

impl<N> Odd for TwicePlusOne<N> {}

/// Ask the type system for an odd number.
pub fn assert_odd<N: Odd>() -> &'static str {
    "odd by shape"
}

/// Ask the type system for an even number.
pub fn assert_even<N: Even>() -> &'static str {
    "even by shape"
}
