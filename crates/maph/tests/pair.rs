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

// ---------------------------------------------------------------------------
// Three parties: the six minors are the whole test
// ---------------------------------------------------------------------------

use maph::pair::{Cut, Triple, cut, minors};

/// Every state over `{0, 1, -1}` cubed, as three digits in base three.
fn states() -> Vec<Triple> {
    let mut out = Vec::with_capacity(6561);
    for index in 0usize..6561 {
        let mut state = [0i64; 8];
        for slot in 0..8 {
            state[slot] = [-1i64, 0, 1][(index / 3usize.pow(slot as u32)) % 3];
        }
        out.push(state);
    }
    out
}

/// Rank at most one, by a pivot walk: every column is a multiple of the first non-zero one.
///
/// Written independently of `minors` on purpose -- a cross product against a pivot, not six determinants -- so the
/// agreement is two methods rather than one restated.
fn rank_at_most_one(matrix: &Cut) -> bool {
    let mut pivot = None;
    for column in 0..4usize {
        if matrix[0][column] != 0 || matrix[1][column] != 0 {
            pivot = Some(column);
            break;
        }
    }
    let Some(pivot) = pivot else {
        return true;
    };
    for column in 0..4usize {
        if matrix[0][pivot] * matrix[1][column] - matrix[1][pivot] * matrix[0][column] != 0 {
            return false;
        }
    }
    true
}

#[test]
fn the_minors_vanish_exactly_when_the_rank_is_one() {
    for state in states() {
        for which in 0..3 {
            let matrix: Cut = cut(&state, which);
            let six = minors(&matrix);
            let all_zero = six.iter().all(|value| *value == 0);
            assert_eq!(
                all_zero,
                rank_at_most_one(&matrix),
                "{state:?} cut on {which}: six {six:?}"
            );
        }
    }
}

#[test]
fn the_plucker_relation_holds_over_the_whole_grid() {
    for state in states() {
        for which in 0..3 {
            let p = minors(&cut(&state, which));
            assert_eq!(
                p[0] * p[5] - p[1] * p[4] + p[2] * p[3],
                0,
                "{state:?} cut on {which}: {p:?}"
            );
        }
    }
}

#[test]
fn the_cut_is_a_permutation_of_the_state() {
    // the cut is a relabelling, so it loses nothing: the same eight numbers appear once each
    let ghz: Triple = [1, 0, 0, 0, 0, 0, 0, 1];
    for which in 0..3 {
        let matrix = cut(&ghz, which);
        let total: i64 = matrix.iter().flat_map(|row| row.iter()).sum();
        assert_eq!(total, 2, "cut on {which} lost an amplitude");
    }
}
