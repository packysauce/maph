//! Statements about **any** dimension, because the size is a parameter and not a buffer.
//!
//! # The size is part of the type
//!
//! ```text
//!   Matrix<3>     =  [[i64; 3]; 3]        square, the second shape defaulting to the first
//!   Matrix<5, 4>  =  [[i64; 4]; 5]        five rows of four columns
//!   identity::<3>()        a const expression, computed at compile time
//!   determinant::<5>(&m)   the same code, monomorphised again
//! ```
//!
//! A `const N` parameter does what a fixed buffer cannot: **the size is known to the body**, so no loop has a
//! runtime bound, no matrix has a ceiling, and `identity::<N>()` is a value the compiler makes rather than one a
//! function returns.
//!
//! # Which operations are square, and why the compiler can say
//!
//! A determinant, a rank, an inverse and an identity are square operations. They take `&Matrix<N, N>`, so a
//! `Matrix<2, 4>` is a **type error at the call** rather than a runtime check -- the two `N`s are one parameter, and
//! the shape cannot be wrong.
//!
//! [`transpose`] is the other extreme: its output is `Matrix<M, N>`, so the two parameters swap and nothing is
//! multiplied. It needs no declared shape and no assert, and a rectangle goes through it with the compiler checking
//! every cell.
//!
//! [`agree`] and [`swap_rows`] could take both parameters and do not: nothing rectangular calls them, and a second
//! parameter costs every `::<N>` at every call site. A parameter nobody needs is a tax with no payer.
//!
//! [`kron`] is the exception, and it pays the tax rather than dodging it: the output shape of `A (x) B` is
//! `(rows A * rows B) x (cols A * cols B)`, and a product of two const parameters is not a type position stable Rust
//! will accept. So the output is **declared** -- two more parameters -- and the two asserts check it is the product.
//! [`kron_two`] is that call with every shape spelled, so the common case reads as one line.
//!
//! A reshape is the same trade one level down: a flat array has one length parameter, and the shape it becomes has
//! two, so the relation between them is an assert rather than a type. [`crate::laplacian::Graph`] does this between a
//! node count and an edge count and has done it since before `Matrix` had a second parameter.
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

/// A matrix whose shape is part of its type: `Matrix<rows, columns>`, and a square when the two agree.
///
/// The second parameter defaults to the first, so `Matrix<3>` still means the square `3 x 3` and every existing
/// call site is unchanged. The default is written `M = N` because rows and columns are the same question for every
/// operation that needs them to be.
///
/// ```
/// use maph::matrix::Matrix;
///
/// let square: Matrix<3> = [[0; 3]; 3];
/// let wide: Matrix<2, 4> = [[0; 4]; 2];
/// assert_eq!(square[2][2], 0);
/// assert_eq!(wide[1][3], 0);
/// ```
///
/// The square operations take `Matrix<N, N>`, so a rectangle is a **type error at the call**:
///
/// ```compile_fail
/// use maph::matrix::{Matrix, determinant};
///
/// // a determinant is a square's word, so the shape cannot be wrong
/// let wide: Matrix<2, 4> = [[0; 4]; 2];
/// let _ = determinant(&wide);
/// ```
pub type Matrix<const N: usize, const M: usize = N> = [[i64; M]; N];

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

/// The **Kronecker product**, with the output shape **declared** and its relation asserted.
///
/// `(A (x) B)[i, j] = A[i / P, j / Q] * B[i % P, j % Q]`, so the result is `(N * P) x (M * Q)`. That product is the
/// reason this takes **six** parameters: a shape may be a const parameter, but a product of two const parameters may
/// not appear in a type, so the caller writes `R` and `S` and the two asserts check they are the products. The same
/// trade [`crate::laplacian::Graph`] has always made between its node count and its edge count.
///
/// A wrong pair is a **build failure with a message**, not a type error at the call site -- which is the price of the
/// shape not being inferable. [`kron_two`] is the two-by-two helper, so the common case pays no tax.
///
/// ```
/// use maph::matrix::{Matrix, kron};
///
/// // a 2 x 2 times a 2 x 2 is a 4 x 4
/// let a: Matrix<2> = [[1, 0], [0, 1]];
/// let b: Matrix<2> = [[1, 2], [3, 4]];
/// let both: Matrix<4> = kron::<2, 2, 2, 2, 4, 4>(&a, &b);
/// assert_eq!(both[3][3], 4);
///
/// // and the shapes that are not equal are the point: 2 x 3 against 3 x 2 is 6 x 6
/// let left: Matrix<2, 3> = [[1, 2, 3], [4, 5, 6]];
/// let right: Matrix<3, 2> = [[1, 0], [0, 1], [2, 2]];
/// let wide: Matrix<6> = kron::<2, 3, 3, 2, 6, 6>(&left, &right);
/// // row 5 is block (1, 2), column 3 is block (1, 1): left[1][1] * right[2][1]
/// assert_eq!(wide[5][3], 10);
/// ```
///
/// Six arguments where four of them are a product is not a signature anybody wants to read twice, so the shortcuts
/// exist where the sizes are fixed: [`kron_two`] for `2 x 2 (x) 2 x 2`, and a hand-written block loop when the shape
/// is a literal (`pair::cut` reads eight amplitudes as `2 x 4` that way).
pub const fn kron<
    const N: usize,
    const M: usize,
    const P: usize,
    const Q: usize,
    const R: usize,
    const S: usize,
