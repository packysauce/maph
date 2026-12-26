//! The ring-agnostic exact Fourier core — the port of Pebble.Fourier's
//! minimal interface into maph. Werner-Wolf 2001 read the Bell-correlation
//! structure as a Fourier transform over the outcome group; this module is
//! that view, exact over any carrier ring, for the periodic-table thread's
//! certification-grade fingerprints (T4) and the coprime hologram's CRT
//! split (T11).
//!
//! Two laws only — `w^n == 1` and the orthogonality of the powers — and ONE
//! implementation serves every base. The carriers are the crate's own
//! [`crate::number::ring::Ring`] contract (the matrix algebra's minimal
//! entries: `const ZERO/ONE` plus `plus/minus/times`, deliberately no
//! arithmetic tower), which the DFT never exceeds — it never subtracts.
//! The idft needs no ring inversion: `w^{-1} = w^{n-1}`.

use crate::number::ring::Ring;

/// Binary exponentiation over any [`Ring`] — the transform's only power need.
pub fn pow<R: Ring>(base: R, e: u32) -> R {
    if e == 0 {
        return R::ONE;
    }
    let mut base = base;
    let mut out = R::ONE;
    let mut e = e;
    while e > 0 {
        if e & 1 == 1 {
            out = out.times(base);
        }
        base = base.times(base);
        e >>= 1;
    }
    out
}

/// The root check, at the boundary: `w^n == 1` and the orthogonality
/// `Σ_j w^{kj} == 0` for every `k` in `1..n-1`. The two laws the transform
/// needs, verified once here — and both load-bearing: a root of the wrong
/// order satisfies the first law whenever its order divides n, and is caught
/// only by the second.
pub fn check_root<R: Ring>(n: usize, w: R) -> Result<R, String> {
    if n == 0 {
        return Err("transform length n must be >= 1".to_string());
    }
    if pow(w, n as u32) != R::ONE {
        return Err(format!("root fails w^{n} == 1"));
    }
    for k in 1..n {
        let mut s = R::ZERO;
        for j in 0..n {
            s = s.plus(pow(w, ((k * j) % n) as u32));
        }
        if !s.is_zero() {
            return Err(format!("orthogonality failed at frequency k={k}"));
        }
    }
    Ok(w)
}

/// The exact DFT: `X[k] = Σ_j x[j]·w^{kj}`, O(n²), no approximation.
pub fn dft_raw<R: Ring>(n: usize, w: R, xs: &[R]) -> Vec<R> {
    let pows: Vec<R> = (0..n).map(|i| pow(w, i as u32)).collect();
    (0..n)
        .map(|k| {
            let mut s = R::ZERO;
            for (j, x) in xs.iter().enumerate() {
                s = s.plus(x.times(pows[(k * j) % n]));
            }
            s
        })
        .collect()
}

/// The unnormalized inverse: `idft_raw n w (dft_raw n w xs) == n·xs` —
/// `w^{-1} = w^{n-1}`, no ring inversion needed.
pub fn idft_raw<R: Ring>(n: usize, w: R, xs: &[R]) -> Vec<R> {
    dft_raw(n, pow(w, (n - 1) as u32), xs)
}

/// Exact division by the transform size — a separate trait from [`Ring`] so
/// rings without division still run [`dft_raw`] (the Haskell original's
/// `DivN` split, kept).
pub trait DivN: Ring {
    fn div_by_n(n: usize, x: Self) -> Option<Self>;
}

/// The circular convolution theorem, exact and normalized:
/// `dft(a ⊛ b) = dft(a)·dft(b)` — gated on [`DivN`] because the inverse DFT
/// must divide by `n`.
pub fn circ_conv<R: DivN>(n: usize, w: R, a: &[R], b: &[R]) -> Vec<R> {
    let da = dft_raw(n, w, a);
    let db = dft_raw(n, w, b);
    let ab: Vec<R> = (0..n).map(|k| da[k].times(db[k])).collect();
    dft_raw(n, pow(w, (n - 1) as u32), &ab)
        .into_iter()
        .map(|x| R::div_by_n(n, x).expect("n invertible in the DivN ring"))
        .collect()
}

/// The number-theoretic transform's base: `Z/pZ`, the modulus carried by the
/// type — `KnownNat` in the Haskell original, `const` here — because the
/// ring's constants must know `p` without state. The `p ≡ 1 mod n` fields
/// carry primitive `n`-th roots.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ModP<const P: u64>(pub u64);

impl<const P: u64> ModP<P> {
    pub fn new(val: u64) -> Self {
        ModP(val % P)
    }
}

impl<const P: u64> Ring for ModP<P> {
    const ZERO: Self = ModP(0);
    const ONE: Self = ModP(1);

    fn plus(self, other: Self) -> Self {
        ModP((self.0 + other.0) % P)
    }

    fn minus(self, other: Self) -> Self {
        ModP((P + self.0 - (other.0 % P)) % P)
    }

    fn times(self, other: Self) -> Self {
        ModP(((self.0 as u128 * other.0 as u128) % P as u128) as u64)
    }

    fn is_zero(self) -> bool {
        self.0 == 0
    }
}

/// Over a prime field the division is Fermat's little theorem: n^{p−2} mod p.
impl<const P: u64> DivN for ModP<P> {
    fn div_by_n(n: usize, x: Self) -> Option<Self> {
        // n invertible mod the prime P whenever gcd(n, P) == 1; the small
        // transform sizes against big primes make this the only case used
        if P % (n as u64) == 0 {
            return None;
        }
        let nf = ModP::new(n as u64);
        Some(x.times(pow(nf, (P - 2) as u32)))
    }
}

/// The wide integers as a Fourier carrier — the forward transform runs
/// without division at any size; the invertible round-trip needs a root of
/// unity, and over Z only ±1 qualify (so n = 2, w = −1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Wide(pub i128);

impl Ring for Wide {
    const ZERO: Self = Wide(0);
    const ONE: Self = Wide(1);

    fn plus(self, other: Self) -> Self {
        Wide(self.0 + other.0)
    }

    fn minus(self, other: Self) -> Self {
        Wide(self.0 - other.0)
    }

    fn times(self, other: Self) -> Self {
        Wide(self.0 * other.0)
    }

    fn is_zero(self) -> bool {
        self.0 == 0
    }
}
