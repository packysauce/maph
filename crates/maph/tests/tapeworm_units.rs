//! The Fourier magnitudes of a Shor coset are **units times a power of two**.
//!
//! Last file left the √2 magnitudes as the thing the "presence + phase" digit
//! set cannot hold. This file asks *how big* they are: the real subfield of
//! `Q(ζ_M)` has units, and the coset spectrum's squared magnitudes turn out
//! to be **2-units** — an element of the form `2^a · (unit)` — everywhere
//! except the aligned (subgroup) frequencies, where the coefficient is the
//! plain integer `J²` (`J` = the number of coset elements).
//!
//! Measurement: in `Z[ζ_M]` (exact integer arithmetic, basis `ζ^0..ζ^{M/2−1}`
//! with `ζ^{M/2} = −1`), for every `r` and `k` at M = 8 and M = 16:
//!
//!   * `F(k) = 0` → skipped;
//!   * `M | rk` (aligned) → `|F(k)|² = J²` rational;
//!   * otherwise `Norm(|F(k)|²)` is a power of two.
//!
//! (The same census at M = 32 was run in the scratch oracle: every non-aligned
//! squared magnitude again has norm a power of two.)
//!
//! What that means for the state: the magnitude's *log* is a lattice vector
//! too — `log|F| = a·log 2 + (unit log)` — the mirror image of the
//! log-phase. The "complex binary" state gains a third small register: the
//! 2-adic log of the magnitude, with the unit part in the real subfield.
//! Not yet: whether the 2-adic log alone (ignoring the unit) is enough to
//! sample.

fn mul(a: &[i128], b: &[i128]) -> Vec<i128> {
    let d = a.len();
    let mut r = vec![0i128; 2 * d - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            r[i + j] += x * y;
        }
    }
    for k in ((d)..(2 * d - 1)).rev() {
        let c = r[k];
        r[k - d] -= c;
        r[k] = 0;
    }
    r.truncate(d);
    r
}

fn add(a: &[i128], b: &[i128]) -> Vec<i128> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

/// `σ_a`: `ζ → ζ^a` (pow k ↦ (k·a) mod M, reduced by ζ^{M/2} = −1).
fn galois(a: &[i128], aa: usize, m: usize) -> Vec<i128> {
    let d = a.len();
    let mut out = vec![0i128; d];
    for k in 0..d {
        let e = (k * aa) % m;
        if e < d {
            out[e] += a[k];
        } else {
            out[e - d] -= a[k];
        }
    }
    out
}

fn conj(a: &[i128], m: usize) -> Vec<i128> {
    galois(a, m - 1, m)
}

fn zpow(e: usize, m: usize) -> Vec<i128> {
    let d = m / 2;
    let e = e % m;
    let mut v = vec![0i128; d];
    if e < d {
        v[e] = 1;
    } else {
        v[e - d] = -1;
    }
    v
}

fn coset_sum(k: usize, r: usize, m: usize) -> Vec<i128> {
    let mut acc = vec![0i128; m / 2];
    let mut x = 0usize;
    while x < m {
        acc = add(&acc, &zpow((x * k) % m, m));
        x += r;
    }
    acc
}

/// The field norm: `Π_{a odd} σ_a(x)` (M even: the Galois group is the odd a).
fn norm(a: &[i128], m: usize) -> i128 {
    let d = m / 2;
    let mut prod = vec![0i128; d];
    prod[0] = 1;
    let mut aa = 1usize;
    while aa < m {
        prod = mul(&prod, &galois(a, aa, m));
        aa += 2;
    }
    assert!(
        prod[1..].iter().all(|&v| v == 0),
        "the norm of a rational element must be rational"
    );
    prod[0]
}

#[test]
fn the_spectrum_of_a_shor_coset_is_2_units() {
    for m in [8usize, 16] {
        for r in 1..m {
            let j = (0..m).filter(|x| x % r == 0).count() as i128;
            for k in 0..m {
                let f = coset_sum(k, r, m);
                let sq = mul(&f, &conj(&f, m));
                if sq.iter().all(|&v| v == 0) {
                    continue;
                }
                if (r * k) % m == 0 {
                    // the aligned (subgroup) frequency: F = J, a plain integer
                    assert_eq!(sq[0], j * j, "m={m} r={r} k={k}: aligned value is J²");
                    assert!(sq[1..].iter().all(|&v| v == 0));
                } else {
                    let nm = norm(&sq, m).abs();
                    assert!(
                        nm > 0 && (nm as u128).is_power_of_two(),
                        "m={m} r={r} k={k}: norm {nm} is not a power of two"
                    );
                }
            }
        }
    }
}
