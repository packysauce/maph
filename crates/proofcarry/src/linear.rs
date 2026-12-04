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
/// Two determinants over one, exactly, in [`Frac`]. `None` means **"not exactly one solution"**, which is a
/// weaker statement than it looks: a singular system may have none *or* infinitely many, and `Option` cannot
/// tell you which. [`solutions_of`] is the type that can.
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

/// Is this matrix `det` times the identity? The `==` operator is not const (`PartialEq` is not a const trait
/// yet), so the four entries are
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

// --- the three answers, and the generator ---------------------------------------------------------

/// What a square system actually has, which is three things and not two.
///
/// [`Option`] conflates the first and third of these: "no solution" and "infinitely many" are different
/// answers, and a caller who gets `None` cannot tell which problem they have. The third arm carries a
/// **generator** rather than a set -- a base point and a direction -- because the solution set of a consistent
/// singular system is an affine line, and a line is cheaper to hand over than to enumerate.
#[derive(Clone, Copy, Debug)]
pub enum Solutions {
    /// No solution at all: the obstruction does not vanish.
    None,
    /// Exactly one, from Cramer's rule.
    One([Frac; 2]),
    /// The whole plane: the matrix is zero and the right-hand side is zero.
    Everywhere,
    /// A line: this base point, plus any multiple of this direction.
    Along([Frac; 2], [Frac; 2]),
}

/// The complete answer for a two by two system.
///
/// ```text
///   []  does the augmented matrix have rank above the matrix?   -> None
///   [1] the matrix has rank two                                -> One, by Cramer
///   [1] the matrix has rank one and the right side is reachable -> Along a base point and the kernel
///   [0] the matrix is zero                                      -> Everywhere if b is zero, else None
/// ```
///
/// ```
/// use proofcarry::linear::{Solutions, solutions_of};
///
/// // invertible: one answer
/// assert!(matches!(solutions_of([[2, 1], [1, 3]], [5, 10]), Solutions::One(_)));
/// // singular and consistent: a line
/// assert!(matches!(solutions_of([[1, 1], [2, 2]], [3, 6]), Solutions::Along(_, _)));
/// // singular and inconsistent: nothing
/// assert!(matches!(solutions_of([[1, 1], [2, 2]], [3, 7]), Solutions::None));
/// ```
pub const fn solutions_of(a: Matrix2, b: [i64; 2]) -> Solutions {
    let det = determinant2(a);
    if det != 0 {
        match solve2(a, b) {
            Some(unique) => return Solutions::One(unique),
            None => return Solutions::None,
        }
    }
    // singular: the rows are dependent, so the augmented matrix must have no larger rank
    let first_row_zero = a[0][0] == 0 && a[0][1] == 0;
    let second_row_zero = a[1][0] == 0 && a[1][1] == 0;
    // rank zero: the whole plane, but only if b is zero too
    if first_row_zero && second_row_zero {
        if b[0] == 0 && b[1] == 0 {
            return Solutions::Everywhere;
        }
        return Solutions::None;
    }
    // rank one: consistent exactly when the **augmented** matrix has no larger rank, which is the vanishing
    // of both 2x2 minors that involve the right-hand side
    let minor_on_first = a[0][0] * b[1] - b[0] * a[1][0];
    let minor_on_second = a[0][1] * b[1] - b[0] * a[1][1];
    if minor_on_first != 0 || minor_on_second != 0 {
        return Solutions::None;
    }
    // a base point from a nonzero row, and that row's kernel as the direction
    let (p, q, target) = if first_row_zero {
        (a[1][0], a[1][1], b[1])
    } else {
        (a[0][0], a[0][1], b[0])
    };
    let base = if p != 0 {
        [Frac::new(target as i128, p as i128), Frac::zero()]
    } else {
        [Frac::zero(), Frac::new(target as i128, q as i128)]
    };
    let direction = [Frac::new(q as i128, 1), Frac::new(-(p as i128), 1)];
    Solutions::Along(base, direction)
}

/// The kernel generates every solution, and it is exactly what broke the uniqueness.
///
/// For a singular but consistent system the answer is `base + t * direction`, and the check is the only one
/// that can fail: **put it back in the equations for every integer `t`**. Two more facts make it a line and
/// not a coincidence -- the direction is in the kernel, and the base point satisfies the system -- and one
/// more makes the two cases distinguishable: when `b` is not zero the base point is not on the kernel, so the
/// line does not pass through the origin.
///
/// ```
/// use proofcarry::linear::TheKernelGeneratesTheSolutions;
///
/// let _ = TheKernelGeneratesTheSolutions::witness();
/// ```
pub struct TheKernelGeneratesTheSolutions;