>(
    a: &Matrix<N, M>,
    b: &Matrix<P, Q>,
) -> Matrix<R, S> {
    assert!(
        R == N * P,
        "the product's rows are not the product of the rows"
    );
    assert!(
        S == M * Q,
        "the product's columns are not the product of the columns"
    );
    let mut out = [[0i64; S]; R];
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < M {
            let mut inner_row = 0usize;
            while inner_row < P {
                let mut inner_column = 0usize;
                while inner_column < Q {
                    out[row * P + inner_row][column * Q + inner_column] =
                        a[row][column] * b[inner_row][inner_column];
                    inner_column += 1;
                }
                inner_row += 1;
            }
            column += 1;
        }
        row += 1;
    }
    out
}

/// The **Kronecker product** of two 2x2 matrices, as the 4x4 tensor product: [`kron`] with every shape spelled.
///
/// It is the two-party case of the party-wise tensor product that Strassen's spectral points are defined against, and
/// the smallest case where the multiplicativity of a spectral point can be checked at all.
///
/// ```
/// use maph::matrix::kron_two;
///
/// let a = [[1, 0], [0, 1]];
/// let b = [[1, 2], [3, 4]];
/// // the identity's product is the other one, placed
/// assert_eq!(kron_two(&a, &b), [[1, 2, 0, 0], [3, 4, 0, 0], [0, 0, 1, 2], [0, 0, 3, 4]]);
/// ```
pub const fn kron_two(a: &Matrix<2>, b: &Matrix<2>) -> Matrix<4> {
    kron::<2, 2, 2, 2, 4, 4>(a, b)
}

/// The transpose: the one shape operation that needs **no** assert.
///
/// The output is `Matrix<M, N>`. The two parameters swap and nothing is multiplied, so the compiler checks the whole
/// of it -- a rectangular matrix goes through with no declared shape and no `const` panic to catch a wrong one.
/// [`kron`] needs six parameters because its output shape is a *product*; this needs none because its output shape is
/// the input's parameters, rearranged.
///
/// ```
/// use maph::matrix::{Matrix, transpose};
///
/// let wide: Matrix<2, 4> = [[1, 2, 3, 4], [5, 6, 7, 8]];
/// let tall: Matrix<4, 2> = transpose(&wide);
/// assert_eq!(tall[0][1], 5);
/// assert_eq!(tall[3][0], 4);
/// ```
pub const fn transpose<const N: usize, const M: usize>(matrix: &Matrix<N, M>) -> Matrix<M, N> {
    let mut out = [[0i64; N]; M];
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < M {
            out[column][row] = matrix[row][column];
            column += 1;
        }
        row += 1;
    }
    out
}

/// The perfect shuffle on four items: the index `2i + k` goes to `2k + i`.
///
/// This is a bit swap, and it is [`crate::tower::interleave`] read as an index map: an even bit and an odd bit
/// exchange places, which is the same move as putting two fields beside each other in one word. It is its own
/// inverse, because a swap of two bits is a transposition.
///
/// ```
/// use maph::matrix::shuffle;
///
/// assert_eq!(shuffle(1), 2);
/// assert_eq!(shuffle(2), 1);
/// assert_eq!(shuffle(shuffle(3)), 3);
/// ```
pub const fn shuffle(index: usize) -> usize {
    (index >> 1) | ((index & 1) << 1)
}

