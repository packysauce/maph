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

/// Population count of a 64-bit word — the body's own name for the intrinsic the GPU tables map
/// (`popcount` in MSL, `__popcll` in CUDA).
pub const fn popcount(x: u64) -> u32 {
    x.count_ones()
}

/// The count of leading zero bits of a 64-bit word — the body's own name for the intrinsic the table maps
/// (`clz` in MSL, `__clzll` in CUDA).
pub const fn leading_zeros(x: u64) -> u32 {
    x.leading_zeros()
}

/// The count of trailing zero bits of a non-zero 64-bit word: `63 - clz` of its lowest set bit.
pub const fn trailing_zeros(x: u64) -> u32 {
    63 - leading_zeros(x & ((ones64() - x) + 1))
}

/// Is the two-limb unsigned value `(a_lo, a_hi)` strictly less than `(b_lo, b_hi)`?
#[cuda]
#[metal]
pub const fn less128(a_lo: u64, a_hi: u64, b_lo: u64, b_hi: u64) -> bool {
    let mut less: bool = false;
    if a_hi < b_hi {
        less = true;
    } else {
        if a_hi == b_hi {
            if a_lo < b_lo {
                less = true;
            }
        }
    }
    less
}

/// The greatest common divisor of two non-negative two-limb values (Stein's binary algorithm: shift out the
/// twos, subtract the smaller from the larger, shift the count back in at the end). The limbs of the sweep's
/// ray entries are non-negative here — the caller takes the absolute value of an i128 first.
#[cuda]
#[metal]
pub const fn gcd128(a_lo: u64, a_hi: u64, b_lo: u64, b_hi: u64, out: &mut [u64; 2]) {
    let mut x_lo: u64 = a_lo;
    let mut x_hi: u64 = a_hi;
    let mut y_lo: u64 = b_lo;
    let mut y_hi: u64 = b_hi;
    let mut r_lo: u64 = 0;
    let mut r_hi: u64 = 0;
    if (x_lo | x_hi) == 0 {
        r_lo = y_lo;
        r_hi = y_hi;
    } else {
        if (y_lo | y_hi) == 0 {
            r_lo = x_lo;
            r_hi = x_hi;
        } else {
            // the twos the two share: the only twos that belong in the gcd
            let mut shift: usize = 0;
            while ((x_lo & 1) == 0) && ((y_lo & 1) == 0) {
                x_lo = (x_lo >> 1) | (x_hi << 63);
                x_hi = x_hi >> 1;
                y_lo = (y_lo >> 1) | (y_hi << 63);
                y_hi = y_hi >> 1;
                shift += 1;
            }
            // both are now not both even; subtract the smaller, strip the twos of the difference
            while !((x_lo == y_lo) && (x_hi == y_hi)) {
                while (x_lo & 1) == 0 {
                    x_lo = (x_lo >> 1) | (x_hi << 63);
                    x_hi = x_hi >> 1;
                }
                while (y_lo & 1) == 0 {
                    y_lo = (y_lo >> 1) | (y_hi << 63);
                    y_hi = y_hi >> 1;
                }
                // the twos may have made them equal: the end, not a subtraction to zero
                if !((x_lo == y_lo) && (x_hi == y_hi)) {
                    if less128(x_lo, x_hi, y_lo, y_hi) {
                        let t_lo: u64 = x_lo;
                        let t_hi: u64 = x_hi;
                        x_lo = y_lo;
                        x_hi = y_hi;
                        y_lo = t_lo;
                        y_hi = t_hi;
                    }
                    let n_lo: u64 = x_lo - y_lo;
                    let mut n_hi: u64 = x_hi - y_hi;
                    if x_lo < y_lo {
                        n_hi -= 1;
                    }
                    x_lo = n_lo;
                    x_hi = n_hi;
                }
            }
            r_lo = x_lo;
            r_hi = x_hi;
            let mut done: usize = 0;
            while done < shift {
                r_hi = (r_hi << 1) | (r_lo >> 63);
                r_lo = r_lo << 1;
                done += 1;
            }
        }
    }
    out[0] = r_lo;
    out[1] = r_hi;
}

