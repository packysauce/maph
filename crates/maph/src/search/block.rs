//! The fixed-width 2^15-ray block layout for the GPU path: layout constants, bitset splits and
//! candidate-pair bitsets, all slice-based so the same code sits on device buffers.

use super::orbits::{combine_wide, dot_wide, sign_wide};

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

/// One DD row step over slice-backed buffers (heap/device): uses `row_split` bitsets and
/// `candidate_row` to enumerate adjacent positive×negative pairs, writes the next state into
/// `out_rays`/`out_masks`, and returns `(new_count, complete)`.
pub fn row_step_block<const DIM: usize, const W: usize, const MWORDS: usize>(
    rays: &[[Wide<W>; DIM]],
    masks: &[[u64; MWORDS]],
    count: usize,
    row: &[Wide<W>; DIM],
    row_index: usize,
    out_rays: &mut [[Wide<W>; DIM]],
    out_masks: &mut [[u64; MWORDS]],
    pos: &mut [u64],
    neg: &mut [u64],
    zero: &mut [u64],
    cand: &mut [u64],
) -> (usize, bool) {
    row_split::<DIM, W>(rays, count, row, pos, neg, zero);
    let words = (count + 63) / 64;
    let mut live = 0usize;
    let mut complete = true;
    let mut insert = |ray: [Wide<W>; DIM], mask: [u64; MWORDS]| {
        let mut j = 0usize;
        while j < live {
            if out_rays[j] == ray {
                let mut w = 0;
                while w < MWORDS {
                    out_masks[j][w] |= mask[w];
                    w += 1;
                }
                return;
            }
            j += 1;
        }
        if live < out_rays.len() {
            out_rays[live] = ray;
            out_masks[live] = mask;
            live += 1;
        } else {
            complete = false;
        }
    };
    // carry positive and zero rays
    let mut word = 0usize;
    while word < words {
        let mut bits = pos[word] | zero[word];
        while bits != 0 {
            let b = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let i = word * 64 + b;
            if i < count {
                let mut mask = masks[i];
                if (zero[word] >> b) & 1 == 1 && row_index / 64 < MWORDS {
                    mask[row_index / 64] |= 1u64 << (row_index % 64);
                }
                insert(rays[i], mask);
            }
        }
        word += 1;
    }
    // pairs: for each positive p, candidate bitset over negatives
    let mut pw = 0usize;
    while pw < words {
        let mut pbits = pos[pw];
        while pbits != 0 {
            let pb = pbits.trailing_zeros() as usize;
            pbits &= pbits - 1;
            let p = pw * 64 + pb;
            if p < count {
                candidate_row::<MWORDS>(p, p, p, DIM, masks, neg, count, cand);
                let dp = dot_wide::<DIM, W>(row, &rays[p]);
                let mut qw = 0usize;
                while qw < words {
                    let mut qbits = cand[qw];
                    while qbits != 0 {
                        let qb = qbits.trailing_zeros() as usize;
                        qbits &= qbits - 1;
                        let q = qw * 64 + qb;
                        if q < count {
                            let dq = dot_wide::<DIM, W>(row, &rays[q]);
                            let fresh = combine_wide::<DIM, W>(&rays[p], &rays[q], dp, dq);
                            let mut zero_ray = true;
                            let mut k = 0usize;
                            while k < DIM {
                                if !fresh[k].is_zero() {
                                    zero_ray = false;
                                    break;
                                }
                                k += 1;
                            }
                            if !zero_ray {
                                let mut mask = [0u64; MWORDS];
                                let mut w = 0usize;
                                while w < MWORDS {
                                    mask[w] = masks[p][w] & masks[q][w];
                                    w += 1;
                                }
                                if row_index / 64 < MWORDS {
                                    mask[row_index / 64] |= 1u64 << (row_index % 64);
                                }
                                insert(fresh, mask);
                            }
                        }
                    }
                    qw += 1;
                }
            }
        }
        pw += 1;
    }
    (live, complete)
}

/// Buckets for the fixed-size open-addressed ray table (one `u32` index per bucket; empty is
/// `u32::MAX`). Sized for the 32k block arena with load factor <= 1/2.
pub const BLOCK_TABLE: usize = 1 << 16;

