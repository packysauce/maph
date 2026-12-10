//! The family: every object here is the same nugget with **one more rule**, and the tree branches
//! at the root of unity.
//!
//! The picture is **generated**, not drawn here. It is the registry, walked by the mermaid visitor
//! over the `At`-returning functions:
//!
//! ```sh
//! cargo run -p maph -- deps --mermaid --nodes
//! ```
//!
//! Each rung is a node in its own module, and its parent is a **call**, so the edges are the code:
//! `the_fraction` calls `the_ratio`, `the_rotor` calls `the_point`, and `the_quaternions` calls
//! `the_gaussians` -- which is where the algebra chain meets the plane.
//!
//! Every branch is a *simplification* of the one below it: a quotient, an embedding, or a choice
//! of generator. So a reader can enter anywhere and see only the part they need.
//!
//! # The trunk forks once, at the bottom
//!
//! [`Ratio`] and [`Frac`] are not two rungs; they are one rung with two spellings. `Ratio<N, D>`
//! carries the pair in the type, so the compiler can check it; `Frac` carries it in a value, so a
//! loop can build it. Neither is above the other, and the crate keeps both on purpose.
//!
//! # The QCD side is a branch of the root of unity
//!
//! A link of the finite `SU(3)` is a permutation times `diag(w^s)`, and `w^3 = 1`. So the link
//! group is [`RootOfUnity`] with a permutation attached, and its order -- 27 -- is the count of
//! three even permutations times nine phase triples whose shifts sum to zero mod three. That is
//! [`Monomial`], and every lattice claim in [`crate::lattice_qcd`] runs on it.
//!
//! # One branch is capped, and the cap is a theorem
//!
//! The algebra branch -- [`Quaternion`], [`Octonion`] -- stops at eight. A normed division algebra
//! has dimension `1`, `2`, `4` or `8`, and there is no rung above [`Octonion`], not because nobody
//! has written it but because it cannot exist. [`crate::answer::HurwitzBoundsDivisionNotDimension`]
//! states the refusal.
//!
//! The price of each rung on that branch is a property:
//!
//! ```text
//!   i64         order
//!   Zig         order, and no order on the plane
//!   Quaternion  order gone        i j = -j i
//!   Octonion    associativity gone (e1 e2) e4 = e7, e1 (e2 e4) = -e7
//! ```
//!
//! # Type, value, trait
//!
//! [`RootOfUnity`] is a **marker**: an angle in type parameters and no payload. [`gauss::Elem`] is
//! the same object as a value, and it is what [`crate::Ring`] can actually add. Three layers, one
//! object.

pub use crate::gauss::{Elem, Gauss};
pub use crate::gaussian_integers::Zig;
pub use crate::lemniscate::Frac;
pub use crate::octonion::Octonion;
pub use crate::quaternion::Quaternion;
pub use crate::ratio::Ratio;
pub use crate::rotor::Rotor;
pub use crate::su3::Monomial;
pub use crate::symbol::RootOfUnity;

/// The family, as a node.
impl crate::defined::Defined for TheFamilyAt {}

/// Every rung, as one vertex: the two roots the branches grow from.
///
/// `the_ratio` is the trunk -- the step -- and `the_reals` is the doubling chain. Everything else is
/// reachable from one of them, which is what makes this a picture rather than a list.
#[maph_macros::maph(
    subject = crate::subject::Algebra,
    definition = r"\mathcal{F}",
    definition_typst = "cal(F)"
)]
pub const fn the_family() -> TheFamilyAt {
    crate::ratio::the_ratio();
    crate::algebra::the_reals();
    TheFamilyAt(core::marker::PhantomData)
}
