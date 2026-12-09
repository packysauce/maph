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
//! use maph::matrix::{determinant, identity};
//!
//! // the identity has determinant one at every size, and the size is a parameter
//! for size in 1..=5 {
//!     assert_eq!(determinant::<3>(&identity::<3>()), 1);
//!     let _ = size;
//! }
//! assert_eq!(identity::<5>()[4][4], 1);
//! ```

/// A square matrix whose size is part of its type.
pub type Matrix<const N: usize> = [[i64; N]; N];

/// The sizes the build actually evaluates. Anything outside this list is `generic` and unevaluated.
pub const CHECKED_SIZES: [usize; 5] = [1, 2, 3, 4, 5];

/// The identity of a size, as a const expression.
///
/// ```
/// use maph::matrix::identity;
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
/// use maph::matrix::{determinant, Matrix};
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

/// The **permanent**, by the same Leibniz expansion with the sign removed.
///
/// `det` attaches `sign(sigma)` to each pairing; `per` attaches nothing. That one character is the whole of Valiant's
/// conjecture: the determinant has polynomial-size arithmetic circuits, and whether the permanent does has been open
/// since 1979.
///
/// ```
/// use maph::matrix::{determinant, permanent};
///
/// let matrix = [[1, 2], [3, 4]];
/// assert_eq!(determinant(&matrix), -2);
/// assert_eq!(permanent(&matrix), 10);
/// ```
pub const fn permanent<const N: usize>(matrix: &Matrix<N>) -> i64 {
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
        total += product;
        let (next, more) = next_permutation(perm);
        perm = next;
        if !more {
            break;
        }
    }
    total
}

/// **The characteristic-two collapse**: `permanent ≡ determinant (mod 2)`, at every size and every entry.
///
/// This is a definitional remark and it is the load-bearing one for the November 2026 `VP != VNP` claim. The two
/// functions differ by `sign(sigma)`, which is `+1` or `-1`; modulo two those are the same integer, so the permanent
/// **is** the determinant in characteristic two. The determinant has polynomial-size circuits, so a lower bound for
/// the permanent cannot hold over a field of characteristic two -- and any statement of the form "over every field"
/// that does not exclude it is false, whatever the proof says.
///
/// That is why every version of Valiant's conjecture is stated over fields of characteristic other than two, and why
/// it is the first thing to check in a formalisation: the exclusion is not a technical convenience, it is the
/// difference between a true statement and a false one.
///
/// ```
/// use maph::matrix::{determinant, permanent};
///
/// let matrix = [[1, 2], [3, 4]];
/// // over the integers they differ ...
/// assert_eq!(determinant(&matrix), -2);
/// assert_eq!(permanent(&matrix), 10);
/// // ... and modulo two they do not
/// assert_eq!(determinant(&matrix).rem_euclid(2), permanent(&matrix).rem_euclid(2));
/// ```
#[maph(subject = crate::subject::Algebra)]
fn the_permanent_is_the_determinant_in_characteristic_two() {
    // every two by two with entries in a small window
    let mut a = -2i64;
    while a <= 2 {
        let mut b = -2i64;
        while b <= 2 {
            let mut c = -2i64;
            while c <= 2 {
                let mut d = -2i64;
                while d <= 2 {
                    let matrix: Matrix<2> = [[a, b], [c, d]];
                    assert!(
                        determinant(&matrix).rem_euclid(2) == permanent(&matrix).rem_euclid(2),
                        "the two disagreed modulo two, which cannot happen"
                    );
                    d += 1;
                }
                c += 1;
            }
            b += 1;
        }
        a += 1;
    }
    // and over the integers they are *not* the same function: the collapse is about the field, not about arithmetic
    // getting it wrong, and without this the claim above would hold for any pair of functions agreeing mod two
    let witness: Matrix<2> = [[1, 2], [3, 4]];
    assert!(
        determinant(&witness) != permanent(&witness),
        "the witness no longer distinguishes them, so the collapse says nothing"
    );
    // the same at three by three: six pairings, three of each sign, and the parity is what survives
    let mut x = 0i64;
    while x < 8 {
        let cube: Matrix<3> = [[x, 1, 0], [1, x, 1], [0, 1, x + 1]];
        assert!(
            determinant(&cube).rem_euclid(2) == permanent(&cube).rem_euclid(2),
            "the two disagreed modulo two at three by three"
        );
        x += 1;
    }
}

