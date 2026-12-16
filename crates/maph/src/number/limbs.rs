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

/// Signs of `row · ray_j` for `RAYS` rays stored flat (ray `j` occupies `[j·DIM, (j+1)·DIM)`); `out[j]`
/// receives `-1`, `0` or `1`. One call is one row against a whole ridge set — the sweep's partition step.
///
/// The flat buffers are slices, not `[u64; RAYS * DIM]`: stable Rust forbids a const expression on generic
/// parameters in a signature, and the emitted C does not need the product — an array parameter decays to a
/// pointer, so `ray_lo` is `ulong* ray_lo` and the loop bounds come from the folded `DIM` and `RAYS`.
#[cuda(DIM = 49, RAYS = 128)]
#[metal(DIM = 49, RAYS = 128)]
pub const fn row_signs<const DIM: usize, const RAYS: usize>(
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
            let b_lo: u64 = ray_lo[j * DIM + i];
            let b_hi: u64 = ray_hi[j * DIM + i];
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