/// FNV-style hash of a flat-layout ray, used by the fixed-size dedupe table.
pub fn ray_hash<const DIM: usize, const W: usize>(ray: &[Wide<W>; DIM]) -> usize {
    let mut h = 1469598103934665603u64;
    let mut i = 0usize;
    while i < DIM {
        let v = if ray[i].neg { !0u64 } else { 0u64 };
        h ^= v ^ ray[i].mag[0];
        h = h.wrapping_mul(1099511628211);
        if W > 1 {
            h ^= ray[i].mag[1];
            h = h.wrapping_mul(1099511628211);
        }
        i += 1;
    }
    h as usize
}

/// One DD row step with a fixed-size open-addressed dedupe table instead of linear scanning the
/// live output. `table` must have length `BLOCK_TABLE` (or any power of two >= 2 * out cap) and is
/// cleared to `u32::MAX` here.
pub fn row_step_block_table<const DIM: usize, const W: usize, const MWORDS: usize>(
    rays: &[[Wide<W>; DIM]],
    masks: &[[u64; MWORDS]],
    count: usize,
    row: &[Wide<W>; DIM],
    row_index: usize,
    out_rays: &mut [[Wide<W>; DIM]],
    out_masks: &mut [[u64; MWORDS]],
    pos: &mut [u64],
    neg: &mut [u64],
    zero: &mut [u64],
    cand: &mut [u64],
    table: &mut [u32],
) -> (usize, bool) {
    let tslots = table.len();
    let mut t = 0usize;
    while t < tslots {
        table[t] = u32::MAX;
        t += 1;
    }
    row_split::<DIM, W>(rays, count, row, pos, neg, zero);
    let words = (count + 63) / 64;
    let mut live = 0usize;
    let mut complete = true;
    let mut insert = |ray: [Wide<W>; DIM], mask: [u64; MWORDS]| {
        let mut slot = ray_hash::<DIM, W>(&ray) % tslots;
        loop {
            let entry = table[slot];
            if entry == u32::MAX {
                if live < out_rays.len() {
                    out_rays[live] = ray;
                    out_masks[live] = mask;
                    table[slot] = live as u32;
                    live += 1;
                } else {
                    complete = false;
                }
                return;
            }
            let j = entry as usize;
            if out_rays[j] == ray {
                let mut w = 0;
                while w < MWORDS {
                    out_masks[j][w] |= mask[w];
                    w += 1;
                }
                return;
            }
            slot += 1;
            if slot == tslots {
                slot = 0;
            }
        }
    };
    // carry positive and zero rays
    let mut word = 0usize;
    while word < words {
        let mut bits = pos[word] | zero[word];
        while bits != 0 {
            let b = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let i = word * 64 + b;
            if i < count {
                let mut mask = masks[i];
                if (zero[word] >> b) & 1 == 1 && row_index / 64 < MWORDS {
                    mask[row_index / 64] |= 1u64 << (row_index % 64);
                }
                insert(rays[i], mask);
            }
        }
        word += 1;
    }
    // pairs: for each positive p, candidate bitset over negatives
    let mut pw = 0usize;
    while pw < words {
        let mut pbits = pos[pw];
        while pbits != 0 {
            let pb = pbits.trailing_zeros() as usize;
            pbits &= pbits - 1;
            let p = pw * 64 + pb;
            if p < count {
                candidate_row::<MWORDS>(p, p, p, DIM, masks, neg, count, cand);
                let dp = dot_wide::<DIM, W>(row, &rays[p]);
                let mut qw = 0usize;
                while qw < words {
                    let mut qbits = cand[qw];
                    while qbits != 0 {
                        let qb = qbits.trailing_zeros() as usize;
                        qbits &= qbits - 1;
                        let q = qw * 64 + qb;
                        if q < count {
                            let dq = dot_wide::<DIM, W>(row, &rays[q]);
                            let fresh = combine_wide::<DIM, W>(&rays[p], &rays[q], dp, dq);
                            let mut zero_ray = true;
                            let mut k = 0usize;
                            while k < DIM {
                                if !fresh[k].is_zero() {
                                    zero_ray = false;
                                    break;
                                }
                                k += 1;
                            }
                            if !zero_ray {
                                let mut mask = [0u64; MWORDS];
                                let mut w = 0usize;
                                while w < MWORDS {
                                    mask[w] = masks[p][w] & masks[q][w];
                                    w += 1;
                                }
                                if row_index / 64 < MWORDS {
                                    mask[row_index / 64] |= 1u64 << (row_index % 64);
                                }
                                insert(fresh, mask);
                            }
                        }
                    }
                    qw += 1;
                }
            }
        }
        pw += 1;
    }
    (live, complete)
}

