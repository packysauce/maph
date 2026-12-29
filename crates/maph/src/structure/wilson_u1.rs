//! The U(1) character engine: the circle's Fourier series as the character
//! table, and the 2x2 contraction it buys.
//!
//! This is the sibling of [`crate::structure::wilson`] one group coarser:
//! there the link group is the 27-element Heisenberg group and the engine
//! is its character table; here the link group is the circle `Z/N` and the
//! engine is the Fourier series. The translation is one-to-one:
//!
//! ```text
//!   wilson.rs                     here
//!   --------                      ----
//!   irrep            ->  Fourier mode n in Z/N, character chi_n = zeta^(n phi)
//!   C_lambda(q)      ->  c_n(q) = (1/N) sum_phi q^(S(phi)) conj(chi_n(phi))
//!   fusion identity  ->  sum_phi chi_n conj(chi_m) = N [n = m], the delta
//!   2x1 check        ->  the 2x2 contraction against direct enumeration
//! ```
//!
//! The payoff of abelianness: every root of unity cancels inside the
//! partition function, and what survives is a **group convolution of
//! q-polynomials with integer coefficients** -- no cyclotomic arithmetic
//! anywhere in the machine. The contraction runs in four moves:
//!
//! ```text
//!   expand    q^(S_p) = sum_n c_n chi_n(P)         each plaquette, exactly
//!   sum links sum_phi chi chi_bar = N delta        momentum conservation
//!   constrain all plaquette momenta equal          2x2 torus, links shared
//!   collect   Z(2x2) = N^5 (f*f*f*f)(0)            one convolution tree
//! ```
//!
//! where `f(phi) = q^(S(phi))` is the single-link weight and `*` is
//! convolution on `Z/N`. At `q = 1` this reads `Z = N^5 * N^3 = N^8` --
//! every configuration counted once -- which is the sanity anchor the
//! receipts assert.
//!
//! What this module delivers is exactly the step
//! [`crate::structure::wilson`] names as open -- "the 2x2 number at
//! general q" -- for the circle, where the character expansion is a
//! Fourier series and the fusion is a convolution. The loops the 2x2 torus
//! can support come out as ratios of integer polynomials:
//!
//! ```text
//!   <W(1x1)>    =  sum_n c_n^3 c_{n-1} / sum_n c_n^4   a charge-1 plaquette
//!   <W winding> =  sum_n c_n^2 c_{n-1}^2 / sum c_n^4   charge on two links
//! ```
//!
//! and the winding bookkeeping follows the rule stated in
//! [`crate::structure::wilson`]: a loop that wraps measures the
//! topological sector, an enclosed loop measures tension. On a 2x2 torus
//! the only enclosed loop is the 1x1 cell; the ring ladder (2x2, 3x3, ...
//! enclosed loops on bigger matrices) is the transfer-matrix rung this
//! engine is the foundation of.
//!
//! The action is the shortest arc, the same shape as the link layer's
//! `flux_distance`, parameterized by the group order:
//! `S(phi) = min(phi, N - phi)`.

/// The widest polynomial the engine needs: four single-link weights
/// multiplied, each of degree at most `N/2 <= 6` for the groups handled,
/// so degree <= 24 plus headroom.
const POLY: usize = 32;

/// The shortest-arc action of one phase.
const fn action_at(phase: usize, n: usize) -> usize {
    let a = phase % n;
    if a <= n - a { a } else { n - a }
}

/// The single-link weight `f(phi) = q^(S(phi))` as an integer polynomial.
const fn weight(phase: usize, n: usize) -> [i128; POLY] {
    let mut out = [0i128; POLY];
    out[action_at(phase, n)] = 1;
    out
}

const fn is_zero(value: &[i128; POLY]) -> bool {
    let mut i = 0usize;
    while i < POLY {
        if value[i] != 0 {
            return false;
        }
        i += 1;
    }
    true
}

