//! The one-sitting core.
//!
//! Everything a receipt is allowed to trust lives here, and it is meant to be read
//! in one pass. Nothing in this crate carries data at run time: a type is fillable
//! exactly when the claim it names is provable.
//!
//! Nothing here reaches outside the standard library, and the whole crate
//! forbids unsafe code.

use std::marker::PhantomData;

/// The claim with no makers. Nothing can be built, so nothing can prove it.
pub enum False {}

/// The claim with one maker and no parts. Always provable.
pub struct True;

/// Both claims at once. Fillable exactly when both sides are.
pub struct And<P, Q> {
    pub left: P,
    pub right: Q,
}

/// At least one of the two. Fillable exactly when either side is.
pub enum Or<P, Q> {
    Left(P),
    Right(Q),
}

/// The claim that `A` and `B` are one type.
///
/// The field is private and the only maker is [`Same::refl`], which exists for
/// `Same<T, T>` alone. So a `Same<A, B>` can be built exactly when `A` and `B`
/// simplify to the same type — decided by the compiler, not by us.
pub struct Same<A, B>(PhantomData<(A, B)>);

impl<T> Same<T, T> {
    /// The only maker of `Same`.
    pub const fn refl() -> Self {
        Same(PhantomData)
    }
}

mod sealed {
    pub trait Sealed {}
}

/// A type that means a claim, not data.
///
/// Without this, a receipt for `P ∧ Q → Q ∧ P` would also accept `u32` and
/// `String` as the "claims" — true of the swap, but not what was proved. The
/// seal is private, so only the claim types below can ever implement it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is data, not a claim",
    label = "a receipt only applies to claims",
    note = "a claim is `False`, `True`, `And<P, Q>`, `Or<P, Q>` or `Same<A, B>`"
)]
pub trait Claim: sealed::Sealed {}

impl sealed::Sealed for False {}
impl Claim for False {}

impl sealed::Sealed for True {}
impl Claim for True {}

impl<P: Claim, Q: Claim> sealed::Sealed for And<P, Q> {}
impl<P: Claim, Q: Claim> Claim for And<P, Q> {}

impl<P: Claim, Q: Claim> sealed::Sealed for Or<P, Q> {}
impl<P: Claim, Q: Claim> Claim for Or<P, Q> {}

impl<A, B> sealed::Sealed for Same<A, B> {}
impl<A, B> Claim for Same<A, B> {}

/// A proof that `P` gives `Q`.
///
/// This cannot be a plain function type: a closure would hide whether it ever
/// actually produced a `Q`. An implementation has to do the work.
pub trait Implies<P, Q> {
    fn give(claim: P) -> Q;
}

/// A proof that `P` is impossible.
pub trait Refutes<P> {
    fn refute(claim: P) -> False;
}

// --- numbers, as makers ---------------------------------------------------
//
// Adding is two cases and the solver picks between them. Those two impls are the
// entire semantics of summing: nothing hidden, nothing to trust. That costs one
// solver step per unit of the number, which is the point — it is a route, not a
// representation.

/// No units.
pub struct Zero;

/// One more than `N`.
pub struct Succ<N>(PhantomData<N>);

pub type One = Succ<Zero>;
pub type Two = Succ<One>;
pub type Three = Succ<Two>;
pub type Four = Succ<Three>;
pub type Five = Succ<Four>;

/// One number can be added to another.
#[diagnostic::on_unimplemented(
    message = "cannot add `{Rhs}` to `{Self}`",
    label = "this sum is not defined",
    note = "addition is defined one step at a time, by `CanAdd<Zero>` and `CanAdd<Succ<R>>`"
)]
pub trait CanAdd<Rhs> {
    type Out;
}

/// Base case: adding nothing changes nothing.
impl<L> CanAdd<Zero> for L {
    type Out = L;
}

/// Step case: one more on the right, one more in the answer.
impl<L, R> CanAdd<Succ<R>> for L
where
    L: CanAdd<R>,
{
    type Out = Succ<<L as CanAdd<R>>::Out>;
}

/// The sum of two numbers.
///
/// Sugar over the projection, so a claim can say `Sum<Two, Two>` instead of
/// `<Two as CanAdd<Two>>::Out`. The two impls above are what it means.
pub type Sum<L, R> = <L as CanAdd<R>>::Out;

// --- numbers, as counts ---------------------------------------------------
//
// A number carried in the type, so compile-time evaluation does the arithmetic
// instead of the solver.

/// A number carried in the type.
pub struct Count<const N: usize>;

impl<const N: usize> Count<N> {
    pub const VALUE: usize = N;
}