/// All 64 bits set, built without a literal so it needs no typed-literal spelling in the dialects.
/// Used where the Rust body would write bitwise complement: in the emitted C `!` on an integer is *logical*
/// negation, so the complement is written `ones64() - x` instead.
#[cuda]
#[metal]
pub const fn ones64() -> u64 {
    let mut v: u64 = 0;
    let mut i: usize = 0;
    while i < 64 {
        v = (v << 1) | 1;
        i += 1;
    }
    v
}

/// Unsigned division of a two-limb value by a non-zero two-limb divisor: long division one bit at a time
/// (shift the remainder left, bring down the next bit of `n`, subtract the divisor when it fits).
/// `out[0]` is the quotient's low limb, `out[1]` its high limb; the remainder is dropped.
#[cuda]
#[metal]
pub const fn divide128(n_lo: u64, n_hi: u64, d_lo: u64, d_hi: u64, out: &mut [u64; 2]) {
    let mut r_lo: u64 = 0;
    let mut r_hi: u64 = 0;
    let mut q_lo: u64 = 0;
    let mut q_hi: u64 = 0;
    // the quotient mask walks down from the top bit: built by doubling, so no typed literal is needed
    let mut top: u64 = 1;
    let mut s: usize = 0;
    while s < 63 {
        top = top << 1;
        s += 1;
    }
    // high half of the dividend: bits 127 down to 64
    let mut b: i32 = 127;
    let mut place: u64 = top;
    while b >= 64 {
        let bit: u64 = (n_hi >> (b - 64)) & 1;
        r_hi = (r_hi << 1) | (r_lo >> 63);
        r_lo = (r_lo << 1) | bit;
        if !less128(r_lo, r_hi, d_lo, d_hi) {
            let s_lo: u64 = r_lo - d_lo;
            let mut s_hi: u64 = r_hi - d_hi;
            if r_lo < d_lo {
                s_hi -= 1;
            }
            r_lo = s_lo;
            r_hi = s_hi;
            q_hi |= place;
        }
        place = place >> 1;
        b -= 1;
    }
    // low half: bits 63 down to 0
    place = top;
    while b >= 0 {
        let bit: u64 = (n_lo >> b) & 1;
        r_hi = (r_hi << 1) | (r_lo >> 63);
        r_lo = (r_lo << 1) | bit;
        if !less128(r_lo, r_hi, d_lo, d_hi) {
            let s_lo: u64 = r_lo - d_lo;
            let mut s_hi: u64 = r_hi - d_hi;
            if r_lo < d_lo {
                s_hi -= 1;
            }
            r_lo = s_lo;
            r_hi = s_hi;
            q_lo |= place;
        }
        place = place >> 1;
        b -= 1;
    }
    out[0] = q_lo;
    out[1] = q_hi;
}

/// Divide every entry of a ray (each a signed two-limb value) by the positive two-limb divisor, in place:
/// the sign is taken off, [`divide128`] runs on the magnitude, and the sign is put back.
#[cuda(DIM = 49)]
#[metal(DIM = 49)]
pub const fn divide_ray<const DIM: usize>(
    d_lo: u64,
    d_hi: u64,
    lo: &mut [u64; DIM],
    hi: &mut [u64; DIM],
) {
    let mut k: usize = 0;
    while k < DIM {
        let mut a_lo: u64 = lo[k];
        let mut a_hi: u64 = hi[k];
        let negative: bool = (a_hi >> 63) != 0;
        if negative {
            // absolute value: two's complement negate
            a_lo = ones64() - a_lo + 1;
            if a_lo == 0 {
                a_hi = ones64() - a_hi + 1;
            } else {
                a_hi = ones64() - a_hi;
            }
        }
        let mut q: [u64; 2] = [0; 2];
        divide128(a_lo, a_hi, d_lo, d_hi, &mut q);
        let mut q_lo: u64 = q[0];
        let mut q_hi: u64 = q[1];
        if negative {
            q_lo = ones64() - q_lo + 1;
            if q_lo == 0 {
                q_hi = ones64() - q_hi + 1;
            } else {
                q_hi = ones64() - q_hi;
            }
        }
        lo[k] = q_lo;
        hi[k] = q_hi;
        k += 1;
    }
}

