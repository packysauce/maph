//! The QFT kernel in `Z[ζ_M]` — the Fourier matrix, the coset transform, the
//! winding, the flux.
//!
//! Search terms: qft, quantum fourier transform, shor, coset, cyclotomic,
//! phase ladder, winding, flux quantum, fourier matrix.
//!
//! The kernel is `F[x][y] = ζ_M^{xy} ∈ Z[ζ_M]` (a struct of `i64`
//! coefficients, [`crate::gauss::Elem<Root<M, C>, C>`]). Every function here is a
//! `const fn` over that ring, so each law below is evaluated by the compiler
//! and the last block is the receipt. This is the ring-specific twin of the
//! ring-agnostic core in [`crate::search::fourier_ring`]: that one runs the DFT
//! over any [`crate::number::ring::Ring`]; this one is the cyclotomic
//! instance, where the closed forms and the magnitudes are exact.

use crate::number::frac::Frac;
use crate::number::poly;
use crate::search::ternary::Trit;
use crate::structure::gauss::{Elem, Root};

/// The packed width for order `M` (a power of two, `M ≥ 8`): `ceiling_needed(M)`.
/// Use it as the `C` in `Elem<Root<M, C>, C>` when the default `512` is waste.
pub const fn packed_width(m: usize) -> usize {
    crate::structure::gauss::ceiling_needed(m)
}

/// The Fourier kernel entry `F[x][y] = ζ_M^{x·y}`.
pub const fn entry<const M: usize, const C: usize>(x: usize, y: usize) -> Elem<Root<M, C>, C> {
    Elem::<Root<M, C>, C>::root((x * y) % M)
}

/// The number of elements of the coset `x ≡ x0 (mod r)` inside `0..M`.
///
/// `r` must be nonzero; a coset with `x0 >= M` is empty and has size zero.
pub const fn coset_size<const M: usize>(r: usize, x0: usize) -> usize {
    assert!(r > 0, "the coset stride r must be nonzero");
    let mut n = 0usize;
    let mut x = x0 % r;
    while x < M {
        n += 1;
        x += r;
    }
    n
}

/// The coset transform: `F(k) = Σ_{x ≡ x0 (mod r), x < M} ζ_M^{x·k}` — the
/// post-QFT amplitude at frequency `k` of the coset indicator.
pub const fn coset<const M: usize, const C: usize>(
    k: usize,
    r: usize,
    x0: usize,
) -> Elem<Root<M, C>, C> {
    assert!(r > 0, "the coset stride r must be nonzero");
    let mut acc = Elem::<Root<M, C>, C>::zero();
    let mut x = x0 % r;
    while x < M {
        acc = acc.add(&Elem::<Root<M, C>, C>::root((x * k) % M));
        x += r;
    }
    acc
}

/// The squared magnitude `|F(k)|² = F̄(k)·F(k)` — a real element of the ring:
/// a 2-unit for the non-aligned frequencies, `J²` for the aligned ones.
pub const fn squared_modulus<const M: usize, const C: usize>(
    k: usize,
    r: usize,
    x0: usize,
) -> Elem<Root<M, C>, C> {
    let f = coset::<M, C>(k, r, x0);
    f.conjugate().multiply(&f)
}

/// The winding of the phase ladder at frequency `k`: `Some(w)` when the ladder
/// closes (`M | r·k`), `None` when it does not (the presence bit is off).
/// `w = J·r·k / M` counts the full turns the exponent walk makes over its `J`
/// steps — the degree of the closed walk into `U(1)`, which the angle `ζ` of
/// the phases cannot see.
pub const fn winding<const M: usize>(r: usize, k: usize) -> Option<usize> {
    if (r * k) % M != 0 {
        return None;
    }
    Some(coset_size::<M>(r, 0) * r * k / M)
}

/// The transform on an arbitrary input vector: `c[k] = Σ_x b[x]·ζ_M^{x·k}` —
/// the QFT kernel applied to a vector of ring elements (the coset transform is
/// the case where `b` is an indicator).
pub const fn transform<const M: usize, const C: usize>(
    b: &[Elem<Root<M, C>, C>; M],
) -> [Elem<Root<M, C>, C>; M] {
    let mut out = [Elem::<Root<M, C>, C>::zero(); M];
    let mut k = 0;
    while k < M {
        let mut acc = Elem::<Root<M, C>, C>::zero();
        let mut x = 0;
        while x < M {
            acc = acc.add(&entry::<M, C>(x, k).multiply(&b[x]));
            x += 1;
        }
        out[k] = acc;
        k += 1;
    }
    out
}

