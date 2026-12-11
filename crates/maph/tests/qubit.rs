//! The amplitude representation at depth, and the gate identities it has to satisfy.
//!
//! `qubit.rs` proves the norm on every word of depth up to three. This walks deeper, and then checks the identities
//! that make the gates the gates: `H H = I` and `H X H = Z`. Those are the content a norm check cannot see -- a pair
//! of gates that were both wrong by the same factor would keep the norm exact and still compute the wrong state.

use maph::qubit::{State, ZERO, apply, hadamard, squared_norm, x_gate, z_gate};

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