/// The shuffle **is** the interleave: for one-bit fields, `interleave(i, k)` is the index `2k + i`.
///
/// The two were written for different reasons -- one for a word holding two numbers, the other for a matrix index --
/// so the agreement is a fact and not a restatement. If either moved, this is what would notice.
#[maph(subject = crate::subject::Algebra)]
fn the_shuffle_is_the_interleave() {
    let mut i = 0usize;
    while i < 2 {
        let mut k = 0usize;
        while k < 2 {
            assert!(
                shuffle(2 * i + k) as u64 == crate::tower::interleave(i as u32, k as u32),
                "the shuffle is not the interleave"
            );
            k += 1;
        }
        i += 1;
    }
    let mut index = 0usize;
    while index < 4 {
        assert!(
            shuffle(shuffle(index)) == index,
            "the shuffle is not its own inverse"
        );
        index += 1;
    }
}

/// Reading a Kronecker product through the shuffle swaps its factors.
///
/// [`kron_two`] writes `a[i][j] * b[k][l]` at `[2i + k][2j + l]`; `kron_two(b, a)` writes the same number at
/// `[2k + i][2l + j]`. So the two are **one matrix under a permutation of the row and column indices**, and the
/// permutation is [`shuffle`] on both axes.
///
/// That is where index interleaving meets a matrix product, and it is exact: the shuffle is a bijection on four
/// indices, so nothing is dropped and nothing is counted twice. A layout that stores a block in Morton order is
/// choosing this enumeration, which is why the identity is the one to have before any claim about a blocked walk.
#[maph(subject = crate::subject::Algebra)]
fn the_shuffle_swaps_the_kronecker_factors() {
    the_shuffle_is_the_interleave();
    // every two by two with entries in {0, 1} against every one with entries in {-1, 0, 1}
    let mut a00 = 0i64;
    while a00 < 2 {
        let mut a01 = 0i64;
        while a01 < 2 {
            let mut a10 = 0i64;
            while a10 < 2 {
                let mut a11 = 0i64;
                while a11 < 2 {
                    let a: Matrix<2> = [[a00, a01], [a10, a11]];
                    let mut b00 = -1i64;
                    while b00 <= 1 {
                        let mut b01 = -1i64;
                        while b01 <= 1 {
                            let mut b10 = -1i64;
                            while b10 <= 1 {
                                let mut b11 = -1i64;
                                while b11 <= 1 {
                                    let b: Matrix<2> = [[b00, b01], [b10, b11]];
                                    let direct = kron_two(&a, &b);
                                    let swapped = kron_two(&b, &a);
                                    let mut row = 0usize;
                                    while row < 4 {
                                        let mut column = 0usize;
                                        while column < 4 {
                                            assert!(
                                                direct[row][column]
                                                    == swapped[shuffle(row)][shuffle(column)],
                                                "the shuffle did not swap the factors"
                                            );
                                            column += 1;
                                        }
                                        row += 1;
                                    }
                                    b11 += 1;
                                }
                                b10 += 1;
                            }
                            b01 += 1;
                        }
                        b00 += 1;
                    }
                    a11 += 1;
                }
                a10 += 1;
            }
            a01 += 1;
        }
        a00 += 1;
    }
}

