//! Spike 004: subtraction that returns canonical tower types.
//!
//! The raw subtractor carries a borrow. Every place a zero bit could be
//! appended goes through `PackTwice`, which drops the bit when the tail is
//! zero. So `2 − 2` is `Zero`, never `Twice<Zero>`.

#![forbid(unsafe_code)]

use proofcarry::binary::{Shape, Twice, TwicePlusOne, Zero};

/// A borrow arrived from the less significant bit.
pub struct Borrow;

/// No borrow arrived.
pub struct NoBorrow;

/// Append a 0 bit, or stay zero. The normalization step.
pub trait PackTwice {
    type Output;
}

impl PackTwice for Zero {
    type Output = Zero;
}
impl<N> PackTwice for Twice<N> {
    type Output = Twice<Twice<N>>;
}
impl<N> PackTwice for TwicePlusOne<N> {
    type Output = Twice<TwicePlusOne<N>>;
}

/// Subtraction with a borrow coming in.
pub trait MinusWithBorrow<Rhs, In> {
    type Output;
    type OutBorrow;
}

impl MinusWithBorrow<Zero, NoBorrow> for Zero {
    type Output = Zero;
    type OutBorrow = NoBorrow;
}

impl<A> MinusWithBorrow<Zero, NoBorrow> for Twice<A> {
    type Output = Twice<A>;
    type OutBorrow = NoBorrow;
}
impl<A> MinusWithBorrow<Zero, NoBorrow> for TwicePlusOne<A> {
    type Output = TwicePlusOne<A>;
    type OutBorrow = NoBorrow;
}

impl<A> MinusWithBorrow<Zero, Borrow> for Twice<A>
where
    A: MinusWithBorrow<TwicePlusOne<Zero>, NoBorrow>,
{
    type Output = TwicePlusOne<<A as MinusWithBorrow<TwicePlusOne<Zero>, NoBorrow>>::Output>;
    type OutBorrow = <A as MinusWithBorrow<TwicePlusOne<Zero>, NoBorrow>>::OutBorrow;
}

impl<A> MinusWithBorrow<Zero, Borrow> for TwicePlusOne<A>
where
    A: PackTwice,
{
    type Output = <A as PackTwice>::Output;
    type OutBorrow = NoBorrow;
}

impl<A, B> MinusWithBorrow<Twice<B>, NoBorrow> for Twice<A>
where
    A: MinusWithBorrow<B, NoBorrow>,
    <A as MinusWithBorrow<B, NoBorrow>>::Output: PackTwice,
{
    type Output = <<A as MinusWithBorrow<B, NoBorrow>>::Output as PackTwice>::Output;
    type OutBorrow = <A as MinusWithBorrow<B, NoBorrow>>::OutBorrow;
}

impl<A, B> MinusWithBorrow<Twice<B>, Borrow> for Twice<A>
where
    A: MinusWithBorrow<B, Borrow>,
{
    type Output = TwicePlusOne<<A as MinusWithBorrow<B, Borrow>>::Output>;
    type OutBorrow = <A as MinusWithBorrow<B, Borrow>>::OutBorrow;
}

impl<A, B> MinusWithBorrow<TwicePlusOne<B>, NoBorrow> for Twice<A>
where
    A: MinusWithBorrow<B, Borrow>,
{
    type Output = TwicePlusOne<<A as MinusWithBorrow<B, Borrow>>::Output>;
    type OutBorrow = <A as MinusWithBorrow<B, Borrow>>::OutBorrow;
}

impl<A, B> MinusWithBorrow<TwicePlusOne<B>, Borrow> for Twice<A>
where
    A: MinusWithBorrow<B, Borrow>,
    <A as MinusWithBorrow<B, Borrow>>::Output: PackTwice,
{
    type Output = <<A as MinusWithBorrow<B, Borrow>>::Output as PackTwice>::Output;
    type OutBorrow = <A as MinusWithBorrow<B, Borrow>>::OutBorrow;
}

impl<A, B> MinusWithBorrow<Twice<B>, NoBorrow> for TwicePlusOne<A>
where
    A: MinusWithBorrow<B, NoBorrow>,
{
    type Output = TwicePlusOne<<A as MinusWithBorrow<B, NoBorrow>>::Output>;
    type OutBorrow = <A as MinusWithBorrow<B, NoBorrow>>::OutBorrow;
}

impl<A, B> MinusWithBorrow<Twice<B>, Borrow> for TwicePlusOne<A>
where
    A: MinusWithBorrow<B, NoBorrow>,
    <A as MinusWithBorrow<B, NoBorrow>>::Output: PackTwice,
{
    type Output = <<A as MinusWithBorrow<B, NoBorrow>>::Output as PackTwice>::Output;
    type OutBorrow = <A as MinusWithBorrow<B, NoBorrow>>::OutBorrow;
}

impl<A, B> MinusWithBorrow<TwicePlusOne<B>, NoBorrow> for TwicePlusOne<A>
where
    A: MinusWithBorrow<B, NoBorrow>,
    <A as MinusWithBorrow<B, NoBorrow>>::Output: PackTwice,
{
    type Output = <<A as MinusWithBorrow<B, NoBorrow>>::Output as PackTwice>::Output;
    type OutBorrow = <A as MinusWithBorrow<B, NoBorrow>>::OutBorrow;
}

impl<A, B> MinusWithBorrow<TwicePlusOne<B>, Borrow> for TwicePlusOne<A>
where
    A: MinusWithBorrow<B, Borrow>,
{
    type Output = TwicePlusOne<<A as MinusWithBorrow<B, Borrow>>::Output>;
    type OutBorrow = <A as MinusWithBorrow<B, Borrow>>::OutBorrow;
}

/// Subtraction that refuses to underflow: the public surface.
pub trait Minus<Rhs> {
    type Output;
}

impl<A, B> Minus<B> for A
where
    A: MinusWithBorrow<B, NoBorrow, OutBorrow = NoBorrow>,
{
    type Output = <A as MinusWithBorrow<B, NoBorrow>>::Output;
}

/// How many bits a value takes. Zero takes none.
pub const fn bit_length(value: usize) -> usize {
    if value == 0 {
        0
    } else {
        usize::BITS as usize - value.leading_zeros() as usize
    }
}

/// Check one pair: the value, and the canonical shape.
pub const fn audit<A, B>()
where
    A: Shape + Minus<B>,
    B: Shape,
    <A as Minus<B>>::Output: Shape,
{
    let a = <A as Shape>::COUNT;
    let b = <B as Shape>::COUNT;
    assert!(a >= b, "audit pair underflows");
    let got = <<A as Minus<B>>::Output as Shape>::COUNT;
    let width = <<A as Minus<B>>::Output as Shape>::BITS;
    assert!(got == a - b, "wrong difference");
    assert!(width == bit_length(a - b), "difference is not canonical");
}
