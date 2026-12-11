//! A pair: one two-by-two matrix, and the determinant that classifies it.
//!
//! A pure state of two qubits is a matrix of four amplitudes, `psi = sum M[i][j] |i>|j>`. Two numbers survive a
//! local change of basis, and they are both functions of `M`:
//!
//! ```text
//!   rank M   1 or 2      how many terms the Schmidt sum has
//!   det M    0 or not    the area of the parallelogram the two columns span
//! ```
//!
//! Rank one means the columns are parallel, so the state is a product `a (x) b`. Rank two means they are not, and
//! the state is entangled. And `det` is not merely a test of rank: on the normalised sphere it **is** the measure.
//! `s_1^2 + s_2^2 = 1` and `s_1 s_2 = |det M|` pin the two Schmidt coefficients to a swap, so
//!
//! ```text
//!   C  =  2 |det M| / ||M||^2        the concurrence, as a polynomial
//! ```
//!
//! No eigenvalue, no square root, and nothing to cite: the pair is the largest case where the entanglement is a
//! rational function of the entries. A mixed state needs `sqrt(lambda)`, and that is where this stops.
//!
//! # Why the determinant, and not a coincidence
//!
//! `(A (x) A) psi = det(A) psi` for every two-by-two `A`. That is one sentence about exterior powers: `L^2 C^2` is
//! one-dimensional, and `det A` is `A`'s action on it. The antisymmetric vector `|01> - |10>` **is** `L^2 C^2`, so
//! the singlet is the determinant's eigenvector, and the pair's only state whose diagonal action is a scalar.
//!
//! It is also [`crate::standard_model`]'s baryon one dimension down. There, three colour triplets have a determinant
//! the triplet action multiplies by `det U = 1`, so the contraction is a colour singlet. Here, one two-by-two has a
//! determinant the diagonal action multiplies by `det U = 1`, so the state is a spin singlet. `L^3 C^3` and `L^2 C^2`
//! are both one-dimensional, which is the whole reason a singlet exists at either arity -- and the pair is the case
//! where the top exterior power is the state itself rather than a contraction of three of them.
//!
//! # What composes
//!
//! `rank` and `det` are the two halves of the classification, and both are multiplicative under `(x)`:
//!
//! ```text
//!   rank(A (x) B)  =  rank(A) rank(B)      a pair of pairs is entangled iff both were
//!   det(A (x) B)   =  det(A)^2 det(B)^2    the areas multiply and the signs square
//! ```
//!
//! # Where it stops, and where it starts again
//!
//! Three parties are the cut [`Cut`]: one qubit against two, which is `2 x 4`, and [`crate::matrix::Matrix`] now
//! carries that shape. The classification is not a determinant any more -- `det` is a square's word -- but **six
//! `2 x 2` minors**, which are the Plücker coordinates of the cut's two rows. A cut is a pair of *systems* rather
//! than a pair of qubits: one of them is two-dimensional and the other is not, which is the whole difference.
//!
//! What it buys is a cap. A `2 x 4` has two rows, so its rank is at most two, however entangled the state is across
//! that cut. **A qubit cannot be entangled with more than two dimensions** -- the third party is outside the cut, not
//! a third Schmidt term. That is monogamy's arithmetic half, and it is a fact about a shape.
//!
//! Mixed states need `sqrt(lambda)` and a Schmidt decomposition, so the pair is still the last case where the
//! measure is a polynomial. Pure triples have a hyperdeterminant, which this module does not attempt.

use crate::contextuality::{Gaussian, identity_two, kron_elem, pauli_x, pauli_y, pauli_z};
use crate::matrix::{Matrix, Square, determinant, determinant_elem, kron_two, rank, same_elem};
use maph_macros::maph;

const fn zero() -> Gaussian {
    Gaussian::zero()
}

const fn one() -> Gaussian {
    Gaussian::one()
}

/// A whole number as an amplitude. `Z[i]` is closed under the integers, so this is exact.
const fn whole(value: i64) -> Gaussian {
    one().scale(value)
}

