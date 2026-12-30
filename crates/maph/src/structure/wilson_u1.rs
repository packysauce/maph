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

// the no_std build has no prelude Vec/vec!; those come from alloc
#[cfg(not(feature = "std"))]
use alloc::vec;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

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
/// phase and each plaquette reads four of them with signs. The TRUE unit
/// cell at `(x, y)` reads `R(x,y) + U(x+1,y) - R(x,y+1) - U(x,y)` mod N:
/// bottom edge forward, right edge forward, top edge backward, left edge
/// backward — a connected counterclockwise face on any lattice, not just
/// the 2x2 where an earlier diagonal reading also closed.
///
/// Link slots: the first four are the right links, the last four the up
/// links, both in row-major 2x2.
fn plaquette_phase(phases: &[usize; 8], x: usize, y: usize, n: usize) -> usize {
    let raw = phases[y * 2 + x]
        .wrapping_add(phases[4 + y * 2 + (x + 1) % 2])
        .wrapping_sub(phases[((y + 1) % 2) * 2 + x])
        .wrapping_sub(phases[4 + y * 2 + x]);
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

/// The ring ladder: the transfer-matrix rung.
///
/// The 2x2 contraction said `Z = N^5 (f*f*f*f)(0)`. On any `R x T` torus
/// the same four moves run word for word: every plaquette expands in
/// characters, every shared link enforces momentum conservation, and the
/// plaquette adjacency graph of a torus with `R, T >= 2` is connected — so
/// all `RT` plaquette momenta are forced equal and
///
/// ```text
///   Z(R x T)  =  N^(RT+1)  (f^(x RT))(0)
/// ```
///
/// where the power is the GROUP-convolution power (repeated squaring on
/// `Z/N`). An enclosed charge-1 loop of area `B = R0*T0` inserts exactly
/// one momentum shift — the `B` plaquettes inside the loop carry momentum
/// `n-1` while the `RT - B` outside carry `n` — so
///
/// ```text
///   <W(R0 x T0)>  =  sum_r  zeta^r (f^xA)(-r) (f^xB)(r)  /  (f^x RT)(0)
/// ```
///
/// with `A = RT - B`. By the evenness of the shortest-arc action the
/// numerator is real: terms pair `r` with `N - r` into `2 cos(2 pi r/N)`
/// times an integer polynomial. This is the exact anchor the driven
/// sampling receipt (tests/gauge_temperature.rs) was missing, and the curve it
/// prints is the area-law table that measurement could not resolve.
///
/// Exactness standing: the small-lattice receipts (2x2, 2x3, 2x4) are
/// asserted as exact integer polynomials against an INDEPENDENT
/// computation — a row-by-row transfer matrix, a completely different
/// contraction. The big-lattice curve is evaluated in f64 from exact
/// per-phase integer weights (powers of two, so the weights themselves
/// are exact; only the accumulation rounds), the same standing as the
/// readouts in the tau receipt.
#[cfg(test)]
mod ladder {
    use super::action_at;

    /// Polynomial in q, coefficient vector, exact.
    type Poly = Vec<i128>;

    fn pmul(a: &Poly, b: &Poly) -> Poly {
        let mut out = vec![0i128; a.len() + b.len() - 1];
        for (i, &ai) in a.iter().enumerate() {
            if ai == 0 {
                continue;
            }
            for (j, &bj) in b.iter().enumerate() {
                if bj != 0 {
                    out[i + j] += ai * bj;
                }
            }
        }
        out
    }

    /// Group convolution on Z/N of polynomial-valued functions.
    fn gconv(a: &[Poly], b: &[Poly], n: usize) -> Vec<Poly> {
        let mut out = vec![vec![0i128; 1]; n];
        for x in 0..n {
            let mut acc = vec![0i128; a[0].len() + b[0].len()];
            for y in 0..n {
                if a[y].iter().all(|&c| c == 0) {
                    continue;
                }
                let product = pmul(&a[y], &b[(x + n - y) % n]);
                for (k, &c) in product.iter().enumerate() {
                    acc[k] += c;
                }
            }
            out[x] = acc;
        }
        out
    }

    /// The group-convolution power, by repeated squaring.
    fn gpower(f: &[Poly], m: usize, n: usize) -> Vec<Poly> {
        let mut base = f.to_vec();
        // the group identity is the DELTA: one at residue 0, zero elsewhere.
        // A constant-1 "identity" convolves to the sum over all residues —
        // the (1+q)^8 collapse the transfer check caught.
        let mut result = vec![vec![0i128; f[0].len()]; n];
        result[0][0] = 1;
        let mut e = m;
        while e > 0 {
            if e & 1 == 1 {
                result = gconv(&result, &base, n);
            }
            base = gconv(&base, &base, n);
            e >>= 1;
        }
        result
    }

    /// The single-link weight vector: f(phi) = q^(S(phi)) as polynomials.
    fn weights(n: usize) -> Vec<Poly> {
        (0..n)
            .map(|p| {
                let mut out = vec![0i128; action_at(n / 2, n) + 1];
                out[action_at(p, n)] = 1;
                out
            })
            .collect()
    }

    /// The closed form for the partition function.
    fn closed_form_z(r: usize, t: usize, n: usize) -> Poly {
        let rt = r * t;
        let power = gpower(&weights(n), rt, n);
        let factor = (n as i128).pow(rt as u32 + 1);
        power[0].iter().map(|&c| c * factor).collect()
    }

    /// The row transfer matrix for a width-2 lattice, exact: entry
    /// M(sigma, sigma') sums the four vertical links and carries the two
    /// plaquette weights of the row.
    fn transfer_row2(n: usize) -> Vec<Vec<Poly>> {
        let side = n * n;
        let mut m = vec![vec![vec![0i128; 1]; side]; side];
        for s in 0..side {
            for sp in 0..side {
                let (s0, s1) = (s / n, s % n);
                let (p0, p1) = (sp / n, sp % n);
                // the two plaquettes of the row, sharing the sigma links
                for u0 in 0..n {
                    for u1 in 0..n {
                        // TRUE faces: P(x) = sigma_x + u_{x+1} - sigma'_x - u_x
                        // bottom forward, right (next column) forward,
                        // top (next row) backward, left backward
                        let phase0 = (s0 + u1 + 3 * n - p0 - u0) % n;
                        let phase1 = (s1 + u0 + 3 * n - p1 - u1) % n;
                        let deg0 = action_at(phase0, n);
                        let deg1 = action_at(phase1, n);
                        let width = deg0 + deg1 + 1;
                        // the row weight is ONE monomial: q^(deg0 + deg1)
                        let mut product = vec![0i128; width];
                        product[width - 1] = 1;
                        if m[s][sp].len() < width {
                            m[s][sp].resize(width, 0);
                        }
                        for (k, &c) in product.iter().enumerate() {
                            m[s][sp][k] += c;
                        }
                    }
                }
            }
        }
        // trim polynomial lengths to a common size
        let width = m.iter().flatten().map(|p| p.len()).max().unwrap();
        for row in m.iter_mut() {
            for entry in row.iter_mut() {
                entry.resize(width, 0);
            }
        }
        m
    }

    /// Matrix product with polynomial entries.
    fn mat_mul(a: &[Vec<Poly>], b: &[Vec<Poly>]) -> Vec<Vec<Poly>> {
        let side = a.len();
        let mut out = vec![vec![Vec::new(); side]; side];
        for i in 0..side {
            for j in 0..side {
                let mut acc: Vec<i128> = Vec::new();
                for k in 0..side {
                    if a[i][k].iter().all(|&c| c == 0) {
                        continue;
                    }
                    let product = pmul(&a[i][k], &b[k][j]);
                    if acc.len() < product.len() {
                        acc.resize(product.len(), 0);
                    }
                    for (d, &c) in product.iter().enumerate() {
                        acc[d] += c;
                    }
                }
                out[i][j] = acc;
            }
        }
        out
    }

    /// trace(M^T), exact.
    fn transfer_trace(n: usize, t: usize) -> Poly {
        let m = transfer_row2(n);
        let side = m.len();
        let mut acc = vec![vec![Vec::new(); side]; side];
        for i in 0..side {
            acc[i][i] = vec![1i128];
        }
        let mut e = t;
        let mut base = m;
        while e > 0 {
            if e & 1 == 1 {
                acc = mat_mul(&acc, &base);
            }
            base = mat_mul(&base, &base);
            e >>= 1;
        }
        let width = acc[0][0].len();
        let mut out = vec![0i128; width];
        for i in 0..side {
            for (d, &c) in acc[i][i].iter().enumerate() {
                out[d] += c;
            }
        }
        out
    }

    #[test]
    fn the_closed_form_agrees_with_the_transfer_matrix() {
        for n in [4usize, 6] {
            for t in [2usize, 3, 4] {
                let closed = closed_form_z(2, t, n);
                let traced = transfer_trace(n, t);
                for d in 0..closed.len().max(traced.len()) {
                    let c = closed.get(d).copied().unwrap_or(0);
                    let w = traced.get(d).copied().unwrap_or(0);
                    assert_eq!(
                        c, w,
                        "the closed form disagreed with the transfer trace at q^{d}, 2x{t}, N = {n}"
                    );
                }
            }
        }
    }

    /// The area-law curve: enclosed L x L loops on an 8x8 torus, exact
    /// ratio evaluated at a fixed temperature. This is the table the
    /// driven sampling receipt could not resolve.

    #[test]
    fn the_area_law_curve_prints() {
        for n in [6usize, 8, 12] {
            let r = 8usize;
            let t = 8usize;
            let rt = r * t;
            for h in [2u32] {
                let s_max = action_at(n / 2, n);
                // exact per-phase integer weights, carried in f64
                let f: Vec<f64> = (0..n)
                    .map(|p| {
                        let s = action_at(p, n);
                        (1u64 << (h as usize * (s_max - s))) as f64
                    })
                    .collect();
                let conv = |a: &[f64], b: &[f64]| -> Vec<f64> {
                    let mut out = vec![0f64; n];
                    for x in 0..n {
                        for y in 0..n {
                            out[x] += a[y] * b[(x + n - y) % n];
                        }
                    }
                    out
                };
                // (f^(x RT))(0) by repeated squaring — the accumulator
                // starts at the group DELTA (the identity), not at f, or
                // every power carries one extra factor
                let mut power = vec![0f64; n];
                power[0] = 1.0;
                let mut e = rt;
                let mut base = f.clone();
                while e > 0 {
                    if e & 1 == 1 {
                        power = conv(&power, &base);
                    }
                    base = conv(&base, &base);
                    e >>= 1;
                }
                let denom = power[0];
                println!("N = {n}, 8x8 torus, q = 2^-{h}:  (f^x{rt})(0) summed = {denom:.4e}");
                println!("  L |   <W(LxL)>  |   ln<W>   | ln/area | ln/perim");
                for l in 1..8usize {
                    let b = l * l; // enclosed area in plaquettes
                    let a = rt - b;
                    // f^xA and f^xB by squaring (fresh accumulators)
                    let pow_at = |m: usize| -> Vec<f64> {
                        // delta start: f^{*m}, exactly m factors
                        let mut p = vec![0f64; n];
                        p[0] = 1.0;
                        let mut e = m;
                        let mut base = f.clone();
                        while e > 0 {
                            if e & 1 == 1 {
                                p = conv(&p, &base);
                            }
                            base = conv(&base, &base);
                            e >>= 1;
                        }
                        p
                    };
                    let fa = pow_at(a);
                    let fb = pow_at(b);
                    // numerator: sum_r zeta^r FA(-r) FB(r), real part
                    let mut num = 0f64;
                    for rr in 0..n {
                        let angle = std::f64::consts::TAU * rr as f64 / n as f64;
                        num += angle.cos() * fa[(n - rr) % n] * fb[rr];
                    }
                    let w = num / denom;
                    let area = b as f64;
                    let perim = (4 * l) as f64;
                    println!(
                        "{l:>3} | {:>12.6} | {:>9.4} | {:>7.4} | {:>8.4}",
                        w,
                        w.max(1e-300).ln(),
                        w.max(1e-300).ln() / area,
                        w.max(1e-300).ln() / perim
                    );
                }
            }
        }
    }
}
