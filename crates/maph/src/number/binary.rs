//! Whole numbers as types, written in binary.
//!
//! Each number is a stack of constructors, and the outermost constructor is
//! the least significant bit. So parity is answered by shape alone:
//! `TwicePlusOne<_>` is odd, `Twice<_>` and `Zero` are even.
//!
//! `number!(255)` expands to the type that spells 255.
//!
//! A wrong product is refused at compile time:
//!
//! ```compile_fail
//! use maph::binary::*;
//!
//! fn same<A: Same<B>, B>() {}
//! trait Same<T> {}
//! impl<T> Same<T> for T {}
//!
//! same::<<number!(3) as Times<number!(5)>>::Output, number!(14)>();
//! ```
//!
//! An even number is not odd:
//!
//! ```compile_fail
//! use maph::binary::{assert_odd, number};
//!
//! assert_odd::<number!(6)>();
//! ```

use crate::sign::{Line, Sign};
use maph_macros::maph;
pub use maph_macros::number;

/// Zero. The end of every number.
pub struct Zero;

/// Append a 0 bit: twice the inner number.
pub struct Twice<N>(pub N);

/// Append a 1 bit: twice the inner number, plus one.
pub struct TwicePlusOne<N>(pub N);

/// **Symbolic negation**: `Neg<X>` is `-X`, as a type.
///
/// The signed numbers in this crate are runtime tuples -- `signed::reciprocal` returns `(negative, numerator, denominator)`
/// -- because a `usize` const generic cannot hold a minus sign. That is why `Complex<RN, RD, IN, ID>` cannot name
/// `s = -1`: the negative real parts are simply not spellable, and the reflection type cannot reach them either, since
/// `Reflected::witness()` asserts `AN + BN == AD` and so keeps the point inside `[0, 1]`.
///
/// A **sign bit** would be the wrong answer even if the consts were `isize`, because then `-1/2` has two spellings --
/// `Ratio<-1, 2>` and `Ratio<1, -2>` -- which are different types naming one number, and no `const fn` can prove them
/// equal without a normaliser written by hand.
///
/// So the sign is a **constructor**, which gives one spelling per number and lets the involution be arithmetic:
///
/// ```text
///   Neg<Neg<X>>  has the sign of X           double negation cancels, structurally
///   Neg<Zero>    is zero, and not negative    the only defensive case
/// ```
///
/// ```
/// use maph::binary::{Neg, Signed, Twice, TwicePlusOne, Zero};
/// use maph_macros::number;
///
/// // -3, and negating twice returns
/// assert!(<Neg<number!(3)> as Signed>::NEGATIVE);
/// assert_eq!(<Neg<number!(3)> as Signed>::MAGNITUDE, 3);
/// assert!(!<Neg<Neg<number!(3)>> as Signed>::NEGATIVE);
/// assert_eq!(<Neg<Neg<number!(3)>> as Signed>::MAGNITUDE, 3);
/// ```
///
/// The constructor is [`Flipped`] with the *line's* minus, and that is the only sign a number has: a `Wrapped` minus is a
/// location, not a value, which is why [`Signed`] is implemented for `Flipped<Line, N>` and nothing else. The general
/// form exists because the group law composes over all four — see [`crate::sign`].
pub type Neg<N> = Flipped<Line, N>;

/// A number carrying a **sign**, which is a type, so the result is a type too.
///
/// This is the type-level counterpart of [`Signed`] below: whole numbers are unsigned, and a `Flipped` is not.
pub struct Flipped<S: Sign, N>(core::marker::PhantomData<(S, N)>);

/// A number that knows its **sign** as well as its magnitude.
///
/// [`Shape`] gives the magnitude and nothing else; this adds the one bit a symbolic ratio needs. Every numeral in the
/// tower implements it, so an unsigned number is a `Signed` with `NEGATIVE == false` and no extra spelling.
pub trait Signed {
    /// Is it below zero?
    const NEGATIVE: bool;
    /// The magnitude, as a number.
    const MAGNITUDE: usize;
}

impl Signed for Zero {
    const NEGATIVE: bool = false;
    const MAGNITUDE: usize = 0;
}

impl<N: Signed> Signed for Twice<N> {
    const NEGATIVE: bool = N::NEGATIVE;
    const MAGNITUDE: usize = 2 * N::MAGNITUDE;
}

impl<N: Signed> Signed for TwicePlusOne<N> {
    const NEGATIVE: bool = N::NEGATIVE;
    const MAGNITUDE: usize = 2 * N::MAGNITUDE + 1;
}

/// One impl for every nesting depth: the sign is the marker's minus **composed** with the inner number's, which is the
/// group product read as a value. `Neg<Neg<X>>` cancels because `Line ⊗ Line = Plain`, not because of a second impl.
impl<N: Signed> Signed for Neg<N> {
    // zero is not negative however many times it is negated, which is the one case the constructor has to touch: the
    // composition alone would report `-0` as a minus
    const NEGATIVE: bool = <Line as Sign>::NEGATIVE ^ N::NEGATIVE && N::MAGNITUDE != 0;
    const MAGNITUDE: usize = N::MAGNITUDE;
}

/// The symbolic negation is an **involution** on the tower, checked rather than asserted.
///
/// Three things, and the third is the one that earns the constructor: negation commutes with the bit append (`-2x` is
/// twice `-x`, `-(2x+1)` is `-(2x)+1`), and it cancels. A sign bit would satisfy all three at run time; only the
/// constructor satisfies them *at the type level*, which is what makes `Ratio<Neg<number!(1)>, number!(2)>` a value
/// with exactly one spelling.
#[maph(subject = crate::subject::Numbers)]
fn the_symbolic_negation_is_an_involution() {
    // -1, -2, -3 and their double negations, as the tower spells them
    assert!(
        <Neg<number!(1)> as Signed>::MAGNITUDE == 1,
        "the magnitudes disagreed"
    );
    assert!(<Neg<number!(1)> as Signed>::NEGATIVE);
    assert!(!<Neg<Neg<number!(1)>> as Signed>::NEGATIVE);
    assert!(
        <Neg<Neg<number!(1)>> as Signed>::MAGNITUDE == 1,
        "the magnitudes disagreed"
    );

    assert!(
        <Neg<number!(2)> as Signed>::MAGNITUDE == 2,
        "the magnitudes disagreed"
    );
    assert!(!<Neg<Neg<number!(2)>> as Signed>::NEGATIVE);

    assert!(
        <Neg<number!(3)> as Signed>::MAGNITUDE == 3,
        "the magnitudes disagreed"
    );
    assert!(<Neg<number!(3)> as Signed>::NEGATIVE);
    // three negations is one: the sign is odd parity, and this assertion was written backwards first and the
    // compiler refused the build -- which is the whole argument for putting it in a claim
    assert!(<Neg<Neg<Neg<number!(3)>>> as Signed>::NEGATIVE);

    // zero is the case the sign bit gets wrong: `-0` must not come out negative
    assert!(!<Zero as Signed>::NEGATIVE);
    assert!(!<Neg<Zero> as Signed>::NEGATIVE);
    assert!(!<Neg<Neg<Zero>> as Signed>::NEGATIVE);
    assert!(
        <Neg<Zero> as Signed>::MAGNITUDE == 0,
        "the magnitudes disagreed"
    );

    // and it commutes with the append: `Neg<TwicePlusOne<X>>` has the magnitude of `TwicePlusOne<Neg<X>>`
    assert!(
        <Neg<TwicePlusOne<number!(3)>> as Signed>::MAGNITUDE
            == <TwicePlusOne<Neg<number!(3)>> as Signed>::MAGNITUDE,
        "negation did not commute with the append"
    );
    // the control: the two spellings are genuinely different types, so the equality above is arithmetic and not a
    // restatement -- `Neg<TwicePlusOne<X>>` and `TwicePlusOne<Neg<X>>` are distinct constructors over the same number
    assert!(
        <Neg<TwicePlusOne<number!(3)>> as Signed>::NEGATIVE
            && <TwicePlusOne<Neg<number!(3)>> as Signed>::NEGATIVE,
        "one of the two spellings lost its sign"
    );
}

