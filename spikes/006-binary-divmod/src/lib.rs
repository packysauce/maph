//! Spike 006: division with remainder, one bit per step.
//!
//! The tower's outer constructor is the low bit and its tail is `floor(n/2)`,
//! so recursing on the tail is long division from the high end:
//!
//! ```text
//! n = 2t + b,  t = dq + r  (r < d)
//! n = d(2q) + (2r + b)
//! c = 1 iff 2r + b >= d          (c <= 1 because r < d)
//! q' = 2q + c,  r' = 2r + b - c d
//! ```

#![forbid(unsafe_code)]

use proofcarry::binary::{
    Compare, Larger, Minus, PackTwice, Same, Shape, Smaller, Twice, TwicePlusOne, Zero, bits, count,
};

/// A divisor that is not zero. Division by zero has no impl.
pub trait NonZero {}
impl<N> NonZero for Twice<N> {}
impl<N> NonZero for TwicePlusOne<N> {}

/// One bit of long division: given the quotient so far, the doubled remainder
/// (plus the bit), and the divisor, decide the carry.
pub trait Carry<Q, V, D> {
    type Quotient;
    type Remainder;
}

impl<Q, V, D> Carry<Q, V, D> for Smaller
where
    Q: PackTwice,
{
    type Quotient = <Q as PackTwice>::Output;
    type Remainder = V;
}

impl<Q, V, D> Carry<Q, V, D> for Larger
where
    V: Minus<D>,
{
    type Quotient = TwicePlusOne<Q>;
    type Remainder = <V as Minus<D>>::Output;
}

impl<Q, V, D> Carry<Q, V, D> for Same
where
    V: Minus<D>,
{
    type Quotient = TwicePlusOne<Q>;
    type Remainder = <V as Minus<D>>::Output;
}

/// Division with remainder.
pub trait DivMod<D> {
    type Quotient;
    type Remainder;
}

impl<D> DivMod<D> for Zero
where
    D: NonZero,
{
    type Quotient = Zero;
    type Remainder = Zero;
}

impl<N, D> DivMod<D> for Twice<N>
where
    D: NonZero,
    N: DivMod<D>,
    <N as DivMod<D>>::Quotient: PackTwice,
    <N as DivMod<D>>::Remainder: PackTwice,
    <<N as DivMod<D>>::Remainder as PackTwice>::Output: Compare<D>,
    <<<N as DivMod<D>>::Remainder as PackTwice>::Output as Compare<D>>::Ordering: Carry<
        <N as DivMod<D>>::Quotient,
        <<N as DivMod<D>>::Remainder as PackTwice>::Output,
        D,
    >,
{
    type Quotient = <<<<N as DivMod<D>>::Remainder as PackTwice>::Output as Compare<D>>::Ordering as Carry<
        <N as DivMod<D>>::Quotient,
        <<N as DivMod<D>>::Remainder as PackTwice>::Output,
        D,
    >>::Quotient;
    type Remainder = <<<<N as DivMod<D>>::Remainder as PackTwice>::Output as Compare<D>>::Ordering as Carry<
        <N as DivMod<D>>::Quotient,
        <<N as DivMod<D>>::Remainder as PackTwice>::Output,
        D,
    >>::Remainder;
}

impl<N, D> DivMod<D> for TwicePlusOne<N>
where
    D: NonZero,
    N: DivMod<D>,
    <N as DivMod<D>>::Quotient: PackTwice,
    TwicePlusOne<<N as DivMod<D>>::Remainder>: Compare<D>,
    <TwicePlusOne<<N as DivMod<D>>::Remainder> as Compare<D>>::Ordering: Carry<
        <N as DivMod<D>>::Quotient,
        TwicePlusOne<<N as DivMod<D>>::Remainder>,
        D,
    >,
{
    type Quotient = <<TwicePlusOne<<N as DivMod<D>>::Remainder> as Compare<D>>::Ordering as Carry<
        <N as DivMod<D>>::Quotient,
        TwicePlusOne<<N as DivMod<D>>::Remainder>,
        D,
    >>::Quotient;
    type Remainder = <<TwicePlusOne<<N as DivMod<D>>::Remainder> as Compare<D>>::Ordering as Carry<
        <N as DivMod<D>>::Quotient,
        TwicePlusOne<<N as DivMod<D>>::Remainder>,
        D,
    >>::Remainder;
}

/// How many bits a value takes. Zero takes none.
pub const fn bit_length(value: usize) -> usize {
    if value == 0 {
        0
    } else {
        usize::BITS as usize - value.leading_zeros() as usize
    }
}

/// Check one pair against `/` and `%`, for values and for shapes.
pub const fn audit<N, D>()
where
    N: Shape + DivMod<D>,
    D: Shape + NonZero,
    <N as DivMod<D>>::Quotient: Shape,
    <N as DivMod<D>>::Remainder: Shape,
{
    let n = count::<N>();
    let d = count::<D>();
    assert!(d != 0, "divisor must not be zero");
    let q = count::<<N as DivMod<D>>::Quotient>();
    let r = count::<<N as DivMod<D>>::Remainder>();
    assert!(q == n / d, "wrong quotient");
    assert!(r == n % d, "wrong remainder");
    assert!(r < d, "remainder not below the divisor");
    assert!(
        bits::<<N as DivMod<D>>::Quotient>() == bit_length(q),
        "quotient is not canonical"
    );
    assert!(
        bits::<<N as DivMod<D>>::Remainder>() == bit_length(r),
        "remainder is not canonical"
    );
}
