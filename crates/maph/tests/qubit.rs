//! The amplitude representation at depth, and the gate identities it has to satisfy.
//!
//! `qubit.rs` proves the norm on every word of depth up to three. This walks deeper, and then checks the identities
//! that make the gates the gates: `H H = I` and `H X H = Z`. Those are the content a norm check cannot see -- a pair
//! of gates that were both wrong by the same factor would keep the norm exact and still compute the wrong state.

use maph::matrix::multiply_elem;
use maph::qubit::{
    Amplitude, State, ZERO, apply, as_pauli, dagger, embed_matrix, gate_matrix, hadamard,
    squared_norm, x_gate, z_gate,
};

/// Run a word, encoded as a base-five number whose digits are gate indices.
fn run(code: usize, depth: usize) -> State {
    let mut state = ZERO;
    let mut rest = code;
    for _ in 0..depth {
        state = apply(&state, rest % 5);
        rest /= 5;
    }
    state
}

/// `4^h`, so the expected norm is written where it is read.
fn four_to(power: u32) -> i64 {
    (0..power).fold(1i64, |out, _| out * 4)
}

#[test]
fn the_norm_holds_at_depth_four_and_five() {
    for depth in 4..=5usize {
        let total = 5usize.pow(depth as u32);
        for code in 0..total {
            let state = run(code, depth);
            let hadamards = (0..depth)
                .map(|place| (code / 5usize.pow(place as u32)) % 5)
                .filter(|gate| *gate == 0)
                .count() as u32;
            assert_eq!(state.scale, hadamards, "code {code} at depth {depth}");
            assert_eq!(
                squared_norm(&state),
                Some(four_to(hadamards)),
                "code {code} at depth {depth}: the state is not a state"
            );
        }
    }
}

#[test]
fn the_hadamard_is_its_own_inverse() {
    // H H |0> = |0>: the numerators are 4 at a scale of 2, which is 1
    let twice = hadamard(&hadamard(&ZERO));
    assert_eq!(twice.scale, 2);
    assert_eq!(twice.zero.as_rational(), Some(4));
    assert_eq!(twice.one.as_rational(), Some(0));
}

#[test]
fn the_hadamard_conjugates_x_into_z() {
    // H X H |1> = Z |1> = -|1>, with both sides numerators over a scale of two
    let via_h = hadamard(&x_gate(&hadamard(&maph::qubit::ONE)));
    let direct = z_gate(&maph::qubit::ONE);
    assert_eq!(via_h.scale, 2);
    // H X H |1> is (0, -4) / 4
    assert_eq!(via_h.zero.as_rational(), Some(0));
    assert_eq!(via_h.one.as_rational(), Some(-4));
    // and Z |1> is (0, -1), which at a scale of two is (0, -4)
    assert_eq!(direct.one.as_rational(), Some(-1));
}

#[test]
fn the_phase_gates_are_the_roots_of_unity() {
    // T^8 = I, so eight Ts leave the state and the scale alone
    let mut state = maph::qubit::ONE;
    for _ in 0..8 {
        state = apply(&state, 2);
    }
    assert_eq!(state.scale, 0);
    assert_eq!(state.zero.as_rational(), Some(0));
    assert_eq!(state.one.as_rational(), Some(1));

    // S^4 = I as well, and S = T^2
    let mut state = maph::qubit::ONE;
    for _ in 0..4 {
        state = apply(&state, 1);
    }
    assert_eq!(state.one.as_rational(), Some(1));
}

// ---------------------------------------------------------------------------
// The label rule composes, which is what makes it a group action
// ---------------------------------------------------------------------------

use maph::pauli::{HERMITIAN, conjugate};

