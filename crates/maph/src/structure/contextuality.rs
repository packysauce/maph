//! The Mermin square: nine observables, six products, and no signing.
//!
//! ```text
//!   observable   a 4x4 matrix over Z[i] whose square is one, so its value is one or minus one
//!   line         three observables that commute, whose product is a scalar: five lines give +1, one gives -1
//!   signing      a choice of one or minus one for each of the nine that satisfies all six lines -- and there is none
//! ```
//!
//! # The argument, in the order the claim runs it
//!
//! A non-contextual hidden variable would have to give each of the nine observables a value in `{+1, -1}` before
//! anything is measured, and those values would have to reproduce every line's product -- the three in a line are
//! simultaneously measurable, so their product is the product of their values. Multiply the six equations together.
//! Every observable sits in exactly two lines, so the left side is `v1^2 v2^2 ... v9^2 = +1`. The right side is the
//! product of the six line products, which is `+1`, five times, times `-1`. So `+1 = -1`.
//!
//! # Why this is exact here
//!
//! The Paulis are matrices over `Z[i]`, and `i` is `ζ_4` -- so every product below is integer coefficient arithmetic
//! over [`Root<4>`], and the observation that a line's product is a *scalar* is a comparison against the identity
//! rather than a calculation in `ℂ`. Nothing is approximated: an element is a pair of integers meaning `a + b i`,
//! reduced by `Φ_4 = x^2 + 1`, so `i^2 = -1` is arithmetic rather than a convention.
//!
//! # What is derived and what is typed
//!
//! The signs of the six lines are **read off the matrices**, not written down: each product is compared with the
//! identity and with its negative. The combinatorics is derived too -- that every observable sits in exactly two lines
//! is counted, not assumed. So the only thing this module asserts outright is that the search over all `2^9 = 512`
//! signings finds nothing, and the reason it finds nothing is the arithmetic above.

use crate::gauss::{Elem, Root};
use crate::matrix::{Square, identity_elem, multiply_elem, same_elem};
use maph_macros::maph;

/// The field the Paulis live in: `Z[ζ_4]`, which is `Z[i]`. The ceiling is the smallest the order allows, because
/// every arithmetic step in the claim walks it.
pub type Gaussian = Elem<Root<4, 5>, 5>;

const fn zero() -> Gaussian {
    Elem::<Root<4, 5>, 5>::zero()
}

const fn one() -> Gaussian {
    Elem::<Root<4, 5>, 5>::one()
}

const fn imaginary() -> Gaussian {
    Elem::<Root<4, 5>, 5>::root(1)
}

pub(crate) const fn pauli_x() -> Square<Gaussian, 2> {
    [[zero(), one()], [one(), zero()]]
}

pub(crate) const fn pauli_y() -> Square<Gaussian, 2> {
    [[zero(), imaginary().neg()], [imaginary(), zero()]]
}

pub(crate) const fn pauli_z() -> Square<Gaussian, 2> {
    [[one(), zero()], [zero(), one().neg()]]
}

pub(crate) const fn identity_two() -> Square<Gaussian, 2> {
    [[one(), zero()], [zero(), one()]]
}

/// The tensor product of two 2x2 matrices over the field, as the 4x4 two-party observable.
///
/// [`crate::matrix::kron_two`] is the same loop for `i64`; this is the cyclotomic case, where the entries are
/// field elements and the product is [`multiply_elem`].
pub const fn kron_elem<F: crate::gauss::CyclotomicField<CEIL> + Copy, const CEIL: usize>(
    left: &Square<crate::gauss::Elem<F, CEIL>, 2>,
    right: &Square<crate::gauss::Elem<F, CEIL>, 2>,
) -> Square<crate::gauss::Elem<F, CEIL>, 4> {
    let mut out = [[crate::gauss::Elem::<F, CEIL>::zero(); 4]; 4];
    let mut row = 0usize;
    while row < 4 {
        let mut column = 0usize;
        while column < 4 {
            out[row][column] = left[row / 2][column / 2].multiply(&right[row % 2][column % 2]);
            column += 1;
        }
        row += 1;
    }
    out
}

/// Entry-by-entry equality, because `==` on an array is not a `const fn`.
const fn same_matrix(left: &Square<Gaussian, 4>, right: &Square<Gaussian, 4>) -> bool {
    let mut row = 0usize;
    while row < 4 {
        let mut column = 0usize;
        while column < 4 {
            if !same_elem(&left[row][column], &right[row][column]) {
                return false;
            }
            column += 1;
        }
        row += 1;
    }
    true
}