/// Convolution on `Z/N` of polynomial-valued functions, exact.
fn convolve(left: &[[i128; POLY]], right: &[[i128; POLY]], n: usize) -> Vec<[i128; POLY]> {
    let mut out = vec![[0i128; POLY]; n];
    let mut a = 0usize;
    while a < n {
        if is_zero(&left[a]) {
            a += 1;
            continue;
        }
        let mut b = 0usize;
        while b < n {
            let mut degree = 0usize;
            while degree < POLY {
                if left[a][degree] == 0 {
                    degree += 1;
                    continue;
                }
                let mut d2 = 0usize;
                while degree + d2 < POLY {
                    out[(a + b) % n][degree + d2] += left[a][degree] * right[b][d2];
                    d2 += 1;
                }
                degree += 1;
            }
            b += 1;
        }
        a += 1;
    }
    out
}

/// The 2x2 torus has four plaquettes and eight links; each link carries a
/// phase and each plaquette reads four of them with signs. The plaquette
/// phase at `(x, y)` is `R(x,y) + U(x,y) - R(x+1,y) - U(x,y+1)` mod N.
///
/// Link slots: the first four are the right links, the last four the up
/// links, both in row-major 2x2.
fn plaquette_phase(phases: &[usize; 8], x: usize, y: usize, n: usize) -> usize {
    let raw = phases[y * 2 + x]
        .wrapping_add(phases[4 + y * 2 + x])
        .wrapping_sub(phases[y * 2 + (x + 1) % 2])
        .wrapping_sub(phases[4 + ((y + 1) % 2) * 2 + x]);
    ((raw as isize).rem_euclid(n as isize)) as usize
}

#[cfg(test)]
mod receipts {
    use super::*;

    /// Ground truth: every one of the N^8 configurations, all four
    /// plaquette actions summed into a q-polynomial.
    fn enumerate_two_by_two(n: usize) -> [i128; POLY] {
        let mut out = [0i128; POLY];
        let mut config = 0usize;
        let total = n.pow(8);
        while config < total {
            let mut rest = config;
            let mut phases = [0usize; 8];
            for slot in phases.iter_mut() {
                *slot = rest % n;
                rest /= n;
            }
            let mut degree = 0usize;
            for xy in 0..4 {
                degree += action_at(plaquette_phase(&phases, xy % 2, xy / 2, n), n);
            }
            out[degree] += 1;
            config += 1;
        }
        out
    }

    /// The contraction: `Z(2x2) = N^5 (f*f*f*f)(0)`, exactly.
    fn contract_two_by_two(n: usize) -> [i128; POLY] {
        let weights: Vec<[i128; POLY]> = (0..n).map(|p| weight(p, n)).collect();
        let once = convolve(&weights, &weights, n);
        let twice = convolve(&once, &once, n);
        let factor = (n as i128).pow(5);
        let mut out = [0i128; POLY];
        for degree in 0..POLY {
            out[degree] = twice[0][degree] * factor;
        }
        out
    }

    /// The headline receipt: the contraction agrees with enumeration
    /// coefficient by coefficient, at several group orders. This is
    /// [`crate::structure::wilson`]'s named-open step, answered for the
    /// circle.
    #[test]
    fn the_two_by_two_contraction_agrees_with_enumeration() {
        for n in [4usize, 6, 8] {
            let walked = enumerate_two_by_two(n);
            let contracted = contract_two_by_two(n);
            for degree in 0..POLY {
                assert_eq!(
                    walked[degree], contracted[degree],
                    "the contraction disagreed with enumeration at q^{degree}, N = {n}"
                );
            }
        }
    }

    /// The single-link weight at `N = 6` is `(1 + 2q + 2q^2 + q^3)/6` -- and
    /// the numerator is `(1+q)(1+q+q^2)`, the binary-times-ternary row the
    /// strata work keeps meeting. Asserted as exact integers.
    #[test]
    fn the_single_link_weight_is_the_shortest_arc_row() {
        let mut counts = [0i128; POLY];
        for phase in 0..6 {
            counts[action_at(phase, 6)] += 1;
        }
        assert_eq!(counts[0], 1, "the trivial phase's count moved");
        assert_eq!(counts[1], 2, "the first arc's count moved");
        assert_eq!(counts[2], 2, "the second arc's count moved");
        assert_eq!(counts[3], 1, "the antipode's count moved");
        for degree in 4..POLY {
            assert_eq!(counts[degree], 0, "a weight appeared past the antipode");
        }
    }

