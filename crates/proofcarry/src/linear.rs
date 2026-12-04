//! Linear systems, exactly: a determinant, a solution, and the identity that says they are the same thing.
//!
//! # Why this is heavy without being clever
//!
//! A linear system is where [`crate::signed`], [`crate::lemniscate::Frac`] and [`crate::interval`] all meet,
//! and every statement about one is an **integer identity** once you clear denominators. So none of this needs
//! a real number, an eigenvalue, or a limit -- three claims cover the whole of "what a square system does":
//!
//! ```text
//!   det(A B) = det(A) det(B)                the determinant is multiplicative
//!   A adj(A) = det(A) I                     the adjugate is the inverse times the determinant
//!   Ax = b has one solution iff det A /= 0  and Cramer's rule writes it down
//! ```
//!
//! Each is checked by evaluation over integer matrices, and the third is checked the only way that can fail:
//! **substitute the answer back and see whether it is `b`**.
//!
//! # What it is for
//!
//! [`crate::gram`] already has the argument's one matrix -- the Gram determinant, bounded above by Hadamard
//! and below by the product formula, which is *"a nonzero integer is at least one"* in higher dimension. What
//! was missing there was the algebra underneath: that a determinant is multiplicative, and that an
//! obstruction to a system is a determinant and not a coincidence. That is what this module is.
//!
//! ```
//! use proofcarry::linear::{adjugate2, determinant2, multiply2};
//!
//! let a = [[2, 1], [1, 3]];
//! // the adjugate times the matrix is the determinant times the identity
//! let product = multiply2(a, adjugate2(a));
//! let det = determinant2(a);          // 5
//! assert_eq!(product, [[det, 0], [0, det]]);
//! ```

use crate::lemniscate::Frac;

/// A two by two integer matrix, rows first.
pub type Matrix2 = [[i64; 2]; 2];

/// A three by three integer matrix, rows first.
pub type Matrix3 = [[i64; 3]; 3];

/// The determinant of a two by two matrix, exactly.
///
/// ```
/// use proofcarry::linear::determinant2;
///
/// assert_eq!(determinant2([[2, 1], [1, 3]]), 5);
/// assert_eq!(determinant2([[1, 2], [2, 4]]), 0);
/// ```
pub const fn determinant2(a: Matrix2) -> i64 {
    a[0][0] * a[1][1] - a[0][1] * a[1][0]
}

/// The product of two two by two matrices.
///
/// ```
/// use proofcarry::linear::multiply2;
///
/// assert_eq!(multiply2([[1, 1], [0, 1]], [[1, 1], [0, 1]]), [[1, 2], [0, 1]]);
/// ```
pub const fn multiply2(a: Matrix2, b: Matrix2) -> Matrix2 {
    let mut out = [[0i64; 2]; 2];
    let mut row = 0usize;
    while row < 2 {
        let mut column = 0usize;
        while column < 2 {
            out[row][column] = a[row][0] * b[0][column] + a[row][1] * b[1][column];
            column += 1;
        }
        row += 1;
    }
    out
}

/// The adjugate: the transpose of the cofactor matrix, which is the inverse without the division.
///
/// ```
/// use proofcarry::linear::adjugate2;
///
/// assert_eq!(adjugate2([[2, 1], [1, 3]]), [[3, -1], [-1, 2]]);
/// ```
pub const fn adjugate2(a: Matrix2) -> Matrix2 {
    [[a[1][1], -a[0][1]], [-a[1][0], a[0][0]]]
}

/// Cramer's rule: the unique solution of `a x = b`, or `None` when the determinant vanishes.
///
/// Two determinants over one, exactly, in [`Frac`]. `None` is the honest answer for a singular system: it may
/// have none or infinitely many, and this function does not pretend to choose.
///
/// ```
/// use proofcarry::linear::solve2;
/// use proofcarry::lemniscate::Frac;
///
/// // 2x + y = 5, x + 3y = 10  ->  x = 1, y = 3
/// let x = solve2([[2, 1], [1, 3]], [5, 10]).expect("a nonzero determinant");
/// assert_eq!((x[0].numerator(), x[0].denominator()), (1, 1));
/// assert_eq!((x[1].numerator(), x[1].denominator()), (3, 1));
/// // and a singular system has no unique solution for this right-hand side
/// assert!(solve2([[1, 2], [2, 4]], [1, 1]).is_none());
/// ```
pub const fn solve2(a: Matrix2, b: [i64; 2]) -> Option<[Frac; 2]> {
    let det = determinant2(a);
    if det == 0 {
        return None;
    }
    let on_b = determinant2([[b[0], a[0][1]], [b[1], a[1][1]]]);
    let on_both = determinant2([[a[0][0], b[0]], [a[1][0], b[1]]]);
    Some([
        Frac::new(on_b as i128, det as i128),
        Frac::new(on_both as i128, det as i128),
    ])
}