/// Sweep a slice-backed block through all rows (host driver over the same buffer shapes the GPU
/// kernel uses). Returns `(count, complete)`.
pub fn sweep_block_slices<const DIM: usize, const W: usize, const MWORDS: usize>(
    rays: &mut [[Wide<W>; DIM]],
    masks: &mut [[u64; MWORDS]],
    count: usize,
    rows: &[[Wide<W>; DIM]],
    row_offset: usize,
    work_rays: &mut [[Wide<W>; DIM]],
    work_masks: &mut [[u64; MWORDS]],
    pos: &mut [u64],
    neg: &mut [u64],
    zero: &mut [u64],
    cand: &mut [u64],
) -> (usize, bool) {
    let mut cur = count;
    let mut complete = true;
    let mut ri = 0usize;
    while ri < rows.len() {
        let (n, ok) = row_step_block::<DIM, W, MWORDS>(
            rays,
            masks,
            cur,
            &rows[ri],
            row_offset + ri,
            work_rays,
            work_masks,
            pos,
            neg,
            zero,
            cand,
        );
        complete &= ok;
        let mut i = 0usize;
        while i < n {
            rays[i] = work_rays[i];
            masks[i] = work_masks[i];
            i += 1;
        }
        cur = n;
        if !complete {
            break;
        }
        ri += 1;
    }
    (cur, complete)
}

/// Build per-row postings: for each row bit `r`, a bitset (BLOCK_WORDS words) of the rays whose
/// zero-set mask contains `r`. `postings.len() == rows * BLOCK_WORDS`, counts `rows`.
pub fn build_postings<const MWORDS: usize>(
    masks: &[[u64; MWORDS]],
    count: usize,
    rows: usize,
    postings: &mut [u64],
    counts: &mut [u32],
) {
    let mut r = 0usize;
    while r < rows {
        counts[r] = 0;
        let base = r * BLOCK_WORDS;
        let mut w = 0usize;
        while w < BLOCK_WORDS {
            postings[base + w] = 0;
            w += 1;
        }
        r += 1;
    }
    let mut i = 0usize;
    while i < count {
        let mut mw = 0usize;
        while mw < MWORDS {
            let mut bits = masks[i][mw];
            while bits != 0 {
                let b = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let row = mw * 64 + b;
                if row < rows {
                    postings[row * BLOCK_WORDS + i / 64] |= 1u64 << (i % 64);
                    counts[row] += 1;
                }
            }
            mw += 1;
        }
        i += 1;
    }
}

/// Adjacency witness scan using the per-row posting bitsets instead of walking all `count` masks.
/// Any ray containing `inter = masks[p] & masks[q]` must lie in the posting list of every row in
/// `inter`; we pick the rarest row and scan only that list.
pub fn has_container_posted<const MWORDS: usize>(
    inter: &[u64; MWORDS],
    tp: usize,
    tq: usize,
    masks: &[[u64; MWORDS]],
    postings: &[u64],
    post_counts: &[u32],
) -> bool {
    let mut best_row = usize::MAX;
    let mut best_count = u32::MAX;
    let mut mw = 0usize;
    while mw < MWORDS {
        let mut bits = inter[mw];
        while bits != 0 {
            let b = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let row = mw * 64 + b;
            if (post_counts[row] as usize) < (best_count as usize) {
                best_count = post_counts[row];
                best_row = row;
            }
        }
        mw += 1;
    }
    if best_row == usize::MAX {
        return false;
    }
    let base = best_row * BLOCK_WORDS;
    let mut w = 0usize;
    while w < BLOCK_WORDS {
        let mut bits = postings[base + w];
        while bits != 0 {
            let b = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let other = w * 64 + b;
            if other != tp && other != tq {
                let mut contains = true;
                let mut k = 0usize;
                while k < MWORDS {
                    if inter[k] & !masks[other][k] != 0 {
                        contains = false;
                        break;
                    }
                    k += 1;
                }
                if contains {
                    return true;
                }
            }
        }
        w += 1;
    }
    false
}

