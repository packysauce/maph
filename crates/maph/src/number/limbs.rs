//! Two-limb 128-bit signed integers — the representation the GPU has no type for.
//!
//! A value is two `u64` words, `(lo, hi)`, in two's complement: `value = hi·2^64 + lo`, negative iff the
//! top bit of `hi` is set. The dot product of a row with a ray is 49 limb products summed with carry; the
//! sign is read off the pair, no reconstruction. (The alternative, residues mod four 31-bit primes, was
//! measured 6–9× slower on the M4 Max and cannot give a sign without 128-bit CRT — `tools/metal/imul_bench`.)
//!
//! The same Rust bodies emit as CUDA and Metal: `mul_hi` is four 32-bit multiplies, no intrinsic needed.

use maph_macros::{cuda, metal};

/// The high 64 bits of the unsigned product of two 64-bit words.
#[cuda]
#[metal]
pub const fn mul_hi(a: u64, b: u64) -> u64 {
    let a0: u64 = a & 0xFFFF_FFFFu64;
    let a1: u64 = a >> 32;
    let b0: u64 = b & 0xFFFF_FFFFu64;
    let b1: u64 = b >> 32;
    let p00: u64 = a0 * b0;
    let p01: u64 = a0 * b1;
    let p10: u64 = a1 * b0;
    let p11: u64 = a1 * b1;
    let mid: u64 = (p00 >> 32) + (p01 & 0xFFFF_FFFFu64) + (p10 & 0xFFFF_FFFFu64);
    p11 + (p01 >> 32) + (p10 >> 32) + (mid >> 32)
}

/// The sign of the dot product of a row with a ray, each entry a pair of limbs; `-1`, `0` or `1`.
///
/// `DIM` is folded into the emitted text (`DIM = 49` is the (2,4,2,4) polytope's ray length).
#[cuda(DIM = 49)]
#[metal(DIM = 49)]
pub const fn dot_sign<const DIM: usize>(
    row_lo: [u64; DIM],
    row_hi: [u64; DIM],
    ray_lo: [u64; DIM],
    ray_hi: [u64; DIM],
) -> i32 {
    let mut sum_lo: u64 = 0;
    let mut sum_hi: u64 = 0;
    let mut i: usize = 0;
    while i < DIM {
        let a_lo: u64 = row_lo[i];
        let a_hi: u64 = row_hi[i];
        let b_lo: u64 = ray_lo[i];
        let b_hi: u64 = ray_hi[i];
        let p_lo: u64 = a_lo * b_lo;
        let p_hi: u64 = mul_hi(a_lo, b_lo) + a_lo * b_hi + a_hi * b_lo;
        let next: u64 = sum_lo + p_lo;
        if next < sum_lo {
            sum_hi += 1;
        }
        sum_hi += p_hi;
        sum_lo = next;
        i += 1;
    }
    if (sum_hi >> 63) != 0 {
        return -1;
    }
    if sum_hi != 0 {
        return 1;
    }
    if sum_lo != 0 {
        return 1;
    }
    0
}

/// Signs of `row · ray_j` for `RAYS` rays; `out[j]` receives `-1`, `0` or `1`. One call is one row against a
/// whole ridge set — the sweep's partition step.
///
/// The rays are addressed by the **beano**: ray `j`, entry `i` lives at `(j << LOG) | i`, so the shape is
/// the bit-join `(ray bits, entry bits)` (7 + 6 = 13 → 8192 slots for 128 × 49) and no product is computed
/// anywhere — not in Rust (where stable forbids `[u64; RAYS * DIM]`, both by const parameter and by type-level
/// tower: the probe in docs/cuda-dialect.md) and not in the emitted address arithmetic (a shift and an or).
/// Measured the same speed as `j * 49 + i` (1.72 vs 1.73 ns per dot) at 30 % more slots.
#[cuda(DIM = 49, RAYS = 128, LOG = 6)]
#[metal(DIM = 49, RAYS = 128, LOG = 6)]
pub const fn row_signs<const DIM: usize, const RAYS: usize, const LOG: usize>(
    row_lo: &[u64; DIM],
    row_hi: &[u64; DIM],
    ray_lo: &[u64],
    ray_hi: &[u64],
    out: &mut [i64],
) {
    let mut j: usize = 0;
    while j < RAYS {
        let mut sum_lo: u64 = 0;
        let mut sum_hi: u64 = 0;
        let mut i: usize = 0;
        while i < DIM {
            let a_lo: u64 = row_lo[i];
            let a_hi: u64 = row_hi[i];
            let b_lo: u64 = ray_lo[(j << LOG) | i];
            let b_hi: u64 = ray_hi[(j << LOG) | i];
            let p_lo: u64 = a_lo * b_lo;
            let p_hi: u64 = mul_hi(a_lo, b_lo) + a_lo * b_hi + a_hi * b_lo;
            let next: u64 = sum_lo + p_lo;
            if next < sum_lo {
                sum_hi += 1;
            }
            sum_hi += p_hi;
            sum_lo = next;
            i += 1;
        }
        if (sum_hi >> 63) != 0 {
            out[j] = -1;
        } else {
            if sum_hi != 0 {
                out[j] = 1;
            } else {
                if sum_lo != 0 {
                    out[j] = 1;
                } else {
                    out[j] = 0;
                }
            }
        }
        j += 1;
    }
}

