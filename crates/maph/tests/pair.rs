//! The pair's classification, swept.
//!
//! The claim in `pair.rs` states the classification on a battery; this walks the whole grid. Two statements:
//!
//! - for a two-by-two over the integers, `det = 0` **exactly when** the rank is below two;
//! - and both invariants compose under `(x)`: rank multiplies, the area squares.
//!
//! The second is `6561` pairs of matrices, which is a test and not a claim: a `#[maph]` body is a `const`, and the
//! long-const-eval lint stops a build that walks this far.

use maph::matrix::{determinant, kron_two, rank};

/// Every two-by-two with entries in `{-1, 0, 1}`.
fn grid() -> Vec<[[i64; 2]; 2]> {
    let mut out = Vec::with_capacity(81);
    for a in -1..=1 {
        for b in -1..=1 {
            for c in -1..=1 {
                for d in -1..=1 {
                    out.push([[a, b], [c, d]]);
                }
            }
        }
    }
    out
}

#[test]
fn the_determinant_is_the_rank_for_a_pair() {
    for matrix in grid() {
        let area = determinant(&matrix);
        let dimension = rank(&matrix);
        assert_eq!(
            area == 0,
            dimension < 2,
            "{matrix:?}: determinant {area}, rank {dimension}"
        );
        if dimension == 2 {
            // a rank-two pair has a non-zero area, and the converse is the same statement
            assert_ne!(area, 0);
        }
    }
}

#[test]
fn a_pair_of_pairs_multiplies_the_rank() {
    let matrices = grid();
    for left in &matrices {
        for right in &matrices {
            let product = kron_two(left, right);
            assert_eq!(
                rank(&product),
                rank(left) * rank(right),
                "{left:?} (x) {right:?}: the rank did not multiply"
            );
        }
    }
}

#[test]
fn a_pair_of_pairs_squares_the_area() {
    let matrices = grid();
    for left in &matrices {
        for right in &matrices {
            let product = kron_two(left, right);
            let want =
                determinant(left) * determinant(left) * determinant(right) * determinant(right);
            assert_eq!(
                determinant(&product),
                want,
                "{left:?} (x) {right:?}: the area did not square"
            );
        }
    }
}

#[test]
fn a_pair_of_pairs_is_entangled_exactly_when_both_were() {
    // the same statement as the rank test, read as entanglement rather than algebra
    let matrices = grid();
    for left in &matrices {
        for right in &matrices {
            let left_area = determinant(left) != 0;
            let right_area = determinant(right) != 0;
            let product_area = determinant(&kron_two(left, right)) != 0;
            assert_eq!(
                product_area,
                left_area && right_area,
                "{left:?} (x) {right:?}: a pair of pairs disagreed about being entangled"
            );
        }
    }
}