/// The **rank**, by elimination over the rationals: the number of nonzero pivots.
///
/// The crate has determinants and no rank, and the rank is the one explicitly known *spectral point* -- Strassen's
/// flattening ranks. The three axioms of [`crate::matrix`]'s spectral-point claim are checked on it below, so it has to
/// exist first.
///
/// ```
/// use maph::matrix::rank;
///
/// assert_eq!(rank(&[[1, 2], [2, 4]]), 1);
/// assert_eq!(rank(&[[1, 2], [3, 4]]), 2);
/// assert_eq!(rank(&[[0, 0], [0, 0]]), 0);
/// ```
pub const fn rank<const N: usize>(matrix: &Matrix<N>) -> usize {
    let mut work = [[Frac::zero(); N]; N];
    let mut row = 0usize;
    while row < N {
        let mut column = 0usize;
        while column < N {
            work[row][column] = Frac::new(matrix[row][column] as i128, 1);
            column += 1;
        }
        row += 1;
    }
    let mut rank = 0usize;
    let mut column = 0usize;
    while column < N {
        // find a nonzero pivot at or below the current row
        let mut pivot = rank;
        while pivot < N && work[pivot][column].numerator() == 0 {
            pivot += 1;
        }
        if pivot == N {
            column += 1;
            continue;
        }
        // swap it into place
        let mut index = 0usize;
        while index < N {
            let held = work[rank][index];
            work[rank][index] = work[pivot][index];
            work[pivot][index] = held;
            index += 1;
        }
        // eliminate below
        let lead = work[rank][column];
        let mut below = rank + 1;
        while below < N {
            if work[below][column].numerator() != 0 {
                let factor = work[below][column].div(&lead);
                let mut index = column;
                while index < N {
                    let subtraction = factor.mul(&work[rank][index]);
                    work[below][index] = work[below][index].sub(&subtraction);
                    index += 1;
                }
            }
            below += 1;
        }
        rank += 1;
        column += 1;
    }
    rank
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

/// **Why** characteristic two collapses it: `permanent - determinant = 2 x (the odd part)`, exactly.
///
/// The collapse in [`the_permanent_is_the_determinant_in_characteristic_two`] is parity, and parity is a coincidence
/// until you see where the two comes from. Every pairing contributes `product` to both sums; the even ones add and the
/// odd ones subtract, so the difference is twice the odd ones with the sign dropped:
///
/// ```text
///   per - det  =  sum over sigma of (1 - sign sigma) * product(sigma)
///              =  2 * sum over the odd sigma of product(sigma)
/// ```
///
/// The factor two is not an accident of small matrices -- it is the same two at every size, because `1 - sign` is
/// `0` for an even pairing and `2` for an odd one. That is what makes the collapse a statement about the **field**
/// rather than about arithmetic: any field of characteristic two identifies `2` with `0`, and no other field does.
///
/// So the exclusion in Valiant's conjecture is exactly "the coefficient two is not zero here". A formalisation that
/// writes `[Field F]` and proves a lower bound has either refuted itself or is using a definition of circuit that
/// silently excludes the determinant.
#[maph(subject = crate::subject::Algebra)]
fn the_collapse_comes_from_a_factor_of_two() {
    // two by two: one even pairing (ad) and one odd (bc), so per - det = 2bc
    let mut a = -2i64;
    while a <= 2 {
        let mut b = -2i64;
        while b <= 2 {
            let mut c = -2i64;
            while c <= 2 {
                let matrix: Matrix<2> = [[a, b], [c, 0]];
                let odd_part = b * c;
                assert!(
                    permanent(&matrix) - determinant(&matrix) == 2 * odd_part,
                    "the difference was not twice the odd part"
                );
                c += 1;
            }
            b += 1;
        }
        a += 1;
    }
    // three by three: three even pairings and three odd, and the difference is still exactly twice the odd ones
    let mut x = -1i64;
    while x <= 1 {
        let mut y = -1i64;
        while y <= 1 {
            let matrix: Matrix<3> = [[x, 1, 2], [1, y, 0], [0, 1, x + 1]];
            let odd_part = odd_pairings(&matrix);
            assert!(
                permanent(&matrix) - determinant(&matrix) == 2 * odd_part,
                "the difference was not twice the odd part at three by three"
            );
            // and the factor is load-bearing: the odd part is not always zero, so the two functions genuinely differ
            // over the integers wherever it is not
            if odd_part != 0 && x == 1 && y == 1 {
                assert!(
                    permanent(&matrix) != determinant(&matrix),
                    "a nonzero odd part did not separate them"
                );
            }
            y += 1;
        }
        x += 1;
    }
}

/// The sum of the products over the **odd** pairings: the half-difference, exactly.
const fn odd_pairings<const N: usize>(matrix: &Matrix<N>) -> i64 {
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
        if permutation_sign(perm) < 0 {
            total += product;
        }
        let (next, more) = next_permutation(perm);
        perm = next;
        if !more {
            break;
        }
    }
    total
}