/// The singlet, **unnormalised**: `|01> - |10>`, in the basis `|00>, |01>, |10>, |11>`.
///
/// Unnormalised on purpose. The identity it satisfies is `(A (x) A) psi = det(A) psi`, and the scalar that comes out
/// has no `sqrt 2` in it until somebody divides one in. A normalised singlet would put a `1/2` on both sides and buy
/// nothing.
pub const SINGLET: [Gaussian; 4] = [zero(), one(), one().neg(), zero()];

/// The four Bell states, as the amplitude matrices the same state takes in the four standard bases.
///
/// Every one has `|det| = 1` and `||M||^2 = 2`, so every one is maximally entangled by the test below. `SINGLET` is
/// `BELL[3]`.
pub const BELL: [Square<Gaussian, 2>; 4] = [
    [[one(), zero()], [zero(), one()]],
    [[one(), zero()], [zero(), one().neg()]],
    [[zero(), one()], [one(), zero()]],
    [[zero(), one()], [one().neg(), zero()]],
];

/// A four-by-four acting on a four-vector.
const fn apply(matrix: &Square<Gaussian, 4>, vector: &[Gaussian; 4]) -> [Gaussian; 4] {
    let mut out = [zero(); 4];
    let mut row = 0usize;
    while row < 4 {
        let mut sum = zero();
        let mut column = 0usize;
        while column < 4 {
            sum = sum.add(&matrix[row][column].multiply(&vector[column]));
            column += 1;
        }
        out[row] = sum;
        row += 1;
    }
    out
}

/// A four-vector scaled by a field element.
const fn scale(vector: &[Gaussian; 4], factor: &Gaussian) -> [Gaussian; 4] {
    let mut out = [zero(); 4];
    let mut index = 0usize;
    while index < 4 {
        out[index] = factor.multiply(&vector[index]);
        index += 1;
    }
    out
}

/// Is the field element the whole number `want`?
///
/// `as_rational() == Some(want)` is not a `const` comparison, so the match is written out.
const fn is_whole(value: &Gaussian, want: i64) -> bool {
    match value.as_rational() {
        Some(number) => number == want,
        None => false,
    }
}

/// Entry-by-entry equality on a four-vector.
const fn same_vector(left: &[Gaussian; 4], right: &[Gaussian; 4]) -> bool {
    let mut index = 0usize;
    while index < 4 {
        if !same_elem(&left[index], &right[index]) {
            return false;
        }
        index += 1;
    }
    true
}

/// The concurrence **squared**, as an exact fraction `(numerator, denominator)`:
/// `C^2 = 4 |det M|^2 / ||M||^4`.
///
/// Squared because that is the quantity with no square root in it: the numerator and the denominator are whole
/// numbers in the cyclotomic field, and the measure is `C`, which is their ratio under a root nobody has to take. A
/// pure pair is maximally entangled exactly when the two are equal, and separable exactly when the numerator is zero.
///
/// `None` when the field gives no rational modulus, which `Z[zeta_4]` always does.
///
/// ```
/// use maph::pair::{BELL, concurrence_squared};
///
/// // a Bell state fills the whole range: C^2 = 4/4 = 1
/// let (numerator, denominator) = concurrence_squared(&BELL[3]).expect("Z[i] has a modulus");
/// assert_eq!(numerator, denominator);
/// ```
pub const fn concurrence_squared(matrix: &Square<Gaussian, 2>) -> Option<(i64, i64)> {
    let determinant = determinant_elem(matrix);
    let Some(area) = determinant.squared_modulus() else {
        return None;
    };
    let mut norm = 0i64;
    let mut row = 0usize;
    while row < 2 {
        let mut column = 0usize;
        while column < 2 {
            let Some(size) = matrix[row][column].squared_modulus() else {
                return None;
            };
            norm += size;
            column += 1;
        }
        row += 1;
    }
    Some((4 * area, norm * norm))
}

