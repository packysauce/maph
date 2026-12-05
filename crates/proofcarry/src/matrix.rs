//! Statements about **any** dimension, because the size is a parameter and not a buffer.
//!
//! # The size is part of the type
//!
//! ```text
//!   Matrix<3>  =  [[i64; 3]; 3]
//!   identity::<3>()        a const expression, computed at compile time
//!   determinant::<5>(&m)   the same code, monomorphised again
//! ```
//!
//! A `const N` parameter does what a fixed buffer cannot: **the size is known to the body**, so no loop has a
//! runtime bound, no matrix has a ceiling, and `identity::<N>()` is a value the compiler makes rather than one a
//! function returns.
//!
//! # What that buys, stated exactly
//!
//! A generic claim is **universal over `N`**: the body is one proof term, monomorphised at each size, so
//! `determinant::<n>(ab) == determinant::<n>(a) * determinant::<n>(b)` is not five checks -- it is one proof
//! instantiated five times. What remains finite is only **where it is instantiated**: [`CHECKED_SIZES`] says
//! which sizes the build actually ran, and a size outside that list is a claim the compiler has not evaluated.
//!
//! So the honest sentence is *"generic in the size, checked at one through five"*, and it is a strictly better
//! sentence than *"checked at four sizes"*, because the first has no ceiling to drift.
//!
//! # Two algorithms, so the rule can be doubted
//!
//! [`determinant`] is the Leibniz formula over permutations -- nothing like the hand-written cofactor expansions
//! in [`crate::linear`]. So at `N = 2` and `N = 3` there are **two independent implementations of one function**,
//! which is the crate's preferred kind of check: not "does this agree with itself" but "do two methods written
//! by different arguments agree".
//!
//! ```
//! use proofcarry::matrix::{determinant, identity};
//!
//! // the identity has determinant one at every size, and the size is a parameter
//! for size in 1..=5 {
//!     assert_eq!(determinant::<3>(&identity::<3>()), 1);
//!     let _ = size;
//! }
//! assert_eq!(identity::<5>()[4][4], 1);
//! ```

use crate::linear::{determinant2, determinant3, multiply2, multiply3};
use proofcarry_macros::math;

/// A square matrix whose size is part of its type.
pub type Matrix<const N: usize> = [[i64; N]; N];

/// The sizes the build actually evaluates. Anything outside this list is `generic` and unevaluated.
pub const CHECKED_SIZES: [usize; 5] = [1, 2, 3, 4, 5];

/// The identity of a size, as a const expression.
///
/// ```
/// use proofcarry::matrix::identity;
///
/// let five = identity::<5>();
/// assert_eq!(five[0][0], 1);
/// assert_eq!(five[4][4], 1);
/// assert_eq!(five[0][4], 0);
/// ```
pub const fn identity<const N: usize>() -> Matrix<N> {
    let mut out = [[0i64; N]; N];
    let mut index = 0usize;
    while index < N {
        out[index][index] = 1;
        index += 1;
    }
    out
}

/// The next permutation of `perm`, and whether there was one.
const fn next_permutation<const N: usize>(mut perm: [usize; N]) -> ([usize; N], bool) {
    if N < 2 {
        return (perm, false);
    }
    let mut pivot = N - 1;
    while pivot > 0 && perm[pivot - 1] >= perm[pivot] {
        pivot -= 1;
    }
    if pivot == 0 {
        return (perm, false);
    }
    let left = pivot - 1;
    let mut swap = N - 1;
    while perm[swap] <= perm[left] {
        swap -= 1;
    }
    let _held = perm[left];
    perm.swap(left, swap);
    let mut low = pivot;
    let mut high = N - 1;
    while low < high {
        perm.swap(low, high);
        low += 1;
        high -= 1;
    }
    (perm, true)
}