/// Numbers whose lowest bit is 1.
pub trait Odd {}

/// Numbers whose lowest bit is 0, or that have no bits at all.
pub trait Even {}

impl Even for Zero {}
impl<N> Even for Twice<N> {}
impl<N> Odd for TwicePlusOne<N> {}

/// Two types are the same type.
///
/// ```
/// use maph::binary::{SameAs, number};
///
/// fn same<A: SameAs<B>, B>() {}
/// same::<number!(8), number!(8)>();
/// ```
///
/// Eight and nine are not the same:
///
/// ```compile_fail
/// use maph::binary::{SameAs, number};
///
/// fn same<A: SameAs<B>, B>() {}
/// same::<number!(8), number!(9)>();
/// ```
pub trait SameAs<T> {}

impl<T> SameAs<T> for T {}

/// A number that is not zero, as a shape.
pub trait NotZero {}

impl<N> NotZero for Twice<N> {}
impl<N> NotZero for TwicePlusOne<N> {}

/// A number greater than one.
pub trait AboveOne {}

impl<N> AboveOne for Twice<N> {}
impl<N> AboveOne for TwicePlusOne<Twice<N>> {}
impl<N> AboveOne for TwicePlusOne<TwicePlusOne<N>> {}

/// Ask the type system whether a number is greater than one.
///
/// One is not:
///
/// ```compile_fail
/// use maph::binary::{AboveOne, number};
///
/// fn need<N: AboveOne>() {}
/// need::<number!(1)>();
/// ```
pub const fn assert_above_one<N: AboveOne>() {}

/// A number that is not zero. Division by zero has no impl.
pub trait NonZero {}

impl<N> NonZero for Twice<N> {}
impl<N> NonZero for TwicePlusOne<N> {}

/// Numbers divisible by four: two zero bits at the bottom, or zero.
pub trait DivisibleByFour {}

/// Numbers divisible by eight: three zero bits at the bottom, or zero.
///
/// In the tower the low bits *are* the residue mod 2^k, so divisibility by a
/// power of two is a shape check — no division and no gcd. `Even` is the k = 1
/// case.
pub trait DivisibleByEight {}

impl DivisibleByFour for Zero {}
impl<N> DivisibleByFour for Twice<Twice<N>> {}

impl DivisibleByEight for Zero {}
impl<N> DivisibleByEight for Twice<Twice<Twice<N>>> {}

/// Ask the type system whether a number is divisible by four.
pub const fn assert_divisible_by_four<N: DivisibleByFour>() {}

/// Numbers divisible by sixteen: four zero bits at the bottom, or zero.
pub trait DivisibleBySixteen {}

impl DivisibleBySixteen for Zero {}
impl<N> DivisibleBySixteen for Twice<Twice<Twice<Twice<N>>>> {}

/// Ask the type system whether a number is divisible by sixteen.
pub const fn assert_divisible_by_sixteen<N: DivisibleBySixteen>() {}

/// `N` is divisible by `D` when their greatest shared divisor is `D`.
///
/// This works for any divisor, not only powers of two:
///
/// ```
/// use maph::binary::{assert_divisible, number};
///
/// assert_divisible::<number!(3), number!(15)>();
/// assert_divisible::<number!(4), number!(12)>();
/// ```
///
/// Six does not divide fifteen:
///
/// ```compile_fail
/// use maph::binary::{assert_divisible, number};
///
/// assert_divisible::<number!(6), number!(15)>();
/// ```
pub trait DivisibleBy<D> {}

impl<N, D> DivisibleBy<D> for N where D: Gcd<N, Output = D> {}

/// Ask the type system whether `D` divides `N`.
pub const fn assert_divisible<D, N>()
where
    N: DivisibleBy<D>,
{
}

/// The remainder of `N` divided by `D`, as a value.
///
/// ```
/// use maph::binary::{number, remainder};
///
/// assert_eq!(remainder::<number!(15), number!(8)>(), 7);
/// assert_eq!(remainder::<number!(16), number!(8)>(), 0);
/// ```
pub const fn remainder<N: Shape, D: Shape>() -> usize {
    N::COUNT % D::COUNT
}

/// Ask the type system whether a number is divisible by eight.
///
/// ```
/// use maph::binary::{assert_divisible_by_eight, number};
///
/// assert_divisible_by_eight::<number!(0)>();
/// assert_divisible_by_eight::<number!(8)>();
/// assert_divisible_by_eight::<number!(80)>();
/// ```
///
/// Twelve has only two zero bits at the bottom:
///
/// ```compile_fail
/// use maph::binary::{assert_divisible_by_eight, number};
///
/// assert_divisible_by_eight::<number!(12)>();
/// ```
pub const fn assert_divisible_by_eight<N: DivisibleByEight>() {}

/// How many bits a number takes, as a type.
///
/// `bits` gives the same answer as a value; this gives it as a tower type, so it
/// can be squared with `Times`. In the tower the bit length *is* the constructor
/// count, which is why log base two is free.
pub trait BitLength {
    type Output;
}

impl BitLength for Zero {
    type Output = Zero;
}
impl<N: BitLength> BitLength for Twice<N>
where
    <N as BitLength>::Output: Next,
{
    type Output = <<N as BitLength>::Output as Next>::Output;
}
impl<N: BitLength> BitLength for TwicePlusOne<N>
where
    <N as BitLength>::Output: Next,
{
    type Output = <<N as BitLength>::Output as Next>::Output;
}

/// The next whole number: add one, carrying through trailing ones.
pub trait Next {
    type Output;
}

impl Next for Zero {
    type Output = TwicePlusOne<Zero>;
}
impl<N> Next for Twice<N> {
    type Output = TwicePlusOne<N>;
}
impl<N: Next> Next for TwicePlusOne<N> {
    type Output = Twice<N::Output>;
}

/// Addition, with the carry.
pub trait Plus<Rhs> {
    type Output;
}

impl<M> Plus<M> for Zero {
    type Output = M;
}

impl<N> Plus<Zero> for Twice<N> {
    type Output = Twice<N>;
}
impl<N, M> Plus<Twice<M>> for Twice<N>
where
    N: Plus<M>,
{
    type Output = Twice<N::Output>;
}
impl<N, M> Plus<TwicePlusOne<M>> for Twice<N>
where
    N: Plus<M>,
{
    type Output = TwicePlusOne<N::Output>;
}

impl<N> Plus<Zero> for TwicePlusOne<N> {
    type Output = TwicePlusOne<N>;
}
impl<N, M> Plus<Twice<M>> for TwicePlusOne<N>
where
    N: Plus<M>,
{
    type Output = TwicePlusOne<N::Output>;
}
impl<N, M> Plus<TwicePlusOne<M>> for TwicePlusOne<N>
where
    N: Plus<M>,
    <N as Plus<M>>::Output: Next,
{
    type Output = Twice<<<N as Plus<M>>::Output as Next>::Output>;
}

/// Multiplication: strip the low bit of each factor, multiply the tails, and
/// add the pieces back.
///
/// This is computation **during trait solving**: the solver recurses on the tower and arrives at `Output`.
/// There is no `mul` method and no value, because the operands are shapes. That is the first phase of the
/// build, and it is why a product can be a type the machine never handles.
pub trait Times<Rhs> {
    type Output;
}

