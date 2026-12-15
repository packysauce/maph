//! The bilinear schemes, run on real matrices.

use maph::bilinear::{
    Form, LadermanMultipliesThreeByThreeInTwentyThree, OwnedProduct, Product,
    StrassenMultipliesTwoByTwoInSeven, addition_count, computes_owned_product, kronecker, laderman,
    strassen,
};

fn evaluate(form: Form, flat: &[i64]) -> i64 {
    let mut total = 0i64;
    for (coefficient, index) in form {
        total += *coefficient as i64 * flat[*index];
    }
    total
}

/// Apply a scheme to two flat matrices, giving the flat product.
fn apply(scheme: &[Product], a: &[i64], b: &[i64], outputs: usize) -> Vec<i64> {
    let mut c = vec![0i64; outputs];
    for product in scheme {
        let m = evaluate(product.left, a) * evaluate(product.right, b);
        for (coefficient, index) in product.out {
            c[*index] += *coefficient as i64 * m;
        }
    }
    c
}

fn schoolbook(a: &[i64], b: &[i64], m: usize, n: usize, p: usize) -> Vec<i64> {
    let mut c = vec![0i64; m * p];
    for i in 0..m {
        for k in 0..n {
            for j in 0..p {
                c[i * p + j] += a[i * n + k] * b[k * p + j];
            }
        }
    }
    c
}

fn next(state: &mut u64) -> i64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*state >> 33) % 9) as i64 - 4
}

#[test]
fn the_claims_hold() {
    let _ = StrassenMultipliesTwoByTwoInSeven::witness();
    let _ = LadermanMultipliesThreeByThreeInTwentyThree::witness();
    assert_eq!(strassen().len(), 7);
    assert_eq!(addition_count::<2, 2, 2>(&strassen()), 18);
    assert_eq!(laderman().len(), 23);
    assert_eq!(addition_count::<3, 3, 3>(&laderman()), 98);
}

#[test]
fn strassen_multiplies_two_by_two_matrices() {
    let mut state = 1u64;
    for _ in 0..200 {
        let a: Vec<i64> = (0..4).map(|_| next(&mut state)).collect();
        let b: Vec<i64> = (0..4).map(|_| next(&mut state)).collect();
        assert_eq!(
            apply(&strassen(), &a, &b, 4),
            schoolbook(&a, &b, 2, 2, 2),
            "Strassen's seven products gave the wrong 2x2 product for {a:?} * {b:?}"
        );
    }
}

#[test]
fn laderman_multiplies_three_by_three_matrices() {
    let mut state = 7u64;
    for _ in 0..50 {
        let a: Vec<i64> = (0..9).map(|_| next(&mut state)).collect();
        let b: Vec<i64> = (0..9).map(|_| next(&mut state)).collect();
        assert_eq!(
            apply(&laderman(), &a, &b, 9),
            schoolbook(&a, &b, 3, 3, 3),
            "Laderman's 23 products gave the wrong 3x3 product for {a:?} * {b:?}"
        );
    }
}
fn evaluate_owned(form: &[(i8, usize)], flat: &[i64]) -> i64 {
    let mut total = 0i64;
    for (coefficient, index) in form {
        total += *coefficient as i64 * flat[*index];
    }
    total
}

fn apply_owned(scheme: &[OwnedProduct], a: &[i64], b: &[i64], outputs: usize) -> Vec<i64> {
    let mut c = vec![0i64; outputs];
    for product in scheme {
        let m = evaluate_owned(&product.left, a) * evaluate_owned(&product.right, b);
        for (coefficient, index) in &product.out {
            c[*index] += *coefficient as i64 * m;
        }
    }
    c
}

#[test]
fn strassen_kronecker_strassen_is_49_products_for_4x4() {
    let big = kronecker::<2, 2, 2, 2, 2, 2>(&strassen(), &strassen());
    assert_eq!(big.len(), 49, "7 x 7 products");
    assert!(
        computes_owned_product::<4, 4, 4>(&big),
        "Strassen on 2x2 blocks does not expand to the 4x4 product"
    );
    let mut state = 11u64;
    for _ in 0..12 {
        let a: Vec<i64> = (0..16).map(|_| next(&mut state)).collect();
        let b: Vec<i64> = (0..16).map(|_| next(&mut state)).collect();
        assert_eq!(
            apply_owned(&big, &a, &b, 16),
            schoolbook(&a, &b, 4, 4, 4),
            "the composed scheme gave the wrong 4x4 product"
        );
    }
}

#[test]
fn strassen_kronecker_laderman_is_161_products_for_6x6() {
    let big = kronecker::<2, 2, 2, 3, 3, 3>(&strassen(), &laderman());
    assert_eq!(big.len(), 7 * 23, "7 x 23 products");
    assert!(
        computes_owned_product::<6, 6, 6>(&big),
        "Strassen on 2x2 blocks of 3x3 does not expand to the 6x6 product"
    );
}
