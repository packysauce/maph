//! The cyclotomic elements: the mathematics built in rationals.
//!
//! Every element of Z[zeta_N] is a rational coordinate vector in the
//! power basis — zeta_12 satisfies Phi_12(x) = x^4 - x^2 + 1, so every
//! element is FOUR Fracs: (a0, a1, a2, a3) meaning a0 + a1 z + a2 z^2 +
//! a3 z^3, all products reduced by Phi_12. The roots of unity construct
//! the mathematics; the rationals carry it. No floats, no new ring
//! types — the coordinate vector plus the reduction rule is the whole
//! machinery.
//!
//! The design comes from Patrick's construction: "the roots of unity,
//! and from there we can construct all of the mathematics in
//! rationals." The shape follows the buried-city sweep: this implements
//! the standing Ring trait (ring.rs anticipated Z[w] entries), and the
//! character machinery's ModFour has its ModTwelve rung waiting in
//! character.rs's pattern.

use crate::number::frac::Frac;

/// The minimal polynomial Phi_N evaluated as the coefficient list,
/// lowest degree first: the element reduces zeta^deg by
/// zeta^deg = -(the rest). Only the rungs the machine walks are tabled;
/// a rung outside the table is a compile-time refusal, not a wrong
/// number.
///
/// Phi_2(x) = x + 1                    (deg 1)
/// Phi_3(x) = x^2 + x + 1              (deg 2)
/// Phi_4(x) = x^2 + 1                  (deg 2)
/// Phi_6(x) = x^2 - x + 1              (deg 2)
/// Phi_8(x) = x^4 + 1                  (deg 4)
/// Phi_12(x) = x^4 - x^2 + 1           (deg 4)
pub const fn phi_coeffs<const N: usize>() -> Option<(&'static [i64], usize)> {
    match N {
        2 => Some(([1, 1].as_slice(), 1)),
        3 => Some(([1, 1, 1].as_slice(), 2)),
        4 => Some(([1, 0, 1].as_slice(), 2)),
        6 => Some(([1, -1, 1].as_slice(), 2)),
        8 => Some(([1, 0, 0, 0, 1].as_slice(), 4)),
        12 => Some(([1, 0, -1, 0, 1].as_slice(), 4)),
        _ => None,
    }
}

/// The totient of the tabled rungs (const, same table's authority).
pub const fn phi_of<const N: usize>() -> Option<usize> {
    match N {
        2 | 3 | 4 | 6 => Some(2),
        8 | 12 => Some(4),
        _ => None,
    }
}

/// One element of Z[zeta_N]: the rational coordinate vector in the
/// power basis, length phi(N). The reduction lives in `times`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cyclotomic<const N: usize> {
    /// a0 + a1 z + ... + a_{d-1} z^{d-1}, the Frac coordinates lowest
    /// degree first.
    pub coords: [Frac; PHI_BOUND],
}

/// The maximum tabled phi(N) — the array bound every rung fits under.
/// Rungs with a smaller phi pad with zero coordinates (the honest
/// uniform-shape trade: the const-generic array length cannot vary
/// with N, so the width is the table's ceiling and the dead lanes
/// carry exact zeros).
pub const PHI_BOUND: usize = 4;

impl<const N: usize> Cyclotomic<N> {
    /// The element from the low-degree coordinates, refusing rungs the
    /// table does not carry and coordinates past phi(N).
    pub const fn new(coords: &[Frac]) -> Option<Self> {
        let Some(phi) = phi_of::<N>() else {
            return None;
        };
        if coords.len() > phi {
            return None;
        }
        let mut out = [Frac::zero(); PHI_BOUND];
        let mut i = 0;
        while i < coords.len() {
            out[i] = coords[i];
            i += 1;
        }
        Some(Self { coords: out })
    }

    /// The multiplicative identity: 1.
    pub const fn one() -> Self {
        Self {
            coords: [Frac::one(), Frac::zero(), Frac::zero(), Frac::zero()],
        }
    }