impl<M> Times<M> for Zero {
    type Output = Zero;
}
impl<N> Times<Zero> for Twice<N> {
    type Output = Zero;
}
impl<N> Times<Zero> for TwicePlusOne<N> {
    type Output = Zero;
}

impl<N, M> Times<Twice<M>> for Twice<N>
where
    N: Times<M>,
    <N as Times<M>>::Output: PackTwice,
    <<N as Times<M>>::Output as PackTwice>::Output: PackTwice,
{
    type Output = <<<N as Times<M>>::Output as PackTwice>::Output as PackTwice>::Output;
}

impl<N, M> Times<TwicePlusOne<M>> for Twice<N>
where
    N: Times<M>,
    <N as Times<M>>::Output: PackTwice,
    <<N as Times<M>>::Output as PackTwice>::Output: Plus<N>,
    <<<N as Times<M>>::Output as PackTwice>::Output as Plus<N>>::Output: PackTwice,
{
    type Output =
        <<<<N as Times<M>>::Output as PackTwice>::Output as Plus<N>>::Output as PackTwice>::Output;
}

impl<N, M> Times<Twice<M>> for TwicePlusOne<N>
where
    N: Times<M>,
    <N as Times<M>>::Output: PackTwice,
    <<N as Times<M>>::Output as PackTwice>::Output: Plus<M>,
    <<<N as Times<M>>::Output as PackTwice>::Output as Plus<M>>::Output: PackTwice,
{
    type Output =
        <<<<N as Times<M>>::Output as PackTwice>::Output as Plus<M>>::Output as PackTwice>::Output;
}

impl<N, M> Times<TwicePlusOne<M>> for TwicePlusOne<N>
where
    N: Times<M>,
    <N as Times<M>>::Output: PackTwice,
    <<N as Times<M>>::Output as PackTwice>::Output: Plus<N>,
    <<<N as Times<M>>::Output as PackTwice>::Output as Plus<N>>::Output: Plus<M>,
{
    type Output = TwicePlusOne<
        <<<<N as Times<M>>::Output as PackTwice>::Output as Plus<N>>::Output as Plus<M>>::Output,
    >;
}

/// Halve an even number. Odd numbers cannot be halved.
///
/// ```
/// use maph::binary::{Halve, count, number};
///
/// assert_eq!(count::<<number!(8) as Halve>::Output>(), 4);
/// ```
///
/// Three is odd, so it has no half:
///
/// ```compile_fail
/// use maph::binary::{Halve, number};
///
/// fn need<N: Halve>() {}
/// need::<number!(3)>();
/// ```
pub trait Halve {
    type Output;
}

impl Halve for Zero {
    type Output = Zero;
}
impl<N> Halve for Twice<N> {
    type Output = N;
}

/// Exponentiation by square-and-multiply, halving the exponent each step.
///
/// ```
/// use maph::binary::{Power, count, number};
///
/// assert_eq!(count::<<number!(2) as Power<number!(8)>>::Output>(), 256);
/// assert_eq!(count::<<number!(3) as Power<number!(3)>>::Output>(), 27);
/// assert_eq!(count::<<number!(0) as Power<number!(0)>>::Output>(), 1);
/// ```
pub trait Power<Exp> {
    type Output;
}

impl<B> Power<Zero> for B {
    type Output = TwicePlusOne<Zero>;
}

impl<B, E> Power<Twice<E>> for B
where
    B: Power<E>,
    <B as Power<E>>::Output: Times<<B as Power<E>>::Output>,
{
    type Output = <<B as Power<E>>::Output as Times<<B as Power<E>>::Output>>::Output;
}

impl<B, E> Power<TwicePlusOne<E>> for B
where
    B: Power<E>,
    <B as Power<E>>::Output: Times<<B as Power<E>>::Output>,
    B: Times<<<B as Power<E>>::Output as Times<<B as Power<E>>::Output>>::Output>,
{
    type Output =
        <B as Times<<<B as Power<E>>::Output as Times<<B as Power<E>>::Output>>::Output>>::Output;
}

/// How many one bits a number has.
///
/// ```
/// use maph::binary::{Popcount, ones, number};
///
/// assert_eq!(ones::<number!(255)>(), 8);
/// assert_eq!(ones::<number!(8)>(), 1);
/// ```
pub trait Popcount {
    type Output;
}

impl Popcount for Zero {
    type Output = Zero;
}
impl<N: Popcount> Popcount for Twice<N> {
    type Output = <N as Popcount>::Output;
}
impl<N: Popcount> Popcount for TwicePlusOne<N>
where
    <N as Popcount>::Output: Next,
{
    type Output = <<N as Popcount>::Output as Next>::Output;
}

/// The number of one bits, as a value.
pub const fn ones<N: Popcount>() -> usize
where
    <N as Popcount>::Output: Shape,
{
    <<N as Popcount>::Output as Shape>::COUNT
}

/// A power, as a number you can print.
pub const fn power<B, E>() -> usize
where
    B: Power<E>,
    <B as Power<E>>::Output: Shape,
{
    <<B as Power<E>>::Output as Shape>::COUNT
}

/// One bit of long division: given the quotient so far, the doubled remainder
/// plus the bit, and the divisor, decide the carry.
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

