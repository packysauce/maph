//! The four signs, as **types**.
//!
//! [`Flip`](crate::quaternion::Flip) is the sign a *value* carries: four states, decided at run time, because
//! `accumulated_flip(count)` reads a `usize` and no type can hold that answer. This module is the same four signs in
//! the *type* namespace, and it exists for one job: `-x` has to be spellable inside another type, and
//! [`Neg`](crate::binary::Neg) is that spelling.
//!
//! # Why types, and not an enum
//!
//! An enum cannot parameterise a type. `Ratio<Flip::Line, 2>` would be `adt_const_params`, which is unstable, so a sign
//! that appears *inside* another type has to be a type. The four markers are those four types, and they carry the enum's
//! four variant names — `sign::Line` and `Flip::Line` are the same minus seen twice, and
//! [`the_two_forms_are_one_group`](crate::quaternion) is the claim that says so.
//!
//! (Not [`Line`](crate::answer) or [`Plane`](crate::answer): those are rungs of the division-algebra tower, one and two
//! real coordinates. Same word, different question — the dimension a rung needs, not which minus a component carries.
//! Nothing here is re-exported at the crate root, so the two can only be confused by writing the path out.)
//!
//! Nor is this [`signed`](crate::signed), the module next door: a directed *number* is one bit (`Directed<true, 1, 2>`)
//! because a value on the line has one way to be negative. This module is two bits, because a plane does not sit on the
//! line and a minus that came from turning it over is not a value standing to the left of zero.
//!
//! # Why markers, and not two `bool` const parameters
//!
//! `Sign<const LINE: bool, const PLANE: bool>` is legal on stable — `bool` is an allowed const parameter — and it has
//! the same four inhabitants. What it cannot have is an **associated type**, and that is what the group law needs: the
//! product of two signs is a *third type*, so `Line.times(Wrapped) = Both` has to be `type Output`. Written over const
//! parameters the output is `Sign<{ L1 ^ L2 }, { P1 ^ P2 }>`, which needs `generic_const_exprs`. Thirteen impls write
//! the sixteen answers once and the compiler reads them off.
//!
//! # The group
//!
//! [`Times`] is the Klein four-group, as a type: `Plain` is the identity, each of the other three is its own inverse,
//! and the two different minuses multiply to the third. The impls are the table, so the table cannot be mistyped
//! without the claim in [`crate::quaternion`] noticing — it walks all sixteen pairs and compares them against the
//! run-time `Flip`.
//!
//! The diagonal is a **blanket** over `S: Sign`, because "every element is its own inverse" is a theorem of the group
//! and four impls would be four facts that happen to be true; a fifth sign gets its square for free and cannot get it
//! wrong. Thirteen impls, and twelve is the floor.
//!
//! # What cannot be a blanket, and why
//!
//! The group is **abelian**, so `Line ⊗ Wrapped` and `Wrapped ⊗ Line` are the same type, and it is tempting to derive
//! one from the other the way `Into` is derived from `From`:
//!
//! ```ignore
//! impl<L: Sign, R: Sign> Times<L> for R where L: Times<R> { type Output = <L as Times<R>>::Output; }
//! ```
//!
//! That does not compile, and not for a mathematical reason: it **overlaps every concrete impl above**, because
//! `Self` and `Rhs` are both bare parameters and unify with everything. `From`/`Into` escapes the same wall only by
//! being *two different traits* — the table lives on `From`, `Into` has exactly one blanket, and nothing else
//! implements `Into`. Mirroring that here means a second trait holding these same thirteen impls plus a `Times`
//! blanket over it, which is one more name for no more answers. The symmetry is checked instead: `product_agrees` asks
//! both orders in [`crate::quaternion`]'s claim.

use crate::binary::Times;

/// A sign, as a type. One of four.
///
/// `LINE` and `PLANE` are the two bits [`Flip`](crate::quaternion::Flip) carries, so a marker and a value agree on the
/// representation rather than on a mapping.
pub trait Sign {
    /// Is this minus a point to the left of the real origin — a **value**?
    const LINE: bool;
    /// Is this minus a plane turned over — a **location**, not a value on the line?
    const PLANE: bool;
    /// Is this a minus at all? `Both` is not: two flips cancel.
    const NEGATIVE: bool = <Self as Sign>::LINE ^ <Self as Sign>::PLANE;
}

/// Positive. No minus at all.
#[derive(Clone, Copy, Debug)]
pub struct Plain;
/// Negative because it is a point to the left of the real origin: a **value**.
#[derive(Clone, Copy, Debug)]
pub struct Line;
/// Negative because a plane turned over: a **location**, not a value on the line.
#[derive(Clone, Copy, Debug)]
pub struct Wrapped;
/// Flipped by both, which cancels: **positive** again. Kept so the composition table closes.
#[derive(Clone, Copy, Debug)]
pub struct Both;

impl Sign for Plain {
    const LINE: bool = false;
    const PLANE: bool = false;
}
impl Sign for Line {
    const LINE: bool = true;
    const PLANE: bool = false;
}
impl Sign for Wrapped {
    const LINE: bool = false;
    const PLANE: bool = true;
}
impl Sign for Both {
    const LINE: bool = true;
    const PLANE: bool = true;
}

// The composition table. `Plain` is the identity, so its row and column are the other operand unchanged; the twelve
// off-diagonal entries are the XOR of two bits, spelled out because that is what the compiler solves rather than
// evaluates.
//
// **The diagonal is one impl, not four.** "Every sign is its own inverse" is a theorem of `Z/2 x Z/2`, not four facts
// that happen to be true, and writing it once means a fifth sign cannot arrive with a square that is not `Plain`.
impl<S: Sign> Times<S> for S {
    type Output = Plain;
}

impl Times<Line> for Plain {
    type Output = Line;
}
impl Times<Wrapped> for Plain {
    type Output = Wrapped;
}
impl Times<Both> for Plain {
    type Output = Both;
}

impl Times<Plain> for Line {
    type Output = Line;
}
impl Times<Wrapped> for Line {
    type Output = Both;
}
impl Times<Both> for Line {
    type Output = Wrapped;
}

impl Times<Plain> for Wrapped {
    type Output = Wrapped;
}
impl Times<Line> for Wrapped {
    type Output = Both;
}
impl Times<Both> for Wrapped {
    type Output = Line;
}

impl Times<Plain> for Both {
    type Output = Both;
}
impl Times<Line> for Both {
    type Output = Wrapped;
}
impl Times<Wrapped> for Both {
    type Output = Line;
}
