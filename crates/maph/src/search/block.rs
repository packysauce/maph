//! The fixed-width 2^15-ray block layout for the GPU path: layout constants, bitset splits and
//! candidate-pair bitsets, all slice-based so the same code sits on device buffers.

use super::orbits::{dot_wide, sign_wide};
use super::wide::Wide;

/// The block capacity for the 144/240-row cones: 32,768 = 2^15 covers the 29,497-ray 144-cone.
pub const BLOCK_CAP: usize = 1 << 15;
/// `u64` words in one bitset over BLOCK_CAP rays.
pub const BLOCK_WORDS: usize = BLOCK_CAP / 64;

/// Split the rays by the sign of `row · ray` into three bitsets (each `ceil(count/64)` words long).
/// Zero rays get their bit in `zero`; `pos`/`neg` get theirs accordingly.
pub fn row_split<const DIM: usize, const W: usize>(
    rays: &[[Wide<W>; DIM]],
    count: usize,
    row: &[Wide<W>; DIM],
    pos: &mut [u64],
    neg: &mut [u64],
    zero: &mut [u64],
) {
    let words = (count + 63) / 64;
    let mut w = 0usize;
    while w < words {
        pos[w] = 0;
        neg[w] = 0;
        zero[w] = 0;
        w += 1;
    }
    let mut i = 0usize;
    while i < count {
        let d = dot_wide::<DIM, W>(row, &rays[i]);
        match sign_wide(&d) {
            1 => pos[i / 64] |= 1u64 << (i % 64),
            -1 => neg[i / 64] |= 1u64 << (i % 64),
            _ => zero[i / 64] |= 1u64 << (i % 64),
        }
        i += 1;
    }
}

/// Candidate-pair row for one positive ray `p`: for each negative ray `q` set bit `q` in `out`
/// when the pair passes the shared-row-count filter (`>= dim - 2` shared zero rows) and no third
/// ray `r` contains the common zero set. `out` has `ceil(count/64)` words (same indexing as `neg`).
pub fn candidate_row<const MWORDS: usize>(
    p: usize,
    tp: usize,
    tn: usize,
    dim: usize,
    masks: &[[u64; MWORDS]],
    neg: &[u64],
    count: usize,
    out: &mut [u64],
) {
    let words = (count + 63) / 64;
    let mut w = 0usize;
    while w < words {
        out[w] = 0;
        w += 1;
    }
    let nwords = (count + 63) / 64;
    let mut word = 0usize;
    while word < nwords {
        let mut bits = neg[word];
        while bits != 0 {
            let b = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let q = word * 64 + b;
            if q < count && q != tp && q != tn {
                let mut inter = [0u64; MWORDS];
                let mut shared = 0u32;
                let mut k = 0usize;
                while k < MWORDS {
                    inter[k] = masks[tp][k] & masks[q][k];
                    shared += inter[k].count_ones();
                    k += 1;
                }
                if (shared as usize) >= dim.saturating_sub(2) {
                    let mut adjacent = true;
                    let mut r = 0usize;
                    while r < count {
                        if r != tp && r != q {
                            let mut contains = true;
                            let mut k2 = 0usize;
                            while k2 < MWORDS {
                                if inter[k2] & !masks[r][k2] != 0 {
                                    contains = false;
                                    break;
                                }
                                k2 += 1;
                            }
                            if contains {
                                adjacent = false;
                                break;
                            }
                        }
                        r += 1;
                    }
                    if adjacent {
                        out[q / 64] |= 1u64 << (q % 64);
                    }
                }
            }
        }
        word += 1;
    }
    let _ = p;
}