const fn negate(matrix: &Square<Gaussian, 4>) -> Square<Gaussian, 4> {
    let mut out = [[zero(); 4]; 4];
    let mut row = 0usize;
    while row < 4 {
        let mut column = 0usize;
        while column < 4 {
            out[row][column] = matrix[row][column].neg();
            column += 1;
        }
        row += 1;
    }
    out
}

/// The Mermin square's six lines: the three rows, then the three columns, as `(row, column)` cells.
pub const GRID_LINES: [[(usize, usize); 3]; 6] = [
    [(0, 0), (0, 1), (0, 2)],
    [(1, 0), (1, 1), (1, 2)],
    [(2, 0), (2, 1), (2, 2)],
    [(0, 0), (1, 0), (2, 0)],
    [(0, 1), (1, 1), (2, 1)],
    [(0, 2), (1, 2), (2, 2)],
];

/// How many of the `512` signings satisfy every line, given what each line's product must be.
///
/// Every cell is in exactly two lines, so multiplying the six line equations gives `v1^2 ... v9^2 = +1` on the left
/// whatever the signing is. The count is therefore zero exactly when the six required products multiply to `-1`.
const fn signings(lines: &[[(usize, usize); 3]; 6], required: &[i8; 6]) -> usize {
    let mut found = 0usize;
    let mut assignment = 0usize;
    while assignment < 512 {
        let mut values = [1i8; 9];
        let mut index = 0usize;
        while index < 9 {
            if (assignment >> index) & 1 == 1 {
                values[index] = -1;
            }
            index += 1;
        }

        let mut satisfies = true;
        let mut line = 0usize;
        while line < 6 {
            let mut product = 1i8;
            let mut factor = 0usize;
            while factor < 3 {
                let (valued_row, valued_column) = lines[line][factor];
                product *= values[valued_row * 3 + valued_column];
                factor += 1;
            }
            if product != required[line] {
                satisfies = false;
            }
            line += 1;
        }
        if satisfies {
            found += 1;
        }
        assignment += 1;
    }
    found
}

/// The odd line is what empties the search: five `+1` and one `-1` admit nothing, six `+1` admit something.
///
/// This is the sibling [`the_mermin_square_has_no_signing`] needs. That claim asserts a count of zero, and a count of
/// zero is what a search that never finds anything also returns. Here the **same** search, on a sign vector whose
/// product is `+1`, finds signings, so the empty result is the parity and not a loop that cannot count.
///
/// The fault is the plausible reading: the search is empty for some other reason, so lifting the one `-1` changes
/// nothing.
#[maph(
    subject = crate::subject::Algebra,
    fault("one negative line is not what empties it", one_negative_line_is_not_what_empties_it)
)]
pub fn the_odd_line_is_what_empties_the_search(odd: usize) -> bool {
    let mut required = [1i8; 6];
    required[odd % 6] = -1;
    signings(&GRID_LINES, &required) == 0 && signings(&GRID_LINES, &[1i8; 6]) > 0
}

/// The fault: the search returns nothing either way, so the parity is not the reason.
fn one_negative_line_is_not_what_empties_it(odd: usize) -> bool {
    let mut required = [1i8; 6];
    required[odd % 6] = -1;
    signings(&GRID_LINES, &required) == 0 && signings(&GRID_LINES, &[1i8; 6]) == 0
}