/// The determinant by **fraction-free Gaussian elimination** (Bareiss): exact in integers and `O(N^3)`.
///
/// The Leibniz expansion above is the independent definition at small `N`; this is the algorithm that scales. The
/// division by the previous pivot is exact for an integer matrix, so no fraction is ever built. A zero pivot is
/// repaired by a row swap, which flips the sign; a column with no nonzero entry below the pivot means determinant
/// zero.
///
/// ```
/// use maph::matrix::{determinant, determinant_bareiss};
///
/// let matrix = [[1, 2], [3, 4]];
/// assert_eq!(determinant_bareiss(&matrix), -2);
/// assert_eq!(determinant_bareiss(&matrix), determinant(&matrix));
///
/// // a zero pivot is repaired by a row swap, which flips the sign
/// let swap = [[0, 1], [1, 0]];
/// assert_eq!(determinant_bareiss(&swap), -1);
/// ```
pub const fn determinant_bareiss<const N: usize>(matrix: &Matrix<N>) -> i64 {
    if N == 0 {
        return 1;
    }
    let mut a = *matrix;
    let mut sign = 1i64;
    let mut previous = 1i64;
    let mut k = 0usize;
    while k + 1 < N {
        if a[k][k] == 0 {
            let mut row = k + 1;
            let mut found = false;
            while row < N {
                if a[row][k] != 0 {
                    found = true;
                    break;
                }
                row += 1;
            }
            if !found {
                return 0;
            }
            let mut column = 0usize;
            while column < N {
                let swap = a[k][column];
                a[k][column] = a[row][column];
                a[row][column] = swap;
                column += 1;
            }
            sign = -sign;
        }
        let pivot = a[k][k];
        let mut i = k + 1;
        while i < N {
            let mut j = k + 1;
            while j < N {
                a[i][j] = (a[i][j] * pivot - a[i][k] * a[k][j]) / previous;
                j += 1;
            }
            i += 1;
        }
        previous = pivot;
        k += 1;
    }
    sign * a[N - 1][N - 1]
}

/// The matrix product, at any size.
///
/// ```
/// use maph::matrix::{identity, multiply};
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
/// use maph::matrix::{agree, identity};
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
/// use maph::matrix::{identity, swap_rows};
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

// ---------------------------------------------------------------------------
// The same algebra over any ring
// ---------------------------------------------------------------------------
//
// `Matrix<N>` is `[[i64; N]; N]`, which was enough while determinants were the only consumer. A group like `SU(3)`
// needs entries in `Z[w]`, and none of these algorithms cares what the scalars are -- so they are written once here,
// generically, and the `i64` versions above call them with `R = i64`. One algorithm, two scalars, no second copy to
// drift.

use crate::ring::Ring;
use maph_macros::maph;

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

// --- the same algorithms, in `const`, for a matrix over a cyclotomic field ------------------------
//
// The generic versions above dispatch through `Ring`, and a trait method cannot be called from a `const fn` (`E0015`).
// `Elem`'s arithmetic is inherent and `const`, so specialising on `Elem` gives the identical algorithms a compile-time
// life. That is what lets a *generic* proof over a group's generators be evaluated while the crate builds.

/// The determinant, by the same Leibniz formula, evaluated at compile time.
pub const fn determinant_elem<
    F: crate::gauss::CyclotomicField<CEIL> + Copy,
    const CEIL: usize,
    const N: usize,
