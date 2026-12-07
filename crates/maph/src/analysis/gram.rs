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
//! Neither is analysis: they are facts about determinants, and this module checks them exactly -- the upper half by
//! Lagrange's identity on the entries it is handed, the lower by the determinant's square -- with a type-level witness
//! at each claim's own scale.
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
//! use maph::gram::{det_squared, Hadamard, IntegerVolume};
//!
//! // the unit vectors in the plane: volume one, exactly
//! let unit = [[1i64, 0], [0, 1]];
//! assert_eq!(det_squared(unit), 1);
//! let _ = IntegerVolume::<4>::witness();
//!
//! // two lengths of five give a Hadamard bound of twenty-five for a square
//! let _ = Hadamard::<4>::witness();
//! ```

use maph_macros::maph;
/// The determinant of a two-by-two integer matrix, squared.
///
/// Taking the square keeps everything integral: a Gram determinant is naturally a square, and a
/// squared volume is a nonzero *integer* whenever the vectors are integral and independent -- which
/// is the lower bound the sandwich needs.
///
/// ```
/// use maph::gram::det_squared;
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
/// use maph::gram::hadamard_bound;
///
/// // rows (3, 4) and (0, 1): squared lengths 25 and 1
/// assert_eq!(hadamard_bound([[3, 4], [0, 1]]), 25);
/// ```
pub const fn hadamard_bound(matrix: [[i64; 2]; 2]) -> i64 {
    let first = matrix[0][0] * matrix[0][0] + matrix[0][1] * matrix[0][1];
    let second = matrix[1][0] * matrix[1][0] + matrix[1][1] * matrix[1][1];
    first * second
}

/// A signed entry, from a magnitude and one sign bit.
///
/// The generated fuzz spec hands a predicate **one `usize` per argument** (`maph_tactic::Case::at`), so a predicate
/// cannot take a matrix. Four magnitudes and one word of sign bits reconstruct one; the corpus draws each from a
/// byte, so it walks every entry in `-255 ..= 255`, and the type-level witnesses pass their scale with no sign bits
/// at all.
///
/// ```
/// use maph::gram::signed_entry;
///
/// assert_eq!(signed_entry(3, 0), 3);
/// assert_eq!(signed_entry(3, 1), -3);
/// ```
pub const fn signed_entry(magnitude: usize, flip: usize) -> i64 {
    let value = magnitude as i64;
    if flip % 2 == 0 { value } else { -value }
}

/// The matrix `a b / c d`, with bit `i` of `signs` negating the `i`th entry.
pub const fn signed_matrix(a: usize, b: usize, c: usize, d: usize, signs: usize) -> [[i64; 2]; 2] {
    [
        [signed_entry(a, signs), signed_entry(b, signs / 2)],
        [signed_entry(c, signs / 4), signed_entry(d, signs / 8)],
    ]
}

/// **Hadamard's inequality holds, with equality exactly when the rows are perpendicular — for every matrix the
/// predicate is handed.**
///
/// The whole content is Lagrange's identity in two dimensions:
///
/// ```text
///   det^2  +  <u, v>^2  =  ||u||^2 ||v||^2
/// ```
///
/// The squared volume and the squared overlap fill the box exactly, so the volume is at most the product of the
/// squared lengths, and it is **equal** to it exactly when the overlap is zero — perpendicular rows. This is not a
/// check on "a square and a slant": the identity is evaluated on the entries the predicate is given, the fuzz
/// registry walks every entry in `-255 ..= 255` (four magnitudes and one word of sign bits), and the type-level
/// witness runs the claim's own scale through the same predicate.
///
/// ```
/// use maph::gram::{hadamard_holds, Hadamard};
///
/// let _ = Hadamard::<4>::witness();
/// // perpendicular rows (3, 4) and (4, -3): sign bit three negates the last entry
/// assert!(hadamard_holds(3, 4, 4, 3, 0b1000));
/// // and the bound is slack for (4, 4) and (4, 0), whose overlap is sixteen
/// assert!(hadamard_holds(4, 4, 4, 0, 0));
/// ```
#[maph(
    subject = crate::subject::Algebra,
    fault("the bound from one row", the_bound_from_one_row)
)]
pub const fn hadamard_holds(a: usize, b: usize, c: usize, d: usize, signs: usize) -> bool {
    let matrix = signed_matrix(a, b, c, d, signs);
    let volume = det_squared(matrix);
    let bound = hadamard_bound(matrix);
    let overlap = matrix[0][0] * matrix[1][0] + matrix[0][1] * matrix[1][1];
    // Lagrange's identity: the squared volume and the squared overlap fill the box exactly
    volume + overlap * overlap == bound
        // so the volume is at most the box ...
        && volume <= bound
        // ... and it reaches the box exactly when the rows are perpendicular
        && ((volume == bound) == (overlap == 0))
}

