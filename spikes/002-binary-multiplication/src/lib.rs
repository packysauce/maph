//! Spike 002: multiplication for the binary tower from spike 001.
//!
//! Little-endian bits as nested types. Multiplication strips the low bit of
//! each factor and accumulates the pieces with binary addition, including the
//! carry.

#![forbid(unsafe_code)]

/// Zero.
pub struct Zero;

/// Append a 0 bit: `2n`.
pub struct Twice<N>(pub N);

/// Append a 1 bit: `2n + 1`.
pub struct TwicePlusOne<N>(pub N);

/// Numbers whose lowest bit is 1.
pub trait Odd {}
/// Numbers whose lowest bit is 0 (or that have no bits).
pub trait Even {}

impl Even for Zero {}
impl<N> Even for Twice<N> {}
impl<N> Odd for TwicePlusOne<N> {}

/// Add one, propagating the carry through trailing 1 bits.
pub trait Increment {
    type Output;
}

impl Increment for Zero {
    type Output = TwicePlusOne<Zero>;
}
impl<A> Increment for Twice<A> {
    type Output = TwicePlusOne<A>;
}
impl<A: Increment> Increment for TwicePlusOne<A> {
    type Output = Twice<A::Output>;
}

/// Binary addition.
pub trait Add<Rhs> {
    type Output;
}

impl<M> Add<M> for Zero {
    type Output = M;
}

impl<A> Add<Zero> for Twice<A> {
    type Output = Twice<A>;
}
impl<A, B> Add<Twice<B>> for Twice<A>
where
    A: Add<B>,
{
    type Output = Twice<A::Output>;
}
impl<A, B> Add<TwicePlusOne<B>> for Twice<A>
where
    A: Add<B>,
{
    type Output = TwicePlusOne<A::Output>;
}

impl<A> Add<Zero> for TwicePlusOne<A> {
    type Output = TwicePlusOne<A>;
}
impl<A, B> Add<Twice<B>> for TwicePlusOne<A>
where
    A: Add<B>,
{
    type Output = TwicePlusOne<A::Output>;
}
impl<A, B> Add<TwicePlusOne<B>> for TwicePlusOne<A>
where
    A: Add<B>,
    <A as Add<B>>::Output: Increment,
{
    type Output = Twice<<<A as Add<B>>::Output as Increment>::Output>;
}

/// Binary multiplication.
pub trait Mul<Rhs> {
    type Output;
}

impl<M> Mul<M> for Zero {
    type Output = Zero;
}
impl<A> Mul<Zero> for Twice<A> {
    type Output = Zero;
}
impl<A> Mul<Zero> for TwicePlusOne<A> {
    type Output = Zero;
}

impl<A, B> Mul<Twice<B>> for Twice<A>
where
    A: Mul<B>,
{
    type Output = Twice<Twice<<A as Mul<B>>::Output>>;
}

impl<A, B> Mul<TwicePlusOne<B>> for Twice<A>
where
    A: Mul<B>,
    Twice<<A as Mul<B>>::Output>: Add<A>,
{
    type Output = Twice<<Twice<<A as Mul<B>>::Output> as Add<A>>::Output>;
}

impl<A, B> Mul<Twice<B>> for TwicePlusOne<A>
where
    A: Mul<B>,
    Twice<<A as Mul<B>>::Output>: Add<B>,
{
    type Output = Twice<<Twice<<A as Mul<B>>::Output> as Add<B>>::Output>;
}

impl<A, B> Mul<TwicePlusOne<B>> for TwicePlusOne<A>
where
    A: Mul<B>,
    Twice<<A as Mul<B>>::Output>: Add<A>,
    <Twice<<A as Mul<B>>::Output> as Add<A>>::Output: Add<B>,
{
    type Output =
        TwicePlusOne<<<Twice<<A as Mul<B>>::Output> as Add<A>>::Output as Add<B>>::Output>;
}

/// Read a binary natural as a `usize`, so a spike can print it.
pub trait Value {
    const VALUE: usize;
}

impl Value for Zero {
    const VALUE: usize = 0;
}
impl<N: Value> Value for Twice<N> {
    const VALUE: usize = 2 * N::VALUE;
}
impl<N: Value> Value for TwicePlusOne<N> {
    const VALUE: usize = 2 * N::VALUE + 1;
}

/// Two types that must be the same.
pub trait Same<T> {}
impl<T> Same<T> for T {}

/// Compile only when both types are identical.
pub fn assert_same<A: Same<B>, B>() {}

/// Print a natural's value.
pub fn show<A: Value>() -> usize {
    A::VALUE
}

/// Ask the type system for an odd number.
pub fn assert_odd<N: Odd>() -> &'static str {
    "odd by shape"
}

/// Ask the type system for an even number.
pub fn assert_even<N: Even>() -> &'static str {
    "even by shape"
}

/// The theorem, as a shape: every odd number's square is odd.
///
/// The where clause is a real obligation: the compiler multiplies the number
/// by itself and asks the structural `Odd` impl for the answer.
pub trait OddHasOddSquare {}
impl<K> OddHasOddSquare for TwicePlusOne<K>
where
    TwicePlusOne<K>: Mul<TwicePlusOne<K>>,
    <TwicePlusOne<K> as Mul<TwicePlusOne<K>>>::Output: Odd,
{
}

/// Ask for the theorem at a concrete odd number.
pub fn odd_square_is_odd<N: OddHasOddSquare>() -> &'static str {
    "the square is odd"
}

/// Build a value of a natural, for probes that need a real expression.
pub trait Build {
    fn build() -> Self;
}

impl Build for Zero {
    fn build() -> Self {
        Zero
    }
}
impl<N: Build> Build for Twice<N> {
    fn build() -> Self {
        Twice(N::build())
    }
}
impl<N: Build> Build for TwicePlusOne<N> {
    fn build() -> Self {
        TwicePlusOne(N::build())
    }
}

// Small numbers, written as types.
pub type One = TwicePlusOne<Zero>;
pub type Two = Twice<One>;
pub type Three = TwicePlusOne<One>;
pub type Four = Twice<Two>;
pub type Five = TwicePlusOne<Two>;
pub type Six = Twice<Three>;
pub type Seven = TwicePlusOne<Three>;
pub type Eleven = TwicePlusOne<Five>;
pub type Thirteen = TwicePlusOne<Six>;
pub type Fourteen = Twice<Seven>;
pub type Fifteen = TwicePlusOne<Seven>;
pub type ThirtyOne = TwicePlusOne<Fifteen>;
pub type SixtyThree = TwicePlusOne<ThirtyOne>;
pub type OneTwentySeven = TwicePlusOne<SixtyThree>;
pub type TwoFiftyFive = TwicePlusOne<OneTwentySeven>;
pub type FiveHundredEleven = TwicePlusOne<TwoFiftyFive>;
pub type OneThousandTwentyThree = TwicePlusOne<FiveHundredEleven>;
pub type TwoThousandFortySeven = TwicePlusOne<OneThousandTwentyThree>;
pub type FourThousandNinetyFive = TwicePlusOne<TwoThousandFortySeven>;
pub type EightThousandOneNinetyOne = TwicePlusOne<FourThousandNinetyFive>;
pub type SixteenThousandThreeEightyThree = TwicePlusOne<EightThousandOneNinetyOne>;
pub type ThirtyTwoThousandSevenSixtySeven = TwicePlusOne<SixteenThousandThreeEightyThree>;
pub type SixtyFiveThousandFiveThirtyFive = TwicePlusOne<ThirtyTwoThousandSevenSixtySeven>;