/// The two-limb dot products `row · ray_j` for `RAYS` rays at the beano addresses `(j << LOG) | i`, written as
/// limb pairs: `out_lo[j]`, `out_hi[j]`. The magnitudes, not just the signs — the combine needs `a·p`, `a·q`.
#[cuda(DIM = 49, RAYS = 128, LOG = 6)]
#[metal(DIM = 49, RAYS = 128, LOG = 6)]
pub const fn row_dots<const DIM: usize, const RAYS: usize, const LOG: usize>(
    row_lo: &[u64; DIM],
    row_hi: &[u64; DIM],
    ray_lo: &[u64],
    ray_hi: &[u64],
    out_lo: &mut [u64],
    out_hi: &mut [u64],
) {
    let mut j: usize = 0;
    while j < RAYS {
        let mut sum_lo: u64 = 0;
        let mut sum_hi: u64 = 0;
        let mut i: usize = 0;
        while i < DIM {
            let a_lo: u64 = row_lo[i];
            let a_hi: u64 = row_hi[i];
            let b_lo: u64 = ray_lo[(j << LOG) | i];
            let b_hi: u64 = ray_hi[(j << LOG) | i];
            let p_lo: u64 = a_lo * b_lo;
            let p_hi: u64 = mul_hi(a_lo, b_lo) + a_lo * b_hi + a_hi * b_lo;
            let next: u64 = sum_lo + p_lo;
            if next < sum_lo {
                sum_hi += 1;
            }
            sum_hi += p_hi;
            sum_lo = next;
            i += 1;
        }
        out_lo[j] = sum_lo;
        out_hi[j] = sum_hi;
        j += 1;
    }
}

/// The contraction `i_a(p ∧ q) = (a·p) q − (a·q) p`, entry by entry in two limbs: the DD's combine.
///
/// `dp` is `a·p` and `dq` is `a·q`. Each product is the low 128 bits of a 128×128 product (exact: the sweep's
/// `checked_mul` guarantees the product fits an i128), and the difference is the two's-complement subtraction
/// with borrow from the low limb. `p` and `q` are rows of `DIM` limbs (not beano-addressed: the ray's own
/// coordinates, 49 of them).
#[cuda(DIM = 49)]
#[metal(DIM = 49)]
pub const fn combine_rays<const DIM: usize>(
    dp_lo: u64,
    dp_hi: u64,
    q_lo: &[u64; DIM],
    q_hi: &[u64; DIM],
    dq_lo: u64,
    dq_hi: u64,
    p_lo: &[u64; DIM],
    p_hi: &[u64; DIM],
    out_lo: &mut [u64; DIM],
    out_hi: &mut [u64; DIM],
) {
    let mut k: usize = 0;
    while k < DIM {
        let ql: u64 = q_lo[k];
        let qh: u64 = q_hi[k];
        let left_lo: u64 = dp_lo * ql;
        let left_hi: u64 = mul_hi(dp_lo, ql) + dp_lo * qh + dp_hi * ql;
        let pl: u64 = p_lo[k];
        let ph: u64 = p_hi[k];
        let right_lo: u64 = dq_lo * pl;
        let right_hi: u64 = mul_hi(dq_lo, pl) + dq_lo * ph + dq_hi * pl;
        let lo: u64 = left_lo - right_lo;
        let mut hi: u64 = left_hi - right_hi;
        if left_lo < right_lo {
            hi -= 1;
        }
        out_lo[k] = lo;
        out_hi[k] = hi;
        k += 1;
    }
}
