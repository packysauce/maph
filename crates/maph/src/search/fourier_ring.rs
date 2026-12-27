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

// ---- the generic zeta_N <-> zeta_M resampler (Pebble.Mace's Zeta core) ----
//
// Why lcm (not gcd): every N-th root zeta_N = zeta_L^(L/N) AND every M-th
// root zeta_M = zeta_L^(L/M) live side-by-side in the ONE exact field
// Q(zeta_L), L = lcm(N, M). gcd(N, M) is the number of points where the two
// circles physically overlap. The carrier ring needs only a primitive
// L-th root `wL` and DivN (characteristic zero always divides).

/// Shift an `n`-point signal by `steps / l` of a full turn (`n | l`), inside
/// any ring carrying a primitive `l`-th root `wl`: the modes ride
/// `dft(n, wL^(l/n))`, mode `k` is multiplied by `wl^(-k*steps)`, and the
/// unnormalized inverse comes home divided by `n`. The sign convention
/// matches `dft_raw`'s `w^(k*j)`: `steps = +1` evaluates the trigonometric
/// polynomial at `x = j/n + 1/l`.
pub fn shift_in_lcm<R: DivN>(n: usize, l: usize, wl: R, steps: i64, sig: &[R]) -> Vec<R> {
    assert!(n > 0 && l % n == 0, "shift_in_lcm needs n | l, n > 0");
    assert!(
        l <= u32::MAX as usize,
        "the exponent arithmetic is u32-wide"
    );
    let stride = (l / n) as u32;
    let wn = pow(wl, stride);
    let modes = dft_raw(n, wn, sig);
    let shifted: Vec<R> = modes
        .iter()
        .enumerate()
        .map(|(k, m)| {
            let e = ((-(k as i64) * steps).rem_euclid(l as i64)) as u32;
            m.times(pow(wl, e))
        })
        .collect();
    idft_raw(n, wn, &shifted)
        .into_iter()
        .map(|x| R::div_by_n(n, x).expect("DivN ring: n divides"))
        .collect()
}

/// Lift an `n`-point signal onto the `l`-point common circle (`n | l`),
/// evaluating the exact trigonometric polynomial at every slot. The
/// original samples sit untouched at indices `0, l/n, 2(l/n), ...`.
pub fn resample_to_lcm<R: DivN>(n: usize, l: usize, wl: R, sig: &[R]) -> Vec<R> {
    assert!(n > 0 && l % n == 0, "resample_to_lcm needs n | l, n > 0");
    let stride = l / n;
    let cosets: Vec<Vec<R>> = (0..stride)
        .map(|r| shift_in_lcm(n, l, wl, r as i64, sig))
        .collect();
    (0..l)
        .map(|idx| cosets[idx % stride][idx / stride])
        .collect()
}