/// Candidate-pair row using the posting index for the adjacency witness scan. Same semantics as
/// `candidate_row`.
pub fn candidate_row_posted<const MWORDS: usize>(
    p: usize,
    tp: usize,
    tn: usize,
    dim: usize,
    masks: &[[u64; MWORDS]],
    neg: &[u64],
    count: usize,
    postings: &[u64],
    post_counts: &[u32],
    out: &mut [u64],
) {
    let words = (count + 63) / 64;
    let mut w = 0usize;
    while w < words {
        out[w] = 0;
        w += 1;
    }
    let mut word = 0usize;
    while word < words {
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
                    if !has_container_posted::<MWORDS>(&inter, tp, q, masks, postings, post_counts)
                    {
                        out[q / 64] |= 1u64 << (q % 64);
                    }
                }
            }
        }
        word += 1;
    }
    let _ = p;
}

/// One DD row step over slice-backed buffers using the posting-indexed adjacency scan and the
/// fixed-size dedupe table. Same contract as `row_step_block`, plus `postings` (`rows*BLOCK_WORDS`)
/// and `post_counts` (`rows`) workspace arrays.
pub fn row_step_block_indexed<const DIM: usize, const W: usize, const MWORDS: usize>(
    rays: &[[Wide<W>; DIM]],
    masks: &[[u64; MWORDS]],
    count: usize,
    row: &[Wide<W>; DIM],
    row_index: usize,
    out_rays: &mut [[Wide<W>; DIM]],
    out_masks: &mut [[u64; MWORDS]],
    pos: &mut [u64],
    neg: &mut [u64],
    zero: &mut [u64],
    cand: &mut [u64],
    table: &mut [u32],
    postings: &mut [u64],
    post_counts: &mut [u32],
) -> (usize, bool) {
    let rows = MWORDS * 64;
    build_postings::<MWORDS>(masks, count, rows, postings, post_counts);
    let tslots = table.len();
    let mut t = 0usize;
    while t < tslots {
        table[t] = u32::MAX;
        t += 1;
    }
    row_split::<DIM, W>(rays, count, row, pos, neg, zero);
    let words = (count + 63) / 64;
    let mut live = 0usize;
    let mut complete = true;
    let mut insert = |ray: [Wide<W>; DIM], mask: [u64; MWORDS]| {
        let mut slot = ray_hash::<DIM, W>(&ray) % tslots;
        loop {
            let entry = table[slot];
            if entry == u32::MAX {
                if live < out_rays.len() {
                    out_rays[live] = ray;
                    out_masks[live] = mask;
                    table[slot] = live as u32;
                    live += 1;
                } else {
                    complete = false;
                }
                return;
            }
            let j = entry as usize;
            if out_rays[j] == ray {
                let mut w = 0;
                while w < MWORDS {
                    out_masks[j][w] |= mask[w];
                    w += 1;
                }
                return;
            }
            slot += 1;
            if slot == tslots {
                slot = 0;
            }
        }
    };
    let mut word = 0usize;
    while word < words {
        let mut bits = pos[word] | zero[word];
        while bits != 0 {
            let b = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let i = word * 64 + b;
            if i < count {
                let mut mask = masks[i];
                if (zero[word] >> b) & 1 == 1 && row_index / 64 < MWORDS {
                    mask[row_index / 64] |= 1u64 << (row_index % 64);
                }
                insert(rays[i], mask);
            }
        }
        word += 1;
    }
    let mut pw = 0usize;
    while pw < words {
        let mut pbits = pos[pw];
        while pbits != 0 {
            let pb = pbits.trailing_zeros() as usize;
            pbits &= pbits - 1;
            let p = pw * 64 + pb;
            if p < count {
                candidate_row_posted::<MWORDS>(
                    p,
                    p,
                    p,
                    DIM,
                    masks,
                    neg,
                    count,
                    postings,
                    post_counts,
                    cand,
                );
                let dp = dot_wide::<DIM, W>(row, &rays[p]);
                let mut qw = 0usize;
                while qw < words {
                    let mut qbits = cand[qw];
                    while qbits != 0 {
                        let qb = qbits.trailing_zeros() as usize;
                        qbits &= qbits - 1;
                        let q = qw * 64 + qb;
                        if q < count {
                            let dq = dot_wide::<DIM, W>(row, &rays[q]);
                            let fresh = combine_wide::<DIM, W>(&rays[p], &rays[q], dp, dq);
                            let mut zero_ray = true;
                            let mut k = 0usize;
                            while k < DIM {
                                if !fresh[k].is_zero() {
                                    zero_ray = false;
                                    break;
                                }
                                k += 1;
                            }
                            if !zero_ray {
                                let mut mask = [0u64; MWORDS];
                                let mut w = 0usize;
                                while w < MWORDS {
                                    mask[w] = masks[p][w] & masks[q][w];
                                    w += 1;
                                }
                                if row_index / 64 < MWORDS {
                                    mask[row_index / 64] |= 1u64 << (row_index % 64);
                                }
                                insert(fresh, mask);
                            }
                        }
                    }
                    qw += 1;
                }
            }
        }
        pw += 1;
    }
    (live, complete)
}