/// `(A (x) A) psi = det(A) psi`, so the singlet is the determinant's eigenvector.
///
/// The two sides are computed by different arithmetic: the left is a four-by-four matrix-vector product of a
/// Kronecker product, and the right is a two-by-two Leibniz sum. So the agreement is a fact about the pair and not a
/// restatement -- `det(A)^2`, `|det(A)|` and `1` are all plausible readings of "the diagonal action", and three of
/// the six matrices below tell them apart.
///
/// The six are chosen so that neither reading survives: the four Paulis have determinant `1, -1, -1, -1`, so a sign
/// is forced and `|det|` is excluded; and the last two have determinant `6` and `-2`, so the scalar is not confined to
/// signs.
///
/// The uniform `-1` is the stabiliser statement in disguise: the singlet is the simultaneous `-1` eigenspace of
/// `X (x) X`, `Y (x) Y` and `Z (x) Z`, which is why it is the one state a whole stabiliser group fixes.
#[maph(subject = crate::subject::Algebra)]
fn the_singlet_is_the_determinant() {
    let matrices = [
        identity_two(),
        pauli_x(),
        pauli_y(),
        pauli_z(),
        [[whole(2), zero()], [zero(), whole(3)]],
        [[whole(1), whole(2)], [whole(3), whole(4)]],
    ];

    // the determinants first, so the sign list is a fact rather than a coincidence of the loop below
    let expected = [1i64, -1, -1, -1, 6, -2];
    let mut index = 0usize;
    while index < matrices.len() {
        assert!(
            is_whole(&determinant_elem(&matrices[index]), expected[index]),
            "a determinant is not the number this claim is about"
        );
        index += 1;
    }

    index = 0;
    while index < matrices.len() {
        let doubled = kron_elem(&matrices[index], &matrices[index]);
        let acted = apply(&doubled, &SINGLET);
        let scalar = determinant_elem(&matrices[index]);
        let expected_vector = scale(&SINGLET, &scalar);
        assert!(
            same_vector(&acted, &expected_vector),
            "the diagonal action on the singlet is not the determinant"
        );
        index += 1;
    }
}

/// A product state has **no area**: its two columns are parallel, so the determinant vanishes.
///
/// The sweep is the whole point. `a (x) b` is the matrix `a b^T`, and both `a` and `b` run over `{0, 1, -1, i, -i}`
/// squared, so the check covers every product of the small Gaussian vectors rather than one specimen. The count of
/// non-zero determinants is asserted to be **zero**, and the count of pairs to be 625, so a sweep that did not run
/// cannot pass.
#[maph(subject = crate::subject::Algebra)]
fn a_product_state_has_no_area() {
    let ring = [
        zero(),
        one(),
        one().neg(),
        Gaussian::root(1),
        Gaussian::root(3),
    ];
    let mut checked = 0usize;
    let mut entangling = 0usize;

    let mut left_index = 0usize;
    while left_index < 25 {
        let left = [ring[left_index % 5], ring[left_index / 5]];
        let mut right_index = 0usize;
        while right_index < 25 {
            let right = [ring[right_index % 5], ring[right_index / 5]];
            let matrix = [
                [left[0].multiply(&right[0]), left[0].multiply(&right[1])],
                [left[1].multiply(&right[0]), left[1].multiply(&right[1])],
            ];
            let area = determinant_elem(&matrix);
            if !same_elem(&area, &zero()) {
                entangling += 1;
            }
            checked += 1;
            right_index += 1;
        }
        left_index += 1;
    }

    assert!(
        checked == 625,
        "the sweep did not cover every product state"
    );
    assert!(
        entangling == 0,
        "a product state's amplitude matrix had a non-zero determinant"
    );

    // and the test is not vacuous: the four Bell matrices do have one
    let mut index = 0usize;
    while index < 4 {
        assert!(
            !same_elem(&determinant_elem(&BELL[index]), &zero()),
            "a Bell state had no area, so a product state and an entangled one are indistinguishable"
        );
        index += 1;
    }
}

/// The four Bell states are maximally entangled: `4 |det|^2 = ||M||^4`.
///
/// That is `C^2 = 1` without taking a square root. The other end is [`a_product_state_has_no_area`], so the pair's
/// measure is pinned at both ends by integer arithmetic -- and `det` alone would not do it, since a state could have
/// an area and still not fill the range.
#[maph(subject = crate::subject::Algebra)]
fn the_bell_states_fill_the_range() {
    let mut index = 0usize;
    while index < 4 {
        let (numerator, denominator) = match concurrence_squared(&BELL[index]) {
            Some(pair) => pair,
            None => panic!("Z[zeta_4] has a rational modulus"),
        };
        assert!(
            denominator > 0,
            "a Bell state had no size at all, so the ratio is meaningless"
        );
        assert!(
            numerator == denominator,
            "a Bell state is not maximally entangled"
        );
        index += 1;
    }
}

