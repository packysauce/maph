//! Spike 005: the greatest shared divisor as a type-level function.
//!
//! Halve the even ones. When both are odd, subtract the smaller from the larger,
//! halve that difference, and keep the smaller. The last number left when the
//! other hits zero is the shared divisor.

#![forbid(unsafe_code)]

use proofcarry::binary::{Minus, PackTwice, Shape, Twice, TwicePlusOne, Zero, gcd};

/// The left number is smaller.
pub struct Smaller;
/// The numbers are equal.
pub struct Same;
/// The left number is larger.
pub struct Larger;

/// Order two numbers by shape.
pub trait Compare<Rhs> {
    type Ordering;
}

/// Keep an ordering as it is.
pub trait Keep {
    type Output;
}
impl Keep for Smaller {
    type Output = Smaller;
}
impl Keep for Same {
    type Output = Same;
}
impl Keep for Larger {
    type Output = Larger;
}

/// `Twice<A>` against `TwicePlusOne<B>`: equal tails make the even one smaller.
pub trait TwiceMeetsOdd {
    type Output;
}
impl TwiceMeetsOdd for Smaller {
    type Output = Smaller;
}
impl TwiceMeetsOdd for Same {
    type Output = Smaller;
}
impl TwiceMeetsOdd for Larger {
    type Output = Larger;
}

/// `TwicePlusOne<A>` against `Twice<B>`: equal tails make the odd one larger.
pub trait OddMeetsTwice {
    type Output;
}
impl OddMeetsTwice for Smaller {
    type Output = Smaller;
}
impl OddMeetsTwice for Same {
    type Output = Larger;
}
impl OddMeetsTwice for Larger {
    type Output = Larger;
}

impl Compare<Zero> for Zero {
    type Ordering = Same;
}
impl<B> Compare<Twice<B>> for Zero {
    type Ordering = Smaller;
}
impl<B> Compare<TwicePlusOne<B>> for Zero {
    type Ordering = Smaller;
}
impl<A> Compare<Zero> for Twice<A> {
    type Ordering = Larger;
}
impl<A> Compare<Zero> for TwicePlusOne<A> {
    type Ordering = Larger;
}

impl<A, B> Compare<Twice<B>> for Twice<A>
where
    A: Compare<B>,
    <A as Compare<B>>::Ordering: Keep,
{
    type Ordering = <<A as Compare<B>>::Ordering as Keep>::Output;
}
impl<A, B> Compare<TwicePlusOne<B>> for Twice<A>
where
    A: Compare<B>,
    <A as Compare<B>>::Ordering: TwiceMeetsOdd,
{
    type Ordering = <<A as Compare<B>>::Ordering as TwiceMeetsOdd>::Output;
}
impl<A, B> Compare<Twice<B>> for TwicePlusOne<A>
where
    A: Compare<B>,
    <A as Compare<B>>::Ordering: OddMeetsTwice,
{
    type Ordering = <<A as Compare<B>>::Ordering as OddMeetsTwice>::Output;
}
impl<A, B> Compare<TwicePlusOne<B>> for TwicePlusOne<A>
where
    A: Compare<B>,
    <A as Compare<B>>::Ordering: Keep,
{
    type Ordering = <<A as Compare<B>>::Ordering as Keep>::Output;
}

/// Both odd: keep the smaller, and replace the larger by half the difference.
///
/// For odd `2A+1` and `2B+1` the half-difference is just `A − B`, so the tails
/// do the work and the pair shrinks at every step.
pub trait OddStep<A, B> {
    type Output;
}

impl<A, B> OddStep<A, B> for Larger
where
    A: Minus<B>,
    <A as Minus<B>>::Output: Gcd<TwicePlusOne<B>>,
{
    type Output = <<A as Minus<B>>::Output as Gcd<TwicePlusOne<B>>>::Output;
}

impl<A, B> OddStep<A, B> for Smaller
where
    B: Minus<A>,
    TwicePlusOne<A>: Gcd<<B as Minus<A>>::Output>,
{
    type Output = <TwicePlusOne<A> as Gcd<<B as Minus<A>>::Output>>::Output;
}

impl<A, B> OddStep<A, B> for Same {
    type Output = TwicePlusOne<A>;
}

/// The greatest shared divisor.
pub trait Gcd<Rhs> {
    type Output;
}

impl<B> Gcd<B> for Zero {
    type Output = B;
}

impl<A> Gcd<Zero> for Twice<A> {
    type Output = Twice<A>;
}
impl<A, B> Gcd<Twice<B>> for Twice<A>
where
    A: Gcd<B>,
    <A as Gcd<B>>::Output: PackTwice,
{
    type Output = <<A as Gcd<B>>::Output as PackTwice>::Output;
}
impl<A, B> Gcd<TwicePlusOne<B>> for Twice<A>
where
    A: Gcd<TwicePlusOne<B>>,
{
    type Output = <A as Gcd<TwicePlusOne<B>>>::Output;
}

impl<A> Gcd<Zero> for TwicePlusOne<A> {
    type Output = TwicePlusOne<A>;
}
impl<A, B> Gcd<Twice<B>> for TwicePlusOne<A>
where
    TwicePlusOne<A>: Gcd<B>,
{
    type Output = <TwicePlusOne<A> as Gcd<B>>::Output;
}
impl<A, B> Gcd<TwicePlusOne<B>> for TwicePlusOne<A>
where
    TwicePlusOne<A>: Compare<TwicePlusOne<B>>,
    <TwicePlusOne<A> as Compare<TwicePlusOne<B>>>::Ordering: OddStep<A, B>,
{
    type Output =
        <<TwicePlusOne<A> as Compare<TwicePlusOne<B>>>::Ordering as OddStep<A, B>>::Output;
}

/// How many bits a value takes. Zero takes none.
pub const fn bit_length(value: usize) -> usize {
    if value == 0 {
        0
    } else {
        usize::BITS as usize - value.leading_zeros() as usize
    }
}

/// Check one pair against the const-fn oracle, for value and for shape.
pub const fn audit<A, B>()
where
    A: Shape + Gcd<B>,
    B: Shape,
    <A as Gcd<B>>::Output: Shape,
{
    let got = <<A as Gcd<B>>::Output as Shape>::COUNT;
    assert!(got == gcd::<A, B>(), "wrong greatest shared divisor");
    assert!(
        <<A as Gcd<B>>::Output as Shape>::BITS == bit_length(got),
        "greatest shared divisor is not canonical"
    );
}