/// Division with remainder, one bit per step.
///
/// The outer constructor is the low bit and the tail is `floor(n/2)`, so
/// recursing on the tail is long division from the high end:
/// `n = 2t + b`, `t = dq + r` gives `n = d(2q) + (2r + b)`. The carry is one
/// exactly when `2r + b >= d`, and it can never be more because `r < d`.
///
/// ```
/// use maph::binary::{DivMod, number, quotient_of, remainder_of};
///
/// assert_eq!(quotient_of::<number!(13), number!(5)>(), 2);
/// assert_eq!(remainder_of::<number!(13), number!(5)>(), 3);
/// ```
///
/// Zero is not a divisor:
///
/// ```compile_fail
/// use maph::binary::{DivMod, number};
///
/// fn need<N: DivMod<D>, D>() {}
/// need::<number!(1), number!(0)>();
/// ```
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
    <<<N as DivMod<D>>::Remainder as PackTwice>::Output as Compare<D>>::Ordering:
        Carry<<N as DivMod<D>>::Quotient, <<N as DivMod<D>>::Remainder as PackTwice>::Output, D>,
{
    type Quotient =
        <<<<N as DivMod<D>>::Remainder as PackTwice>::Output as Compare<D>>::Ordering as Carry<
            <N as DivMod<D>>::Quotient,
            <<N as DivMod<D>>::Remainder as PackTwice>::Output,
            D,
        >>::Quotient;
    type Remainder =
        <<<<N as DivMod<D>>::Remainder as PackTwice>::Output as Compare<D>>::Ordering as Carry<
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
    <TwicePlusOne<<N as DivMod<D>>::Remainder> as Compare<D>>::Ordering:
        Carry<<N as DivMod<D>>::Quotient, TwicePlusOne<<N as DivMod<D>>::Remainder>, D>,
{
    type Quotient =
        <<TwicePlusOne<<N as DivMod<D>>::Remainder> as Compare<D>>::Ordering as Carry<
            <N as DivMod<D>>::Quotient,
            TwicePlusOne<<N as DivMod<D>>::Remainder>,
            D,
        >>::Quotient;
    type Remainder =
        <<TwicePlusOne<<N as DivMod<D>>::Remainder> as Compare<D>>::Ordering as Carry<
            <N as DivMod<D>>::Quotient,
            TwicePlusOne<<N as DivMod<D>>::Remainder>,
            D,
        >>::Remainder;
}

/// The quotient the tower computes.
/// Division on plain numbers: the reference both levels agree to.
///
/// The tower computes quotients with bit recursion; a mirror computes them with
/// arithmetic on values. Both are checked against *this*, so there is one place
/// where "what division means" is written down, and the sweep that compares the
/// type level to it is the same function a runtime mirror calls.
///
/// A zero divisor is not a claim anyone makes here, so it answers `None` rather than
/// refusing: totality is kinder than a panic in a `const fn`. The `None` matters —
/// a sentinel pair like `(0, 0)` is a *value*, and `(0, 0)` says `0 = 0 * d + 0`,
/// which is true for every `d` and means nothing. "No quotient" has to be a
/// different shape from "the quotient is zero".
pub const fn divide(n: usize, d: usize) -> Option<(usize, usize)> {
    if d == 0 {
        return None;
    }
    Some((n / d, n % d))
}

/// A property a *shape* can satisfy, named so that a claim can be gated on it.
///
/// This is the way around [`Family`](crate::claims::Family)'s limit. A family
/// cannot compute its claim from the value of an index — `{ K % 2 }` is refused
/// as a generic const operation — but the tower's shapes *are* the bits, so
/// evenness is a trait on the shape rather than a modulo on the value.
#[derive(Clone, Copy)]
pub struct Evenness;

/// The odd counterpart of [`Evenness`].
#[derive(Clone, Copy)]
pub struct Oddness;

/// "`K` has this property", decided by the shape of `K` and nothing else.
///
/// The makers are what gate it: `HasProperty::<K, Evenness>::even()` exists only
/// when `K: Even`, so an odd shape has no way to produce the value.
///
/// ```
/// use maph::binary::{Evenness, HasProperty, Oddness, Twice, TwicePlusOne, Zero};
///
/// type One = TwicePlusOne<Zero>;
/// type Two = Twice<One>;              // 10 in binary
/// type Three = TwicePlusOne<Two>;     // 11 in binary
///
/// let even = HasProperty::<Two, Evenness>::even();
/// let odd = HasProperty::<Three, Oddness>::odd();
/// ```
///
/// ```compile_fail
/// use maph::binary::{Evenness, HasProperty, Twice, TwicePlusOne, Zero};
/// type One = TwicePlusOne<Zero>;
/// type Two = Twice<One>;
/// type Three = TwicePlusOne<Two>;
/// // three is not even, so there is no maker to call
/// let wrong = HasProperty::<Three, Evenness>::even();
/// ```
#[maph(subject = crate::subject::Numbers, model = true)]
pub struct HasProperty<K, P> {
    _marker: core::marker::PhantomData<(K, P)>,
}

impl<K: Even> HasProperty<K, Evenness> {
    /// The proof that `K` is even: its shape is a doubling.
    pub const fn even() -> Self {
        Self {
            _marker: core::marker::PhantomData,
        }
    }
}

impl<K: Odd> HasProperty<K, Oddness> {
    /// The proof that `K` is odd: its shape ends in a one.
    pub const fn odd() -> Self {
        Self {
            _marker: core::marker::PhantomData,
        }
    }
}

/// The smallest divisor of `n` at or above two, or `n` itself when it is prime.
///
/// The value-level search behind a [`Find`]: the compiler runs this in a
/// `const`, so a witness can be discovered rather than declared.
pub const fn first_divisor(n: usize) -> usize {
    if n < 4 {
        return n;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return d;
        }
        d += 1;
    }
    n
}

/// The smallest prime strictly above `n`.
///
/// Reuses [`is_prime`], so there is one idea of primality in the crate, not two.
pub const fn first_prime_above(n: usize) -> usize {
    let mut candidate = n + 1;
    while !is_prime(candidate) {
        candidate += 1;
    }
    candidate
}

/// A property that can name its own first witness.
///
/// `Exists` is introduction: you have the number, so you may say it exists. This
/// is discovery: you have only the property, and the witness comes out of a
/// `const fn` the compiler runs.
///
/// ```
/// use maph::binary::{Find, first_divisor};
///
/// /// "A number divides sixteen, besides one and sixteen."
/// pub struct DivisorOf16;
/// impl Find for DivisorOf16 {
///     const FIRST: usize = first_divisor(16);
/// }
///
/// // Discovered, not declared.
/// const _: () = assert!(<DivisorOf16 as Find>::FIRST == 2);
/// ```
///
/// It works one property at a time and cannot be asked generically: a type
/// parameter in a const expression is `error: generic parameters may not be used
/// in const operations`. Naming the property is what makes the search run.
pub trait Find {
    /// The smallest number the property holds for.
    const FIRST: usize;
}

pub const fn quotient_of<N, D>() -> usize
where
    N: DivMod<D>,
    <N as DivMod<D>>::Quotient: Shape,
{
    <<N as DivMod<D>>::Quotient as Shape>::COUNT
}

/// The remainder the tower computes.
pub const fn remainder_of<N, D>() -> usize
where
    N: DivMod<D>,
    <N as DivMod<D>>::Remainder: Shape,
{
    <<N as DivMod<D>>::Remainder as Shape>::COUNT
}

/// `A` and `B` leave the same remainder modulo `M`.
///
/// ```
/// use maph::binary::{Congruent, number};
///
/// fn need<A: Congruent<B, M>, B, M>() {}
/// need::<number!(9), number!(1), number!(8)>();
/// need::<number!(15), number!(3), number!(4)>();
/// ```
///
/// Nine and two differ modulo eight:
///
/// ```compile_fail
/// use maph::binary::{Congruent, number};
///
/// fn need<A: Congruent<B, M>, B, M>() {}
/// need::<number!(9), number!(2), number!(8)>();
/// ```
pub trait Congruent<Rhs, M> {}

impl<A, B, M> Congruent<B, M> for A
where
    A: DivMod<M>,
    B: DivMod<M>,
    <A as DivMod<M>>::Remainder: SameAs<<B as DivMod<M>>::Remainder>,
{
}

/// One step of the divisibility search: keep going while `d² < n`, stop when
/// `d² > n`.
///
/// The ordering is of `d²` against `n`, so `Larger` means the square root has
/// been passed and `Smaller` means there are divisors left to try.
pub trait DivisorSearch<N, D> {}

impl<N, D> DivisorSearch<N, D> for Larger {}

impl<N, D> DivisorSearch<N, D> for Smaller
where
    D: Next,
    N: DivMod<D>,
    <N as DivMod<D>>::Remainder: NotZero,
    N: PrimeCheck<<D as Next>::Output>,
{
}

impl<N, D> DivisorSearch<N, D> for Same
where
    D: Next,
    N: DivMod<D>,
    <N as DivMod<D>>::Remainder: NotZero,
    N: PrimeCheck<<D as Next>::Output>,
{
}

/// No divisor of `N` from `D` upward, as far as the square root.
///
/// A divisor makes the remainder zero, `NotZero` fails, and the whole search
/// fails to resolve — which is the answer "not prime".
pub trait PrimeCheck<D> {}

impl<N, D> PrimeCheck<D> for N
where
    N: AboveOne,
    D: Times<D>,
    <D as Times<D>>::Output: Compare<N>,
    <<D as Times<D>>::Output as Compare<N>>::Ordering: DivisorSearch<N, D>,
{
}

/// `N` is prime: greater than one, with no divisor up to its square root.
///
/// ```
/// use maph::binary::{Prime, number};
///
/// fn need<N: Prime>() {}
/// need::<number!(2)>();
/// need::<number!(7)>();
/// need::<number!(97)>();
/// ```
///
/// Fifteen is not prime:
///
/// ```compile_fail
/// use maph::binary::{Prime, number};
///
/// fn need<N: Prime>() {}
/// need::<number!(15)>();
/// ```
pub trait Prime {}

