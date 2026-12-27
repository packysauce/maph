//! The Redheffer divisibility pillar — the exact core, from Pebble.Redheffer.
//!
//! Three threads, one matrix:
//!   1. The `i | j` Redheffer matrix `R_n` — Euclid's orchard as a pillar grid.
//!   2. **Barrett–Jarvis (1992) exact nilpotent reduction**: with
//!      `k = levels_of(n)` (maph's own, `analysis/error.rs`), `R_n` has
//!      `n - k - 1` eigenvalues identically 1 and only `k + 1` nontrivial
//!      ones, the roots of the exact integer polynomial
//!      `P(w) = w^(k+1) - sum_m a_m(n) w^(k+1-m)` where `a_m(n)` counts the
//!      strict divisor chains `1 = d_0 | d_1 | ... | d_{m-1} <= n`.
//!   3. **Redheffer's theorem (1977)**: `det(R_n) = M(n)`, the Mertens
//!      function — and `RH <=> |M(n)| = O(n^(1/2 + eps))`.
//!
//! The beano tower, applied: the chains, the determinant, the Mertens sums
//! and the polynomial's coefficients are EXACT (`i128`, zero drift); the
//! eigenvalues are the *measured window* — Aberth–Ehrlich in f64, a domain
//! attached, because the roots of a degree-(k+1) polynomial are generally
//! not in any cyclotomic field and pretending otherwise would be exactness
//! theater. `Elem<Root<4>>` (gauss.rs) is the crate's exact Q(i); the
//! solver's answers are not its citizens.
//!
//! Engine: Redheffer 1977; Barrett–Jarvis 1992. Ours: the exact-arithmetic
//! port and the tie to maph's own `levels_of` and `mobius`.

use crate::analysis::error::levels_of;
#[cfg(not(feature = "std"))]
use alloc::vec;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;
#[cfg(feature = "std")]
use std::vec;
#[cfg(feature = "std")]
use std::vec::Vec;

/// The strict divisor-chain counts `a_m(n)`, m = 1 ..= k+1: the exact
/// integer counts of chains `1 = d_0 | d_1 | ... | d_{m-1} <= n`.
/// The O(n log n) step `(B v)[i] = sum_{m >= 2, m i <= n} v[m i]`, seeded
/// with `v_0[1] = 0`, `v_0[i] = 1` — Pebble's stepFast, verbatim.
pub fn divisor_chains(n: usize) -> Vec<i128> {
    if n < 1 {
        return Vec::new();
    }
    let k = levels_of(n);
    let mut v: Vec<i128> = vec![0; n + 1];
    for i in 2..=n {
        v[i] = 1;
    }
    let mut chains = Vec::with_capacity(k + 1);
    for _ in 0..=k {
        chains.push(v[1]);
        let mut next = vec![0i128; n + 1];
        for i in 1..=n {
            let mut s = 0i128;
            let mut m = 2usize;
            while m * i <= n {
                s += v[m * i];
                m += 1;
            }
            next[i] = s;
        }
        v = next;
    }
    chains
}

/// The exact Redheffer determinant: `det(R_n) = 1 - sum_m (-1)^m a_m(n)`.
pub fn det_from_chains(chains: &[i128]) -> i128 {
    let mut det = 1i128;
    for (idx, c) in chains.iter().enumerate() {
        let m = idx + 1;
        det += if m % 2 == 0 { -c } else { *c };
    }
    det
}

/// The exact determinant, direct: `det(R_n)`.
pub fn redheffer_det(n: usize) -> i128 {
    det_from_chains(&divisor_chains(n))
}

/// The Möbius sieve to `n`, exclusive of zero: `mu[1..=n]`.
pub fn mobius_up_to(n: usize) -> Vec<i32> {
    let mut mu: Vec<i32> = vec![1; n + 1];
    let mut is_prime: Vec<bool> = vec![true; n + 1];
    mu[0] = 0;
    for p in 2..=n {
        if is_prime[p] {
            for multiple in (p..=n).step_by(p) {
                if multiple != p {
                    is_prime[multiple] = false;
                }
                mu[multiple] *= -1;
            }
            let sq = p.checked_mul(p);
            if let Some(sq) = sq {
                if sq <= n {
                    for multiple in (sq..=n).step_by(sq) {
                        mu[multiple] = 0;
                    }
                }
            }
        }
    }
    mu
}