/// Sweep a slice-backed block with the posting-indexed adjacency scan and table dedupe.
pub fn sweep_block_slices_indexed<const DIM: usize, const W: usize, const MWORDS: usize>(
    rays: &mut [[Wide<W>; DIM]],
    masks: &mut [[u64; MWORDS]],
    count: usize,
    rows: &[[Wide<W>; DIM]],
    row_offset: usize,
    work_rays: &mut [[Wide<W>; DIM]],
    work_masks: &mut [[u64; MWORDS]],
    pos: &mut [u64],
    neg: &mut [u64],
    zero: &mut [u64],
    cand: &mut [u64],
    table: &mut [u32],
    postings: &mut [u64],
    post_counts: &mut [u32],
) -> (usize, bool) {
    let mut cur = count;
    let mut complete = true;
    let mut ri = 0usize;
    while ri < rows.len() {
        let (n, ok) = row_step_block_indexed::<DIM, W, MWORDS>(
            rays,
            masks,
            cur,
            &rows[ri],
            row_offset + ri,
            work_rays,
            work_masks,
            pos,
            neg,
            zero,
            cand,
            table,
            postings,
            post_counts,
        );
        complete &= ok;
        let mut i = 0usize;
        while i < n {
            rays[i] = work_rays[i];
            masks[i] = work_masks[i];
            i += 1;
        }
        cur = n;
        if !complete {
            break;
        }
        ri += 1;
    }
    (cur, complete)
}

/// Sweep a slice-backed block with the fixed-size open-addressed dedupe table.
pub fn sweep_block_slices_table<const DIM: usize, const W: usize, const MWORDS: usize>(
    rays: &mut [[Wide<W>; DIM]],
    masks: &mut [[u64; MWORDS]],
    count: usize,
    rows: &[[Wide<W>; DIM]],
    row_offset: usize,
    work_rays: &mut [[Wide<W>; DIM]],
    work_masks: &mut [[u64; MWORDS]],
    pos: &mut [u64],
    neg: &mut [u64],
    zero: &mut [u64],
    cand: &mut [u64],
    table: &mut [u32],
) -> (usize, bool) {
    let mut cur = count;
    let mut complete = true;
    let mut ri = 0usize;
    while ri < rows.len() {
        let (n, ok) = row_step_block_table::<DIM, W, MWORDS>(
            rays,
            masks,
            cur,
            &rows[ri],
            row_offset + ri,
            work_rays,
            work_masks,
            pos,
            neg,
            zero,
            cand,
            table,
        );
        complete &= ok;
        let mut i = 0usize;
        while i < n {
            rays[i] = work_rays[i];
            masks[i] = work_masks[i];
            i += 1;
        }
        cur = n;
        if !complete {
            break;
        }
        ri += 1;
    }
    (cur, complete)
}