impl<N> Prime for N
where
    N: AboveOne,
    N: PrimeCheck<Twice<TwicePlusOne<Zero>>>,
{
}

/// Ask the type system whether a number is prime.
pub const fn assert_prime<N: Prime>() {}

/// Whether a value is prime, by trial division to the square root.
///
/// This is the value engine beside the type-level `Prime`: the same answer,
/// computed once at const time instead of walked as trait obligations.
///
/// ```
/// use maph::binary::is_prime;
///
/// assert!(is_prime(97));
/// assert!(!is_prime(65535));
/// ```
pub const fn is_prime(value: usize) -> bool {
    if value < 2 {
        return false;
    }
    let mut divisor = 2;
    while divisor <= value / divisor {
        if value % divisor == 0 {
            return false;
        }
        divisor += 1;
    }
    true
}

/// A borrow arrived from the less significant bit.
pub struct Borrow;

/// No borrow arrived.
pub struct NoBorrow;

/// Append a 0 bit, or stay zero.
///
/// This is where subtraction keeps its canonical shape: `Twice<_>` of a zero
/// tail would be a leading zero, so the zero is kept instead.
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

/// Subtraction with a borrow coming in. Prefer [`Minus`].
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

/// Subtraction that refuses to underflow.
///
/// The result is canonical: `2 − 2` is `Zero`, never `Twice<Zero>`.
///
/// ```
/// use maph::binary::{Minus, count, number};
///
/// assert_eq!(count::<<number!(5) as Minus<number!(3)>>::Output>(), 2);
/// assert_eq!(count::<<number!(9) as Minus<number!(9)>>::Output>(), 0);
/// ```
///
/// A larger number cannot be taken from a smaller one:
///
/// ```compile_fail
/// use maph::binary::{Minus, number};
///
/// fn need<A, B>()
/// where
///     A: Minus<B>,
/// {}
///
/// need::<number!(0), number!(1)>();
/// ```
pub trait Minus<Rhs> {
    type Output;
}

impl<A, B> Minus<B> for A
where
    A: MinusWithBorrow<B, NoBorrow, OutBorrow = NoBorrow>,
{
    type Output = <A as MinusWithBorrow<B, NoBorrow>>::Output;
}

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
/// This is the odd/odd step of Stein's algorithm. For odd `2A+1` and `2B+1` the
/// half-difference is just `A − B`, so the tails do the work and the pair shrinks
/// at every step.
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

/// The greatest whole number that divides both, by the binary gcd.
///
/// This is Stein's algorithm: no division, only parity, subtraction, and
/// halving.
///
/// - `gcd(0, b) = b`
/// - one even, one odd: halve the even one
/// - both even: halve both, then double the answer
/// - both odd: keep the smaller, and halve the difference
///
/// ```
/// use maph::binary::{Gcd, count, number};
///
/// assert_eq!(count::<<number!(9) as Gcd<number!(6)>>::Output>(), 3);
/// assert_eq!(count::<<number!(8) as Gcd<number!(12)>>::Output>(), 4);
/// assert_eq!(count::<<number!(0) as Gcd<number!(7)>>::Output>(), 7);
/// ```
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

/// What a whole number is, in terms a value can compute with.
///
/// The tower says *which* number a type is; these consts say *how much*.
/// Arithmetic over a generic `N::COUNT` is fine in a const initializer. The
/// same const cannot be an array length or another const argument — that needs
/// `generic_const_exprs`. Values may be generic; type positions may not.
///
/// # What *does* compose: wrappers, one at a time
///
/// A type parameter in a type position is free. `Twice<T>` for a generic `T` is perfectly
/// legal, so the tower can be grown a level at a time, and each level is written out:
///
/// ```
/// use maph::binary::{Shape, Twice, TwicePlusOne, Zero};
///
/// const fn twice<T>(t: T) -> Twice<T> {
///     Twice(t)
/// }
/// const fn push_one<T>(t: T) -> TwicePlusOne<T> {
///     TwicePlusOne(t)
/// }
///
/// // start at one and double three times, each level a written wrapper
/// let grown = twice(twice(twice(push_one(Zero))));
/// assert_eq!(<Twice<Twice<Twice<TwicePlusOne<Zero>>>> as Shape>::COUNT, 8);
/// # let _ = grown;
/// ```
///
/// The base has to be one, not zero: this tower appends *low* bits, so `Twice<Zero>` is
/// still zero and only a `TwicePlusOne` starts the number growing.
///
/// # And what does not: a *recursion* whose type grows
///
/// The tower can be grown by hand, never by a loop. A recursive function whose return type
/// changes with the depth has no single return type, so there is nothing to name:
///
/// ```compile_fail
/// use maph::binary::{Shape, Twice};
///
/// // the type would have to describe how deep we went
/// fn runaway<T: Shape>(t: T) -> impl Sized {
///     runaway(Twice(t))
/// }
/// ```
///
/// `E0720: cannot resolve opaque type`. Which sharpens what tail call elimination is: it
/// works because the recursive call returns the **same** type, so the frame can be reused.
/// A recursion whose type grows has no frame to reuse and no signature to satisfy, and the
/// type checker stops it long before any question about the stack.
///
/// # When it *does* compile: move the growth into the value
///
/// Two escapes, and both of them keep the type fixed while the value carries the depth.
///
/// **Indirection** — a recursive enum. The type is one type at every depth; the chain lives
/// on the heap:
///
/// ```
/// use maph::binary::{Shape, Twice, Zero};
///
/// enum Bits { Zero, Twice(Box<Bits>) }
///
/// fn twice(bits: Bits) -> Bits { Bits::Twice(Box::new(bits)) }
///
/// let deep = (0..64).fold(Bits::Twice(Box::new(Bits::Zero)), |b, _| twice(b));
/// // one type, one size, sixty-five levels of value
/// assert!(std::mem::size_of::<Bits>() <= 2 * std::mem::size_of::<usize>());
/// # let _ = (deep, <Zero as Shape>::COUNT);
/// ```
///
/// **Erasure** — `Box<dyn Any>`, where the return type is the same at every level and the
/// value is a tower nobody can name:
///
/// ```
/// use maph::binary::{Twice, Zero};
/// use std::any::Any;
///
/// fn runaway(value: Box<dyn Any>, steps: usize) -> Box<dyn Any> {
///     if steps == 0 { value } else { runaway(Box::new(Twice(value)), steps - 1) }
/// }
///
/// let built = runaway(Box::new(Zero), 32);
/// assert!(built.is::<Twice<Box<dyn Any>>>());
/// ```
///
/// The rule underneath both: **growth in the type is refused, growth in the value is not.**
/// `tests/runaway.rs` measures the value side; the two refusals above are `compile_fail`.
///
/// The same rule shows up as a habit: drive unbounded things with a [`Shape::COUNT`], a
/// `const` parameter, a `usize` — values can loop, and types cannot.
///
/// # The one-way valve
///
/// Type to value is open: `N::COUNT` reads a type's number, and `Twice<N>` computes
/// `2 * N::COUNT` from it. Value to type is **closed**. This does not compile:
///
/// ```compile_fail
/// use maph::binary::{Shape, Twice};
///
/// // take a type's number, do arithmetic on it, and try to put it back in a type
/// fn push_one<N: Shape>() -> Twice<{ 2 * N::COUNT + 1 }> {
/// #   unimplemented!()
/// }
/// ```
///
/// The compiler says `cannot perform const operation using N` and names `E0747`, and it
/// says it at the *definition*, not at some call site: `Twice<{ 2 * N::COUNT + 1 }>` is not
/// a type that may be written while `N` is generic. So a computation over the tower can run
/// down to a value — the value of a number, the bit length of a shape — but nothing can
/// climb back up.
///
/// # What that costs, and how it is paid
///
/// It means a type-level function cannot return `Twice<2 * N + 1>` when handed `N`, which
/// is why [`crate::claims::Family`] cannot compute its own cases. The workaround used
/// everywhere in this crate is to stop *computing* the type and start **stating** it: the
/// caller names the shape it wants, and a `const fn` checks the numbers agree.
///
/// ```
/// use maph::binary::Shape;
/// use maph_macros::number;
///
/// // the shape is stated, and the numbers behind it are checked
/// assert_eq!(<number!(4)>::COUNT, 4);
/// assert_eq!(<number!(9)>::COUNT, 9);
/// // the arithmetic that could not be a type is a value anyone can check
/// assert_eq!(2 * <number!(4)>::COUNT + 1, <number!(9)>::COUNT);
/// ```
///
/// Counts are `usize`, so a number that does not fit in `usize` is an error.
pub trait Shape {
    /// The number itself.
    const COUNT: usize;
    /// How many bits it takes. Zero takes none.
    const BITS: usize;
}