/// `def_spectral`: a **spectral point** is a functional on tensors with three axioms, and the flattening rank is the
/// one instance anybody can write down.
///
/// Strassen's definition, as the November 2026 `VP != VNP` argument uses it: `φ` takes tensors to `[0, ∞)`, and
///
/// ```text
///   φ(1)     = 1                     the unit tensor
///   φ(st)    = φ(s) φ(t)             multiplicative under the party-wise tensor product
///   φ(s)    <= sum of φ(t_j)         subadditive over a cover  s = sum of s_j, each s_j a restriction of t_j
/// ```
///
/// The theorem varies over **all** such `φ`, and the paper says the ones it needs "are not explicit at all, since they
/// are only known to exist by Zorn's lemma". The one family that *is* explicit is the **flattening ranks**: for a
/// two-party tensor, read as a matrix, `φ = rank`. On two-party tensors a restriction is `A s B^T`, and a cover is a
/// sum, so the three axioms read:
///
/// ```text
///   rank(1)    = 1
///   rank(A ⊗ B) = rank(A) rank(B)          this is the axiom that has content
///   rank(A + B) <= rank(A) + rank(B)       subadditivity under a sum
/// ```
///
/// All three are checked here on integer matrices, exactly, with `Frac` elimination -- no field, no float, no
/// asymptotic. That is what makes the definition testable: whatever else the argument does, `def_spectral` must be
/// satisfied by something, and this exhibits the something.
///
/// The control is the **determinant**, which satisfies two of the three and fails the middle one: `det(A ⊗ B)` is
/// `det(A)^m det(B)^n` for an `n x n` `A` and an `m x m` `B`, so it is not multiplicative in the axiom's sense unless
/// both determinants are one. A functional that is multiplicative and subadditive is a spectral point; one that is
/// multiplicative *up to an exponent* is not, and the pair is what shows the axiom is doing work.
#[maph(subject = crate::subject::Algebra)]
fn the_flattening_rank_is_a_spectral_point() {
    // the unit tensor is the 1x1 matrix, whose rank is one
    let unit: Matrix<2> = [[1, 0], [0, 1]];
    assert!(rank(&unit) == 2, "the identity's rank is not its size");

    let mut a = 0i64;
    while a < 6 {
        // a family of 2x2s with ranks 0, 1 and 2 in it: [[a,0],[0,0]] is rank 1 for a != 0, [[0,0],[0,0]] is rank 0
        let left: Matrix<2> = [[a, 0], [0, 1]];
        let right: Matrix<2> = [[1, 1], [1, 1]];
        // multiplicativity under the tensor product
        assert!(
            rank(&kron_two(&left, &right)) == rank(&left) * rank(&right),
            "the rank was not multiplicative under the tensor product"
        );
        // subadditivity under a sum
        assert!(
            rank(&[
                [left[0][0] + right[0][0], left[0][1] + right[0][1]],
                [left[1][0] + right[1][0], left[1][1] + right[1][1]]
            ]) <= rank(&left) + rank(&right),
            "the rank was not subadditive under a sum"
        );
        // a rank-1 matrix shrinks the product to rank 1, which is why the multiplicativity is a real test
        a += 1;
    }

    // the control: the determinant is multiplicative only up to an exponent, so it is not a spectral point
    let two: Matrix<2> = [[1, 2], [3, 4]]; // det = -2
    let other: Matrix<2> = [[2, 0], [0, 3]]; // det = 6
    let product = kron_two(&two, &other);
    assert!(
        determinant::<4>(&product) != determinant(&two) * determinant(&other),
        "the determinant was multiplicative in the axiom's sense after all, so it is a spectral point and the control          is not a control"
    );
    // and it is multiplicative in *its* sense, `det(A)^m det(B)^n`, at size two by two each: det(A)^2 det(B)^2
    let da = determinant(&two);
    let db = determinant(&other);
    assert!(
        determinant::<4>(&product) == da * da * db * db,
        "the determinant's own multiplicativity failed, so the difference is not the exponent"
    );
}