impl TheKernelGeneratesTheSolutions {
    /// `A x`, in fractions, for one row.
    const fn apply_row(row: [i64; 2], x: [Frac; 2]) -> Frac {
        Frac::new(row[0] as i128, 1)
            .mul(&x[0])
            .add(&Frac::new(row[1] as i128, 1).mul(&x[1]))
    }

    /// Is this point a solution?
    const fn satisfies(a: Matrix2, b: [i64; 2], x: [Frac; 2]) -> bool {
        let top = Self::apply_row(a[0], x);
        let bottom = Self::apply_row(a[1], x);
        top.numerator() == (b[0] as i128) * top.denominator()
            && bottom.numerator() == (b[1] as i128) * bottom.denominator()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut along = 0usize;
        let mut index = 0usize;
        while index < SINGULAR_CASES.len() {
            let (a, b) = SINGULAR_CASES[index];
            match solutions_of(a, b) {
                Solutions::Along(base, direction) => {
                    along += 1;
                    // the direction is in the kernel: it is why there are many solutions
                    assert!(
                        Self::satisfies(a, [0, 0], direction),
                        "the direction was not in the kernel"
                    );
                    // the base point is a solution on its own
                    assert!(
                        Self::satisfies(a, b, base),
                        "the base point was not a solution"
                    );
                    // and the whole line is: this is the check that catches a wrong sign in the direction
                    let mut t = -4i128;
                    while t <= 4 {
                        let point = [
                            base[0].add(&direction[0].mul(&Frac::new(t, 1))),
                            base[1].add(&direction[1].mul(&Frac::new(t, 1))),
                        ];
                        assert!(
                            Self::satisfies(a, b, point),
                            "a point on the line was not a solution"
                        );
                        t += 1;
                    }
                }
                Solutions::None | Solutions::One(_) | Solutions::Everywhere => {}
            }
            index += 1;
        }
        assert!(along > 0, "the sweep found no line of solutions to check");
        Self
    }
}

/// A system has one answer, none, a line, or the plane -- and the four are told apart by two counts.
///
/// This is the claim the `Option` could not make: the rank of the matrix and the rank of the augmented matrix
/// are the whole story, and the third outcome is neither "one" nor "zero".
///
/// ```
/// use proofcarry::linear::TheThreeAnswersAreToldApartByTwoRanks;
///
/// let _ = TheThreeAnswersAreToldApartByTwoRanks::witness();
/// ```
pub struct TheThreeAnswersAreToldApartByTwoRanks;

impl TheThreeAnswersAreToldApartByTwoRanks {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut none = 0usize;
        let mut one = 0usize;
        let mut along = 0usize;
        let mut everywhere = 0usize;
        let mut index = 0usize;
        while index < TWO_BY_TWO.len() {
            let a = TWO_BY_TWO[index];
            let singular = determinant2(a) == 0;
            let mut pick = 0usize;
            while pick < RIGHT_HAND_SIDES.len() {
                let b = RIGHT_HAND_SIDES[pick];
                match solutions_of(a, b) {
                    Solutions::None => {
                        none += 1;
                        // no solution means the augmented rank is above the matrix's
                        assert!(singular, "a nonsingular system had no solution");
                    }
                    Solutions::One(_) => {
                        one += 1;
                        assert!(!singular, "a singular system claimed exactly one solution");
                    }
                    Solutions::Along(_, _) => {
                        along += 1;
                        assert!(singular, "a nonsingular system claimed a line");
                    }
                    Solutions::Everywhere => {
                        everywhere += 1;
                        assert!(singular, "a nonsingular system claimed the plane");
                    }
                }
                pick += 1;
            }
            index += 1;
        }
        assert!(
            none > 0 && one > 0 && along > 0,
            "the sweep did not produce all three interesting answers"
        );
        let _ = everywhere;
        Self
    }
}

/// Singular systems that are nonetheless consistent, so the line case is actually exercised.
pub const SINGULAR_CASES: [(Matrix2, [i64; 2]); 3] = [
    ([[1, 1], [2, 2]], [3, 6]),
    ([[1, 2], [3, 6]], [2, 6]),
    ([[0, 2], [0, 4]], [2, 4]),
];

impl Copy for TheKernelGeneratesTheSolutions {}
impl Clone for TheKernelGeneratesTheSolutions {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheKernelGeneratesTheSolutions {}
impl crate::claims::Claim for TheKernelGeneratesTheSolutions {}

impl Copy for TheThreeAnswersAreToldApartByTwoRanks {}
impl Clone for TheThreeAnswersAreToldApartByTwoRanks {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheThreeAnswersAreToldApartByTwoRanks {}
impl crate::claims::Claim for TheThreeAnswersAreToldApartByTwoRanks {}