impl Shape for Zero {
    const COUNT: usize = 0;
    const BITS: usize = 0;
}
impl<N: Shape> Shape for Twice<N> {
    const COUNT: usize = 2 * N::COUNT;
    const BITS: usize = N::BITS + 1;
}
impl<N: Shape> Shape for TwicePlusOne<N> {
    const COUNT: usize = 2 * N::COUNT + 1;
    const BITS: usize = N::BITS + 1;
}

/// The number a type stands for.
///
/// ```
/// use maph::binary::{count, number};
///
/// assert_eq!(count::<number!(255)>(), 255);
/// ```
#[maph(plain = true, subject = crate::subject::Numbers)]
pub const fn count<S: Shape>() -> usize {
    S::COUNT
}

/// How many bits a number takes.
///
/// ```
/// use maph::binary::{bits, number};
///
/// assert_eq!(bits::<number!(255)>(), 8);
/// assert_eq!(bits::<number!(0)>(), 0);
/// ```
pub const fn bits<S: Shape>() -> usize {
    S::BITS
}

/// Whether a number is odd, in value language.
///
/// This is a receipt, not a statement: it answers for the number you name.
/// `Odd` and `Even` are the statements, because a bound needs a type.
///
/// ```
/// use maph::binary::{is_odd, number};
///
/// assert!(is_odd::<number!(255)>());
/// assert!(!is_odd::<number!(6)>());
/// ```
pub const fn is_odd<S: Shape>() -> bool {
    S::COUNT % 2 == 1
}

/// The greatest whole number that divides both, by Euclid's remainder loop.
///
/// ```
/// use maph::binary::{gcd, number};
///
/// assert_eq!(gcd::<number!(8), number!(9)>(), 1);
/// assert_eq!(gcd::<number!(8), number!(10)>(), 2);
/// assert_eq!(gcd::<number!(0), number!(9)>(), 9);
/// ```
pub const fn gcd<A: Shape, B: Shape>() -> usize {
    let mut a = A::COUNT;
    let mut b = B::COUNT;
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}

/// `N` is at most `L`.
///
/// Comparison is structural: `Twice<A>` against `Twice<L>` asks only whether
/// `A` is at most `L`. So a ceiling costs a handful of impls, not one per
/// allowed value — a bound on the tower is a bound on depth.
pub trait AtMost<Rhs> {}

/// `N` is strictly below `L`.
pub trait Below<Rhs> {}

impl<L> AtMost<L> for Zero {}
impl<A, L> AtMost<Twice<L>> for Twice<A> where A: AtMost<L> {}
impl<A, L> AtMost<TwicePlusOne<L>> for Twice<A> where A: AtMost<L> {}
impl<A, L> AtMost<TwicePlusOne<L>> for TwicePlusOne<A> where A: AtMost<L> {}
impl<A, L> AtMost<Twice<L>> for TwicePlusOne<A> where A: Below<L> {}

impl<L> Below<Twice<L>> for Zero {}
impl<L> Below<TwicePlusOne<L>> for Zero {}
impl<A, L> Below<Twice<L>> for Twice<A> where A: Below<L> {}
impl<A, L> Below<TwicePlusOne<L>> for Twice<A> where A: AtMost<L> {}
impl<A, L> Below<TwicePlusOne<L>> for TwicePlusOne<A> where A: Below<L> {}
impl<A, L> Below<Twice<L>> for TwicePlusOne<A> where A: AtMost<L> {}

/// Ask the type system whether `N` is at most `L`.
/// Order is transitive: from `A ≤ B` and `B ≤ C`, conclude `A ≤ C`.
///
/// This is a **check**, not a derivation. Coherence forbids writing
/// `impl<A, B, C> AtMost<C> for A where A: AtMost<B>, B: AtMost<C>` — it would
/// overlap every structural impl — so the rule is a function that compiles only
/// when all three bounds hold. What that buys is not power but agreement: the
/// impls are forced to be consistent with one another, which is the part that
/// could otherwise be silently wrong.
///
/// ```
/// use maph::binary::{assert_at_most_transitive, number};
///
/// // 1 ≤ 5 and 5 ≤ 9, so 1 ≤ 9.
/// assert_at_most_transitive::<number!(1), number!(5), number!(9)>();
/// ```
///
/// And a chain that does not hold is refused:
///
/// ```compile_fail
/// use maph::binary::{assert_at_most_transitive, number};
///
/// assert_at_most_transitive::<number!(9), number!(5), number!(7)>();
/// ```
pub const fn assert_at_most_transitive<A, B, C>()
where
    A: AtMost<B>,
    B: AtMost<C>,
    A: AtMost<C>,
{
}

/// Adding the same number on both sides preserves the order.
///
/// `a ≤ b` gives `a + c ≤ b + c`. The addition is the tower's own, so the rule
/// is checked against the same shapes the rest of the crate reasons about.
///
/// ```
/// use maph::binary::{assert_at_most_plus_preserved, number};
///
/// // 2 ≤ 5 gives 2 + 7 ≤ 5 + 7.
/// assert_at_most_plus_preserved::<number!(2), number!(5), number!(7)>();
/// ```
pub const fn assert_at_most_plus_preserved<A, B, C>()
where
    A: AtMost<B>,
    A: Plus<C>,
    B: Plus<C>,
    <A as Plus<C>>::Output: AtMost<<B as Plus<C>>::Output>,
{
}

pub const fn assert_at_most<N: AtMost<L>, L>() {}

/// Ask the type system whether `N` is strictly below `L`.
///
/// A number is not below itself:
///
/// ```compile_fail
/// use maph::binary::{assert_below, number};
///
/// assert_below::<number!(16), number!(16)>();
/// ```
pub const fn assert_below<N: Below<L>, L>() {}

/// Ask the type system for an odd number.
pub const fn assert_odd<N: Odd>() -> &'static str {
    "odd by shape"
}

/// Ask the type system for an even number.
pub const fn assert_even<N: Even>() -> &'static str {
    "even by shape"
}