/// The determinant of a three by three matrix, by the rule of Sarrus.
///
/// ```
/// use proofcarry::linear::determinant3;
///
/// assert_eq!(determinant3([[1, 0, 0], [0, 1, 0], [0, 0, 1]]), 1);
/// assert_eq!(determinant3([[1, 2, 3], [4, 5, 6], [7, 8, 9]]), 0);
/// ```
pub const fn determinant3(m: Matrix3) -> i64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// The product of two three by three matrices.
pub const fn multiply3(a: Matrix3, b: Matrix3) -> Matrix3 {
    let mut out = [[0i64; 3]; 3];
    let mut row = 0usize;
    while row < 3 {
        let mut column = 0usize;
        while column < 3 {
            let mut term = 0i64;
            let mut inner = 0usize;
            while inner < 3 {
                term += a[row][inner] * b[inner][column];
                inner += 1;
            }
            out[row][column] = term;
            column += 1;
        }
        row += 1;
    }
    out
}

/// The determinant is multiplicative: `det(A B) = det(A) det(B)`.
///
/// This is the fact every linear-systems argument actually uses, and it is checked over a sweep of integer
/// matrices at both sizes rather than argued. It is also why a change of basis cannot change whether a system
/// has a solution.
///
/// ```
/// use proofcarry::linear::TheDeterminantIsMultiplicative;
///
/// let _ = TheDeterminantIsMultiplicative::witness();
/// ```
pub struct TheDeterminantIsMultiplicative;

impl TheDeterminantIsMultiplicative {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < TWO_BY_TWO.len() {
            let a = TWO_BY_TWO[index];
            let mut other = 0usize;
            while other < TWO_BY_TWO.len() {
                let b = TWO_BY_TWO[other];
                assert!(
                    determinant2(multiply2(a, b)) == determinant2(a) * determinant2(b),
                    "the two by two determinant was not multiplicative"
                );
                other += 1;
            }
            index += 1;
        }
        let mut index = 0usize;
        while index < THREE_BY_THREE.len() {
            let a = THREE_BY_THREE[index];
            let mut other = 0usize;
            while other < THREE_BY_THREE.len() {
                let b = THREE_BY_THREE[other];
                assert!(
                    determinant3(multiply3(a, b)) == determinant3(a) * determinant3(b),
                    "the three by three determinant was not multiplicative"
                );
                other += 1;
            }
            index += 1;
        }
        Self
    }
}

/// `A adj(A) = det(A) I`: the adjugate is the inverse with the division postponed, and the identity is exact.
///
/// This is the whole of "invertible" in one equation. It also says what a singular matrix is: when the
/// determinant vanishes, the adjugate is a nonzero matrix of null effects, which is the obstruction a system
/// runs into.
///
/// ```
/// use proofcarry::linear::TheAdjugateIsTheInverseTimesTheDeterminant;
///
/// let _ = TheAdjugateIsTheInverseTimesTheDeterminant::witness();
/// ```
pub struct TheAdjugateIsTheInverseTimesTheDeterminant;

impl TheAdjugateIsTheInverseTimesTheDeterminant {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < TWO_BY_TWO.len() {
            let a = TWO_BY_TWO[index];
            let det = determinant2(a);
            let product = multiply2(a, adjugate2(a));
            assert!(
                is_scalar(product, det),
                "the adjugate identity failed for a two by two matrix"
            );
            // and the other order agrees, which is not automatic from the first
            let reversed = multiply2(adjugate2(a), a);
            assert!(
                is_scalar(reversed, det),
                "the adjugate identity failed on the other side"
            );
            index += 1;
        }
        Self
    }
}

