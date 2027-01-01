//! Phases: the log-phase is the exponent, the shift is a ramp, and the
//! "not 0" reading is the annihilation the Walsh–Hadamard already does.
//!
//! Three small checks on the "random thoughts":
//!
//! * **log-phase is a thing**: a phase `ζ_M^k` has a discrete log `k mod M`;
//!   multiplying phases is adding logs. That log is the additive register
//!   the whole QFT accumulates (`e ← e + xk`), and the phase ladder is a
//!   straight line in it.
//! * **the roll**: shifting the input by `x0` multiplies each output row by
//!   the ramp `ζ_M^{x0 k}` — the "roll the columns" trick, exact:
//!   `F_{x0}(k) = ζ^{x0k}·F_0(k)`, so a shift is a diagonal ramp (a roll in
//!   the dual address).
//! * **"superposition of phases == not 0"**: over `F₂` the Walsh–Hadamard of
//!   a subspace indicator is the **annihilator** — magnitude `|S|` on the
//!   dual subspace, `0` off it, phases all `±1`. The whole state is one bit
//!   per coefficient ("not 0"), i.e. the subgroup; the coefficients are all
//!   equal, so there is nothing to store but *where it is not zero*. Enumerated
//!   over all 16 subspaces of `F₂³`, exactly.
//!
//! The contrast is the point: over `F₂` the "not 0" bit is the whole state
//! (and it is XOR-linear — the Pauli world, no carries); over `Z/2^n` the
//! transform of a coset is the ramp on the dual subgroup *with the √2
//! magnitudes appearing once the coset doesn't close* (the interference file).

use maph::gauss::{Elem, Root};

/// `Σ_{x ≡ x0 (mod r), x < M} ζ_M^{x·k}` in `Z[ζ_M]`.
fn coset_sum<const M: usize>(k: usize, r: usize, x0: usize) -> Elem<Root<M>> {
    let mut acc = Elem::<Root<M>>::zero();
    let mut x = x0 % r;
    while x < M {
        acc = acc.add(&Elem::<Root<M>>::root((x * k) % M));
        x += r;
    }
    acc
}

#[test]
fn the_log_phase_is_the_exponent() {
    // ζ^a · ζ^b = ζ^{a+b mod M}: the log-phase is additive
    for a in 0..8usize {
        for b in 0..8usize {
            let lhs = Elem::<Root<8>>::root(a).multiply(&Elem::<Root<8>>::root(b));
            assert!(lhs == Elem::<Root<8>>::root((a + b) % 8));
        }
    }
    // the phase ladder's log is a straight line: k ↦ x0·k mod M
    for x0 in 0..8usize {
        for k in 0..8usize {
            let phase = Elem::<Root<8>>::root((x0 * k) % 8);
            assert!(phase == Elem::<Root<8>>::root(x0 * k % 8));
            // and the log of the product is the sum of the logs
            let prod = Elem::<Root<8>>::root((x0 * k) % 8).multiply(&Elem::<Root<8>>::root(0));
            assert!(prod == phase);
        }
    }
}

#[test]
fn the_shift_is_a_phase_ramp() {
    // the shift theorem: F_{x0}(k) = ζ^{x0k} F_0(k) for every r and k
    for r in [1usize, 2, 4] {
        for x0 in 0..r {
            for k in 0..8usize {
                let lhs = coset_sum::<8>(k, r, x0);
                let ramp = Elem::<Root<8>>::root((x0 * k) % 8);
                let rhs = ramp.multiply(&coset_sum::<8>(k, r, 0));
                assert!(lhs == rhs, "M=8 r={r} x0={x0} k={k}");
            }
        }
    }
    for r in [2usize, 4, 8] {
        for x0 in 0..r {
            for k in 0..16usize {
                let lhs = coset_sum::<16>(k, r, x0);
                let ramp = Elem::<Root<16>>::root((x0 * k) % 16);
                let rhs = ramp.multiply(&coset_sum::<16>(k, r, 0));
                assert!(lhs == rhs, "M=16 r={r} x0={x0} k={k}");
            }
        }
    }
}

#[test]
fn the_walsh_hadamard_takes_a_subspace_to_its_annihilator() {
    let dim = 8usize; // F₂³
    let mut subspaces = 0u32;
    for s in 0u32..(1 << dim) {
        if s & 1 == 0 {
            continue; // 0 must be in a subspace
        }
        let members: Vec<usize> = (0..dim).filter(|&x| (s >> x) & 1 == 1).collect();
        // closure under XOR
        let mut closed = true;
        'outer: for &a in &members {
            for &b in &members {
                if (s >> (a ^ b)) & 1 == 0 {
                    closed = false;
                    break 'outer;
                }
            }
        }
        if !closed {
            continue;
        }
        subspaces += 1;
        for k in 0..dim {
            let mut sum = 0i64;
            for &x in &members {
                let sign = if (x & k).count_ones() % 2 == 0 { 1 } else { -1 };
                sum += sign;
            }
            let dual = members.iter().all(|&x| (x & k).count_ones() % 2 == 0);
            let want = if dual { members.len() as i64 } else { 0 };
            assert_eq!(sum, want, "subspace mask {s:#x}, k={k}");
            // the "not 0" bit is the whole state: the coefficients are only
            // |S| (on the dual) or 0 (off it)
            assert!(sum == 0 || sum == members.len() as i64);
        }
    }
    assert_eq!(subspaces, 16, "F₂³ has 1 + 7 + 7 + 1 = 16 subspaces");
}