/// The Mertens partial sums `M(1) ..= M(n)`, exact.
pub fn mertens_up_to(n: usize) -> Vec<i128> {
    let mu = mobius_up_to(n);
    let mut out = Vec::with_capacity(n);
    let mut acc = 0i128;
    for k in 1..=n {
        acc += mu[k] as i128;
        out.push(acc);
    }
    out
}

/// The Mertens function `M(n)`.
pub fn mertens(n: usize) -> i128 {
    match n {
        0 => 0,
        _ => *mertens_up_to(n).last().unwrap(),
    }
}

/// The count of visible pillars `(a, b) in {1..=n}^2` with `gcd(a, b) = 1`:
/// the exact Möbius sum `sum_d mu(d) floor(n/d)^2` — Euclid's orchard.
pub fn euclid_visible_count(n: usize) -> i128 {
    let mu = mobius_up_to(n);
    let mut total = 0i128;
    for d in 1..=n {
        let visible = (n / d) as i128;
        total += mu[d] as i128 * visible * visible;
    }
    total
}

/// Redheffer's theorem as a claim the tests ride: `det(R_n) = M(n)` at
/// every `n` the caller names — the two independent computations meeting.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_determinant_is_the_mertens_function() {
        for n in 1..=300 {
            let chains = divisor_chains(n);
            assert_eq!(
                chains.len(),
                levels_of(n) + 1,
                "the chain count is k + 1 at n = {n}"
            );
            if chains.len() >= 2 {
                assert_eq!(chains[1], (n - 1) as i128, "a_2(n) = n - 1 at n = {n}");
            }
            assert_eq!(det_from_chains(&chains), mertens(n), "det(R_{n}) = M({n})");
        }
    }

    #[test]
    fn the_known_mertens_values() {
        assert_eq!(mertens(10), -1);
        assert_eq!(mertens(100), 1);
        assert_eq!(mertens(1_000), 2);
    }

    #[test]
    fn euclids_orchard_counts_visibly() {
        assert_eq!(euclid_visible_count(2), 3);
        // the known density: sum mu(d) floor(n/d)^2 -> (6/pi^2) n^2
        let big = euclid_visible_count(1_000);
        let approx =
            (1_000.0f64 * 1_000.0 * 6.0 / (std::f64::consts::PI * std::f64::consts::PI)) as i128;
        assert!(
            (big - approx).abs() < 10_000,
            "the orchard density drifted: {big} vs ~{approx}"
        );
    }

    #[test]
    fn the_nontrivial_eigen_product_is_the_determinant() {
        use super::numerics::{C64, aberth_roots, poly_from_chains};
        for n in [4usize, 12, 60] {
            let chains = divisor_chains(n);
            let poly = poly_from_chains(&chains);
            let roots = aberth_roots(n, &poly, 200);
            // the eigenvalues are lambda = w + 1 (P's roots shifted); the
            // determinant is their product — the w-roots' own product is
            // P(0)'s sign, a different number entirely
            let prod: C64 = roots.iter().map(|w| *w + C64::new(1.0, 0.0)).product();
            let det = det_from_chains(&chains) as f64;
            assert!(
                (prod.re - det).abs() < 1e-6 && prod.im.abs() < 1e-6,
                "n = {n}: the eigen product drifted from det = {det}"
            );
        }
    }
}

/// The measured window: the degree-(k+1) polynomial's complex roots, by
/// Aberth–Ehrlich. Not cyclotomic — a domain attached, honestly.
// the numerics layer: the f64 transcendental core (the Aberth
// iteration's sqrt/cos/PI) — the std-locked submodule; the exact
// integer layers above stay core-only.
#[cfg(feature = "std")]
pub mod numerics {
    //! f64 complex arithmetic + Aberth–Ehrlich on the tiny degree-(k+1)
    //! polynomial. The exact layers never enter here.

    #[cfg(not(feature = "std"))]
    use alloc::vec;
    #[cfg(not(feature = "std"))]
    use alloc::vec::Vec;
    #[cfg(feature = "std")]
    use std::vec;
    #[cfg(feature = "std")]
    use std::vec::Vec;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct C64 {
        pub re: f64,
        pub im: f64,
    }