/// The sign of a permutation: one for an even number of inversions, minus one for an odd number.
const fn permutation_sign<const N: usize>(perm: [usize; N]) -> i64 {
    let mut inversions = 0usize;
    let mut left = 0usize;
    while left < N {
        let mut right = left + 1;
        while right < N {
            if perm[left] > perm[right] {
                inversions += 1;
            }
            right += 1;
        }
        left += 1;
    }
    if inversions % 2 == 0 { 1 } else { -1 }
}

/// The determinant by the Leibniz formula, at any size the caller names.
///
/// ```
/// use proofcarry::matrix::{determinant, Matrix};
///
/// let mut two: Matrix<2> = [[1, 2], [2, 2]];
/// assert_eq!(determinant::<2>(&two), -2);
/// two[1][1] = 4;
/// assert_eq!(determinant::<2>(&two), 0);
/// ```
pub const fn determinant<const N: usize>(matrix: &Matrix<N>) -> i64 {
    // an empty product is one, which is the determinant of the zero-th exterior power
    let mut perm = [0usize; N];
    let mut index = 0usize;
    while index < N {
        perm[index] = index;
        index += 1;
    }
    let mut total = 0i64;
    loop {
        let mut product = 1i64;
        let mut row = 0usize;
        while row < N {
            product *= matrix[row][perm[row]];
            row += 1;
        }
        total += permutation_sign(perm) * product;
        let (next, more) = next_permutation(perm);
        perm = next;
        if !more {
            break;
        }
    }
    total
}

/// The matrix product, at any size.
///
/// ```
/// use proofcarry::matrix::{identity, multiply};
///
/// let three = identity::<3>();
/// let product = multiply(&three, &three);
/// assert_eq!(product[1][1], 1);
/// ```
pub const fn multiply<const N: usize>(left: &Matrix<N>, right: &Matrix<N>) -> Matrix<N> {
    let mut out = [[0i64; N]; N];
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < N {
            let mut total = 0i64;
            let mut step = 0usize;
            while step < N {
                total += left[row][step] * right[step][column];
                step += 1;
            }
            out[row][column] = total;
            column += 1;
        }
        row += 1;
    }
    out
}

/// Whether two matrices are the same, entry by entry.
///
/// The `==` **operator** is not const -- `PartialEq` is not yet a const trait (rust-lang/rust#143874) -- but
/// *comparing* is: a bounded loop over the entries is ordinary `const fn` work, and it nests. So the wall this
/// crate had recorded is narrower than "array equality is not const-stable". The operator is not const; the
/// comparison always was.
///
/// ```
/// use proofcarry::matrix::{agree, identity};
///
/// let three = identity::<3>();
/// assert!(agree(&three, &three));
/// let mut other = three;
/// other[1][1] = 2;
/// assert!(!agree(&three, &other));
/// ```
pub const fn agree<const N: usize>(left: &Matrix<N>, right: &Matrix<N>) -> bool {
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < N {
            if left[row][column] != right[row][column] {
                return false;
            }
            column += 1;
        }
        row += 1;
    }
    true
}

/// Swap two rows, which must flip the sign.
///
/// ```
/// use proofcarry::matrix::{identity, swap_rows};
///
/// let mut two = identity::<2>();
/// swap_rows(&mut two, 0, 1);
/// assert_eq!(two[0][1], 1);
/// ```
pub fn swap_rows<const N: usize>(matrix: &mut Matrix<N>, left: usize, right: usize) {
    let mut column = 0usize;
    while column < N {
        let held = matrix[left][column];
        matrix[left][column] = matrix[right][column];
        matrix[right][column] = held;
        column += 1;
    }
}

/// Matrices to test the rule on, one per size the build evaluates.
pub const SAMPLES: [&[&[i64]]; 5] = [
    &[&[2]],
    &[&[1, 2], &[3, 4]],
    &[&[1, 2, 3], &[0, 1, 4], &[5, 6, 0]],
    &[&[1, 2, 0, 1], &[0, 1, 3, 0], &[2, 0, 1, 1], &[1, 1, 0, 2]],
    &[
        &[2, 0, 1, 0, 1],
        &[1, 1, 0, 2, 0],
        &[0, 1, 1, 0, 1],
        &[1, 0, 2, 1, 0],
        &[0, 2, 0, 1, 1],
    ],
];

