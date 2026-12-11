//! The label representation at two qubits, checked against the `4 x 4` matrices.
//!
//! `pauli.rs` proves the four-bit rule on one qubit. This is the same claim where it is worth having: a Pauli on two
//! qubits is four label bits and a phase, and the dense side is a `4 x 4` over `Z[i]` built by `kron_elem`. Sixty-four
//! operators against sixty-four is four thousand dense products, which is a test and not a `const` body.
//!
//! The compression is the point, and it is the reason this is not a curiosity: two qubits as a label is **6 bits**,
//! and as a matrix it is thirty-two Gaussian integers.

use maph::contextuality::{Gaussian, kron_elem};
use maph::matrix::{Square, multiply_elem, same_elem};
use maph::pauli::{Pauli, commutes, multiply, of, x_bits, z_bits};

/// The `2 x 2` for a single-qubit label, built from the monomial `X^x Z^z` and the phase.
fn single_matrix(pauli: &Pauli) -> Square<Gaussian, 2> {
    let x = x_bits(pauli.label) & 1;
    let z = z_bits(pauli.label) & 1;
    let base = match (x, z) {
        (0, 0) => [
            [Gaussian::one(), Gaussian::zero()],
            [Gaussian::zero(), Gaussian::one()],
        ],
        (1, 0) => [
            [Gaussian::zero(), Gaussian::one()],
            [Gaussian::one(), Gaussian::zero()],
        ],
        (0, 1) => [
            [Gaussian::one(), Gaussian::zero()],
            [Gaussian::zero(), Gaussian::one().neg()],
        ],
        _ => {
            // X Z = [[0, -1], [1, 0]]
            [
                [Gaussian::zero(), Gaussian::one().neg()],
                [Gaussian::one(), Gaussian::zero()],
            ]
        }
    };
    let imaginary = Gaussian::root(1);
    let mut out = [[Gaussian::zero(); 2]; 2];
    for (row, base_row) in base.iter().enumerate() {
        for (column, value) in base_row.iter().enumerate() {
            let mut value = *value;
            for _ in 0..pauli.phase {
                value = value.multiply(&imaginary);
            }
            out[row][column] = value;
        }
    }
    out
}

/// The sixteen labels on two qubits, with the four phases that make the operator Hermitian.
fn operators() -> Vec<Pauli> {
    let mut out = Vec::with_capacity(64);
    for x in 0u32..4 {
        for z in 0u32..4 {
            for phase in 0u8..4 {
                out.push(of(x, z, phase));
            }
        }
    }
    out
}

fn same_matrix(left: &Square<Gaussian, 4>, right: &Square<Gaussian, 4>) -> bool {
    for row in 0..4usize {
        for column in 0..4usize {
            if !same_elem(&left[row][column], &right[row][column]) {
                return false;
            }
        }
    }
    true
}

/// The dense `4 x 4`: the two single-qubit matrices, tensored.
fn dense(pauli: &Pauli) -> Square<Gaussian, 4> {
    let first = of(
        (x_bits(pauli.label) >> 1) & 1,
        (z_bits(pauli.label) >> 1) & 1,
        0,
    );
    let second = of(x_bits(pauli.label) & 1, z_bits(pauli.label) & 1, 0);
    let mut both = kron_elem(&single_matrix(&first), &single_matrix(&second));
    let imaginary = Gaussian::root(1);
    for row in both.iter_mut() {
        for cell in row.iter_mut() {
            for _ in 0..pauli.phase {
                *cell = cell.multiply(&imaginary);
            }
        }
    }
    both
}

#[test]
fn every_two_qubit_label_product_is_the_matrix_product() {
    let all = operators();
    for left in &all {
        for right in &all {
            let labelled = dense(&multiply(left, right));
            let product = multiply_elem(&dense(left), &dense(right));
            assert!(
                same_matrix(&labelled, &product),
                "labels ({}, {}) and ({}, {}) disagree with their matrices",
                left.label,
                left.phase,
                right.label,
                right.phase
            );
        }
    }
}

#[test]
fn the_form_is_the_commutator_at_two_qubits() {
    let all = operators();
    let mut anticommuting = 0usize;
    for left in &all {
        for right in &all {
            let forwards = multiply_elem(&dense(left), &dense(right));
            let backwards = multiply_elem(&dense(right), &dense(left));
            let agree = same_matrix(&forwards, &backwards);
            assert_eq!(
                commutes(left, right),
                agree,
                "the form and the matrices disagree at ({}, {})",
                left.label,
                right.label
            );
            if !agree {
                anticommuting += 1;
            }
        }
    }
    // The count is exact, not "about half". Of the sixteen labels, the fifteen nonzero ones each cross with exactly
    // eight -- the form against a fixed nonzero label is a nonzero linear functional on four bits, so half the labels
    // pair with it -- and four phases each side give sixteen phase pairs:
    //
    //   15 * 8 labels * 16 phase pairs  =  1920
    //
    // The label with no bits crosses nothing, and a pair sharing a label always commutes, so neither is in the count.
    assert_eq!(anticommuting, 15 * 8 * 16);
}

#[test]
fn a_label_is_six_bits() {
    // two label bits per qubit, two phase bits: the whole point of the representation
    for pauli in operators() {
        assert!(pauli.label < 1 << 4, "a two-qubit label outgrew four bits");
        assert!(pauli.phase < 4, "the phase outgrew two bits");
    }
}