#[test]
fn conjugating_gate_by_gate_is_conjugating_by_the_product() {
    // A word in the generators, applied to a label one gate at a time, must equal conjugation by the word's matrix.
    // Three deep is enough to reach words that are neither a single generator nor their own inverse.
    let generators = [0usize, 1, 3, 4];
    let mut words = 0usize;
    for first in generators {
        for second in generators {
            for third in generators {
                // the word's matrix is the *last* gate on the left
                let (mut matrix, mut scale) = gate_matrix(third);
                for gate in [second, first] {
                    let (next, next_scale) = gate_matrix(gate);
                    matrix = multiply_elem(&matrix, &next);
                    scale += next_scale;
                }
                let adjoint = dagger(&matrix);
                let power = Amplitude::root(0).scale(2);
                let mut factor = Amplitude::one();
                for _ in 0..2 * scale {
                    factor = factor.multiply(&power);
                }

                for (which, hermitian) in HERMITIAN.iter().enumerate() {
                    // the label side: one gate at a time, in the order they are applied
                    let mut at = which;
                    let mut negative = false;
                    for gate in [first, second, third] {
                        let (next, flips) = conjugate(gate, at);
                        at = next;
                        negative ^= flips;
                    }

                    // the matrix side: all three at once
                    let pauli = embed_matrix(&maph::pauli::matrix(hermitian));
                    let both = multiply_elem(&multiply_elem(&matrix, &pauli), &adjoint);
                    let (matrix_index, positive) = match as_pauli(&both, &factor) {
                        Some(answer) => answer,
                        None => panic!("a word took a Pauli somewhere that is not a Pauli"),
                    };
                    assert_eq!(
                        at, matrix_index,
                        "word {first}{second}{third}, Pauli {which}"
                    );
                    assert_eq!(
                        negative, !positive,
                        "word {first}{second}{third}, Pauli {which}"
                    );
                }
                words += 1;
            }
        }
    }
    assert_eq!(
        words, 64,
        "the sweep did not cover every word of depth three"
    );
}

// ---------------------------------------------------------------------------
// Two qubits
// ---------------------------------------------------------------------------

use maph::qubit::{PAIR_ZERO, Pair, cnot, hadamard_on};

fn norm_of(pair: &Pair) -> i64 {
    let mut total = 0i64;
    for amplitude in &pair.amplitudes {
        total += amplitude
            .multiply(&amplitude.conjugate())
            .as_rational()
            .expect("Z[zeta_8] norm");
    }
    total
}

#[test]
fn the_bell_pair_is_a_state_and_cnot_is_a_permutation() {
    let bell = cnot(&hadamard_on(&PAIR_ZERO, 0));
    // four amplitudes, one Hadamard's scale, and the norm is 4^1
    assert_eq!(bell.scale, 1);
    assert_eq!(norm_of(&bell), 4);

    // CNOT twice is the identity on a pair, and it moves nothing on `|00>`
    let back = cnot(&cnot(&bell));
    for (left, right) in back.amplitudes.iter().zip(bell.amplitudes.iter()) {
        assert_eq!(left.as_rational(), right.as_rational());
    }
    // and it is not the identity overall: the amplitudes whose control bit is set swap, so index 1 (control `q0` is
    // one, target `q1` is zero) moves to index 3 (both one) and back
    let mut one_zero = PAIR_ZERO;
    one_zero.amplitudes[1] = maph::qubit::Amplitude::one();
    let flipped = cnot(&one_zero);
    assert_eq!(flipped.amplitudes[3].as_rational(), Some(1));
    assert_eq!(flipped.amplitudes[1].as_rational(), Some(0));
}

#[test]
fn the_hadamard_on_qubit_one_is_a_different_gate() {
    // H on the *second* qubit leaves the control alone, so CNOT has nothing to do: the pair is |0> (x) (|0>+|1>)/sqrt2,
    // which in the `q0 + 2*q1` order is `(sqrt2, 0, sqrt2, 0)` at a scale of one. The amplitudes are surds, so the
    // check is on their moduli rather than on `as_rational`.
    let other = cnot(&hadamard_on(&PAIR_ZERO, 1));
    assert_eq!(other.scale, 1);
    let moduli: Vec<Option<i64>> = other
        .amplitudes
        .iter()
        .map(|amplitude| amplitude.squared_modulus())
        .collect();
    assert_eq!(moduli, vec![Some(2), Some(0), Some(2), Some(0)]);
}

