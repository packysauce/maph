//! The sandwich at the middle of the 2026 proof: **Hadamard above, an integer below**.
//!
//! One integer is the wrong shape for the argument that Rubinstein's outline describes, so the
//! proof replaces it with a **Gram determinant** -- the squared volume of a family of vectors -- and
//! squeezes it from both sides:
//!
//! ```text
//!   above:   the squared volume is at most the product of the squared lengths   (Hadamard)
//!   below:   for integer vectors it is a nonzero integer, so at least one
//! ```
//!
//! The two halves are the whole content of "a nonzero integer is at least one, in higher dimension".
//! Neither is analysis: they are facts about determinants, and this module checks them on small
//! integer families exactly.
//!
//! # Why a determinant and not a single integer
//!
//! A single integer has one file of information: its size. A determinant of many vectors has one
//! number that is simultaneously a *size* (Hadamard bounds it by the lengths) and a *divisibility
//! witness* (the product formula bounds it from below). That double duty is what lets the proof
//! compare "small" against "highly divisible" without ever confronting one enormous main term: the
//! main term appears in both bounds and cancels.
//!
//! ```
//! use proofcarry::gram::{det_squared, Hadamard, IntegerVolume};
//!
//! // the unit vectors in the plane: volume one, exactly
//! let unit = [[1i64, 0], [0, 1]];
//! assert_eq!(det_squared(unit), 1);
//! let _ = IntegerVolume::<4>::witness();
//!
//! // two lengths of five give a Hadamard bound of twenty-five for a square
//! let _ = Hadamard::<4>::witness();
//! ```

/// The determinant of a two-by-two integer matrix, squared.
///
/// Taking the square keeps everything integral: a Gram determinant is naturally a square, and a
/// squared volume is a nonzero *integer* whenever the vectors are integral and independent -- which
/// is the lower bound the sandwich needs.
///
/// ```
/// use proofcarry::gram::det_squared;
///
/// assert_eq!(det_squared([[2, 0], [0, 3]]), 36);
/// assert_eq!(det_squared([[1, 2], [2, 4]]), 0);
/// ```
pub const fn det_squared(matrix: [[i64; 2]; 2]) -> i64 {
    let determinant = matrix[0][0] * matrix[1][1] - matrix[0][1] * matrix[1][0];
    determinant * determinant
}

/// The Hadamard bound: the product of the squared lengths of the rows.
///
/// ```
/// use proofcarry::gram::hadamard_bound;
///
/// // rows (3, 4) and (0, 1): squared lengths 25 and 1
/// assert_eq!(hadamard_bound([[3, 4], [0, 1]]), 25);
/// ```
pub const fn hadamard_bound(matrix: [[i64; 2]; 2]) -> i64 {
    let first = matrix[0][0] * matrix[0][0] + matrix[0][1] * matrix[0][1];
    let second = matrix[1][0] * matrix[1][0] + matrix[1][1] * matrix[1][1];
    first * second
}

/// The claim that **Hadamard's inequality holds**, with equality exactly when the rows are
/// perpendicular.
///
/// ```
/// use proofcarry::gram::Hadamard;
///
/// let _ = Hadamard::<4>::witness();
/// // perpendicular rows: the bound is attained
/// assert!(Hadamard::<4>::tight_when_perpendicular());
/// // slanted rows: strictly inside the bound
/// assert!(!Hadamard::<4>::tight_when_slanted());
/// ```
pub struct Hadamard<const SCALE: i64>;

impl<const SCALE: i64> Hadamard<SCALE> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(SCALE >= 1, "a volume needs a scale");
        // perpendicular rows: (s, 0) and (0, s)
        let square = [[SCALE, 0], [0, SCALE]];
        assert!(
            det_squared(square) <= hadamard_bound(square),
            "Hadamard failed on a square"
        );
        // slanted rows: (s, s) and (s, 0)
        let slanted = [[SCALE, SCALE], [SCALE, 0]];
        assert!(
            det_squared(slanted) <= hadamard_bound(slanted),
            "Hadamard failed on a slanted pair"
        );
        Self
    }

    /// Is the bound attained for perpendicular rows?
    pub const fn tight_when_perpendicular() -> bool {
        let square = [[SCALE, 0], [0, SCALE]];
        det_squared(square) == hadamard_bound(square)
    }

    /// And is it strict as soon as the rows are not perpendicular?
    pub const fn tight_when_slanted() -> bool {
        let slanted = [[SCALE, SCALE], [SCALE, 0]];
        det_squared(slanted) == hadamard_bound(slanted)
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the squared volume never exceeds the product of the squared lengths"
    }
}

/// The claim that an **integer volume is at least one** whenever it is not zero -- the lower half of
/// the sandwich, and the only thing "a nonzero integer is at least one" needs.
///
/// ```
/// use proofcarry::gram::IntegerVolume;
///
/// let _ = IntegerVolume::<4>::witness();
/// // independent integer vectors: volume at least one
/// assert!(IntegerVolume::<4>::well_formed([[2, 1], [1, 3]]));
/// // dependent ones: volume zero, which is not a lattice at all
/// assert!(!IntegerVolume::<4>::well_formed([[2, 4], [1, 2]]));
/// ```
pub struct IntegerVolume<const SCALE: i64>;

impl<const SCALE: i64> IntegerVolume<SCALE> {
    /// Is this pair independent, and therefore of volume at least one?
    pub const fn well_formed(matrix: [[i64; 2]; 2]) -> bool {
        det_squared(matrix) >= 1
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(SCALE >= 1, "a volume needs a scale");
        // a unimodular pair: exactly one
        let unimodular = [[1, 0], [0, 1]];
        assert!(
            det_squared(unimodular) == 1,
            "the unit square did not have volume one"
        );
        // a sheared pair: still an integer, still at least one
        let sheared = [[1, SCALE], [0, 1]];
        assert!(det_squared(sheared) >= 1, "a shear lost the lower bound");
        // and a dependent pair is not a lattice
        let dependent = [[1, 1], [1, 1]];
        assert!(
            !Self::well_formed(dependent),
            "a dependent pair was treated as a lattice"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a nonzero integer volume is at least one"
    }
}

impl<const SCALE: i64> Copy for Hadamard<SCALE> {}
impl<const SCALE: i64> Clone for Hadamard<SCALE> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const SCALE: i64> Copy for IntegerVolume<SCALE> {}
impl<const SCALE: i64> Clone for IntegerVolume<SCALE> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const SCALE: i64> crate::claims::sealed::Sealed for Hadamard<SCALE> {}
impl<const SCALE: i64> crate::claims::Claim for Hadamard<SCALE> {}
impl<const SCALE: i64> crate::claims::sealed::Sealed for IntegerVolume<SCALE> {}
impl<const SCALE: i64> crate::claims::Claim for IntegerVolume<SCALE> {}
