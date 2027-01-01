//! The interference step: the QFT readout of a coset state, exact in the
//! cyclotomic ring, and what its "state" costs.
//!
//! Shor's middle is: a register in the coset state `Σ_{x ≡ x₀ (mod r)} |x⟩`
//! (`M = 2^n`), then the QFT, then read `k`. Everything here is exact in
//! `Z[ζ_M]` (`Elem<Root<M>>`) — no floats, no tolerance.
//!
//! **The ideal case (r | M).** `F(k) = Σ_{j} ζ_M^{(x₀ + jr)k}` is a cycle of
//! roots: it is `(M/r)·ζ_M^{x₀k}` when `M | rk`, and exactly `0` otherwise.
//! So the readout is the "complex binary" state: a **presence mask** (the k
//! with `M/r | k` — a subcube: the low bits of k are zero) times a **phase
//! ladder** (a single exponent `x₀k mod M`). Two small objects, no 2^n
//! amplitudes: the interference cancellation is the cycle closing.
//!
//! **What the ideal case hides.** The presence bit is the *cycle closure*:
//! the walker that steps the phase ladder `e ← e + rk (mod M)` and adds
//! `ζ^e` gets `as_rational() = Some(M/r)` iff the cycle closed and
//! `Some(0)` iff not (the exact cancellation — the sum of a full cycle of
//! roots of unity is zero, exactly, in the ring).
//!
//! **Shor's real case (r ∤ M).** e.g. M = 8, r = 3: the coset is short, the
//! cycle never closes, and the magnitudes are *not* equal: `|F(3)|² = 3+2√2`,
//! `|F(2)|² = 1`, `|F(0)|² = 9`. The peak sits near `k = 3` and `k = 5` —
//! `s/r = 3/8, 5/8` — and the continued fraction of `3/8` recovers `r = 3`.
//! So past the ideal case the state needs a **magnitude in the real
//! subfield** (`Z[√2]`, since `√2 = ζ₈ + ζ₈⁻¹` is in the ring) in addition
//! to presence and phase: the first place the two-field "complex binary"
//! is not enough, and the place the √2 of the qubit ALU comes back.

use maph::gauss::{Elem, Root};

/// The exact coset sum `Σ_{x ≡ x0 (mod r), x < M} ζ_M^{x·k}` in `Z[ζ_M]`.
fn coset_sum<const M: usize>(k: usize, r: usize, x0: usize) -> Elem<Root<M>> {
    let mut acc = Elem::<Root<M>>::zero();
    let mut x = x0 % r;
    while x < M {
        acc = acc.add(&Elem::<Root<M>>::root((x * k) % M));
        x += r;
    }
    acc
}

fn zero<const M: usize>() -> Elem<Root<M>> {
    Elem::<Root<M>>::zero()
}

#[test]
fn the_divisible_coset_is_a_presence_mask_times_a_phase_ladder() {
    // M = 8, r | 8, every coset offset
    for r in [1usize, 2, 4] {
        for x0 in 0..r {
            for k in 0..8usize {
                let got = coset_sum::<8>(k, r, x0);
                let want = if (r * k) % 8 == 0 {
                    Elem::<Root<8>>::root((x0 * k) % 8).scale((8 / r) as i64)
                } else {
                    zero::<8>()
                };
                assert!(got == want, "M=8 r={r} x0={x0} k={k}");
            }
        }
    }
    // the support is a subcube: k with M/r | k; the low log2(M/r) bits vanish
    for r in [1usize, 2, 4] {
        for k in 0..8usize {
            let support = coset_sum::<8>(k, r, 0) != zero::<8>();
            assert_eq!(support, k % (8 / r) == 0, "support is the subcube M/r | k");
        }
    }
    // M = 16: the ladder signs/units line up the same way
    for r in [2usize, 4, 8] {
        for x0 in 0..r {
            for k in 0..16usize {
                let got = coset_sum::<16>(k, r, x0);
                let want = if (r * k) % 16 == 0 {
                    Elem::<Root<16>>::root((x0 * k) % 16).scale((16 / r) as i64)
                } else {
                    zero::<16>()
                };
                assert!(got == want, "M=16 r={r} x0={x0} k={k}");
            }
        }
    }
}