/// Normalise a ray in place: the gcd of all `DIM` entries (absolute values), then every entry divided by it.
/// The result has gcd 1, as `sweep_state` leaves each fresh ray.
#[cuda(DIM = 49)]
#[metal(DIM = 49)]
pub const fn normalise_ray<const DIM: usize>(lo: &mut [u64; DIM], hi: &mut [u64; DIM]) {
    let mut g: [u64; 2] = [0; 2];
    let mut k: usize = 0;
    while k < DIM {
        let mut a_lo: u64 = lo[k];
        let mut a_hi: u64 = hi[k];
        if (a_hi >> 63) != 0 {
            // absolute value of a negative two's-complement entry
            a_lo = ones64() - a_lo + 1;
            if a_lo == 0 {
                a_hi = ones64() - a_hi + 1;
            } else {
                a_hi = ones64() - a_hi;
            }
        }
        let mut next: [u64; 2] = [0; 2];
        gcd128(g[0], g[1], a_lo, a_hi, &mut next);
        g[0] = next[0];
        g[1] = next[1];
        k += 1;
    }
    // a zero ray (all entries zero) leaves the gcd at zero: divide only when there is a divisor
    if (g[0] | g[1]) != 0 {
        divide_ray(g[0], g[1], lo, hi);
    }
}

/// One adjacent pair through the whole DD step: dot the row with rays `p` and `q`, combine
/// `dp·q − dq·p` (the contraction i_a(p∧q)), then gcd-normalise the fresh ray into `out`.
/// Rays are read at their beano slots `(j << LOG) | i`, straight from the flat buffers `row_signs` uses.
#[cuda(DIM = 49, LOG = 6)]
#[metal(DIM = 49, LOG = 6)]
pub const fn pair_ray<const DIM: usize, const LOG: usize>(
    row_lo: &[u64; DIM],
    row_hi: &[u64; DIM],
    ray_lo: &[u64],
    ray_hi: &[u64],
    p: usize,
    q: usize,
    out_lo: &mut [u64; DIM],
    out_hi: &mut [u64; DIM],
) {
    let mut p_lo: [u64; DIM] = [0; DIM];
    let mut p_hi: [u64; DIM] = [0; DIM];
    let mut q_lo: [u64; DIM] = [0; DIM];
    let mut q_hi: [u64; DIM] = [0; DIM];
    let mut dp_lo: u64 = 0;
    let mut dp_hi: u64 = 0;
    let mut dq_lo: u64 = 0;
    let mut dq_hi: u64 = 0;
    let mut i: usize = 0;
    while i < DIM {
        let a_lo: u64 = row_lo[i];
        let a_hi: u64 = row_hi[i];
        let b_lo: u64 = ray_lo[(p << LOG) | i];
        let b_hi: u64 = ray_hi[(p << LOG) | i];
        p_lo[i] = b_lo;
        p_hi[i] = b_hi;
        let prod_lo: u64 = a_lo * b_lo;
        let prod_hi: u64 = mul_hi(a_lo, b_lo) + a_lo * b_hi + a_hi * b_lo;
        let next: u64 = dp_lo + prod_lo;
        if next < dp_lo {
            dp_hi += 1;
        }
        dp_hi += prod_hi;
        dp_lo = next;
        let c_lo: u64 = ray_lo[(q << LOG) | i];
        let c_hi: u64 = ray_hi[(q << LOG) | i];
        q_lo[i] = c_lo;
        q_hi[i] = c_hi;
        let prod2_lo: u64 = a_lo * c_lo;
        let prod2_hi: u64 = mul_hi(a_lo, c_lo) + a_lo * c_hi + a_hi * c_lo;
        let next2: u64 = dq_lo + prod2_lo;
        if next2 < dq_lo {
            dq_hi += 1;
        }
        dq_hi += prod2_hi;
        dq_lo = next2;
        i += 1;
    }
    combine_rays(
        dp_lo, dp_hi, &q_lo, &q_hi, dq_lo, dq_hi, &p_lo, &p_hi, out_lo, out_hi,
    );
    normalise_ray(out_lo, out_hi);
}