/// The Mermin square: nine two-qubit observables that admit no value assignment consistent with their products.
///
/// Three checks are derived from the matrices and one is a search:
///
/// - every observable squares to the identity, so a value of one is `±1`;
/// - each of the six lines commutes pairwise, so the line's product is the product of three values;
/// - the six line products are scalars, **five `+1` and one `-1`**;
/// - every observable sits in exactly two lines;
/// - and no assignment of `±1` to the nine satisfies all six, out of all `512`.
///
/// The contradiction is state-independent: no quantum state appears anywhere, and no inequality is involved.
#[maph(
    subject = crate::subject::Algebra,
    cite(
        authors = "Mermin, N. D.",
        year = "1990",
        title = "Simple unified form for the major no-hidden-variables theorems",
        venue = "Physical Review Letters 65(27), 3373-3376"
    )
)]
fn the_mermin_square_has_no_signing() {
    let x = pauli_x();
    let y = pauli_y();
    let z = pauli_z();
    let identity_two = identity_two();

    // the observables, laid out as the square: observables[row][column]
    let observables = [
        [
            kron_elem(&x, &identity_two),
            kron_elem(&identity_two, &x),
            kron_elem(&x, &x),
        ],
        [
            kron_elem(&identity_two, &y),
            kron_elem(&y, &identity_two),
            kron_elem(&y, &y),
        ],
        [kron_elem(&x, &y), kron_elem(&y, &x), kron_elem(&z, &z)],
    ];

    // the three rows, then the three columns
    let lines = GRID_LINES;

    let identity_four: Square<Gaussian, 4> = identity_elem::<Root<4, 5>, 5, 4>();
    let negative_four = negate(&identity_four);

    // every observable is its own inverse, which is what makes its value a sign
    let mut row = 0usize;
    while row < 3 {
        let mut column = 0usize;
        while column < 3 {
            let square = multiply_elem(&observables[row][column], &observables[row][column]);
            assert!(
                same_matrix(&square, &identity_four),
                "an observable did not square to one"
            );
            column += 1;
        }
        row += 1;
    }

    // each line commutes, and its product is a scalar whose sign is read off rather than typed
    let mut required = [0i8; 6];
    let mut line = 0usize;
    while line < 6 {
        let mut first = 0usize;
        while first < 3 {
            let mut second = first + 1;
            while second < 3 {
                let (left_row, left_column) = lines[line][first];
                let (right_row, right_column) = lines[line][second];
                let forwards = multiply_elem(
                    &observables[left_row][left_column],
                    &observables[right_row][right_column],
                );
                let backwards = multiply_elem(
                    &observables[right_row][right_column],
                    &observables[left_row][left_column],
                );
                assert!(same_matrix(&forwards, &backwards), "a line did not commute");
                second += 1;
            }
            first += 1;
        }

        let mut product = identity_four;
        let mut factor = 0usize;
        while factor < 3 {
            let (product_row, product_column) = lines[line][factor];
            product = multiply_elem(&product, &observables[product_row][product_column]);
            factor += 1;
        }
        if same_matrix(&product, &identity_four) {
            required[line] = 1;
        } else if same_matrix(&product, &negative_four) {
            required[line] = -1;
        } else {
            assert!(
                false,
                "a line product is not a scalar, so the line is not a context"
            );
        }
        line += 1;
    }

    let mut positive = 0usize;
    let mut negative = 0usize;
    let mut line = 0usize;
    while line < 6 {
        if required[line] == 1 {
            positive += 1;
        } else {
            negative += 1;
        }
        line += 1;
    }
    assert!(
        positive == 5,
        "the square does not have five positive lines"
    );
    assert!(negative == 1, "the square does not have one negative line");

    // every observable sits in exactly two lines, which is what makes the two products disagree
    let mut counts = [[0usize; 3]; 3];
    let mut line = 0usize;
    while line < 6 {
        let mut factor = 0usize;
        while factor < 3 {
            let (counted_row, counted_column) = lines[line][factor];
            counts[counted_row][counted_column] += 1;
            factor += 1;
        }
        line += 1;
    }
    let mut row = 0usize;
    while row < 3 {
        let mut column = 0usize;
        while column < 3 {
            assert!(
                counts[row][column] == 2,
                "an observable is not in exactly two lines"
            );
            column += 1;
        }
        row += 1;
    }

    // the reason, stated as arithmetic: the six signs multiply to minus one, while every signing squares to plus one
    let mut product_of_lines = 1i8;
    let mut line = 0usize;
    while line < 6 {
        product_of_lines *= required[line];
        line += 1;
    }
    assert!(
        product_of_lines == -1,
        "the six line products do not multiply to minus one"
    );

    // and the search that says no value assignment exists: 512 candidates, none surviving
    assert!(
        signings(&GRID_LINES, &required) == 0,
        "a signing of the nine observables exists"
    );
}

#[cfg(test)]
mod checks {
    use super::*;

    /// The verdict holds and the fault does not: a control and its broken variant, as a test.
    ///
    /// The fact that makes the pair worth having is the second conjunct: `signings` on six positive lines is **not**
    /// zero, so the square's empty result is the parity rather than a search that can never count.
    #[test]
    fn the_fault_is_not_the_verdict() {
        let mut odd = 0usize;
        while odd < 6 {
            assert!(
                the_odd_line_is_what_empties_the_search(odd),
                "the verdict failed at line {odd}"
            );
            assert!(
                !one_negative_line_is_not_what_empties_it(odd),
                "the fault survived at line {odd}"
            );
            odd += 1;
        }
        assert!(
            signings(&GRID_LINES, &[1i8; 6]) > 0,
            "the search finds nothing even with an even parity, so it proves nothing"
        );
    }
}
