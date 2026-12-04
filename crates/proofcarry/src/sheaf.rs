//! Sheaves, in the only form this crate can check: does the local data glue?
//!
//! A sheaf is data on regions plus a rule for restricting it, with one extra promise: **if the
//! pieces agree where they overlap, they come from exactly one thing.** Strip the category
//! theory and that is a statement about merging config — which is why it reads so naturally
//! to anyone who has been on call.
//!
//! ```text
//!   presheaf   data on every region, and a way to read it on a smaller one
//!   sheaf      plus: agreeing pieces glue, and glue uniquely
//!   H¹ ≠ 0     local data that cannot be glued at all
//! ```
//!
//! # The obstruction, concretely
//!
//! `log` on the punctured plane is the classic failure. Every small patch has a logarithm, and
//! neighbouring patches agree on their overlap — the pieces are *locally* consistent. But walk
//! around the origin once and the value comes back shifted by `2 pi i`. Nothing is wrong
//! locally; the loop simply does not close. That shift is the **monodromy**, and its existence
//! is what `H¹ ≠ 0` means.
//!
//! In this crate the winding number is a type, and a single-valued branch is a gate that
//! refuses it.
//!
//! ```
//! use proofcarry::sheaf::{Branch, Winding};
//!
//! // a plain function winds zero times and is single-valued
//! let _ = Branch::<0>::witness();
//! assert_eq!(Winding::<0>::shift(), (0, 1));
//! // the logarithm winds once: it comes back shifted by a whole turn
//! assert_eq!(Winding::<1>::shift(), (1, 1));
//! ```

/// How many times a loop goes around the hole, and what that does to a section.
///
/// The shift is measured in **turns**, not radians: going around once adds one full turn to
/// the argument. That is the same arithmetic as [`crate::rotor`] and
/// [`crate::symbol::RootOfUnity`], because it is the same circle.
///
/// ```
/// use proofcarry::sheaf::Winding;
///
/// assert_eq!(Winding::<0>::shift(), (0, 1));
/// assert_eq!(Winding::<3>::shift(), (3, 1));
/// assert!(Winding::<2>::is_obstructed());
/// assert!(!Winding::<0>::is_obstructed());
/// ```
pub struct Winding<const TURNS: usize>;

impl<const TURNS: usize> Winding<TURNS> {
    /// How far the section moves when the loop closes: `TURNS` whole turns.
    pub const fn shift() -> (usize, usize) {
        (TURNS, 1)
    }

    /// Is there a gluing obstruction? Yes, unless the loop misses the hole.
    pub const fn is_obstructed() -> bool {
        TURNS != 0
    }

    /// What the obstruction is, in one line.
    pub const fn says() -> &'static str {
        "local pieces that agree still fail to glue when the loop winds around a hole"
    }
}

/// The claim that a branch is **single-valued**: it can be glued from local pieces.
///
/// This is the gate the logarithm fails. A function that winds once has a logarithm on every
/// patch and no logarithm anywhere, and this refuses to pretend the pieces add up.
///
/// ```
/// use proofcarry::sheaf::Branch;
///
/// let _ = Branch::<0>::witness();
/// assert!(Branch::<0>::glues());
/// ```
///
/// ```compile_fail
/// use proofcarry::sheaf::Branch;
///
/// // a branch that winds once cannot be glued into a single value
/// const LOG: Branch<1> = Branch::<1>::witness();
/// ```
pub struct Branch<const TURNS: usize>;

impl<const TURNS: usize> Branch<TURNS> {
    /// Hand over the winding, or refuse.
    pub const fn witness() -> Self {
        assert!(
            TURNS == 0,
            "this branch winds around the hole, so its patches agree locally and glue nowhere"
        );
        Self
    }

    /// Whether the pieces glue. Only when nothing winds.
    pub const fn glues() -> bool {
        TURNS == 0
    }
}

impl<const TURNS: usize> Copy for Branch<TURNS> {}
impl<const TURNS: usize> Clone for Branch<TURNS> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const TURNS: usize> crate::claims::sealed::Sealed for Branch<TURNS> {}
impl<const TURNS: usize> crate::claims::Claim for Branch<TURNS> {}

/// The claim that gluing is **unique** when it happens: two global sections that agree on every
/// patch are the same section.
///
/// That is the second half of the sheaf axiom, and the part people forget. Agreeing locally
/// gives you at most one global thing, never two.
///
/// ```
/// use proofcarry::sheaf::{Glue, Branch};
///
/// let _ = Glue::<0>::witness();
/// assert_eq!(Glue::<0>::sections(), 1);
/// ```
pub struct Glue<const TURNS: usize>;

impl<const TURNS: usize> Glue<TURNS> {
    /// Hand over the winding, or refuse.
    pub const fn witness() -> Self {
        assert!(
            TURNS == 0,
            "there is nothing to glue, so nothing to be unique about"
        );
        Self
    }

    /// How many global sections the pieces produce: one, or none.
    pub const fn sections() -> usize {
        if TURNS == 0 { 1 } else { 0 }
    }
}

impl<const TURNS: usize> Copy for Glue<TURNS> {}
impl<const TURNS: usize> Clone for Glue<TURNS> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const TURNS: usize> crate::claims::sealed::Sealed for Glue<TURNS> {}
impl<const TURNS: usize> crate::claims::Claim for Glue<TURNS> {}

/// Two patches that agree on their overlap, and the claim that they therefore agree everywhere.
///
/// The simplest possible sheaf statement, with nothing to wind around: a linear function is
/// determined by its values on two overlapping pieces.
///
/// ```
/// use proofcarry::sheaf::Patch;
///
/// // the values of a line at three points, two of them shared
/// let left = Patch { points: [(0, 0), (2, 4)], slope: 2 };
/// let right = Patch { points: [(2, 4), (3, 6)], slope: 2 };
/// assert!(left.agrees_with(&right));
/// ```
pub struct Patch {
    /// Points the patch knows, as `(x, y)`.
    pub points: [(usize, usize); 2],
    /// The slope it reports.
    pub slope: usize,
}

impl Patch {
    /// Do two patches agree where they overlap?
    pub fn agrees_with(&self, other: &Patch) -> bool {
        self.slope == other.slope && self.points.iter().any(|point| other.points.contains(point))
            || (self.slope == other.slope && self.points[1] == other.points[0])
    }
}