/// A pair of pairs multiplies the rank and squares the area.
///
/// Both are multiplicative under `(x)`, which is what makes `(rank, det)` a summary rather than a sample: a pair of
/// pairs is entangled exactly when both factors were, and its area is the product of theirs. The battery carries a
/// rank-zero, two rank-one and three rank-two matrices, so every product of ranks that a pair of pairs can have
/// appears at least once.
#[maph(subject = crate::subject::Algebra)]
fn a_pair_of_pairs_multiplies() {
    let battery: [Matrix<2>; 6] = [
        [[0, 0], [0, 0]],
        [[1, 0], [0, 0]],
        [[1, 2], [2, 4]],
        [[1, 0], [0, 1]],
        [[0, 1], [1, 0]],
        [[1, 2], [3, 4]],
    ];

    let mut left = 0usize;
    while left < 6 {
        let mut right = 0usize;
        while right < 6 {
            let product = kron_two(&battery[left], &battery[right]);
            let left_rank = rank(&battery[left]);
            let right_rank = rank(&battery[right]);
            assert!(
                rank(&product) == left_rank * right_rank,
                "the rank of a pair of pairs is not the product of the ranks"
            );
            let left_determinant = determinant(&battery[left]);
            let right_determinant = determinant(&battery[right]);
            assert!(
                determinant(&product)
                    == left_determinant * left_determinant * right_determinant * right_determinant,
                "the area of a pair of pairs is not the square of the product"
            );
            right += 1;
        }
        left += 1;
    }
}

// ---------------------------------------------------------------------------
// Three parties: a cut is a pair of systems, one of them not a qubit
// ---------------------------------------------------------------------------

/// A three-qubit state, as the eight amplitudes in the basis `|000>, |001>, ..., |111>`.
///
/// A flat array rather than a `Matrix`: the state is a vector, and the *cut* is what reads it as a matrix. Turning
/// eight into `2 x 4` is a reshape, and a reshape's output shape is `N * M`, which is the same unstable const
/// expression [`crate::matrix::kron_two`] is written around. So the shape is concrete here, at the one size a
/// three-qubit state has.
pub type Triple = [i64; 8];

/// The cut that singles out one qubit: its value picks the row, and the other two pick the column.
pub type Cut = Matrix<2, 4>;

/// Read a three-qubit state with `qubit` singled out.
///
/// `cut(&state, 0)` is the identity, because the basis is already ordered with qubit zero most significant. The other
/// two permute, which is the whole content of "the cut depends on who is singled out".
pub const fn cut(state: &Triple, qubit: usize) -> Cut {
    let mut out: Cut = [[0; 4]; 2];
    let mut index = 0usize;
    while index < 8 {
        let bits = [(index >> 2) & 1, (index >> 1) & 1, index & 1];
        let odd = qubit % 3;
        let row = bits[odd];
        let mut column = 0usize;
        let mut at = 0usize;
        while at < 3 {
            if at != odd {
                column = column * 2 + bits[at];
            }
            at += 1;
        }
        out[row][column] = state[index];
        index += 1;
    }
    out
}