/// The DD's adjacency predicate for one pair of rays, on GPU: the pair's common zero set is
/// `inter = mask[p] & mask[q]`; the pair is adjacent iff `inter` has at least `min_shared` rows and no third
/// live ray vanishes on all of them. `masks` is flat (`WORDS` words per ray); returns 1 adjacent, 0 not.
#[cuda(WORDS = 4)]
#[metal(WORDS = 4)]
pub const fn adjacent_pair<const WORDS: usize>(
    masks: &[u64],
    live: usize,
    p: usize,
    q: usize,
    min_shared: usize,
) -> i32 {
    let mut inter: [u64; WORDS] = [0; WORDS];
    let mut shared: usize = 0;
    let mut w: usize = 0;
    while w < WORDS {
        let v: u64 = masks[p * WORDS + w] & masks[q * WORDS + w];
        inter[w] = v;
        let mut bits: u64 = v;
        while bits != 0 {
            bits = bits & (bits - 1);
            shared += 1;
        }
        w += 1;
    }
    if shared < min_shared {
        return 0;
    }
    let mut adjacent: i32 = 1;
    let mut t: usize = 0;
    while t < live {
        if t != p && t != q {
            let mut contains: bool = true;
            let mut ww: usize = 0;
            while ww < WORDS {
                let m: u64 = masks[t * WORDS + ww];
                if (m & inter[ww]) != inter[ww] {
                    contains = false;
                }
                ww += 1;
            }
            if contains {
                // one witness is enough: stop scanning (t = live ends the loop after this step)
                adjacent = 0;
                t = live;
            }
        }
        t += 1;
    }
    adjacent
}

/// One adjacent pair of a DD row step: if the pair passes `adjacent_pair`, write the fresh ray (the
/// `pair_ray` contraction, gcd-normalised) into `out`, and return 1; otherwise return 0 and leave `out` alone.
#[cuda(DIM = 49, LOG = 6, WORDS = 4)]
#[metal(DIM = 49, LOG = 6, WORDS = 4)]
pub const fn pair_if_adjacent<const DIM: usize, const LOG: usize, const WORDS: usize>(
    row_lo: &[u64; DIM],
    row_hi: &[u64; DIM],
    ray_lo: &[u64],
    ray_hi: &[u64],
    masks: &[u64],
    live: usize,
    p: usize,
    q: usize,
    min_shared: usize,
    out_lo: &mut [u64; DIM],
    out_hi: &mut [u64; DIM],
) -> i32 {
    let adjacent: i32 = adjacent_pair::<WORDS>(masks, live, p, q, min_shared);
    if adjacent != 0 {
        pair_ray::<DIM, LOG>(row_lo, row_hi, ray_lo, ray_hi, p, q, out_lo, out_hi);
        return 1;
    }
    0
}
/// The 32k-block pair kernel on flat row-major rays (`ray[p*DIM + i]`), the layout the block
/// buffers use (unlike the `(j << LOG) | i` beano layout of the 128-ray kernels).
#[cuda]
#[metal]
pub const fn block_pair_ray<const DIM: usize>(
    row_lo: &[u64; DIM],
    row_hi: &[u64; DIM],
    ray_lo: &[u64],
    ray_hi: &[u64],
    p: usize,
    q: usize,
    out_lo: &mut [u64; DIM],
    out_hi: &mut [u64; DIM],
) {
    let mut p_lo: [u64; DIM] = [0; DIM];
    let mut p_hi: [u64; DIM] = [0; DIM];
    let mut q_lo: [u64; DIM] = [0; DIM];
    let mut q_hi: [u64; DIM] = [0; DIM];
    let mut dp_lo: u64 = 0;
    let mut dp_hi: u64 = 0;
    let mut dq_lo: u64 = 0;
    let mut dq_hi: u64 = 0;
    let mut i: usize = 0;
    while i < DIM {
        let a_lo: u64 = row_lo[i];
        let a_hi: u64 = row_hi[i];
        let b_lo: u64 = ray_lo[p * DIM + i];
        let b_hi: u64 = ray_hi[p * DIM + i];
        p_lo[i] = b_lo;
        p_hi[i] = b_hi;
        let prod_lo: u64 = a_lo * b_lo;
        let prod_hi: u64 = mul_hi(a_lo, b_lo) + a_lo * b_hi + a_hi * b_lo;
        let next: u64 = dp_lo + prod_lo;
        if next < dp_lo {
            dp_hi += 1;
        }
        dp_hi += prod_hi;
        dp_lo = next;
        let c_lo: u64 = ray_lo[q * DIM + i];
        let c_hi: u64 = ray_hi[q * DIM + i];
        q_lo[i] = c_lo;
        q_hi[i] = c_hi;
        let prod2_lo: u64 = a_lo * c_lo;
        let prod2_hi: u64 = mul_hi(a_lo, c_lo) + a_lo * c_hi + a_hi * c_lo;
        let next2: u64 = dq_lo + prod2_lo;
        if next2 < dq_lo {
            dq_hi += 1;
        }
        dq_hi += prod2_hi;
        dq_lo = next2;
        i += 1;
    }
    combine_rays(
        dp_lo, dp_hi, &q_lo, &q_hi, dq_lo, dq_hi, &p_lo, &p_hi, out_lo, out_hi,
    );
    normalise_ray(out_lo, out_hi);
}

