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

/// The whole number a type stands for.
///
/// Counts are `usize`, so a number that does not fit in `usize` is an error.
pub trait Count {
    const COUNT: usize;
}

impl Count for Zero {
    const COUNT: usize = 0;
}
impl<N: Count> Count for Twice<N> {
    const COUNT: usize = 2 * N::COUNT;
}
impl<N: Count> Count for TwicePlusOne<N> {
    const COUNT: usize = 2 * N::COUNT + 1;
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

impl<N: ProofView + Count> ProofView for Twice<N> {
    fn type_view<R: Renderer>(renderer: &mut R) -> R::Output {
        let child = N::type_view(renderer);
        renderer.node("Twice", format!("{}", 2 * N::COUNT), vec![child])
    }
    fn value_view<R: Renderer>(&self, renderer: &mut R) -> R::Output {
        let child = self.0.value_view(renderer);
        renderer.node("Twice", format!("{}", 2 * N::COUNT), vec![child])
    }
}

impl<N: ProofView + Count> ProofView for TwicePlusOne<N> {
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
        assert_eq!(<number!(0) as Count>::COUNT, 0);
        assert_eq!(<number!(1) as Count>::COUNT, 1);
        assert_eq!(<number!(6) as Count>::COUNT, 6);
        assert_eq!(<number!(255) as Count>::COUNT, 255);
        assert_eq!(<number!(2048) as Count>::COUNT, 2048);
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
    fn the_tree_draws_the_constructors() {
        let tree = <number!(6) as ProofView>::type_view(&mut crate::typed::Tree).tree();
        assert!(tree.contains("Twice "));
        assert!(tree.contains("TwicePlusOne"));
        assert!(tree.contains("Zero"));
    }
}