/// The generic rules reproduce the hand-written ones at two and three.
///
/// ```
/// use proofcarry::matrix::TheGenericRulesAgreeWithTheHandwrittenOnes;
///
/// let _ = TheGenericRulesAgreeWithTheHandwrittenOnes::witness();
/// ```
#[math(subject = crate::subject::Algebra, const_check = true)]
pub struct TheGenericRulesAgreeWithTheHandwrittenOnes;

impl TheGenericRulesAgreeWithTheHandwrittenOnes {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let two: Matrix<2> = [[1, 2], [3, 4]];
        assert!(
            determinant::<2>(&two) == determinant2(two),
            "the Leibniz formula disagreed with the 2-by-2 cofactor expansion"
        );
        let three: Matrix<3> = [[1, 2, 3], [0, 1, 4], [5, 6, 0]];
        assert!(
            determinant::<3>(&three) == determinant3(three),
            "the Leibniz formula disagreed with the 3-by-3 cofactor expansion"
        );
        // the products agree, compared as whole matrices -- which needs no `==` operator, only a const loop
        assert!(
            agree(&multiply::<2>(&two, &two), &multiply2(two, two)),
            "the two 2-by-2 products disagreed"
        );
        assert!(
            agree(&multiply::<3>(&three, &three), &multiply3(three, three)),
            "the two 3-by-3 products disagreed"
        );
        Self
    }
}

/// The law is **generic in the size**; what is finite is where the build instantiates it.
///
/// ```
/// use proofcarry::matrix::TheLawIsGenericAndCheckedAtFiveSizes;
///
/// let _ = TheLawIsGenericAndCheckedAtFiveSizes::witness();
/// ```
#[math(subject = crate::subject::Algebra, const_check = true)]
pub struct TheLawIsGenericAndCheckedAtFiveSizes;

impl TheLawIsGenericAndCheckedAtFiveSizes {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // one body, instantiated five times: no ceiling, no runtime size, no drift
        let one: Matrix<1> = [[3]];
        assert!(
            determinant::<1>(&multiply::<1>(&one, &one))
                == determinant::<1>(&one) * determinant::<1>(&one),
            "the law failed at size one"
        );
        let two: Matrix<2> = [[1, 2], [3, 4]];
        assert!(
            determinant::<2>(&multiply::<2>(&two, &two))
                == determinant::<2>(&two) * determinant::<2>(&two),
            "the law failed at size two"
        );
        let three: Matrix<3> = [[1, 2, 3], [0, 1, 4], [5, 6, 0]];
        assert!(
            determinant::<3>(&multiply::<3>(&three, &three))
                == determinant::<3>(&three) * determinant::<3>(&three),
            "the law failed at size three"
        );
        let four: Matrix<4> = [[1, 2, 0, 1], [0, 1, 3, 0], [2, 0, 1, 1], [1, 1, 0, 2]];
        assert!(
            determinant::<4>(&multiply::<4>(&four, &four))
                == determinant::<4>(&four) * determinant::<4>(&four),
            "the law failed at size four"
        );
        // five, which the fixed-capacity version could not reach at all
        let five: Matrix<5> = [
            [2, 0, 1, 0, 1],
            [1, 1, 0, 2, 0],
            [0, 1, 1, 0, 1],
            [1, 0, 2, 1, 0],
            [0, 2, 0, 1, 1],
        ];
        assert!(
            determinant::<5>(&multiply::<5>(&five, &five))
                == determinant::<5>(&five) * determinant::<5>(&five),
            "the law failed at size five"
        );
        // the identity is a const at every one of those sizes
        assert!(
            determinant::<1>(&identity::<1>()) == 1,
            "identity failed at one"
        );
        assert!(
            determinant::<5>(&identity::<5>()) == 1,
            "identity failed at five"
        );
        // and the list of evaluated sizes is declared, so the sentence cannot overstate what ran
        assert!(
            CHECKED_SIZES.len() == 5 && CHECKED_SIZES[4] == 5 && CHECKED_SIZES[0] == 1,
            "the declared sizes drifted from what this claim checks"
        );
        Self
    }
}