#[test]
fn the_presence_bit_is_the_cycle_closure() {
    // the walker: e starts 0, add ζ^e, step e by rk mod M; the sum is rational
    // exactly when the walk closes: Some(M/r) if it closed, Some(0) if not.
    let m = 16usize;
    for r in [1usize, 2, 4, 8] {
        for k in 0..m {
            let mut acc = Elem::<Root<16>>::zero();
            let mut e = 0usize;
            for _ in 0..(m / r) {
                acc = acc.add(&Elem::<Root<16>>::root(e));
                e = (e + r * k) % m;
            }
            let closed = (r * k) % m == 0;
            let rational = acc.as_rational();
            if closed {
                assert_eq!(
                    rational,
                    Some((m / r) as i64),
                    "r={r} k={k}: the cycle closed"
                );
            } else {
                assert_eq!(
                    rational,
                    Some(0),
                    "r={r} k={k}: the cycle summed to zero exactly"
                );
                assert!(
                    acc == zero::<16>(),
                    "not merely rational-zero: the ring element is 0"
                );
            }
        }
    }
}

#[test]
fn the_non_dividing_coset_is_shors_peaked_distribution() {
    // M = 8, r = 3: the coset {0, 3, 6}; |F(k)|² = F̄F
    let sq = |k: usize, x0: usize| -> Elem<Root<8>> {
        let f = coset_sum::<8>(k, 3, x0);
        f.conjugate().multiply(&f)
    };
    for x0 in [0usize, 1] {
        // k = 0: |F|² = 9, rational
        assert_eq!(sq(0, x0).as_rational(), Some(9));
        // k = 2, 4, 6: |F|² = 1
        for k in [2usize, 4, 6] {
            assert_eq!(sq(k, x0).as_rational(), Some(1), "x0={x0} k={k}");
        }
        // k = 1, 7: |F|² = 3 − 2√2  (√2 = ζ + ζ^{-1} = ζ − ζ³)
        let three_minus = Elem::<Root<8>>::one()
            .scale(3)
            .add(&Elem::<Root<8>>::root(1).scale(-2))
            .add(&Elem::<Root<8>>::root(3).scale(2));
        for k in [1usize, 7] {
            assert!(sq(k, x0) == three_minus, "x0={x0} k={k}");
            assert_eq!(
                sq(k, x0).as_rational(),
                None,
                "the magnitude is irrational: 3−2√2"
            );
        }
        // k = 3, 5: |F|² = 3 + 2√2  (the peak)
        let three_plus = Elem::<Root<8>>::one()
            .scale(3)
            .add(&Elem::<Root<8>>::root(1).scale(2))
            .add(&Elem::<Root<8>>::root(3).scale(-2));
        for k in [3usize, 5] {
            assert!(sq(k, x0) == three_plus, "x0={x0} k={k}");
        }
    }
    // the peak k = 3 gives 3/8; its continued fraction recovers r = 3
    let (mut num, mut den) = (3i64, 8i64);
    let (mut p_prev, mut q_prev, mut p_cur, mut q_cur) = (0i64, 1i64, 1i64, 0i64);
    let mut denominators = Vec::new();
    while den != 0 {
        let a = num / den;
        let (p_next, q_next) = (a * p_cur + p_prev, a * q_cur + q_prev);
        denominators.push(q_next);
        p_prev = p_cur;
        q_prev = q_cur;
        p_cur = p_next;
        q_cur = q_next;
        let rem = num - a * den;
        num = den;
        den = rem;
    }
    assert!(
        denominators.contains(&3),
        "continued fractions of 3/8 hit denominator 3: {denominators:?}"
    );
}