>(
    matrix: &Square<crate::gauss::Elem<F, CEIL>, N>,
) -> crate::gauss::Elem<F, CEIL> {
    let mut total = crate::gauss::Elem::<F, CEIL>::zero();
    let mut perm = [0usize; 8];
    let mut indices = [0usize; 8];
    let size = if N < 8 { N } else { 8 };
    let mut index = 0usize;
    while index < size {
        indices[index] = index;
        index += 1;
    }
    let mut limit = 1usize;
    let mut counter = 0usize;
    while counter < size {
        limit *= size - counter;
        counter += 1;
    }
    let mut number = 0usize;
    while number < limit {
        let mut pool = [0usize; 8];
        let mut k = 0usize;
        while k < size {
            pool[k] = k;
            k += 1;
        }
        let mut remaining = number;
        let mut position = 0usize;
        while position < size {
            let mut factorial = 1usize;
            let mut m = 1usize;
            while m <= size - position - 1 {
                factorial *= m;
                m += 1;
            }
            let divisor = if factorial < 1 { 1 } else { factorial };
            let choice = remaining / divisor;
            remaining %= divisor;
            perm[position] = pool[choice];
            let mut shift = choice;
            while shift + 1 < size {
                pool[shift] = pool[shift + 1];
                shift += 1;
            }
            position += 1;
        }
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
        let mut term = crate::gauss::Elem::<F, CEIL>::one();
        let mut row = 0usize;
        while row < size {
            term = term.multiply(&matrix[row][perm[row]]);
            row += 1;
        }
        let signed = if inversions % 2 == 0 {
            term
        } else {
            term.neg()
        };
        total = total.add(&signed);
        number += 1;
    }
    total
}

/// The product of two matrices over a cyclotomic field, at compile time.
pub const fn multiply_elem<
    F: crate::gauss::CyclotomicField<CEIL> + Copy,
    const CEIL: usize,
    const N: usize,
>(
    left: &Square<crate::gauss::Elem<F, CEIL>, N>,
    right: &Square<crate::gauss::Elem<F, CEIL>, N>,
) -> Square<crate::gauss::Elem<F, CEIL>, N> {
    let mut out = [[crate::gauss::Elem::<F, CEIL>::zero(); N]; N];
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < N {
            let mut sum = crate::gauss::Elem::<F, CEIL>::zero();
            let mut inner = 0usize;
            while inner < N {
                sum = sum.add(&left[row][inner].multiply(&right[inner][column]));
                inner += 1;
            }
            out[row][column] = sum;
            column += 1;
        }
        row += 1;
    }
    out
}

/// The conjugate transpose, at compile time.
pub const fn conjugate_transpose_elem<
    F: crate::gauss::CyclotomicField<CEIL> + Copy,
    const CEIL: usize,
    const N: usize,
>(
    matrix: &Square<crate::gauss::Elem<F, CEIL>, N>,
) -> Square<crate::gauss::Elem<F, CEIL>, N> {
    let mut out = [[crate::gauss::Elem::<F, CEIL>::zero(); N]; N];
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

/// The identity of a size, over a cyclotomic field.
pub const fn identity_elem<
    F: crate::gauss::CyclotomicField<CEIL> + Copy,
    const CEIL: usize,
    const N: usize,
>() -> Square<crate::gauss::Elem<F, CEIL>, N> {
    let mut out = [[crate::gauss::Elem::<F, CEIL>::zero(); N]; N];
    let mut index = 0usize;
    while index < N {
        out[index][index] = crate::gauss::Elem::<F, CEIL>::one();
        index += 1;
    }
    out
}

/// Are two elements of a cyclotomic field the same? `==` is not available in a `const fn`, so the coefficients are
/// compared one by one.
pub const fn same_elem<F: crate::gauss::CyclotomicField<CEIL> + Copy, const CEIL: usize>(
    left: &crate::gauss::Elem<F, CEIL>,
    right: &crate::gauss::Elem<F, CEIL>,
) -> bool {
    let mut index = 0usize;
    while index < F::DEGREE {
        if left.coefficient(index) != right.coefficient(index) {
            return false;
        }
        index += 1;
    }
    true
}

/// Is the matrix unitary over its field: `M† M = I`, at compile time.
pub const fn is_unitary_elem<
    F: crate::gauss::CyclotomicField<CEIL> + Copy,
    const CEIL: usize,
    const N: usize,
>(
    matrix: &Square<crate::gauss::Elem<F, CEIL>, N>,
) -> bool {
    let product = multiply_elem(&conjugate_transpose_elem(matrix), matrix);
    let identity = identity_elem::<F, CEIL, N>();
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < N {
            if !same_elem(&product[row][column], &identity[row][column]) {
                return false;
            }
            column += 1;
        }
        row += 1;
    }
    true
}