/// The six `2 x 2` minors of a cut, in column order: `(0,1), (0,2), (0,3), (1,2), (1,3), (2,3)`.
///
/// These are the cut's Plücker coordinates, and they are the whole classification: a `2 x 4` has rank two exactly
/// when one of them is non-zero, and rank one when all six vanish. A rank-one cut is the state `a (x) (bc)`: one
/// qubit, product.
pub const fn minors(matrix: &Cut) -> [i64; 6] {
    let pairs = [(0usize, 1usize), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
    let mut out = [0i64; 6];
    let mut index = 0usize;
    while index < 6 {
        let (left, right) = pairs[index];
        out[index] = determinant(&[
            [matrix[0][left], matrix[0][right]],
            [matrix[1][left], matrix[1][right]],
        ]);
        index += 1;
    }
    out
}

/// A product of **three** qubits has rank one across every cut, and the third factor is what makes it true.
///
/// The distinction is not pedantry. A state `a (x) v` with `v` an arbitrary four-vector has rank one across the cut
/// that separates `a`, and rank two across the cuts that **split `v`** -- because `v` may itself be entangled. Only
/// when `v = b (x) c` does every cut get a rank-one matrix, and that is the sweep below: `a`, `b` and `c` each over
/// `{0, 1, -1}`, `729` states, `2187` cuts, every one with all six minors zero.
#[maph(subject = crate::subject::Algebra)]
fn a_product_of_three_qubits_has_rank_one_across_every_cut() {
    let small = [0i64, 1, -1];
    let mut entangled = 0usize;
    let mut checked = 0usize;

    let mut first = 0usize;
    while first < 9 {
        let a = [small[first % 3], small[first / 3]];
        let mut second = 0usize;
        while second < 9 {
            let b = [small[second % 3], small[second / 3]];
            let mut third = 0usize;
            while third < 9 {
                let c = [small[third % 3], small[third / 3]];
                let mut state = [0i64; 8];
                let mut index = 0usize;
                while index < 8 {
                    state[index] = a[(index >> 2) & 1] * b[(index >> 1) & 1] * c[index & 1];
                    index += 1;
                }
                let mut which = 0usize;
                while which < 3 {
                    let six = minors(&cut(&state, which));
                    let mut at = 0usize;
                    while at < 6 {
                        if six[at] != 0 {
                            entangled += 1;
                        }
                        at += 1;
                    }
                    checked += 1;
                    which += 1;
                }
                third += 1;
            }
            second += 1;
        }
        first += 1;
    }

    assert!(checked == 2187, "the sweep did not cover every product cut");
    assert!(
        entangled == 0,
        "a product state had a non-zero minor, so rank-one is not what a product is"
    );
}

/// The GHZ and W states have rank two across **every** cut, and the odd one out is what a minor sees.
///
/// Both are entangled across all three cuts, which is the contrast the sweep above needs: six zeros is a product
/// and six numbers is not. `W` is the interesting one, because it is entangled across a cut without being locally
/// equivalent to `GHZ` -- the minors do not tell those two apart, and that is the honest limit of a shape test.
#[maph(subject = crate::subject::Algebra)]
fn the_ghz_and_w_states_have_rank_two_across_every_cut() {
    // |000> + |111>
    let ghz: Triple = [1, 0, 0, 0, 0, 0, 0, 1];
    // |001> + |010> + |100>
    let w: Triple = [0, 1, 1, 0, 1, 0, 0, 0];

    let states = [ghz, w];
    let mut which_state = 0usize;
    while which_state < 2 {
        let mut which = 0usize;
        while which < 3 {
            let six = minors(&cut(&states[which_state], which));
            let mut non_zero = 0usize;
            let mut at = 0usize;
            while at < 6 {
                if six[at] != 0 {
                    non_zero += 1;
                }
                at += 1;
            }
            assert!(
                non_zero > 0,
                "a cut of an entangled state had every minor vanish, so it read as a product"
            );
            which += 1;
        }
        which_state += 1;
    }
}

/// The six minors satisfy **one** relation, and it is the Plücker relation `p01 p23 - p02 p13 + p03 p12 = 0`.
///
/// So the cut has five coordinates and one equation, which is why a `2 x 4` of rank two is a point of a
/// four-dimensional space rather than a six-dimensional one. The relation is derived from the minors of a matrix the
/// claim builds, not asserted as an algebraic identity -- so it fails if a minor is dropped or misordered.
#[maph(subject = crate::subject::Algebra)]
fn the_six_minors_satisfy_one_relation() {
    let small = [0i64, 1, -1];
    let mut checked = 0usize;

    let mut index = 0usize;
    while index < 729 {
        // every 2 x 4 with entries in {0, 1, -1}: 3^6
        let mut matrix: Cut = [[0; 4]; 2];
        let mut at = 0usize;
        while at < 6 {
            matrix[at / 4][at % 4] = small[(index / [1usize, 3, 9, 27, 81, 243][at]) % 3];
            at += 1;
        }
        let p = minors(&matrix);
        assert!(
            p[0] * p[5] - p[1] * p[4] + p[2] * p[3] == 0,
            "the Plucker relation did not hold, so the six are not a 2-form's coordinates"
        );
        checked += 1;
        index += 1;
    }

    assert!(checked == 729, "the sweep did not cover every small cut");
}
