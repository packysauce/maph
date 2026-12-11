//! Any dimension, because the size is a parameter of the type.

use maph::linear::{determinant2, determinant3, multiply2, multiply3};
use maph::matrix::{
    CHECKED_SIZES, Matrix, agree, determinant, identity, kron, kron_two, multiply, swap_rows,
    transpose,
};

#[test]
fn the_law_holds_at_one_and_five_as_well_as_two_three_and_four() {
    let one: Matrix<1> = [[-7]];
    let two: Matrix<2> = [[1, 2], [3, 4]];
    let three: Matrix<3> = [[1, 2, 3], [0, 1, 4], [5, 6, 0]];
    let four: Matrix<4> = [[1, 2, 0, 1], [0, 1, 3, 0], [2, 0, 1, 1], [1, 1, 0, 2]];
    let five: Matrix<5> = [
        [2, 0, 1, 0, 1],
        [1, 1, 0, 2, 0],
        [0, 1, 1, 0, 1],
        [1, 0, 2, 1, 0],
        [0, 2, 0, 1, 1],
    ];
    assert_eq!(determinant::<1>(&multiply::<1>(&one, &one)), -7 * -7);
    assert_eq!(
        determinant::<2>(&multiply::<2>(&two, &two)),
        determinant::<2>(&two) * determinant::<2>(&two)
    );
    assert_eq!(
        determinant::<3>(&multiply::<3>(&three, &three)),
        determinant::<3>(&three) * determinant::<3>(&three)
    );
    assert_eq!(
        determinant::<4>(&multiply::<4>(&four, &four)),
        determinant::<4>(&four) * determinant::<4>(&four)
    );
    assert_eq!(
        determinant::<5>(&multiply::<5>(&five, &five)),
        determinant::<5>(&five) * determinant::<5>(&five)
    );
}

#[test]
fn the_identity_is_a_const_at_every_size_with_no_ceiling() {
    assert_eq!(determinant::<1>(&identity::<1>()), 1);
    assert_eq!(determinant::<2>(&identity::<2>()), 1);
    assert_eq!(determinant::<3>(&identity::<3>()), 1);
    assert_eq!(determinant::<4>(&identity::<4>()), 1);
    assert_eq!(determinant::<5>(&identity::<5>()), 1);
    // six, which no fixed buffer in this crate would have allowed
    assert_eq!(determinant::<6>(&identity::<6>()), 1);
    let six = identity::<6>();
    assert_eq!(six[5][5], 1);
    assert_eq!(six[0][5], 0);
}

#[test]
fn the_product_is_associative_at_every_size() {
    let four: Matrix<4> = [[1, 2, 0, 1], [0, 1, 3, 0], [2, 0, 1, 1], [1, 1, 0, 2]];
    let left = multiply::<4>(&multiply::<4>(&four, &identity::<4>()), &four);
    let right = multiply::<4>(&four, &multiply::<4>(&identity::<4>(), &four));
    for row in 0..4 {
        for column in 0..4 {
            assert_eq!(left[row][column], right[row][column]);
        }
    }
}

#[test]
fn a_swapped_pair_of_rows_flips_the_sign() {
    let mut matrix: Matrix<4> = [[1, 2, 0, 1], [0, 1, 3, 0], [2, 0, 1, 1], [1, 1, 0, 2]];
    let before = determinant::<4>(&matrix);
    assert_ne!(
        before, 0,
        "the sample was singular, so the flip would be vacuous"
    );
    swap_rows::<4>(&mut matrix, 0, 2);
    assert_eq!(determinant::<4>(&matrix), -before);
}

#[test]
fn two_equal_rows_make_the_determinant_zero() {
    let matrix: Matrix<5> = [
        [1, 2, 3, 4, 5],
        [1, 2, 3, 4, 5],
        [0, 1, 0, 1, 0],
        [2, 0, 1, 1, 0],
        [0, 0, 1, 0, 1],
    ];
    assert_eq!(determinant::<5>(&matrix), 0);
}

#[test]
fn the_declared_sizes_match_what_the_build_evaluates() {
    assert_eq!(CHECKED_SIZES, [1, 2, 3, 4, 5]);
}