    /// The q = 1 anchor: the contraction's zero mode is exactly N^3, so
    /// `Z = N^8` -- every configuration counted once.
    #[test]
    fn the_q_one_anchor_is_the_whole_configuration_space() {
        for n in [4usize, 6, 8] {
            let contracted = contract_two_by_two(n);
            let evaluated: i128 = contracted.iter().sum();
            assert_eq!(evaluated, (n as i128).pow(8), "the anchor moved at N = {n}");
        }
    }

    /// The charge-1 plaquette loop vanishes at infinite temperature, by
    /// exactly the cancellation [`crate::structure::wilson`] proves for its
    /// winding loops: at q = 1 the free links' phases sum uniformly, and
    /// sum_r zeta^r = 0 kills the loop. The exact receipt is the
    /// per-residue count vector, asserted flat.
    #[test]
    fn the_charge_one_loop_vanishes_at_infinite_temperature() {
        let n = 6usize;
        let mut residue_counts = [0i128; 6];
        let mut config = 0usize;
        let total = n.pow(8);
        while config < total {
            let mut rest = config;
            let mut phases = [0usize; 8];
            for slot in phases.iter_mut() {
                *slot = rest % n;
                rest /= n;
            }
            let p = plaquette_phase(&phases, 0, 0, n);
            residue_counts[p] += 1;
            config += 1;
        }
        for r in 0..n {
            assert_eq!(
                residue_counts[r],
                (n as i128).pow(7),
                "the residues are not uniform at r = {r}"
            );
        }
    }

    /// The loop table at general q -- printed, not asserted. The weights
    /// are exact integers (`2^{h(S_max - S(phi))}` for temperature 2^{-h});
    /// the ratio's numerator and denominator are exact integer sums over
    /// the constraint surface, and only the fixed algebraic constants
    /// cos(2 pi d / N) are evaluated in f64, the same standing as the
    /// readouts in the tau and Wilson receipts. This is the first rung of
    /// the ring ladder; the transfer-matrix rung extends it to enclosed
    /// 2x2, 3x3, ... loops on bigger matrices.
    #[test]
    fn the_loop_table_prints() {
        for n in [6usize, 8, 12] {
            let s_max = action_at(n / 2, n);
            println!("N = {n} (S ranges 0..={s_max}):");
            for h in [1u32, 2, 4, 8] {
                // exact integer weights for q = 2^{-h}
                let f: Vec<f64> = (0..n)
                    .map(|p| {
                        let s = action_at(p, n);
                        (1u64 << (h as usize * (s_max - s))) as f64
                    })
                    .collect();
                // denominator: sum over quads with phase sum == 0 of the
                // four weights -- the engine's convolution zero mode
                let mut pair = vec![0f64; n];
                for a in 0..n {
                    for b in 0..n {
                        pair[(a + b) % n] += f[a] * f[b];
                    }
                }
                let mut denom = 0f64;
                for a in 0..n {
                    for b in 0..n {
                        denom += pair[(a + b) % n] * f[a] * f[b];
                    }
                }
                // <W(1x1)> = sum_{sum==0} F1 F2 F3 F4 zeta^{phi4} / denom;
                // the imaginary parts cancel by the evenness of S.
                let mut num_re = 0f64;
                for a in 0..n {
                    for b in 0..n {
                        for c in 0..n {
                            let d = (3 * n - a - b - c) % n;
                            let angle = std::f64::consts::TAU * d as f64 / n as f64;
                            num_re += f[a] * f[b] * f[c] * f[d] * angle.cos();
                        }
                    }
                }
                let stiffness: f64 = f.iter().sum::<f64>() / n as f64 / f[0];
                println!(
                    "  q = 2^-{h}: <W(1x1)> = {:.6}   <q^S> = {:.6}",
                    num_re / denom,
                    stiffness
                );
            }
        }
    }
}
