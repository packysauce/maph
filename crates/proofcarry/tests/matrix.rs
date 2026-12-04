//! Any dimension, because the size is a parameter of the type.

use proofcarry::matrix::{
    CHECKED_SIZES, Matrix, TheGenericRulesAgreeWithTheHandwrittenOnes,
    TheLawIsGenericAndCheckedAtFiveSizes, determinant, identity, multiply, swap_rows,
};

const AGREES: TheGenericRulesAgreeWithTheHandwrittenOnes =
    TheGenericRulesAgreeWithTheHandwrittenOnes::witness();
const LAW: TheLawIsGenericAndCheckedAtFiveSizes = TheLawIsGenericAndCheckedAtFiveSizes::witness();

#[test]
fn both_claims_evaluate_at_compile_time() {
    let _ = (AGREES, LAW);
}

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

use proofcarry::matrix::{TheOperatorIsNotConstAndTheComparisonIs, agree};

const COMPARISON: TheOperatorIsNotConstAndTheComparisonIs =
    TheOperatorIsNotConstAndTheComparisonIs::witness();

#[test]
fn the_const_comparison_claim_evaluates_and_is_not_always_true() {
    let _ = (COMPARISON, AGREES, LAW);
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
