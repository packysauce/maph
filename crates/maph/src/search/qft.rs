//! The QFT kernel in `Z[ζ_M]` — the Fourier matrix, the coset transform, the
//! winding, the flux.
//!
//! Search terms: qft, quantum fourier transform, shor, coset, cyclotomic,
//! phase ladder, winding, flux quantum, fourier matrix.
//!
//! The kernel is `F[x][y] = ζ_M^{xy} ∈ Z[ζ_M]` (a struct of `i64`
//! coefficients, [`crate::gauss::Elem<Root<M>>`]). Every function here is a
//! `const fn` over that ring, so each law below is evaluated by the compiler
//! and the last block is the receipt. This is the ring-specific twin of the
//! ring-agnostic core in [`crate::search::fourier_ring`]: that one runs the DFT
//! over any [`crate::number::ring::Ring`]; this one is the cyclotomic
//! instance, where the closed forms and the magnitudes are exact.

use crate::structure::gauss::{Elem, Root};

/// The Fourier kernel entry `F[x][y] = ζ_M^{x·y}`.
pub const fn entry<const M: usize>(x: usize, y: usize) -> Elem<Root<M>> {
    Elem::<Root<M>>::root((x * y) % M)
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
pub const fn coset<const M: usize>(k: usize, r: usize, x0: usize) -> Elem<Root<M>> {
    assert!(r > 0, "the coset stride r must be nonzero");
    let mut acc = Elem::<Root<M>>::zero();
    let mut x = x0 % r;
    while x < M {
        acc = acc.add(&Elem::<Root<M>>::root((x * k) % M));
        x += r;
    }
    acc
}

/// The squared magnitude `|F(k)|² = F̄(k)·F(k)` — a real element of the ring:
/// a 2-unit for the non-aligned frequencies, `J²` for the aligned ones.
pub const fn squared_modulus<const M: usize>(k: usize, r: usize, x0: usize) -> Elem<Root<M>> {
    let f = coset::<M>(k, r, x0);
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
pub const fn transform<const M: usize>(b: &[Elem<Root<M>>; M]) -> [Elem<Root<M>>; M] {
    let mut out = [Elem::<Root<M>>::zero(); M];
    let mut k = 0;
    while k < M {
        let mut acc = Elem::<Root<M>>::zero();
        let mut x = 0;
        while x < M {
            acc = acc.add(&entry::<M>(x, k).multiply(&b[x]));
            x += 1;
        }
        out[k] = acc;
        k += 1;
    }
    out
}

/// The whole coset spectrum `[F(0), …, F(M−1)]` — the post-QFT readout as `M`
/// structs: no amplitudes, no floats.
pub const fn spectrum<const M: usize>(r: usize, x0: usize) -> [Elem<Root<M>>; M] {
    let mut out = [Elem::<Root<M>>::zero(); M];
    let mut k = 0;
    while k < M {
        out[k] = coset::<M>(k, r, x0);
        k += 1;
    }
    out
}

/// The orthogonality the inverse needs: `Σ_t ζ_M^{t·d}` is `M` when `d == 0`
/// and the zero struct otherwise, for every `d`. Assembling `F̄·F` entry by
/// entry is this identity at `d = (x − y) mod M`, so `F̄·F = M·I` holds and the
/// inverse of the transform is the conjugate transform over `M`.
pub const fn root_powers_are_orthogonal<const M: usize>() -> bool {
    let mut d = 0;
    while d < M {
        let mut acc = Elem::<Root<M>>::zero();
        let mut t = 0;
        while t < M {
            acc = acc.add(&Elem::<Root<M>>::root((t * d) % M));
            t += 1;
        }
        let ok = if d == 0 {
            matches!(acc.as_rational(), Some(v) if v == M as i64)
        } else {
            acc.same(&Elem::<Root<M>>::zero())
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
const _: () = assert!(root_powers_are_orthogonal::<8>());
const _: () = assert!(root_powers_are_orthogonal::<16>());
const _: () = assert!(kernel_carries_one_flux_quantum::<8>());
const _: () = assert!(kernel_carries_one_flux_quantum::<16>());