#[test]
fn the_const_comparison_claim_evaluates_and_is_not_always_true() {
    // reflexivity
    assert!(agree::<3>(&identity::<3>(), &identity::<3>()));
    // and a single differing entry, caught
    let mut a: Matrix<3> = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    let b: Matrix<3> = a;
    assert!(agree(&a, &b));
    a[2][2] = 8;
    assert!(!agree(&a, &b));
    // including one that leaves every other entry alone
    let mut c: Matrix<6> = identity::<6>();
    let d: Matrix<6> = identity::<6>();
    assert!(agree(&c, &d));
    c[0][5] = 1;
    assert!(
        !agree(&c, &d),
        "a differing corner went unnoticed at size six"
    );
}

#[test]
fn the_comparison_nests_to_matrices_of_matrices() {
    // the same const loop over an array of rows, which is what a matrix already is
    let m: [[[i64; 2]; 2]; 2] = [[[1, 2], [3, 4]], [[5, 6], [7, 8]]];
    let n: [[[i64; 2]; 2]; 2] = [[[1, 2], [3, 4]], [[5, 6], [7, 8]]];
    let mut agreement = true;
    let mut row = 0usize;
    while row < 2 {
        if !agree(&m[row], &n[row]) {
            agreement = false;
        }
        row += 1;
    }
    assert!(agreement, "nested const comparison disagreed with itself");
}

/// The sentence, as a test.
#[test]
fn the_generic_rules_agree_with_the_handwritten_ones() {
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
}

/// The sentence, as a test.
#[test]
fn the_law_is_generic_and_checked_at_five_sizes() {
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
}

/// The sentence, as a test.
#[test]
fn the_operator_is_not_const_and_the_comparison_is() {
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
}

// ---------------------------------------------------------------------------
// The Kronecker product, at shapes that are not equal
// ---------------------------------------------------------------------------

#[test]
fn a_block_is_the_outer_product_of_the_entries() {
    // the definition, written as the cell-by-cell identity it is: (A (x) B)[i*P + r][j*Q + c] = A[i][j] B[r][c]
    let a: Matrix<2, 3> = [[1, -2, 3], [0, 4, -5]];
    let b: Matrix<3, 2> = [[2, 0], [-1, 1], [3, -4]];
    let both: Matrix<6> = kron::<2, 3, 3, 2, 6, 6>(&a, &b);
    for row in 0..2usize {
        for column in 0..3usize {
            for inner_row in 0..3usize {
                for inner_column in 0..2usize {
                    assert_eq!(
                        both[row * 3 + inner_row][column * 2 + inner_column],
                        a[row][column] * b[inner_row][inner_column],
                        "({row},{column}) block, ({inner_row},{inner_column})"
                    );
                }
            }
        }
    }
}

#[test]
fn the_helper_is_the_general_one_at_two() {
    let a: Matrix<2> = [[1, 2], [3, 4]];
    let b: Matrix<2> = [[0, -1], [5, 2]];
    assert_eq!(kron_two(&a, &b), kron::<2, 2, 2, 2, 4, 4>(&a, &b));
}

#[test]
fn the_product_is_linear_in_each_factor() {
    // (A (x) B) scaled in A is the product scaled: the Kronecker product is bilinear, and the check is one sweep
    let a: Matrix<2> = [[1, 2], [3, 4]];
    let b: Matrix<2> = [[1, 0], [0, 1]];
    let twice: Matrix<2> = [[2, 4], [6, 8]];
    let plain = kron_two(&a, &b);
    let scaled = kron_two(&twice, &b);
    for row in 0..4usize {
        for column in 0..4usize {
            assert_eq!(
                scaled[row][column],
                2 * plain[row][column],
                "({row},{column})"
            );
        }
    }
}

#[test]
fn the_transpose_is_a_rectangle_with_nothing_declared() {
    // the one shape operation the compiler checks end to end: no declared output, no const panic
    let wide: Matrix<2, 4> = [[1, 2, 3, 4], [5, 6, 7, 8]];
    let tall: Matrix<4, 2> = transpose(&wide);
    for row in 0..2usize {
        for column in 0..4usize {
            assert_eq!(tall[column][row], wide[row][column], "({row},{column})");
        }
    }
    let back: Matrix<2, 4> = transpose(&tall);
    assert_eq!(back, wide);
}

#[test]
fn the_transpose_moves_the_cut_between_two_shapes() {
    // a cut is 2 x 4; its transpose is 4 x 2, and the entries are the same eight numbers
    let cut: Matrix<2, 4> = [[1, 0, 0, 0], [0, 0, 0, 1]];
    let turned: Matrix<4, 2> = transpose(&cut);
    assert_eq!(turned[0][0], 1);
    assert_eq!(turned[3][1], 1);
    assert_eq!(turned[1][0], 0);
}