/// Resample an `n`-point signal onto an `m`-point circle through the common
/// home `l` (`n | l`, `m | l`): lossless when `n <= m`; exact aliasing when
/// `n > m` — the high mode `k` folds cleanly onto `k mod m`.
pub fn resample_n_to_m<R: DivN>(n: usize, m: usize, l: usize, wl: R, sig: &[R]) -> Vec<R> {
    assert!(
        n > 0 && m > 0 && l % n == 0 && l % m == 0,
        "resample_n_to_m needs n | l and m | l"
    );
    let on_l = resample_to_lcm(n, l, wl, sig);
    let step_m = l / m;
    (0..m).map(|j| on_l[j * step_m]).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::number::frac::Frac;
    use crate::search::cyclo::Cyclo;

    /// The constant cyclotomic: the rational `v` carried in Q(zeta_N).
    fn rat<const N: usize>(num: i128, den: i128) -> Cyclo<N> {
        let mut c = [Frac::ZERO; crate::search::cyclo::MAX_PHI];
        c[0] = Frac::new(num, den);
        Cyclo { coeffs: c }
    }

    /// The k-th mode basis element: the signal whose DFT is 1 at k, 0
    /// elsewhere — `f[j] = w^(-k*j)`, since `dft_raw` rides `w^(+kj)`.
    fn mode<const N: usize>(n: usize, w: Cyclo<N>, k: usize) -> Vec<Cyclo<N>> {
        let e = (n - k % n) % n;
        (0..n).map(|j| pow(w, ((e * j) % n) as u32)).collect()
    }

    #[test]
    fn the_typed_face_matches_the_engine() {
        // the impl inventory is the divisibility proof: 4 -> 8 @ 8 exists,
        // and the trait's output agrees with the runtime engine
        let w8 = Cyclo::<8>::root();
        let sig = Signal::<4, Cyclo<8>>(vec![rat(1, 1), rat(2, 1), rat(-1, 1), rat(0, 1)]);
        let out: Signal<8, Cyclo<8>> = sig.resample(w8);
        assert_eq!(out.0.len(), 8);
        assert_eq!(out.0[0], sig.0[0], "the compass slot sat untouched");
        assert_eq!(out.0[2], sig.0[1], "the compass slot sat untouched");
        // the rung lift the census wants: 3 -> 4 @ 12 exists as an impl
        let w12 = Cyclo::<12>::root();
        let tri = Signal::<3, Cyclo<12>>(vec![rat(1, 1), rat(4, 1), rat(-2, 1)]);
        let quad: Signal<4, Cyclo<12>> = tri.resample(w12);
        assert_eq!(quad.0.len(), 4);
        assert_eq!(quad.0[0], tri.0[0], "slot 0 is an original sample");
        // the roundtrip is the exactness claim: 3 -> 4 -> 3 recovers the
        // triangle (the subsample's slots 0,3,6,9 of the lift include two
        // interpolants; the way home rides them all)
        let back: Signal<3, Cyclo<12>> = quad.resample(w12);
        assert_eq!(back.0, tri.0, "3 -> 4 -> 3 @ 12 is lossless");
    }
    #[test]
    fn zeta8_squared_is_the_fourth_root_and_the_real_part_squares_to_two() {
        let z8 = Cyclo::<8>::root();
        // zeta_8^2 = i: the coefficient of zeta^2 is exactly 1
        let sq = z8 * z8;
        let expected = {
            let mut c = [Frac::ZERO; crate::search::cyclo::MAX_PHI];
            c[2] = Frac::one();
            Cyclo::<8> { coeffs: c }
        };
        assert_eq!(sq, expected, "zeta_8^2 is i, exactly");
        // (zeta_8 + zeta_8^-1)^2 == 2: the compass sum's square is the rational two
        let part = z8 + pow(z8, 7);
        assert_eq!(part * part, rat::<8>(2, 1), "(z+z^-1)^2 = 2, exactly");
    }

    #[test]
    fn refine_4_to_8_is_lossless_and_the_diagonals_are_exact() {
        let w8 = Cyclo::<8>::root();
        // an honest rational 4-point signal
        let sig4: Vec<Cyclo<8>> = vec![rat(1, 1), rat(2, 1), rat(-1, 1), rat(0, 1)];
        let sig8 = resample_n_to_m(4, 8, 8, w8, &sig4);
        assert_eq!(sig8.len(), 8);
        // the compass samples sit untouched at even slots
        for j in 0..4 {
            assert_eq!(sig8[2 * j], sig4[j], "the compass slot {j} moved");
        }
        // subsampling back recovers the signal exactly (8 -> 4, modes 4..7 zero)
        let back = resample_n_to_m(8, 4, 8, w8, &sig8);
        assert_eq!(back, sig4, "the 4->8->4 roundtrip is lossless");
    }

    #[test]
    fn eight_half_step_shifts_return_cleanly() {
        let w8 = Cyclo::<8>::root();
        let sig4: Vec<Cyclo<8>> = vec![rat(3, 1), rat(-2, 1), rat(1, 1), rat(0, 1)];
        let mut cur = sig4.clone();
        for _ in 0..8 {
            cur = shift_in_lcm(4, 8, w8, 1, &cur);
        }
        assert_eq!(cur, sig4, "eight half-step shifts are the identity");
    }

    #[test]
    fn square_to_hexagon_to_square_is_lossless_in_q_zeta_12() {
        let w12 = Cyclo::<12>::root();
        let sig4: Vec<Cyclo<12>> = vec![rat(1, 1), rat(0, 1), rat(-3, 1), rat(2, 1)];
        let sig6 = resample_n_to_m(4, 6, 12, w12, &sig4);
        assert_eq!(sig6.len(), 6);
        let back = resample_n_to_m(6, 4, 12, w12, &sig6);
        assert_eq!(back, sig4, "4->6->4 in Q(zeta_12) is lossless");
    }

    #[test]
    fn hexagon_to_square_aliases_mode_4_onto_mode_0() {
        let w12 = Cyclo::<12>::root();
        // a pure mode-4 signal on Z_6
        let w6 = pow(w12, 2); // zeta_12^2 = zeta_6
        let sig6 = mode(6, w6, 4);
        let sig4 = resample_n_to_m(6, 4, 12, w12, &sig6);
        // the aliased spectrum is pure DC on Z_4
        let w4 = pow(w12, 3); // zeta_12^3 = zeta_4
        let spec = dft_raw(4, w4, &sig4);
        for (k, s) in spec.iter().enumerate() {
            let zero = s.is_zero();
            if k == 0 {
                assert!(!zero, "mode 4 folded onto mode 0: the DC line must be lit");
            } else {
                assert!(zero, "mode {k} must be dark after the fold");
            }
        }
    }

    #[test]
    fn triangle_to_pentagon_roundtrips_in_q_zeta_15() {
        let w15 = Cyclo::<15>::root();
        let sig3: Vec<Cyclo<15>> = vec![rat(1, 1), rat(4, 1), rat(-2, 1)];
        let sig5 = resample_n_to_m(3, 5, 15, w15, &sig3);
        assert_eq!(sig5.len(), 5);
        let back = resample_n_to_m(5, 3, 15, w15, &sig5);
        assert_eq!(back, sig3, "3->5->3 in Q(zeta_15) is lossless");
    }
}