    impl C64 {
        pub const ZERO: C64 = C64 { re: 0.0, im: 0.0 };
        pub const ONE: C64 = C64 { re: 1.0, im: 0.0 };
        pub fn new(re: f64, im: f64) -> Self {
            C64 { re, im }
        }
        pub fn abs2(self) -> f64 {
            self.re * self.re + self.im * self.im
        }
    }

    impl core::ops::Add for C64 {
        type Output = C64;
        fn add(self, o: C64) -> C64 {
            C64::new(self.re + o.re, self.im + o.im)
        }
    }

    impl core::ops::Sub for C64 {
        type Output = C64;
        fn sub(self, o: C64) -> C64 {
            C64::new(self.re - o.re, self.im - o.im)
        }
    }

    impl core::ops::Mul for C64 {
        type Output = C64;
        fn mul(self, o: C64) -> C64 {
            C64::new(
                self.re * o.re - self.im * o.im,
                self.re * o.im + self.im * o.re,
            )
        }
    }

    impl core::ops::Div for C64 {
        type Output = C64;
        fn div(self, o: C64) -> C64 {
            let d = o.abs2();
            C64::new(
                (self.re * o.re + self.im * o.im) / d,
                (self.im * o.re - self.re * o.im) / d,
            )
        }
    }

    impl core::iter::Sum for C64 {
        fn sum<I: Iterator<Item = C64>>(iter: I) -> C64 {
            iter.fold(C64::ZERO, |a, b| a + b)
        }
    }

    impl core::iter::Product for C64 {
        fn product<I: Iterator<Item = C64>>(iter: I) -> C64 {
            iter.fold(C64::ONE, |a, b| a * b)
        }
    }

    /// The monic polynomial whose roots are R_n's nontrivial eigenvalues
    /// shifted by -1: `P(w) = w^d - sum_m a_m w^(d-m)`, coefficients
    /// lowest-first with the leading 1.
    pub fn poly_from_chains(chains: &[i128]) -> Vec<f64> {
        let mut poly = vec![1.0f64];
        for c in chains {
            poly.push(-(*c as f64));
        }
        poly
    }

    /// Horner's rule, value and derivative together.
    fn eval_and_deriv(poly: &[f64], z: C64) -> (C64, C64) {
        let mut p = C64::ZERO;
        let mut dp = C64::ZERO;
        for c in poly {
            dp = dp * z + p;
            p = p * z + C64::new(*c, 0.0);
        }
        (p, dp)
    }

    /// Aberth–Ehrlich: simultaneous root finding, the standard correction
    /// `newton / (1 - newton * repel)`. The initial circle rides the
    /// asymmetric phase offset Pebble used (0.13 turns).
    pub fn aberth_roots(n: usize, poly: &[f64], iters: usize) -> Vec<C64> {
        let deg = poly.len() - 1;
        if deg == 0 {
            return Vec::new();
        }
        let _ = poly;
        let _ = poly;
        let r0 = 1.5f64.max((n as f64).sqrt() * 0.7);
        let mut roots: Vec<C64> = (0..deg)
            .map(|j| {
                let theta = 2.0 * std::f64::consts::PI * (j as f64 + 0.13) / deg as f64;
                C64::new(r0 * theta.cos(), r0 * theta.sin())
            })
            .collect();
        for _ in 0..iters {
            let mut moved = false;
            let new_roots: Vec<C64> = (0..deg)
                .map(|i| {
                    let z = roots[i];
                    let (pz, dpz) = eval_and_deriv(poly, z);
                    if pz.abs2() < 1e-28 || dpz.abs2() < 1e-36 {
                        return z;
                    }
                    let newton = pz / dpz;
                    let repel: C64 = (0..deg)
                        .filter(|&j| j != i)
                        .map(|j| C64::new(1.0, 0.0) / (z - roots[j]))
                        .sum();
                    let corr = newton / (C64::new(1.0, 0.0) - newton * repel);
                    let nz = z - corr;
                    moved = moved || corr.abs2() > 1e-24;
                    nz
                })
                .collect();
            roots = new_roots;
            if !moved {
                break;
            }
            let _ = moved;
        }
        roots
    }
}
