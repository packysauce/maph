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
//! use proofcarry::binary::*;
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
//! use proofcarry::binary::{assert_odd, number};
//!
//! assert_odd::<number!(6)>();
//! ```

use crate::typed::{ProofView, Renderer};

pub use proofcarry_macros::number;

/// Zero. The end of every number.
pub struct Zero;

/// Append a 0 bit: twice the inner number.
pub struct Twice<N>(pub N);

/// Append a 1 bit: twice the inner number, plus one.
pub struct TwicePlusOne<N>(pub N);

/// Numbers whose lowest bit is 1.
pub trait Odd {}

/// Numbers whose lowest bit is 0, or that have no bits at all.
pub trait Even {}

impl Even for Zero {}
impl<N> Even for Twice<N> {}
impl<N> Odd for TwicePlusOne<N> {}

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
{
    type Output = Twice<Twice<<N as Times<M>>::Output>>;
}

impl<N, M> Times<TwicePlusOne<M>> for Twice<N>
where
    N: Times<M>,
    Twice<<N as Times<M>>::Output>: Plus<N>,
{
    type Output = Twice<<Twice<<N as Times<M>>::Output> as Plus<N>>::Output>;
}

impl<N, M> Times<Twice<M>> for TwicePlusOne<N>
where
    N: Times<M>,
    Twice<<N as Times<M>>::Output>: Plus<M>,
{
    type Output = Twice<<Twice<<N as Times<M>>::Output> as Plus<M>>::Output>;
}

impl<N, M> Times<TwicePlusOne<M>> for TwicePlusOne<N>
where
    N: Times<M>,
    Twice<<N as Times<M>>::Output>: Plus<N>,
    <Twice<<N as Times<M>>::Output> as Plus<N>>::Output: Plus<M>,
{
    type Output =
        TwicePlusOne<<<Twice<<N as Times<M>>::Output> as Plus<N>>::Output as Plus<M>>::Output>;
}

/// What a whole number is, in terms a value can compute with.
///
/// The tower says *which* number a type is; these consts say *how much*.
/// Arithmetic over a generic `N::COUNT` is fine in a const initializer. The
/// same const cannot be an array length or another const argument — that needs
/// `generic_const_exprs`. Values may be generic; type positions may not.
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
/// use proofcarry::binary::{count, number};
///
/// assert_eq!(count::<number!(255)>(), 255);
/// ```
pub const fn count<S: Shape>() -> usize {
    S::COUNT
}

/// How many bits a number takes.
///
/// ```
/// use proofcarry::binary::{bits, number};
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
/// use proofcarry::binary::{is_odd, number};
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
/// use proofcarry::binary::{gcd, number};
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
pub fn assert_at_most<N: AtMost<L>, L>() {}

/// Ask the type system whether `N` is strictly below `L`.
///
/// A number is not below itself:
///
/// ```compile_fail
/// use proofcarry::binary::{assert_below, number};
///
/// assert_below::<number!(16), number!(16)>();
/// ```
pub fn assert_below<N: Below<L>, L>() {}

/// Ask the type system for an odd number.
pub fn assert_odd<N: Odd>() -> &'static str {
    "odd by shape"
}

/// Ask the type system for an even number.
pub fn assert_even<N: Even>() -> &'static str {
    "even by shape"
}

impl ProofView for Zero {
    fn type_view<R: Renderer>(renderer: &mut R) -> R::Output {
        renderer.node("Zero", "0".to_owned(), Vec::new())
    }
    fn value_view<R: Renderer>(&self, renderer: &mut R) -> R::Output {
        renderer.node("Zero", "0".to_owned(), Vec::new())
    }
}

impl<N: ProofView + Shape> ProofView for Twice<N> {
    fn type_view<R: Renderer>(renderer: &mut R) -> R::Output {
        let child = N::type_view(renderer);
        renderer.node("Twice", format!("{}", 2 * N::COUNT), vec![child])
    }
    fn value_view<R: Renderer>(&self, renderer: &mut R) -> R::Output {
        let child = self.0.value_view(renderer);
        renderer.node("Twice", format!("{}", 2 * N::COUNT), vec![child])
    }
}

impl<N: ProofView + Shape> ProofView for TwicePlusOne<N> {
    fn type_view<R: Renderer>(renderer: &mut R) -> R::Output {
        let child = N::type_view(renderer);
        renderer.node("TwicePlusOne", format!("{}", 2 * N::COUNT + 1), vec![child])
    }
    fn value_view<R: Renderer>(&self, renderer: &mut R) -> R::Output {
        let child = self.0.value_view(renderer);
        renderer.node("TwicePlusOne", format!("{}", 2 * N::COUNT + 1), vec![child])
    }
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
        let tree = <number!(6) as ProofView>::type_view(&mut crate::typed::Tree).tree();
        assert!(tree.contains("Twice "));
        assert!(tree.contains("TwicePlusOne"));
        assert!(tree.contains("Zero"));
    }
}