/// One adjacent pair of a 32k-block row step: `adjacent_pair` on the flat mask table, then
/// `block_pair_ray` on the flat row-major ray buffer. Returns 1 and writes `out` when adjacent.
#[cuda]
#[metal]
pub const fn block_pair_if_adjacent<const DIM: usize, const WORDS: usize>(
    row_lo: &[u64; DIM],
    row_hi: &[u64; DIM],
    ray_lo: &[u64],
    ray_hi: &[u64],
    masks: &[u64],
    live: usize,
    p: usize,
    q: usize,
    min_shared: usize,
    out_lo: &mut [u64; DIM],
    out_hi: &mut [u64; DIM],
) -> i32 {
    let adjacent: i32 = adjacent_pair::<WORDS>(masks, live, p, q, min_shared);
    if adjacent != 0 {
        block_pair_ray::<DIM>(row_lo, row_hi, ray_lo, ray_hi, p, q, out_lo, out_hi);
        return 1;
    }
    0
}

/// Signs of `row · ray_p` on flat row-major rays (`ray[p*DIM + i]`), the 32k block layout.
#[cuda]
#[metal]
pub const fn block_dot_sign<const DIM: usize>(
    row_lo: &[u64; DIM],
    row_hi: &[u64; DIM],
    ray_lo: &[u64],
    ray_hi: &[u64],
    p: usize,
) -> i32 {
    let mut sum_lo: u64 = 0;
    let mut sum_hi: u64 = 0;
    let mut i: usize = 0;
    while i < DIM {
        let a_lo: u64 = row_lo[i];
        let a_hi: u64 = row_hi[i];
        let b_lo: u64 = ray_lo[p * DIM + i];
        let b_hi: u64 = ray_hi[p * DIM + i];
        let pr_lo: u64 = a_lo * b_lo;
        let pr_hi: u64 = mul_hi(a_lo, b_lo) + a_lo * b_hi + a_hi * b_lo;
        let next: u64 = sum_lo + pr_lo;
        if next < sum_lo {
            sum_hi += 1;
        }
        sum_hi += pr_hi;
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

/// The 64-bit coprime-stride prime table `{2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37}` as a pure
/// `const fn` that emits identically to Rust, CUDA, and Metal Shading Language.
#[cuda]
#[metal]
pub const fn coprime_holo_prime(slot: usize) -> usize {
    let s: usize = slot % 12;
    if s == 0 {
        return 2;
    }
    if s == 1 {
        return 3;
    }
    if s == 2 {
        return 5;
    }
    if s == 3 {
        return 7;
    }
    if s == 4 {
        return 11;
    }
    if s == 5 {
        return 13;
    }
    if s == 6 {
        return 17;
    }
    if s == 7 {
        return 19;
    }
    if s == 8 {
        return 23;
    }
    if s == 9 {
        return 29;
    }
    if s == 10 {
        return 31;
    }
    37
}

/// Compute the 64-bit coprime-stride OR hologram for ray `idx` in `masks` (`WORDS` words per ray,
/// active support width `m_base`), matching [`crate::structure::pow2_mask::Pow2Mask::coprime_holo`]
/// bit for bit.
///
/// Returns `0` when `m_base == 0` or `m_base > (WORDS - 1) * 64` (no spare top word).
#[cuda(WORDS = 4)]
#[metal(WORDS = 4)]
pub const fn gale_coprime_holo<const WORDS: usize>(
    masks: &[u64],
    idx: usize,
    m_base: usize,
) -> u64 {
    if m_base == 0 || m_base > (WORDS - 1) * 64 {
        return 0;
    }
    let raw: usize = (m_base + 63) / 64;
    let mut fan_in: usize = raw;
    if fan_in < 3 {
        fan_in = 3;
    }
    if fan_in > 12 {
        fan_in = 12;
    }
    let base: usize = idx * WORDS;
    let mut h: u64 = 0;
    let mut k: usize = 0;
    while k < 64 {
        let mut pos: usize = (k * 7) % m_base;
        let mut acc: u64 = 0;
        let mut f: usize = 0;
        while f < fan_in {
            let word: u64 = masks[base + (pos / 64)];
            acc |= (word >> (pos % 64)) & 1;
            pos = (pos + coprime_holo_prime(k + f * 3)) % m_base;
            f += 1;
        }
        h |= acc << k;
        k += 1;
    }
    h
}

/// Union population count of two rays `(p, q)` in a flat `WORDS`-word-per-ray mask buffer, ignoring
/// the top `HOLO` hologram word(s) (`HOLO = 0` off, `HOLO = 1` on).
///
/// Compiles to hardware `popcount` in MSL and `__popcll` in CUDA, with `WORDS` and `HOLO` folded at
/// template instantiation time (`maph metal --node gale_union_pop --const WORDS=8 --const HOLO=1`).
#[cuda(WORDS = 4, HOLO = 1)]
#[metal(WORDS = 4, HOLO = 1)]
pub const fn gale_union_pop<const WORDS: usize, const HOLO: usize>(
    masks: &[u64],
    p: usize,
    q: usize,
) -> u32 {
    let real_words: usize = WORDS - HOLO;
    let p_base: usize = p * WORDS;
    let q_base: usize = q * WORDS;
    let mut total: u32 = 0;
    let mut w: usize = 0;
    while w < real_words {
        let u: u64 = masks[p_base + w] | masks[q_base + w];
        total += popcount(u);
        w += 1;
    }
    total
}

/// Gale-Dual DD combinatorial adjacency test for a pair of rays `(p, q)` in a flat `WORDS`-word
/// mask table with compile-time hologram switch `HOLO` (`0` = off, `1` = top word holds the
/// coprime-stride OR hologram).
///
/// A pair `(p, q)` is Gale-dual adjacent iff:
/// 1. `|supp(p) ∪ supp(q)| <= max_union` (counting only the `WORDS - HOLO` active words), and
/// 2. no third live ray `t != p, q` has `supp(t) ⊆ supp(p) ∪ supp(q)`.
///
/// When `HOLO != 0`, each witness `t` is first screened by a single 64-bit word check on the
/// hologram word `w = WORDS - 1`: `(holo_t & union_holo) != holo_t` immediately rejects `t` without
/// touching the active words. When `HOLO == 0`, the `if (0 != 0)` guard folds away completely in
/// both MSL and CUDA.
#[cuda(WORDS = 4, HOLO = 1)]
#[metal(WORDS = 4, HOLO = 1)]
pub const fn gale_adjacent_pair<const WORDS: usize, const HOLO: usize>(
    masks: &[u64],
    live: usize,
    p: usize,
    q: usize,
    max_union: u32,
) -> i32 {
    let real_words: usize = WORDS - HOLO;
    let p_base: usize = p * WORDS;
    let q_base: usize = q * WORDS;
    let mut u_mask: [u64; WORDS] = [0; WORDS];
    let mut u_pop: u32 = 0;
    let mut w: usize = 0;
    while w < real_words {
        let v: u64 = masks[p_base + w] | masks[q_base + w];
        u_mask[w] = v;
        u_pop += popcount(v);
        w += 1;
    }
    if u_pop > max_union {
        return 0;
    }
    let mut u_holo: u64 = 0;
    if HOLO != 0 {
        u_holo = masks[p_base + (WORDS - 1)] | masks[q_base + (WORDS - 1)];
        u_mask[WORDS - 1] = u_holo;
    }
    let mut adjacent: i32 = 1;
    let mut t: usize = 0;
    while t < live {
        if t != p && t != q {
            let t_base: usize = t * WORDS;
            let mut subset: bool = true;
            if HOLO != 0 {
                let th: u64 = masks[t_base + (WORDS - 1)];
                if (th & u_holo) != th {
                    subset = false;
                }
            }
            if subset {
                let mut ww: usize = 0;
                while ww < real_words {
                    let mw: u64 = masks[t_base + ww];
                    if (mw & u_mask[ww]) != mw {
                        subset = false;
                        ww = real_words;
                    }
                    ww += 1;
                }
            }
            if subset {
                adjacent = 0;
                t = live;
            }
        }
        t += 1;
    }
    adjacent
}