/// `n!`, as a value — descending.
///
/// The other definitions of the factorial in this file would multiply upwards; this
/// one multiplies downwards, on purpose. Two loops that disagree are easier to see
/// than one loop that is wrong, and the gamma gate compares them.
///
/// ```
/// use maph::binary::factorial;
///
/// assert_eq!(factorial(0), 1);
/// assert_eq!(factorial(1), 1);
/// assert_eq!(factorial(5), 120);
/// ```
/// How many bits it takes to write `n`: the floor of `log2(n) + 1`, for positive `n`.
///
/// The crate's stand-in for a logarithm when a bound only needs the *shape* of one.
/// `log` is a symbol with rules and no value; a bit length is an integer and has both.
///
/// ```
/// use maph::binary::bit_length;
///
/// assert_eq!(bit_length(1), 1);
/// assert_eq!(bit_length(2), 2);
/// assert_eq!(bit_length(1_000_000), 20);
/// ```
pub const fn bit_length(n: usize) -> usize {
    let mut bits = 0;
    let mut value = n;
    while value > 0 {
        bits += 1;
        value >>= 1;
    }
    bits
}

pub const fn factorial(n: usize) -> usize {
    let mut product = 1usize;
    let mut k = n;
    while k > 1 {
        product *= k;
        k -= 1;
    }
    product
}

/// `n!`, as a value — ascending.
///
/// The twin of [`factorial`], climbing instead of descending. Same number, different
/// order of multiplication, so an off-by-one has to disagree somewhere.
pub const fn factorial_ascending(n: usize) -> usize {
    let mut product = 1usize;
    let mut k = 1usize;
    while k <= n {
        product *= k;
        k += 1;
    }
    product
}

/// The factorial node: `N!` as a thing the graph can point at, not just a call.
///
/// Both twins above are vocabulary -- plain `const fn`s with no registry entry, so nothing could ask what rests
/// on them. This is the same value filed as a node, which is what lets `maph function factorial` print its rules
/// and lets a determinant cite the permutation count instead of recomputing it.
#[maph(
    subject = crate::subject::Numbers,
    tex = "N!",
    typst = "N!",
    definition = r"N! = \prod_{k=1}^N k",
    definition_typst = "N! = prod_(k=1)^N k",
    rule(
        "N! = N (N-1)!",
        "the recurrence that chops one factor off the top",
        "the_factorial_chops_one_factor"
    ),
    rule(
        "0! = 1",
        "the empty product, which is why a path has one spanning tree",
        "the_empty_product_is_one"
    )
)]
pub const fn factorial_of<const N: usize>() -> FactorialOfAt<N> {
    // Both readings were checked already and neither was *connected*: the rules named nothing, so the report showed
    // two labels above a claim that had been proving them all along. The calls are the edge.
    the_factorial_chops_one_factor();
    the_empty_product_is_one();
    FactorialOfAt(core::marker::PhantomData)
}

/// The claim that chopping the top factor off `N!` leaves `(N-1)!` -- the identity every quotient in this crate
/// runs on, checked rather than assumed.
///
/// `N! / (N-1)! = N` is exact division for every `N` that fits, which is what makes a falling factorial
/// `N!/(N-k)!` cheap: cancel before multiplying, never build the big number to divide it back down. That is how
/// a determinant over `N!` permutations can be bounded by `N^(N-1)` tree counts instead of `N!` itself.
///
/// A `fn` rather than the older `struct` form, because the rule on [`factorial_of`] has to *call* it: a claim that
/// cannot be named in a body is a label, and the gate that says so is `every_rule_is_a_connection_and_not_only_a_label`.
#[maph(subject = crate::subject::Numbers)]
fn the_factorial_chops_one_factor() {
    // the quotient identity holds exactly at every size that fits a usize
    let mut n = 1usize;
    while n <= 12 {
        let top = factorial(n);
        let below = factorial(n - 1);
        assert!(top == n * below, "the top factor did not chop off cleanly");
        assert!(top % below == 0, "the division was not exact");
        n += 1;
    }
}