/// A system has one solution exactly when the determinant does not vanish, and Cramer's rule finds it.
///
/// The check that matters is **substitution**: the answer is put back into the equations and compared with
/// `b`. A sign error in the adjugate, a transposed index, or a swapped cofactor all survive every argument
/// and die here.
///
/// ```
/// use proofcarry::linear::ASystemHasOneSolutionExactlyWhenTheObstructionVanishes;
///
/// let _ = ASystemHasOneSolutionExactlyWhenTheObstructionVanishes::witness();
/// ```
pub struct ASystemHasOneSolutionExactlyWhenTheObstructionVanishes;

impl ASystemHasOneSolutionExactlyWhenTheObstructionVanishes {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        let mut solved = 0usize;
        let mut refused = 0usize;
        while index < TWO_BY_TWO.len() {
            let a = TWO_BY_TWO[index];
            // three right-hand sides for every matrix, so the singular ones are exercised too
            let mut pick = 0usize;
            while pick < RIGHT_HAND_SIDES.len() {
                let b = RIGHT_HAND_SIDES[pick];
                match solve2(a, b) {
                    Some(x) => {
                        solved += 1;
                        // substitution: a x is b, exactly, in fractions
                        let mut row = 0usize;
                        while row < 2 {
                            let left = Frac::new(a[row][0] as i128, 1)
                                .mul(&x[0])
                                .add(&Frac::new(a[row][1] as i128, 1).mul(&x[1]));
                            let right = Frac::new(b[row] as i128, 1);
                            assert!(
                                left.numerator() == right.numerator()
                                    && left.denominator() == right.denominator(),
                                "the solution did not satisfy the system"
                            );
                            row += 1;
                        }
                        // and a solution exists only when the obstruction vanished
                        assert!(
                            determinant2(a) != 0,
                            "a singular system reported a unique solution"
                        );
                    }
                    None => {
                        refused += 1;
                        assert!(determinant2(a) == 0, "a nonsingular system was refused");
                    }
                }
                pick += 1;
            }
            index += 1;
        }
        assert!(
            solved > 0 && refused > 0,
            "the sweep did not exercise both outcomes"
        );
        Self
    }
}

/// Is this matrix `det` times the identity? Array equality is not const-stable, so the four entries are
/// compared by hand.
const fn is_scalar(m: Matrix2, det: i64) -> bool {
    m[0][0] == det && m[0][1] == 0 && m[1][0] == 0 && m[1][1] == det
}

/// The two by two matrices the claims sweep: invertible, singular, a rotation, and a shear.
pub const TWO_BY_TWO: [Matrix2; 6] = [
    [[1, 0], [0, 1]],
    [[2, 1], [1, 3]],
    [[1, 2], [2, 4]],
    [[0, -1], [1, 0]],
    [[1, 1], [0, 1]],
    [[3, 6], [2, 4]],
];

/// The three by three matrices: the identity, a singlet, a permutation, and two triples.
pub const THREE_BY_THREE: [Matrix3; 5] = [
    [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
    [[1, 2, 3], [4, 5, 6], [7, 8, 9]],
    [[0, 1, 0], [0, 0, 1], [1, 0, 0]],
    [[2, 0, 1], [0, 3, 0], [1, 0, 2]],
    [[1, 1, 1], [1, 1, 1], [1, 1, 1]],
];

/// The right-hand sides the system claim sweeps.
pub const RIGHT_HAND_SIDES: [[i64; 2]; 3] = [[5, 10], [0, 0], [1, 1]];

impl Copy for TheDeterminantIsMultiplicative {}
impl Clone for TheDeterminantIsMultiplicative {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheDeterminantIsMultiplicative {}
impl crate::claims::Claim for TheDeterminantIsMultiplicative {}

impl Copy for TheAdjugateIsTheInverseTimesTheDeterminant {}
impl Clone for TheAdjugateIsTheInverseTimesTheDeterminant {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheAdjugateIsTheInverseTimesTheDeterminant {}
impl crate::claims::Claim for TheAdjugateIsTheInverseTimesTheDeterminant {}

impl Copy for ASystemHasOneSolutionExactlyWhenTheObstructionVanishes {}
impl Clone for ASystemHasOneSolutionExactlyWhenTheObstructionVanishes {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ASystemHasOneSolutionExactlyWhenTheObstructionVanishes {}
impl crate::claims::Claim for ASystemHasOneSolutionExactlyWhenTheObstructionVanishes {}