/// The damaged sibling: bound the volume by **one** row's squared length, which forgets the other.
///
/// It agrees with the statement on every matrix whose second row has squared length one and fails elsewhere --
/// `[[1, 0], [0, 2]]` has volume four against a one-row bound of one.
pub const fn the_bound_from_one_row(a: usize, b: usize, c: usize, d: usize, signs: usize) -> bool {
    let matrix = signed_matrix(a, b, c, d, signs);
    det_squared(matrix) <= matrix[0][0] * matrix[0][0] + matrix[0][1] * matrix[0][1]
}

/// The claim that **Hadamard's inequality holds**, with equality exactly when the rows are perpendicular -- checked
/// on the predicate's window (every entry in `-255 ..= 255`, which is what a byte per argument can name) and at the
/// claim's own scale.
///
/// The mathematics lives in [`hadamard_holds`], which evaluates Lagrange's identity on the entries it is handed; this
/// type is the same statement at one scale, and its witness runs the predicate at the square and at the slant the
/// inequality is usually drawn with.
///
/// ```
/// use maph::gram::Hadamard;
///
/// let _ = Hadamard::<4>::witness();
/// // perpendicular rows: the bound is attained
/// assert!(Hadamard::<4>::tight_when_perpendicular());
/// // slanted rows: strictly inside the bound, so the bound is slack
/// assert!(Hadamard::<4>::slack_when_slanted());
/// ```
#[maph(subject = crate::subject::Algebra)]
pub struct Hadamard<const SCALE: i64>;

impl<const SCALE: i64> Hadamard<SCALE> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(SCALE >= 1, "a volume needs a scale");
        // perpendicular rows: (s, 0) and (0, s)
        assert!(
            hadamard_holds(SCALE as usize, 0, 0, SCALE as usize, 0),
            "Hadamard failed on a square"
        );
        // slanted rows: (s, s) and (s, 0)
        assert!(
            hadamard_holds(SCALE as usize, SCALE as usize, SCALE as usize, 0, 0),
            "Hadamard failed on a slanted pair"
        );
        Self
    }

    /// Is the bound attained for perpendicular rows?
    pub const fn tight_when_perpendicular() -> bool {
        let square = [[SCALE, 0], [0, SCALE]];
        det_squared(square) == hadamard_bound(square)
    }

    /// And is the bound **slack** as soon as the rows are not perpendicular -- strictly inside it, not attained?
    pub const fn slack_when_slanted() -> bool {
        let slanted = [[SCALE, SCALE], [SCALE, 0]];
        det_squared(slanted) < hadamard_bound(slanted)
    }
}