/// The whole coset spectrum `[F(0), …, F(M−1)]` — the post-QFT readout as `M`
/// structs: no amplitudes, no floats.
pub const fn spectrum<const M: usize, const C: usize>(
    r: usize,
    x0: usize,
) -> [Elem<Root<M, C>, C>; M] {
    let mut out = [Elem::<Root<M, C>, C>::zero(); M];
    let mut k = 0;
    while k < M {
        out[k] = coset::<M, C>(k, r, x0);
        k += 1;
    }
    out
}

/// The orthogonality the inverse needs: `Σ_t ζ_M^{t·d}` is `M` when `d == 0`
/// and the zero struct otherwise, for every `d`. Assembling `F̄·F` entry by
/// entry is this identity at `d = (x − y) mod M`, so `F̄·F = M·I` holds and the
/// inverse of the transform is the conjugate transform over `M`.
pub const fn root_powers_are_orthogonal<const M: usize, const C: usize>() -> bool {
    let mut d = 0;
    while d < M {
        let mut acc = Elem::<Root<M, C>, C>::zero();
        let mut t = 0;
        while t < M {
            acc = acc.add(&Elem::<Root<M, C>, C>::root((t * d) % M));
            t += 1;
        }
        let ok = if d == 0 {
            matches!(acc.as_rational(), Some(v) if v == M as i64)
        } else {
            acc.same(&Elem::<Root<M, C>, C>::zero())
        };
        if !ok {
            return false;
        }
        d += 1;
    }
    true
}

/// The kernel's phase field carries **one flux quantum per cell**: around
/// every plaquette of the `M×M` torus the exponent flux is exactly `1`,
/// `(x+1)(y+1) + x·y − (x+1)y − x(y+1) = 1`, so the holonomy of the kernel is
/// a single `ζ` — the same one unit that the Bell polytope's curvature counts.
pub const fn kernel_carries_one_flux_quantum<const M: usize>() -> bool {
    let mut x = 0;
    while x < M {
        let mut y = 0;
        while y < M {
            let flux =
                ((x + 1) * (y + 1) + x * y) as i128 - ((x + 1) * y) as i128 - (x * (y + 1)) as i128;
            if flux != 1 {
                return false;
            }
            y += 1;
        }
        x += 1;
    }
    true
}

// The laws, evaluated by the compiler at both widths the lab uses.
const _: () = assert!(root_powers_are_orthogonal::<8, 512>());
const _: () = assert!(root_powers_are_orthogonal::<16, 512>());
const _: () = assert!(kernel_carries_one_flux_quantum::<8>());
const _: () = assert!(kernel_carries_one_flux_quantum::<16>());

/// `2cos(kθ) = C_k(2cos θ)` in the variable `v = 2cos θ`: `C_0 = 2`, `C_1 = v`,
/// `C_{k+1} = v·C_k − C_{k−1}`.
fn chebyshev_c(k: usize) -> Vec<Frac> {
    let mut prev: Vec<Frac> = vec![Frac::new(2, 1)];
    if k == 0 {
        return prev;
    }
    let mut cur: Vec<Frac> = vec![Frac::zero(), Frac::one()];
    let v: Vec<Frac> = vec![Frac::zero(), Frac::one()];
    for _ in 2..=k {
        let next = poly::sub(&poly::mul(&v, &cur), &prev);
        prev = cur;
        cur = next;
    }
    cur
}

/// The minimal polynomial `Ψ_M` of `v = 2cos(2π/M)`: `Ψ_4(v) = v` and
/// `Ψ_{2M}(v) = Ψ_M(v² − 2)` — all its roots are real and distinct, and the
/// largest of them is `v`.
fn psi<const M: usize>() -> Vec<Frac> {
    let steps = (M.trailing_zeros() as usize).saturating_sub(2);
    let mut p = vec![Frac::zero(), Frac::one()]; // v
    let x2 = vec![Frac::new(-2, 1), Frac::zero(), Frac::one()]; // v² − 2
    for _ in 0..steps {
        let mut res: Vec<Frac> = vec![Frac::zero()];
        for coeff in p.iter().rev() {
            res = poly::mul(&res, &x2);
            res = poly::add(&res, &[*coeff]);
        }
        p = res;
    }
    p
}