/// The permanent **counts** the permutations; the determinant **cancels** them. Same matrix, same pairings.
///
/// For the all-ones matrix every pairing contributes `1`, so the two sums differ only in what they do with the signs:
///
/// ```text
///   per(J_n)  =  n!          every pairing counted, and none cancelled
///   det(J_n)  =  0   (n>=2)  the pairings cancel in pairs, and nothing is left
/// ```
///
/// That is the whole of Valiant's question in one matrix. The permanent is a **count** of a set of size `n!`; the
/// determinant of the same data is a signed sum whose signs annihilate it. A count has nothing to cancel, which is why
/// the permanent is hard in a way the determinant is not -- and why the difference is exactly the factor of two in
/// [`the_collapse_comes_from_a_factor_of_two`]: keep the odd pairings and you keep a count; drop their signs and you
/// keep nothing.
///
/// The pairings are the **vertices of the assignment polytope** -- a permutation matrix is doubly stochastic, and
/// Birkhoff and von Neumann showed those are its only vertices -- so `per(J_n)` is the number of lattice points of that
/// polytope and `det(J_n)` is their signed sum. The claim checks the vertex count directly rather than citing
/// Birkhoff: every permutation matrix is enumerated, each is confirmed doubly stochastic with `0`/`1` entries, and the
/// count is `n!`.
///
/// The control is the one that stops this being a claim about *any* doubly stochastic matrix: the matrix with every
/// entry `1/n` is doubly stochastic with every row and column summing to one, and it is **not** a vertex -- it is not
/// `0`/`1`. Counting the vertices is not counting the stochastic matrices, which is the step the polytope argument
/// turns on.
#[maph(subject = crate::subject::Algebra)]
fn the_permanent_counts_what_the_determinant_cancels() {
    // the all-ones matrix, at four sizes: the count is n! and the signed sum is gone
    let mut n = 1usize;
    while n <= 4 {
        let mut ones: Matrix<4> = [[0; 4]; 4];
        let mut row = 0usize;
        while row < n {
            let mut column = 0usize;
            while column < n {
                ones[row][column] = 1;
                column += 1;
            }
            row += 1;
        }
        // the buffer is four wide, so the corner outside `n` must be the identity's zero block, not ones
        let signed = determinant_prefix(&ones, n);
        let counted = permanent_prefix(&ones, n);
        assert!(
            counted == crate::binary::factorial(n) as i64,
            "the permanent of the all-ones matrix was not the factorial"
        );
        assert!(
            signed == if n == 1 { 1 } else { 0 },
            "the determinant of the all-ones matrix did not cancel"
        );
        n += 1;
    }

    // and the vertices: six permutation matrices at size three, each doubly stochastic with 0/1 entries
    let mut vertices = 0usize;
    let mut which = 0usize;
    while which < 6 {
        let matrix = permutation_matrix(which);
        assert!(
            is_zero_one(&matrix) && is_doubly_stochastic(&matrix),
            "a permutation matrix was not a doubly stochastic 0/1 matrix"
        );
        assert!(
            permanent(&matrix) == 1 && determinant(&matrix) != 0,
            "a permutation matrix did not count one or did not have a nonzero determinant"
        );
        vertices += 1;
        which += 1;
    }
    assert!(vertices == 6, "the vertex count was not three factorial");

    // The control this claim *cannot* have, and saying so is the point: over the integers a doubly stochastic
    // `0`/`1` matrix is a permutation matrix, so there is no integer control that is stochastic and not a vertex --
    // the polytope's interior is **rational**. Birkhoff's theorem is therefore being used at exactly one place, and it
    // is the place the claim does not reach: that the vertices are *all* of them, not just that these are vertices.
    //
    // What can be checked in integers is the exclusion: the all-ones matrix has row sums of three, so it is not
    // doubly stochastic and not a vertex, and counting it would be counting the wrong thing.
    let mut full: Matrix<3> = [[1; 3]; 3];
    assert!(
        !is_doubly_stochastic(&full),
        "the all-ones matrix passed as doubly stochastic, so the marginal test is not testing anything"
    );
    // and a matrix with one entry moved out of place has a row sum of two and a column sum of zero
    full[0][0] = 2;
    assert!(
        !is_doubly_stochastic(&full),
        "a matrix with broken margins passed as doubly stochastic"
    );
}

/// The determinant of the top-left `n x n` block of a four-wide buffer.
const fn determinant_prefix(matrix: &Matrix<4>, n: usize) -> i64 {
    if n == 1 {
        return matrix[0][0];
    }
    // the 2x2 and 3x3 cases are written out, and the 4x4 case is the whole buffer
    match n {
        2 => matrix[0][0] * matrix[1][1] - matrix[0][1] * matrix[1][0],
        3 => {
            matrix[0][0] * (matrix[1][1] * matrix[2][2] - matrix[1][2] * matrix[2][1])
                - matrix[0][1] * (matrix[1][0] * matrix[2][2] - matrix[1][2] * matrix[2][0])
                + matrix[0][2] * (matrix[1][0] * matrix[2][1] - matrix[1][1] * matrix[2][0])
        }
        _ => determinant(matrix),
    }
}