/// **An integer volume is zero exactly when the rows are dependent, and otherwise at least one — for every matrix
/// the predicate is handed.**
///
/// A squared volume of integer vectors is a whole number, so "nonzero" and "at least one" are the same statement; the
/// content is *which* pairs have volume zero, and the answer is the dependent ones. The predicate checks the three
/// faces on the entries it is handed: the volume is the determinant's square, it vanishes exactly when `ad = bc`, and
/// a nonzero integer is at least one. The fuzz registry walks every entry in `-255 ..= 255` (four magnitudes and one
/// word of sign bits), and the type-level witness runs its own scale through the same predicate.
///
/// ```
/// use maph::gram::{an_integer_volume_is_at_least_one, det_squared, IntegerVolume};
///
/// let _ = IntegerVolume::<4>::witness();
/// // independent: det = 5, so the volume is 25, and 25 is at least one
/// assert_eq!(det_squared([[2i64, 1], [1, 3]]), 25);
/// assert!(an_integer_volume_is_at_least_one(2, 1, 1, 3, 0));
/// // dependent: the volume is zero, which is the matrix's own exemption -- and the claim still holds at it
/// assert_eq!(det_squared([[2i64, 4], [1, 2]]), 0);
/// assert!(an_integer_volume_is_at_least_one(2, 4, 1, 2, 0));
/// ```
#[maph(
    subject = crate::subject::Algebra,
    fault(
        "the determinant rather than its square",
        the_determinant_rather_than_its_square
    )
)]
pub const fn an_integer_volume_is_at_least_one(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    signs: usize,
) -> bool {
    let matrix = signed_matrix(a, b, c, d, signs);
    let determinant = matrix[0][0] * matrix[1][1] - matrix[0][1] * matrix[1][0];
    let volume = determinant * determinant;
    // the volume is the square of the integer determinant ...
    volume == det_squared(matrix)
        // ... it is zero exactly when the rows are dependent, `ad = bc` ...
        && ((volume == 0) == (matrix[0][0] * matrix[1][1] == matrix[0][1] * matrix[1][0]))
        // ... and a nonzero integer is at least one
        && (volume == 0 || volume >= 1)
}

/// The damaged sibling: compare the **determinant** with one instead of its square, which refuses the reflection
/// `[[0, 1], [1, 0]]` -- determinant minus one, volume one.
pub const fn the_determinant_rather_than_its_square(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    signs: usize,
) -> bool {
    let matrix = signed_matrix(a, b, c, d, signs);
    matrix[0][0] * matrix[1][1] - matrix[0][1] * matrix[1][0] >= 1
}

/// The claim that an **integer volume is at least one** whenever it is not zero -- the lower half of
/// the sandwich, and the only thing "a nonzero integer is at least one" needs. It is checked on the predicate's
/// window (entries in `-255 ..= 255`) and at the claim's own scale.
///
/// The mathematics lives in [`an_integer_volume_is_at_least_one`]; this type is the same statement at one scale, and
/// its witness runs the predicate at a unimodular pair, a shear and a dependent pair.
///
/// ```
/// use maph::gram::IntegerVolume;
///
/// let _ = IntegerVolume::<4>::witness();
/// // independent integer vectors: volume at least one
/// assert!(IntegerVolume::<4>::well_formed([[2, 1], [1, 3]]));
/// // dependent ones: volume zero, which is not a lattice at all
/// assert!(!IntegerVolume::<4>::well_formed([[2, 4], [1, 2]]));
/// ```
#[maph(subject = crate::subject::Algebra)]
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
        assert!(
            an_integer_volume_is_at_least_one(1, 0, 0, 1, 0),
            "the unit square did not have volume one"
        );
        assert!(
            det_squared([[1, 0], [0, 1]]) == 1,
            "the unit square did not have volume one"
        );
        // a sheared pair: still an integer, still at least one
        assert!(
            an_integer_volume_is_at_least_one(1, SCALE as usize, 0, 1, 0),
            "a shear lost the lower bound"
        );
        assert!(
            det_squared([[1, SCALE], [0, 1]]) >= 1,
            "a shear lost the lower bound"
        );
        // and a dependent pair is not a lattice, which is the same statement seen from the other side
        assert!(
            an_integer_volume_is_at_least_one(1, 1, 1, 1, 0),
            "a dependent pair falsified the claim"
        );
        assert!(
            !Self::well_formed([[1, 1], [1, 1]]),
            "a dependent pair was treated as a lattice"
        );
        Self
    }
}
