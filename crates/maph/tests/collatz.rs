//! The Collatz step's two-bit state machine, and the real axis of its Gaussian lift.

use maph::collatz::{
    collatz_step, every_edge_of_the_shift_register_is_taken, gaussian_step, residue_of_state,
    state, the_doubled_parity, the_gaussian_step_keeps_the_real_axis, the_neighbours_residue,
    the_repeated_bit, the_state_is_the_residue_mod_four,
};

#[test]
fn the_state_reading_and_the_four_states() {
    let mut seen = [false; 4];
    for n in 0..1024u64 {
        let (p0, p1) = state(n);
        assert_eq!(
            residue_of_state(p0, p1),
            n % 4,
            "the two-bit state is not the residue mod 4 at {n}"
        );
        seen[(n % 4) as usize] = true;
    }
    assert_eq!(seen, [true; 4], "a residue class was never attained");
    for bound in [4usize, 5, 8, 63, 640] {
        assert!(
            the_state_is_the_residue_mod_four(bound),
            "the verdict failed at bound {bound}"
        );
    }
    assert!(!the_state_is_the_residue_mod_four(3));
    // the damaged reading is killed on the first odd n
    assert!(!the_doubled_parity(4));
    assert!(!the_doubled_parity(1024));
}

#[test]
fn the_shift_register_covers_every_edge() {
    for bound in [8usize, 9, 64, 4096] {
        assert!(
            every_edge_of_the_shift_register_is_taken(bound),
            "the verdict failed at bound {bound}"
        );
    }
    assert!(!every_edge_of_the_shift_register_is_taken(7));
    // the damaged automaton (the repeated bit) leaves the shift's edges
    assert!(!the_repeated_bit(8));
    assert!(!the_repeated_bit(64));
    // and the shift holds step by step along a whole orbit (27), with the residue read back each time
    let mut x = 27u64;
    for _ in 0..100 {
        let (p0, p1) = state(x);
        assert_eq!(
            residue_of_state(p0, p1),
            x % 4,
            "the state left the residue at {x}"
        );
        let (q0, q1) = state(collatz_step(x));
        assert_eq!(
            q0, p1,
            "the next state's first bit is not the window's second bit at {x}"
        );
        assert_eq!(
            residue_of_state(q0, q1),
            collatz_step(x) % 4,
            "the image's state is not the image's residue at {x}"
        );
        x = collatz_step(x);
    }
}

#[test]
fn the_gaussian_axis_is_invariant() {
    for n in 0..4096u64 {
        assert_eq!(
            gaussian_step(n as i64, 0),
            (collatz_step(n) as i64, 0),
            "the real axis is not the integer map at {n}"
        );
    }
    for bound in [4usize, 5, 64, 4096] {
        assert!(
            the_gaussian_step_keeps_the_real_axis(bound),
            "the verdict failed at bound {bound}"
        );
    }
    assert!(!the_gaussian_step_keeps_the_real_axis(3));
    assert!(!the_neighbours_residue(4));
    // the three off-axis classes move as the four-class table says
    assert_eq!(gaussian_step(1, 1), (2, 2));
    assert_eq!(gaussian_step(0, 1), (0, 2));
    assert_eq!(gaussian_step(0, 0), (0, 0));
    assert_eq!(gaussian_step(2, 0), (1, 0));
}