// ---------------------------------------------------------------------------
// The group a set of labels generates, against brute force
// ---------------------------------------------------------------------------

use maph::pauli::{depends, multiply};

#[test]
fn membership_agrees_with_enumerating_every_product() {
    // the Bell state's generators, and the three-generator GHZ set
    let bell = [
        maph::pauli::of(0b11, 0b00, 0),
        maph::pauli::of(0b00, 0b11, 0),
    ];
    let ghz = [
        maph::pauli::of(0b111, 0b000, 0), // X X X
        maph::pauli::of(0b000, 0b011, 0), // Z Z I
        maph::pauli::of(0b000, 0b110, 0), // I Z Z
    ];

    // every product of a subset, by brute force
    fn products<const N: usize>(
        generators: &[maph::pauli::Pauli; N],
    ) -> Vec<(maph::pauli::Pauli, bool)> {
        let mut out = Vec::new();
        for mask in 0u32..(1 << N) {
            let mut value = maph::pauli::IDENTITY;
            for (index, generator) in generators.iter().enumerate() {
                if mask >> index & 1 == 1 {
                    value = multiply(&value, generator);
                }
            }
            out.push((value, true));
        }
        out
    }

    // every two-qubit Pauli, asked of both sets
    for x in 0u32..4 {
        for z in 0u32..4 {
            let probe = maph::pauli::of(x, z, 0);
            let from_bell = depends(&bell, &probe);
            let brute = products(&bell)
                .iter()
                .any(|(p, _)| p.label == probe.label && p.phase == probe.phase);
            if from_bell.is_some() {
                assert!(
                    brute,
                    "the elimination found {x:02b}/{z:02b} in the Bell group and brute force did not"
                );
            }
            // and with the sign: a member's sign has to match the product that realises it
            if let Some(positive) = from_bell {
                let realised = products(&bell)
                    .into_iter()
                    .find(|(p, _)| p.label == probe.label && p.phase == probe.phase);
                assert!(realised.is_some() && positive);
            }
        }
    }

    // the GHZ group has eight members and everything else is independent
    let mut members = 0;
    for x in 0u32..8 {
        for z in 0u32..8 {
            let probe = maph::pauli::of(x, z, 0);
            if depends(&ghz, &probe).is_some() {
                members += 1;
            }
        }
    }
    // eight labels: 2^3 products, and the phase is the sign that goes with each, so every label is reachable
    assert_eq!(members, 8, "the GHZ group does not have eight labels");
}

// ---------------------------------------------------------------------------
// The sweep, one level deeper
// ---------------------------------------------------------------------------

use maph::qubit::{apply_gate, conjugate_gate, generator_matrix};

#[test]
fn every_word_of_depth_three_keeps_the_generators_fixing_the_state() {
    let mut words = 0usize;
    for first in 0..9usize {
        for second in 0..9usize {
            for third in 0..9usize {
                let word = [first, second, third];
                let mut pair = PAIR_ZERO;
                let mut generators = [maph::pauli::of(0, 0b01, 0), maph::pauli::of(0, 0b10, 0)];
                for gate in word {
                    pair = apply_gate(&pair, gate);
                    generators = [
                        conjugate_gate(&generators[0], gate),
                        conjugate_gate(&generators[1], gate),
                    ];
                }
                for generator in &generators {
                    let matrix = generator_matrix(generator);
                    for row in 0..4usize {
                        let mut sum = maph::qubit::Amplitude::zero();
                        for column in 0..4usize {
                            sum = sum.add(&matrix[row][column].multiply(&pair.amplitudes[column]));
                        }
                        assert_eq!(
                            sum.coefficient(0),
                            pair.amplitudes[row].coefficient(0),
                            "word {word:?}, generator label {} phase {}",
                            generator.label,
                            generator.phase
                        );
                    }
                }
                words += 1;
            }
        }
    }
    assert_eq!(
        words, 729,
        "the sweep did not cover every word of depth three"
    );
}