/// `0! = 1`: the empty product. Checked because everything downstream counts objects, and a path's single
/// spanning tree is only "one" if the zero-case is one rather than zero.
#[maph(subject = crate::subject::Numbers)]
fn the_empty_product_is_one() {
    assert!(factorial(0) == 1, "the empty product was not one");
    assert!(
        factorial_ascending(0) == 1,
        "the ascending twin disagreed at zero"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_macro_spells_the_number_it_was_given() {
        assert_eq!(<number!(0) as Shape>::COUNT, 0);
        assert_eq!(<number!(1) as Shape>::COUNT, 1);
        assert_eq!(<number!(6) as Shape>::COUNT, 6);
        assert_eq!(<number!(255) as Shape>::COUNT, 255);
        assert_eq!(<number!(2048) as Shape>::COUNT, 2048);
    }

    #[test]
    fn multiplication_matches_real_arithmetic() {
        assert_eq!(<number!(3) as Times<number!(5)>>::Output::COUNT, 15);
        assert_eq!(<number!(13) as Times<number!(11)>>::Output::COUNT, 143);
        assert_eq!(<number!(255) as Times<number!(255)>>::Output::COUNT, 65025);
        assert_eq!(
            <number!(65535) as Times<number!(65535)>>::Output::COUNT,
            4_294_836_225
        );
    }

    #[test]
    fn parity_comes_from_the_shape() {
        assert_eq!(assert_odd::<number!(3)>(), "odd by shape");
        assert_eq!(assert_even::<number!(6)>(), "even by shape");
        assert_eq!(assert_odd::<number!(255)>(), "odd by shape");
        assert_eq!(assert_even::<number!(0)>(), "even by shape");
    }

    #[test]
    fn next_steps_by_one() {
        assert_eq!(<number!(8) as Next>::Output::COUNT, 9);
        assert_eq!(<number!(255) as Next>::Output::COUNT, 256);
    }

    #[test]
    fn comparison_is_depth() {
        assert_at_most::<number!(0), number!(0)>();
        assert_at_most::<number!(16), number!(16)>();
        assert_at_most::<number!(0), number!(1024)>();
        assert_below::<number!(15), number!(16)>();
        assert_below::<number!(1023), number!(1024)>();
        assert_below::<number!(0), number!(1)>();
    }

    #[test]
    fn halving_drops_one_zero_bit() {
        assert_eq!(count::<<number!(0) as Halve>::Output>(), 0);
        assert_eq!(count::<<number!(2) as Halve>::Output>(), 1);
        assert_eq!(count::<<number!(8) as Halve>::Output>(), 4);
        assert_eq!(bits::<<number!(8) as Halve>::Output>(), 3);
    }

    #[test]
    fn powers_match_the_value_engine() {
        fn check<B, E>(expected: usize)
        where
            B: Power<E>,
            <B as Power<E>>::Output: Shape,
        {
            let got = power::<B, E>();
            assert_eq!(got, expected);
            let minimal = if got == 0 {
                0
            } else {
                usize::BITS as usize - got.leading_zeros() as usize
            };
            assert_eq!(bits::<<B as Power<E>>::Output>(), minimal);
        }

        check::<number!(2), number!(0)>(1);
        check::<number!(2), number!(1)>(2);
        check::<number!(2), number!(8)>(256);
        check::<number!(2), number!(16)>(65536);
        check::<number!(3), number!(3)>(27);
        check::<number!(0), number!(0)>(1);
        check::<number!(0), number!(3)>(0);
        check::<number!(1), number!(255)>(1);
    }

    #[test]
    fn popcount_matches_the_value_engine() {
        fn check<N>(expected: usize)
        where
            N: Shape + Popcount,
            <N as Popcount>::Output: Shape,
        {
            assert_eq!(ones::<N>(), expected);
            assert_eq!(ones::<N>(), count::<N>().count_ones() as usize);
        }

        check::<number!(0)>(0);
        check::<number!(1)>(1);
        check::<number!(3)>(2);
        check::<number!(7)>(3);
        check::<number!(8)>(1);
        check::<number!(255)>(8);
        check::<number!(65535)>(16);
    }

    #[test]
    fn divisibility_and_remainders_agree_with_the_values() {
        assert_divisible::<number!(3), number!(15)>();
        assert_divisible::<number!(4), number!(12)>();
        assert_divisible::<number!(8), number!(64)>();
        assert_divisible_by_sixteen::<number!(64)>();
        assert_eq!(remainder::<number!(15), number!(8)>(), 7);
        assert_eq!(remainder::<number!(16), number!(8)>(), 0);
        assert_eq!(remainder::<number!(65535), number!(256)>(), 255);
    }

    #[test]
    fn division_matches_the_value_engine() {
        fn check<N, D>()
        where
            N: Shape + DivMod<D>,
            D: Shape + NonZero,
            <N as DivMod<D>>::Quotient: Shape,
            <N as DivMod<D>>::Remainder: Shape,
        {
            let n = count::<N>();
            let d = count::<D>();
            assert_eq!(quotient_of::<N, D>(), n / d);
            assert_eq!(remainder_of::<N, D>(), n % d);
            assert!(remainder_of::<N, D>() < d);
        }

        check::<number!(0), number!(1)>();
        check::<number!(13), number!(5)>();
        check::<number!(255), number!(16)>();
        check::<number!(255), number!(255)>();
        check::<number!(7), number!(255)>();
        check::<number!(65535), number!(256)>();
        check::<number!(65535), number!(65535)>();
    }

    #[test]
    fn congruence_compares_remainders() {
        fn need<A, B, M>()
        where
            A: Congruent<B, M>,
        {
        }

        need::<number!(9), number!(1), number!(8)>();
        need::<number!(0), number!(8), number!(8)>();
        need::<number!(15), number!(3), number!(4)>();
        need::<number!(255), number!(1), number!(2)>();
    }

    #[test]
    fn primes_and_composites_are_told_apart() {
        fn prime<N: Prime>() {}
        prime::<number!(2)>();
        prime::<number!(3)>();
        prime::<number!(5)>();
        prime::<number!(7)>();
        prime::<number!(11)>();
        prime::<number!(13)>();
        prime::<number!(97)>();
    }

    #[test]
    fn the_prime_engine_agrees_with_known_values() {
        assert!(!is_prime(0));
        assert!(!is_prime(1));
        assert!(is_prime(2));
        assert!(is_prime(3));
        assert!(!is_prime(4));
        assert!(!is_prime(15));
        assert!(is_prime(97));
        assert!(is_prime(251));
        assert!(is_prime(1009));
        assert!(is_prime(4093));
        assert!(is_prime(65521));
        assert!(!is_prime(65535));
    }

    #[test]
    fn subtraction_is_canonical() {
        const fn bit_length(value: usize) -> usize {
            if value == 0 {
                0
            } else {
                usize::BITS as usize - value.leading_zeros() as usize
            }
        }

        fn check<A, B>()
        where
            A: Shape + Minus<B>,
            B: Shape,
            <A as Minus<B>>::Output: Shape,
        {
            let a = count::<A>();
            let b = count::<B>();
            assert_eq!(count::<<A as Minus<B>>::Output>(), a - b);
            assert_eq!(bits::<<A as Minus<B>>::Output>(), bit_length(a - b));
        }

        check::<number!(0), number!(0)>();
        check::<number!(1), number!(0)>();
        check::<number!(1), number!(1)>();
        check::<number!(2), number!(1)>();
        check::<number!(3), number!(2)>();
        check::<number!(4), number!(1)>();
        check::<number!(4), number!(3)>();
        check::<number!(8), number!(1)>();
        check::<number!(8), number!(7)>();
        check::<number!(16), number!(15)>();
        check::<number!(255), number!(1)>();
        check::<number!(255), number!(128)>();
        check::<number!(256), number!(255)>();
        check::<number!(65535), number!(32768)>();
        check::<number!(65535), number!(65535)>();
    }

    #[test]
    fn multiplication_is_canonical() {
        fn check<A, B>()
        where
            A: Shape + Times<B>,
            B: Shape,
            <A as Times<B>>::Output: Shape,
        {
            let a = count::<A>();
            let b = count::<B>();
            let got = count::<<A as Times<B>>::Output>();
            assert_eq!(got, a * b);
            let minimal = if got == 0 {
                0
            } else {
                usize::BITS as usize - got.leading_zeros() as usize
            };
            assert_eq!(bits::<<A as Times<B>>::Output>(), minimal);
        }

        check::<number!(0), number!(0)>();
        check::<number!(0), number!(5)>();
        check::<number!(1), number!(1)>();
        check::<number!(1), number!(7)>();
        check::<number!(2), number!(3)>();
        check::<number!(3), number!(3)>();
        check::<number!(5), number!(7)>();
        check::<number!(255), number!(255)>();
        check::<number!(65535), number!(2)>();
    }

    #[test]
    fn greatest_shared_divisor_matches_the_value_engine() {
        fn check<A, B>()
        where
            A: Shape + Gcd<B>,
            B: Shape,
            <A as Gcd<B>>::Output: Shape,
        {
            let got = count::<<A as Gcd<B>>::Output>();
            assert_eq!(got, gcd::<A, B>());
            let minimal = if got == 0 {
                0
            } else {
                usize::BITS as usize - got.leading_zeros() as usize
            };
            assert_eq!(bits::<<A as Gcd<B>>::Output>(), minimal);
        }

        check::<number!(0), number!(0)>();
        check::<number!(0), number!(7)>();
        check::<number!(8), number!(12)>();
        check::<number!(9), number!(6)>();
        check::<number!(17), number!(5)>();
        check::<number!(255), number!(256)>();
        check::<number!(255), number!(85)>();
        check::<number!(65535), number!(65534)>();
        check::<number!(65535), number!(43690)>();
    }

    #[test]
    fn bit_length_matches_the_value_engine() {
        fn check<Q>()
        where
            Q: Shape + BitLength,
            <Q as BitLength>::Output: Shape,
        {
            assert_eq!(count::<<Q as BitLength>::Output>(), bits::<Q>());
        }

        check::<number!(0)>();
        check::<number!(1)>();
        check::<number!(2)>();
        check::<number!(3)>();
        check::<number!(4)>();
        check::<number!(7)>();
        check::<number!(8)>();
        check::<number!(255)>();
        check::<number!(256)>();
        check::<number!(65535)>();
    }

    #[test]
    fn shape_carries_value_and_width() {
        assert_eq!(count::<number!(0)>(), 0);
        assert_eq!(count::<number!(255)>(), 255);
        assert_eq!(bits::<number!(0)>(), 0);
        assert_eq!(bits::<number!(1)>(), 1);
        assert_eq!(bits::<number!(255)>(), 8);
        assert_eq!(bits::<number!(65535)>(), 16);
        assert!(is_odd::<number!(255)>());
        assert!(!is_odd::<number!(6)>());
    }

    #[test]
    fn a_generic_caller_computes_with_any_shape() {
        fn describe<S: Shape>() -> (usize, usize, bool) {
            (count::<S>(), bits::<S>(), is_odd::<S>())
        }
        assert_eq!(describe::<number!(6)>(), (6, 3, false));
        assert_eq!(describe::<number!(255)>(), (255, 8, true));

        // A value-language receipt: compiled, not run.
        const RECEIPT: () = assert!(is_odd::<number!(255)>());
        assert_eq!(RECEIPT, ());
    }

    #[test]
    fn the_tree_draws_the_constructors() {
        use crate::typed::ProofView;
        let tree = <number!(6) as ProofView>::type_view(&mut crate::typed::Tree).tree();
        assert!(tree.contains("Twice "));
        assert!(tree.contains("TwicePlusOne"));
        assert!(tree.contains("Zero"));
    }
}