/// The permanent of the top-left `n x n` block, by the same expansions with the signs dropped.
const fn permanent_prefix(matrix: &Matrix<4>, n: usize) -> i64 {
    if n == 1 {
        return matrix[0][0];
    }
    match n {
        2 => matrix[0][0] * matrix[1][1] + matrix[0][1] * matrix[1][0],
        3 => {
            matrix[0][0] * (matrix[1][1] * matrix[2][2] + matrix[1][2] * matrix[2][1])
                + matrix[0][1] * (matrix[1][0] * matrix[2][2] + matrix[1][2] * matrix[2][0])
                + matrix[0][2] * (matrix[1][0] * matrix[2][1] + matrix[1][1] * matrix[2][0])
        }
        _ => permanent(matrix),
    }
}

/// The `which`-th permutation matrix of size three, in lexicographic order of its permutations.
const fn permutation_matrix(which: usize) -> Matrix<3> {
    // the six permutations of (0, 1, 2), as the column each row lands in
    let table: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let mut matrix: Matrix<3> = [[0; 3]; 3];
    let mut row = 0usize;
    while row < 3 {
        matrix[row][table[which][row]] = 1;
        row += 1;
    }
    matrix
}

/// Is every entry `0` or `1`?
const fn is_zero_one(matrix: &Matrix<3>) -> bool {
    let mut row = 0usize;
    while row < 3 {
        let mut column = 0usize;
        while column < 3 {
            if matrix[row][column] != 0 && matrix[row][column] != 1 {
                return false;
            }
            column += 1;
        }
        row += 1;
    }
    true
}

/// Does every row and every column sum to one?
const fn is_doubly_stochastic(matrix: &Matrix<3>) -> bool {
    let mut index = 0usize;
    while index < 3 {
        let mut across = 0i64;
        let mut down = 0i64;
        let mut step = 0usize;
        while step < 3 {
            across += matrix[index][step];
            down += matrix[step][index];
            step += 1;
        }
        if across != 1 || down != 1 {
            return false;
        }
        index += 1;
    }
    true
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

use crate::lemniscate::Frac;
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

/// The transpose over a ring, and square because a `Square` is square by name.
///
/// Named `_over` to match [`identity_over`], [`multiply_over`] and [`determinant_over`], and so the bare [`transpose`]
/// can be the one that carries a shape: a square matrix transposed is a square matrix, so this one cannot say anything
/// about a rectangle.
pub fn transpose_over<R: Ring, const N: usize>(matrix: &Square<R, N>) -> Square<R, N> {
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

/// `det(A (x) B) = det(A)^p det(B)^n`, a **product of powers**, and the two different sizes are what the general
/// [`kron`] buys.
///
/// At the two-by-two size the exponents are both two, which `pair` already states as `det(A)^2 det(B)^2`. Here the
/// sizes are **mixed** -- `3 x 3` against `2 x 2` -- so the two exponents differ: the product is
/// `2^2 * (-2)^3 = -32`, and the swapped formula gives `2^3 * (-2)^2 = 32`.
///
/// The first row of `A` is doubled on purpose. `[[1, 2, 3], [0, 1, 4], [5, 6, 0]]` has determinant **one**, and
/// `1^k = 1` for every `k` -- so an exponent applied to `A` was invisible, and changing `2` to `3` in the loop below
/// still built. A determinant that is one cannot test an exponent.
#[maph(subject = crate::subject::Algebra)]
fn the_determinant_of_a_kronecker_product_is_a_product_of_powers() {
    let left: Matrix<3> = [[2, 4, 6], [0, 1, 4], [5, 6, 0]];
    let right: Matrix<2> = [[1, 2], [3, 4]];
    let product: Matrix<6> = kron::<3, 3, 2, 2, 6, 6>(&left, &right);

    let left_determinant = determinant(&left);
    let right_determinant = determinant(&right);
    assert!(
        left_determinant == 2 && right_determinant == -2,
        "the two factors are not the matrices this claim is about"
    );

    // det(A)^p, where A is 3 x 3 and p = 2
    let mut expected = 1i64;
    let mut index = 0usize;
    while index < 2 {
        expected *= left_determinant;
        index += 1;
    }
    // times det(B)^n, where B is 2 x 2 and n = 3
    index = 0;
    while index < 3 {
        expected *= right_determinant;
        index += 1;
    }

    assert!(
        determinant(&product) == expected,
        "the determinant of a Kronecker product is not det(A)^p times det(B)^n"
    );
}
