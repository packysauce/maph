//! The ring-agnostic exact Fourier core — the port of Pebble.Fourier's
//! minimal interface into maph. Werner-Wolf 2001 read the Bell-correlation
//! structure as a Fourier transform over the outcome group; this module is
//! that view, exact over any carrier ring, for the periodic-table thread's
//! certification-grade fingerprints (T4) and the coprime hologram's CRT
//! split (T11).
//!
//! Two laws only — `w^n == 1` and the orthogonality of the powers — and ONE
//! implementation serves every base. The idft needs no ring inversion:
//! `w^{-1} = w^{n-1}`.

/// Any ring with 0, 1, +, −, × and integer entry — the minimal Fourier carrier.
pub trait Ring: Copy + PartialEq {
    fn r_zero() -> Self;
    fn r_one() -> Self;
    fn r_add(self, other: Self) -> Self;
    fn r_neg(self) -> Self;
    fn r_mul(self, other: Self) -> Self;
    fn r_from_int(n: i64) -> Self;

    fn r_sub(self, other: Self) -> Self {
        self.r_add(other.r_neg())
    }

    /// Binary exponentiation in any ring.
    fn r_pow(&self, e: u32) -> Self {
        if e == 0 {
            return Self::r_one();
        }
        let mut base = *self;
        let mut out = Self::r_one();
        let mut e = e;
        while e > 0 {
            if e & 1 == 1 {
                out = out.r_mul(base);
            }
            base = base.r_mul(base);
            e >>= 1;
        }
        out
    }
}

/// The root check, at the boundary: `w^n == 1` and the orthogonality
/// `Σ_j w^{kj} == 0` for every `k` in `1..n-1`. The two laws the transform
/// needs, verified once here.
pub fn check_root<R: Ring>(n: usize, w: R) -> Result<R, String> {
    if n == 0 {
        return Err("transform length n must be >= 1".to_string());
    }
    if w.r_pow(n as u32) != R::r_one() {
        return Err(format!("root fails w^{n} == 1"));
    }
    for k in 1..n {
        let mut s = R::r_zero();
        for j in 0..n {
            s = s.r_add(w.r_pow(((k * j) % n) as u32));
        }
        if s != R::r_zero() {
            return Err(format!("orthogonality failed at frequency k={k}"));
        }
    }
    Ok(w)
}

/// The exact DFT: `X[k] = Σ_j x[j]·w^{kj}`, O(n²), no approximation.
pub fn dft_raw<R: Ring>(n: usize, w: R, xs: &[R]) -> Vec<R> {
    let pows: Vec<R> = (0..n).map(|i| w.r_pow(i as u32)).collect();
    (0..n)
        .map(|k| {
            let mut s = R::r_zero();
            for (j, x) in xs.iter().enumerate() {
                s = s.r_add(x.r_mul(pows[(k * j) % n]));
            }
            s
        })
        .collect()
}

/// The unnormalized inverse: `idft_raw n w (dft_raw n w xs) == n·xs` —
/// `w^{-1} = w^{n-1}`, no ring inversion needed.
pub fn idft_raw<R: Ring>(n: usize, w: R, xs: &[R]) -> Vec<R> {
    dft_raw(n, w.r_pow((n - 1) as u32), xs)
}

/// Exact division by the transform size — a separate trait from [`Ring`] so
/// rings like [`Integer`] still run [`dft_raw`] and the Walsh family without
/// any division (the Haskell original's `DivN` split, kept).
pub trait DivN: Ring {
    fn div_by_n(n: usize, x: Self) -> Option<Self>;
}

/// The circular convolution theorem, exact and normalized:
/// `dft(a ⊛ b) = dft(a)·dft(b)` — gated on [`DivN`] because the inverse DFT
/// must divide by `n`.
pub fn circ_conv<R: DivN>(n: usize, w: R, a: &[R], b: &[R]) -> Vec<R> {
    let da = dft_raw(n, w, a);
    let db = dft_raw(n, w, b);
    let ab: Vec<R> = (0..n).map(|k| da[k].r_mul(db[k])).collect();
    dft_raw(n, w.r_pow((n - 1) as u32), &ab)
        .into_iter()
        .map(|x| R::div_by_n(n, x).expect("n invertible in the DivN ring"))
        .collect()
}

/// Over a prime field the division is Fermat's little theorem: n^{p−2} mod p.
impl<const P: u64> DivN for ModP<P> {
    fn div_by_n(n: usize, x: Self) -> Option<Self> {
        // n invertible mod the prime P whenever gcd(n, P) == 1; the small
        // transform sizes against big primes make this the only case used
        if (P % (n as u64)) == 0 {
            return None;
        }
        Some(x.r_mul(ModP::r_from_int(n as i64).r_pow((P - 2) as u32)))
    }
}

/// The integers as a Fourier carrier — `dft_raw` and the Walsh-Hadamard
/// family run without any division.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Integer(pub i128);

impl Ring for Integer {
    fn r_zero() -> Self {
        Integer(0)
    }
    fn r_one() -> Self {
        Integer(1)
    }
    fn r_add(self, other: Self) -> Self {
        Integer(self.0 + other.0)
    }
    fn r_neg(self) -> Self {
        Integer(-self.0)
    }
    fn r_mul(self, other: Self) -> Self {
        Integer(self.0 * other.0)
    }
    fn r_from_int(n: i64) -> Self {
        Integer(n as i128)
    }
}

/// The number-theoretic transform's base: `Z/pZ`, the modulus carried by the
/// type — `KnownNat` in the Haskell original, `const` here — because the
/// ring's constants (`r_zero`, `r_one`) must know `p` without state. The
/// `p ≡ 1 mod n` fields carry primitive `n`-th roots.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ModP<const P: u64>(pub u64);

impl<const P: u64> ModP<P> {
    pub fn new(val: u64) -> Self {
        ModP(val % P)
    }
}

impl<const P: u64> Ring for ModP<P> {
    fn r_zero() -> Self {
        ModP(0)
    }
    fn r_one() -> Self {
        ModP(1)
    }
    fn r_add(self, other: Self) -> Self {
        ModP((self.0 + other.0) % P)
    }
    fn r_neg(self) -> Self {
        ModP((P - self.0) % P)
    }
    fn r_mul(self, other: Self) -> Self {
        ModP(((self.0 as u128 * other.0 as u128) % P as u128) as u64)
    }
    fn r_from_int(n: i64) -> Self {
        let v = if n < 0 {
            (P - (n.unsigned_abs() % P)) % P
        } else {
            (n as u64) % P
        };
        ModP(v)
    }
}