/// A rational exactly between two rationals.
fn mid(lo: Frac, hi: Frac) -> Frac {
    Frac::new(
        lo.numerator() * hi.denominator() + hi.numerator() * lo.denominator(),
        2 * lo.denominator() * hi.denominator(),
    )
}

/// The exact sign of a **real** element of `Z[ζ_M]` (`M` a power of two,
/// `M ≥ 4`) as a [`Trit`] — no floats anywhere.
///
/// `z = Σ c_k cos(2πk/M) = R(v)/2` where `R ∈ Z[v]` (`v = 2cos(2π/M)`), and
/// `v` is the largest root of `Ψ_M`. `sign(z)` is `Trit::Zero` iff `Ψ_M`
/// divides `R`; otherwise `R` is reduced mod `Ψ_M`, Sturm counts of
/// [`crate::poly`] isolate the largest root of `Ψ_M` inside a rational
/// interval that carries no root of the remainder, and the remainder's sign
/// there (one exact rational evaluation) is the sign of `z`.
pub fn sign<const M: usize, const C: usize>(z: &Elem<Root<M, C>, C>) -> Trit {
    assert!(
        z.conjugate().same(z),
        "sign: the element must be real (fixed by conjugation)"
    );
    if M <= 4 {
        let c = z.coefficient(0);
        return Trit::from_sign(c.signum() as i32);
    }
    // R(v) = 2z = Σ c_k C_k(v)
    let mut r: Vec<Frac> = vec![Frac::zero()];
    for k in 0..M / 2 {
        let c = z.coefficient(k);
        if c == 0 {
            continue;
        }
        let ck = chebyshev_c(k);
        let term: Vec<Frac> = ck.iter().map(|q| q.mul(&Frac::new(c as i128, 1))).collect();
        r = poly::add(&r, &term);
    }
    let psi = psi::<M>();
    let rem = match poly::div_rem(&r, &psi) {
        Some((_, rem)) => rem,
        None => return Trit::Zero,
    };
    if poly::is_zero(&rem) {
        return Trit::Zero;
    }
    // The largest root of Ψ_M is in (1, 2). Bisect keeping it inside; at each
    // step evaluate the remainder over the interval in exact rational interval
    // arithmetic. Once the interval image excludes zero, its sign is the sign
    // of rem(v) = sign(z). (Sturm counting is only needed on Ψ_M itself.)
    let (mut lo, mut hi) = (Frac::new(1, 1), Frac::new(2, 1));
    let sturm = poly::sturm_sequence(&psi);
    let at_infinity = poly::sign_variations_at_infinity(&sturm);
    loop {
        let (rl, rh) = poly_interval(&rem, lo, hi);
        if rl > Frac::zero() {
            return Trit::Pos;
        }
        if rh < Frac::zero() {
            return Trit::Neg;
        }
        let m = mid(lo, hi);
        if poly::sign_variations_at(&sturm, m) > at_infinity {
            lo = m; // the largest root of Ψ_M is above m
        } else {
            hi = m;
        }
    }
}

/// Exact rational interval image of a polynomial over `[lo, hi]` (Horner's
/// rule in interval arithmetic).
fn poly_interval(coeffs: &[Frac], lo: Frac, hi: Frac) -> (Frac, Frac) {
    let (mut rl, mut rh) = (Frac::zero(), Frac::zero());
    for c in coeffs.iter().rev() {
        let p = [rl.mul(&lo), rl.mul(&hi), rh.mul(&lo), rh.mul(&hi)];
        let mut nl = p[0];
        let mut nh = p[0];
        for q in p.iter().skip(1) {
            if *q < nl {
                nl = *q;
            }
            if *q > nh {
                nh = *q;
            }
        }
        rl = nl.add(c);
        rh = nh.add(c);
    }
    (rl, rh)
}