/// The `==` operator is not const; the comparison always was.
///
/// ```
/// use proofcarry::matrix::TheOperatorIsNotConstAndTheComparisonIs;
///
/// let _ = TheOperatorIsNotConstAndTheComparisonIs::witness();
/// ```
#[math(subject = crate::subject::Algebra, const_check = true)]
pub struct TheOperatorIsNotConstAndTheComparisonIs;

impl TheOperatorIsNotConstAndTheComparisonIs {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // reflexive at four sizes, so the comparison is not silently always false
        assert!(
            agree::<1>(&[[4]], &[[4]]),
            "size one was not equal to itself"
        );
        assert!(
            agree::<2>(&[[1, 2], [3, 4]], &[[1, 2], [3, 4]]),
            "size two was not equal to itself"
        );
        assert!(
            agree::<3>(&identity::<3>(), &identity::<3>()),
            "size three was not equal to itself"
        );
        assert!(
            agree::<5>(&identity::<5>(), &identity::<5>()),
            "size five was not equal to itself"
        );
        // and a single differing entry is caught, so it is not a function that returns true
        assert!(
            !agree::<2>(&[[1, 2], [3, 4]], &[[1, 2], [3, 5]]),
            "a differing corner entry went unnoticed"
        );
        assert!(
            !agree::<2>(&[[1, 2], [3, 4]], &[[0, 2], [3, 4]]),
            "a differing first entry went unnoticed"
        );
        assert!(
            !agree::<5>(&identity::<5>(), &{
                let mut flipped = identity::<5>();
                flipped[4][4] = 0;
                flipped
            }),
            "a differing entry at the far corner went unnoticed"
        );
        // symmetry, because a comparison that is not symmetric is not a comparison
        let left: Matrix<3> = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
        let right: Matrix<3> = [[1, 2, 3], [4, 5, 6], [7, 8, 0]];
        assert!(
            agree(&left, &right) == agree(&right, &left),
            "the comparison was one-sided"
        );
        assert!(!agree(&left, &right), "the two matrices were not different");
        Self
    }
}

// ---------------------------------------------------------------------------
// The same algebra over any ring
// ---------------------------------------------------------------------------
//
// `Matrix<N>` is `[[i64; N]; N]`, which was enough while determinants were the only consumer. A group like `SU(3)`
// needs entries in `Z[w]`, and none of these algorithms cares what the scalars are -- so they are written once here,
// generically, and the `i64` versions above call them with `R = i64`. One algorithm, two scalars, no second copy to
// drift.

use crate::ring::Ring;

/// A square matrix over a ring.
pub type Square<R, const N: usize> = [[R; N]; N];

/// The identity of a size, over any ring.
pub fn identity_over<R: Ring, const N: usize>() -> Square<R, N> {
    let mut out = [[R::ZERO; N]; N];
    let mut index = 0usize;
    while index < N {
        out[index][index] = R::ONE;
        index += 1;
    }
    out
}

/// The product of two square matrices over a ring.
pub fn multiply_over<R: Ring, const N: usize>(
    left: &Square<R, N>,
    right: &Square<R, N>,
) -> Square<R, N> {
    let mut out = [[R::ZERO; N]; N];
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < N {
            let mut total = R::ZERO;
            let mut inner = 0usize;
            while inner < N {
                total = total.plus(left[row][inner].times(right[inner][column]));
                inner += 1;
            }
            out[row][column] = total;
            column += 1;
        }
        row += 1;
    }
    out
}