// ---- the typed face: the bounds live on the impls, not on the trait ----
//
// Rust cannot say `where L % N == 0` in a where-clause, so the divisibility
// travels a different road: the resampler is a trait implemented per
// (N, M, L) triple, and each impl carries a `const` assertion that the
// compiler itself evaluates — a triple that violates the math fails the
// BUILD, not the run. A transition with no impl is unrepresentable.

/// An `N`-point signal over the ring `R` — the point count is the type.
#[derive(Clone, Debug, PartialEq)]
pub struct Signal<const N: usize, R: Ring>(pub Vec<R>);

/// The resampler through the common home `L`. The beano tower, applied to
/// resampling: the runtime engine below is the *measured window* (it runs
/// and refuses on any pair); the typed impls are the *proved layer* — each
/// carries a const block the compiler itself evaluates, so a triple that
/// violates `N | L` or `M | L` fails the BUILD, not the run; and a
/// transition with no impl is the *refusal* — unrepresentable, not asserted.
pub trait Resample<const M: usize, const L: usize, R: DivN> {
    fn resample(&self, wl: R) -> Signal<M, R>;
}

/// One impl per valid (N, M, L) triple; the const block is the proof.
macro_rules! resample_impl {
    ($n:literal -> $m:literal @ $l:literal) => {
        impl<R: DivN> Resample<$m, $l, R> for Signal<$n, R> {
            fn resample(&self, wl: R) -> Signal<$m, R> {
                const _: () = {
                    assert!($l % $n == 0, "the home must be a multiple of N");
                    assert!($l % $m == 0, "the home must be a multiple of M");
                };
                Signal(resample_n_to_m($n, $m, $l, wl, &self.0))
            }
        }
    };
}

// The impl inventory — the pairs the crate's math names. The carrier's
// MAX_PHI caps the homes: phi(L) <= 8, so 6->7 @ 42 (phi 12) has no impl
// and needs a wider carrier before it can exist at all.
resample_impl!(4 -> 8 @ 8);
resample_impl!(8 -> 4 @ 8);
resample_impl!(4 -> 6 @ 12);
resample_impl!(6 -> 4 @ 12);
resample_impl!(3 -> 5 @ 15);
resample_impl!(5 -> 3 @ 15);
resample_impl!(2 -> 3 @ 6);
resample_impl!(3 -> 4 @ 12);
resample_impl!(4 -> 3 @ 12);
resample_impl!(4 -> 5 @ 20);
resample_impl!(5 -> 6 @ 30);
