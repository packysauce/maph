//! The sampler hill: can the peaked Shor distribution be sampled from the
//! small registers (presence, log-phase, log-magnitude)?
//!
//! The known exact procedures all cost the coset size `J` (or `M`):
//!   * direct sum: O(M);
//!   * rejection from uniform with the exact weights, envelope `J²`:
//!     expected proposals `M·J² / Σ|F|² = M·J²/(M·J) = J` — the coset size;
//!   * "if you knew r" rounding sampler (s uniform in Z/r, k = round(sM/r)) —
//!     cheap, but it is *not* the distribution.
//!
//! The experiment: compare the rounding sampler with the exact distribution,
//! exactly in `Z[ζ_M]` for the discrete facts and in f64 only for the total
//! variation number:
//!
//!   * Parseval, exact: `Σ_k |F(k)|² = M·J` (a rational integer);
//!   * the rounding sampler zeroes coefficients that the exact distribution
//!     has strictly positive (e.g. M=8 r=3: it puts mass only on {0,3,5}, while
//!     `|F(1)|² = 3−2√2 > 0`, and the exact ring sum over its zero set,
//!     `2(3−2√2) + 3 = 9−4√2`, is nonzero — mass the sampler *cannot* move);
//!   * rejection costs exactly `J` proposals per sample (the same
//!     identity rearranged);
//!   * TV(rounding, exact) ≈ 0.15–0.20 across the small cases measured.
//!
//! Verdict recorded here: the three log registers hold the *values* but not a
//! sampler; the exact sampler's cost is `J`, the coset size — so sampling
//! `k` without touching the M frequencies is still the open hill.

use maph::gauss::{Elem, Root};
use std::f64::consts::PI;

fn coset<const M: usize>(k: usize, r: usize) -> Elem<Root<M>> {
    let mut acc = Elem::<Root<M>>::zero();
    let mut x = 0usize;
    while x < M {
        acc = acc.add(&Elem::<Root<M>>::root((x * k) % M));
        x += r;
    }
    acc
}

fn sq<const M: usize>(k: usize, r: usize) -> Elem<Root<M>> {
    let f = coset::<M>(k, r);
    f.conjugate().multiply(&f)
}

/// Evaluate a real element of `Z[ζ_M]` (M a power of two, degree M/2) as f64.
fn value<const M: usize>(e: &Elem<Root<M>>) -> f64 {
    let d = M / 2;
    (0..d)
        .map(|k| e.coefficient(k) as f64 * (2.0 * PI * k as f64 / M as f64).cos())
        .sum()
}

fn check<const M: usize>(r: usize) {
    let j = (0..M).filter(|x| x % r == 0).count();
    // exact Parseval: Σ_k |F(k)|² = M·J
    let mut total = Elem::<Root<M>>::zero();
    for k in 0..M {
        total = total.add(&sq::<M>(k, r));
    }
    assert_eq!(
        total.as_rational(),
        Some((M * j) as i64),
        "M={M} r={r}: Parseval"
    );

    // the rounding sampler: s uniform in Z/r, k = round(sM/r)
    let mut counts = vec![0i64; M];
    for s in 0..r {
        let k = (2 * s * M + r) / (2 * r);
        counts[k.min(M - 1)] += 1;
    }

    // its support is strictly smaller than the exact support, and the exact
    // ring mass it zeroes is nonzero
    let mut off = Elem::<Root<M>>::zero();
    let mut zeroed_positive = 0u32;
    for k in 0..M {
        if counts[k] == 0 {
            let s = sq::<M>(k, r);
            if s != Elem::<Root<M>>::zero() {
                zeroed_positive += 1;
            }
            off = off.add(&s);
        }
    }
    if zeroed_positive > 0 {
        assert!(
            off != Elem::<Root<M>>::zero(),
            "M={M} r={r}: the zeroed mass must be nonzero when some positive coefficient is zeroed"
        );
    } else {
        // support coincides (the r near M cases): the weights still differ —
        // the TV band below is the witness
        assert!((0..M).all(|k| counts[k] > 0 || sq::<M>(k, r) == Elem::<Root<M>>::zero()));
    }

    // total variation, measured
    let denom = (M * j) as f64;
    let tv: f64 = 0.5
        * (0..M)
            .map(|k| (value(&sq::<M>(k, r)) / denom - counts[k] as f64 / r as f64).abs())
            .sum::<f64>();
    assert!(
        tv > 0.1 && tv < 0.3,
        "M={M} r={r}: TV {tv} out of the measured band"
    );
    println!(
        "M={M} r={r} J={j} rounding-sampler TV={tv:.4} (zeroed {zeroed_positive} positive coefficients)"
    );

    // the rejection-cost identity: acceptance 1/J
    let accept = (0..M)
        .map(|k| value(&sq::<M>(k, r)) / (j * j) as f64)
        .sum::<f64>()
        / M as f64;
    assert!(
        (accept - 1.0 / j as f64).abs() < 1e-12,
        "M={M} r={r}: acceptance must be 1/J"
    );
}

#[test]
fn the_rounding_sampler_is_not_the_distribution_and_rejection_costs_j() {
    for r in [3usize, 5, 6, 7] {
        check::<8>(r);
    }
    for r in [3usize, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15] {
        check::<16>(r);
    }
}
