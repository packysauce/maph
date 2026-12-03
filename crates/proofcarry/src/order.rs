//! Bridging the type-level trichotomy to `core::cmp::Ordering`.
//!
//! [`Compare`](crate::binary::Compare) answers with a *type* — `Smaller`, `Same`
//! or `Larger` — because a receipt has to carry the answer in the type system.
//! Everything else in the world speaks `core::cmp::Ordering`, a value. This module
//! is the one place the two meet.
//!
//! The [`AsOrdering`] constant is the useful half: it is `const`, so a receipt's
//! `const fn` body can name it, which a `From` impl could not be called from
//! (`E0015`). The `From` impls are for the runtime side — tooling, tests, and
//! anything sorting claims by size.

use core::cmp::Ordering;

use crate::binary::{Compare, Larger, Same, Smaller};

/// A marker that knows which way it points.
///
/// `const` on purpose: a receipt is a `const fn`, and calling a trait *method*
/// from one is `E0015`. Reading an associated const is fine.
pub trait AsOrdering {
    /// The same answer `core::cmp` would give.
    const ORDERING: Ordering;
}

impl AsOrdering for Smaller {
    const ORDERING: Ordering = Ordering::Less;
}

impl AsOrdering for Same {
    const ORDERING: Ordering = Ordering::Equal;
}

impl AsOrdering for Larger {
    const ORDERING: Ordering = Ordering::Greater;
}

impl From<Smaller> for Ordering {
    fn from(_: Smaller) -> Self {
        Ordering::Less
    }
}

impl From<Same> for Ordering {
    fn from(_: Same) -> Self {
        Ordering::Equal
    }
}

impl From<Larger> for Ordering {
    fn from(_: Larger) -> Self {
        Ordering::Greater
    }
}

/// Order two numbers by shape, and answer in the language `core` speaks.
///
/// # Example
///
/// ```
/// use core::cmp::Ordering;
/// use proofcarry::binary::{Twice, TwicePlusOne, Zero};
/// use proofcarry::order::ordering_of;
///
/// assert_eq!(ordering_of::<Zero, TwicePlusOne<Zero>>(), Ordering::Less);
/// ```
pub fn ordering_of<A, B>() -> Ordering
where
    A: Compare<B>,
    <A as Compare<B>>::Ordering: AsOrdering,
{
    <<A as Compare<B>>::Ordering as AsOrdering>::ORDERING
}

/// The same answer, without leaving `const` land.
pub const fn of<T: AsOrdering>() -> Ordering {
    T::ORDERING
}
