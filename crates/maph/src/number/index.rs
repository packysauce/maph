//! An index is a name, not a number.
//!
//! A numeral in type position is one of three things, and they support **different operations** — which is the
//! argument for different types, not just different names:
//!
//! | kind | example | what it is | its algebra |
//! |---|---|---|---|
//! | arithmetic | `Ratio<N, D>` | a numeral, buildable from 0 and 1 | add, multiply, compare |
//! | index | `Root<Q>`, `Chi<Q>` | a **name** | equality, and the structure of the set it names |
//! | budget | `Root<Q, CEIL>`, `Matrix<M, N>` | a capacity | order, and for a dimension, multiplication |
//!
//! A size lives in a monoid: sizes add and multiply, and there is a zero. An index lives in a *set*: two indices
//! have no sum, which is why there is no `Add`, and the only structure is the one the set carries. For `Q` that is
//! **divisibility** — `Root<4>` sits inside `Root<8>` because `4` divides `8`, a subfield and not a summand.
//!
//! The kinds are roles, not numbers. `Matrix<M, N>` is where both appear at once: `N` is a size (a count of
//! columns) that must also *match* across a product, which is an index's job. Whether a numeral is a name or a
//! quantity is decided by the position, which is exactly why it cannot be decided by looking at the numeral.
//!
//! `Root<4>` and `Root<5>` are already different types and nothing adds them, so an index cannot *behave* as a
//! number. What it can do is *look* like one, which is why this type exists: `Root<Index<4>>` reads as "the fourth
//! root", and the declaration `Root<Index<4>, 8>` shows the label wrapped and the budget bare in one line.
//!
//! # Why this is not a const parameter
//!
//! `struct Index(usize)` cannot be the type of a const generic. On rustc 1.100.1:
//!
//! ```text
//! error: `Index` is forbidden as the type of a const generic parameter
//!   = note: the only supported types are integers, `bool`, and `char`
//! ```
//!
//! `#[repr(transparent)]` and `#[repr(usize)]` change the layout, not the gate. So an index is a **marker type**
//! carrying a `usize`, and a type takes it as an ordinary generic parameter.
//!
//! # What an index cannot do
//!
//! It cannot size anything. This is refused, and the refusal is the rule:
//!
//! ```compile_fail
//! use maph::index::IsIndex;
//!
//! struct Tower<I: IsIndex>(core::marker::PhantomData<I>);
//! impl<I: IsIndex> Tower<I> {
//!     const SIDE: [u8; <I as IsIndex>::VALUE] = [0; 4];
//! }
//! ```
//!
//! `error: generic parameters may not be used in const operations`. So a parameter that sizes an array is a
//! *length*, not a name, and it cannot be wrapped: `Matrix<M, N>([[i64; N]; M])` will always take `usize`.
//!
//! ```
//! use maph::index::{Index, IsIndex};
//!
//! assert_eq!(Index::<4>::VALUE, 4);
//! assert_eq!(<Index<5> as IsIndex>::VALUE, 5);
//! ```

/// A numeral in type position that is a **name**: an order, a modulus, a conductor.
///
/// Two different indices are two different types, which is the whole guarantee: an object at index `4` cannot be
/// added to one at index `5`, because there is no operation that would mean anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Index<const N: usize>;

impl<const N: usize> Index<N> {
    /// The numeral the name stands for, for the places arithmetic cannot be avoided.
    pub const VALUE: usize = N;
}

/// What a parameter must satisfy to be a name rather than a numeral.
///
/// A type that wants an index takes `I: IsIndex` and reads `<I as IsIndex>::VALUE`; a caller writes `Index<4>`.
pub trait IsIndex {
    /// The numeral the name stands for.
    const VALUE: usize;
}

impl<const N: usize> IsIndex for Index<N> {
    const VALUE: usize = N;
}