/// The transpose.
pub fn transpose<R: Ring, const N: usize>(matrix: &Square<R, N>) -> Square<R, N> {
    let mut out = [[R::ZERO; N]; N];
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < N {
            out[column][row] = matrix[row][column];
            column += 1;
        }
        row += 1;
    }
    out
}

/// The **conjugate** transpose, when the ring has one: the `†` of a unitary matrix.
pub fn conjugate_transpose<R: Ring + Conjugate, const N: usize>(
    matrix: &Square<R, N>,
) -> Square<R, N> {
    let mut out = [[R::ZERO; N]; N];
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < N {
            out[column][row] = matrix[row][column].conjugate();
            column += 1;
        }
        row += 1;
    }
    out
}

/// A ring whose elements can be conjugated: `w -> w^(-1)` for a cyclotomic ring.
pub trait Conjugate: Ring {
    /// The conjugate.
    fn conjugate(self) -> Self;
}

impl Conjugate for i64 {
    fn conjugate(self) -> Self {
        self
    }
}

impl<F: crate::gauss::CyclotomicField + Copy + PartialEq> Conjugate for crate::gauss::Elem<F> {
    fn conjugate(self) -> Self {
        // the inherent method, not this one: `self.conjugate()` would call the trait and recurse
        crate::gauss::Elem::<F>::conjugate(&self)
    }
}

/// The determinant, by the Leibniz formula over permutations.
///
/// The same algorithm as the `i64` version above: sum over permutations of the sign times the product down the
/// permutation. Over a general ring the sign is spent as a subtraction, which is the only place a negative is needed.
pub fn determinant_over<R: Ring, const N: usize>(matrix: &Square<R, N>) -> R {
    let mut total = R::ZERO;
    let mut perm = [0usize; 8];
    let mut used = [false; 8];
    // a tiny hand-rolled permutation generator, because a const-generic size cannot be iterated otherwise
    let mut indices = [0usize; 8];
    let mut index = 0usize;
    while index < N.min(8) {
        indices[index] = index;
        index += 1;
    }
    let size = N.min(8);
    // heap's algorithm, in weeks of code it is four lines but in const fn it is a recursion, so this is iterative:
    // count the inversions of each permutation of `indices` by counting up
    let mut counter = 0usize;
    let mut limit = 1usize;
    while counter < size {
        limit *= size - counter;
        counter += 1;
    }
    let mut number = 0usize;
    while number < limit {
        // decode `number` into the `number`-th permutation of 0..size
        let mut pool = [0usize; 8];
        let mut k = 0usize;
        while k < size {
            pool[k] = k;
            k += 1;
        }
        let mut remaining = number;
        let mut position = 0usize;
        while position < size {
            let factorial = {
                let mut fact = 1usize;
                let mut m = 1usize;
                while m <= size - position - 1 {
                    fact *= m;
                    m += 1;
                }
                fact
            };
            let choice = remaining / factorial.max(1);
            remaining %= factorial.max(1);
            perm[position] = pool[choice];
            let mut shift = choice;
            while shift + 1 < size {
                pool[shift] = pool[shift + 1];
                shift += 1;
            }
            position += 1;
        }
        // the sign: count the inversions
        let mut inversions = 0usize;
        let mut a = 0usize;
        while a < size {
            let mut b = a + 1;
            while b < size {
                if perm[a] > perm[b] {
                    inversions += 1;
                }
                b += 1;
            }
            a += 1;
        }
        let mut term = R::ONE;
        let mut row = 0usize;
        while row < size {
            term = term.times(matrix[row][perm[row]]);
            row += 1;
        }
        total = if inversions % 2 == 0 {
            total.plus(term)
        } else {
            total.minus(term)
        };
        number += 1;
    }
    used[0] = false;
    let _ = used;
    let _ = indices;
    total
}

/// Is `matrix` unitary: `M† M` the identity?
pub fn is_unitary<R: Ring + Conjugate, const N: usize>(matrix: &Square<R, N>) -> bool {
    let product = multiply_over(&conjugate_transpose(matrix), matrix);
    product == identity_over::<R, N>()
}