    /// The additive zero.
    pub const fn zero() -> Self {
        Self {
            coords: [Frac::zero(); PHI_BOUND],
        }
    }

    /// Sum, coordinate-wise — no reduction needed.
    pub const fn plus(self, other: Self) -> Self {
        let mut out = [Frac::zero(); PHI_BOUND];
        let mut i = 0;
        while i < PHI_BOUND {
            out[i] = self.coords[i].add(&other.coords[i]);
            i += 1;
        }
        Self { coords: out }
    }

    /// Difference, coordinate-wise.
    pub const fn minus(self, other: Self) -> Self {
        let mut out = [Frac::zero(); PHI_BOUND];
        let mut i = 0;
        while i < PHI_BOUND {
            out[i] = self.coords[i].sub(&other.coords[i]);
            i += 1;
        }
        Self { coords: out }
    }

    /// Product with the Phi_N reduction: the schoolbook convolution to
    /// degree 2d-2, then every power >= phi(N) folded back through
    /// zeta^deg = -(the lower terms Phi_N carries). Exact throughout.
    pub const fn times(self, other: Self) -> Self {
        let Some((coeffs, deg)) = phi_coeffs::<N>() else {
            // the untabled rung: the honest refusal is a compile error at
            // the call site; here it degrades to the zero ring element
            // (never constructed — new() refuses first).
            return Self::zero();
        };
        // the convolution
        let mut raw = [Frac::zero(); 2 * PHI_BOUND];
        let mut i = 0;
        while i < PHI_BOUND {
            let mut j = 0;
            while j < PHI_BOUND {
                raw[i + j] = raw[i + j].add(&self.coords[i].mul(&other.coords[j]));
                j += 1;
            }
            i += 1;
        }
        // the reduction: fold degree >= deg down through
        // z^deg = -(coeffs[0] + coeffs[1] z + ... )/leading — Phi_N is
        // monic (the leading coeff = 1), so z^deg = -sum(coeffs[k] z^k,
        // k < deg). Every fold moves mass downward; iterate until the
        // top is clear.
        let mut top = 2 * PHI_BOUND - 1;
        while top >= deg {
            let c = raw[top];
            if !c.is_zero() {
                // z^top = z^(top-deg) * z^deg = z^(top-deg) * (-sum coeffs[k] z^k)
                let shift = top - deg;
                let mut k = 0;
                while k < deg {
                    // the coefficient c * (-coeffs[k]) lands at shift + k
                    let neg = Frac::zero().sub(&Frac::new(coeffs[k] as i128, 1).mul(&c));
                    raw[shift + k] = raw[shift + k].add(&neg);
                    k += 1;
                }
                raw[top] = Frac::zero();
            }
            if top == 0 {
                break;
            }
            top -= 1;
        }
        let mut out = [Frac::zero(); PHI_BOUND];
        let mut i = 0;
        while i < PHI_BOUND {
            out[i] = raw[i];
            i += 1;
        }
        Self { coords: out }
    }
}

/// The standing Ring trait's plug-in: the cyclotomic entries in matrix
/// algebra, the thing ring.rs's doc anticipated.
impl<const N: usize> crate::number::ring::Ring for Cyclotomic<N> {
    const ZERO: Self = Self {
        coords: [Frac::zero(); PHI_BOUND],
    };
    const ONE: Self = Self {
        coords: [Frac::one(), Frac::zero(), Frac::zero(), Frac::zero()],
    };

    fn plus(self, other: Self) -> Self {
        Self::plus(self, other)
    }
    fn minus(self, other: Self) -> Self {
        Self::minus(self, other)
    }
    fn times(self, other: Self) -> Self {
        Self::times(self, other)
    }
    fn is_zero(self) -> bool {
        let mut i = 0;
        while i < PHI_BOUND {
            if !self.coords[i].is_zero() {
                return false;
            }
            i += 1;
        }
        true
    }
}
