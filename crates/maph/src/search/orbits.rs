//! Fixed-size orbit reduction for rays: no `Vec`, no `HashMap`, no `Frac`.
//!
//! The group action is a list of integer matrices (the contragredient action of each generator with its
//! denominators cleared; rays are projective so any positive scalar is irrelevant). Orbit traversal uses
//! bounded arrays and counted loops, so the same body can be emitted as a Metal/CUDA kernel.

use super::wide::Wide;

/// Primitive integer ray: divide by the gcd of the coordinates and fix the sign convention (first
/// nonzero coordinate positive). `const` and loop-only.
pub const fn primitive_in_place<const DIM: usize>(v: &mut [i128; DIM]) {
    let mut g: i128 = 0;
    let mut i = 0;
    while i < DIM {
        let x = if v[i] < 0 { -v[i] } else { v[i] };
        let mut a = g;
        let mut b = x;
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        g = a;
        i += 1;
    }
    if g == 0 {
        return;
    }
    i = 0;
    while i < DIM {
        v[i] /= g;
        i += 1;
    }
    i = 0;
    while i < DIM {
        if v[i] != 0 {
            if v[i] < 0 {
                let mut j = 0;
                while j < DIM {
                    v[j] = -v[j];
                    j += 1;
                }
            }
            return;
        }
        i += 1;
    }
}

/// The orbit table of an invariant ray list under the given generator matrices.
pub struct OrbitTable<const CAP: usize> {
    /// Index of each orbit's first ray in the input.
    pub reps: [u32; CAP],
    pub rep_count: usize,
    /// Orbit id of each ray, or `u32::MAX` when unassigned.
    pub orbit_of: [u32; CAP],
    /// Size of each orbit.
    pub size_of: [u32; CAP],
    /// False when some group image was missing from the ray list (the list was not invariant).
    pub complete: bool,
}

/// Orbit table from precomputed generator images: `images[g][i]` is the index of generator `g`'s
/// image of ray `i`, or `u32::MAX` if the list is not invariant. No matrices, no rationals, no heap;
/// the group action itself is evaluated once into this table (for the row-permutation action on
/// evaluations it is just a permutation, and for the dual coordinates it is `ray_action_on_rays`).
pub fn orbit_reduce_actions<const CAP: usize, const GENS: usize>(
    count: usize,
    images: &[[u32; CAP]; GENS],
) -> OrbitTable<CAP> {
    let mut table = OrbitTable::<CAP> {
        reps: [0u32; CAP],
        rep_count: 0,
        orbit_of: [u32::MAX; CAP],
        size_of: [0u32; CAP],
        complete: true,
    };
    let mut stack = [0u32; CAP];
    let mut start = 0usize;
    while start < count {
        if table.orbit_of[start] == u32::MAX {
            let id = table.rep_count as u32;
            table.reps[table.rep_count] = start as u32;
            table.rep_count += 1;
            let mut top = 0usize;
            stack[0] = start as u32;
            top += 1;
            table.orbit_of[start] = id;
            let mut size = 0u32;
            while top > 0 {
                top -= 1;
                let k = stack[top] as usize;
                size += 1;
                let mut gi = 0usize;
                while gi < GENS {
                    let found = images[gi][k];
                    if found == u32::MAX {
                        table.complete = false;
                    } else if table.orbit_of[found as usize] == u32::MAX {
                        table.orbit_of[found as usize] = id;
                        if top < CAP {
                            stack[top] = found;
                            top += 1;
                        }
                    }
                    gi += 1;
                }
            }
            table.size_of[id as usize] = size;
        }
        start += 1;
    }
    table
}

/// Primitive normalisation of a Wide ray vector (gcd over coordinates, first nonzero positive).
pub fn primitive_wide<const DIM: usize, const W: usize>(v: &mut [Wide<W>; DIM]) {
    let mut g = Wide::<W>::zero();
    let mut i = 0;
    while i < DIM {
        if !v[i].is_zero() {
            g = g.gcd(v[i]);
        }
        i += 1;
    }
    if g.is_zero() {
        return;
    }
    let mut i = 0;
    while i < DIM {
        v[i] = v[i].div_exact(g);
        i += 1;
    }
}

/// Apply a cleared-denominator Wide generator matrix to a Wide ray and re-primitivise.
pub fn apply_wide<const DIM: usize, const W: usize>(
    matrix: &[[Wide<W>; DIM]; DIM],
    ray: &[Wide<W>; DIM],
) -> [Wide<W>; DIM] {
    let mut out = [Wide::<W>::zero(); DIM];
    let mut r = 0;
    while r < DIM {
        let mut total = Wide::<W>::zero();
        let mut c = 0;
        while c < DIM {
            if !matrix[r][c].is_zero() && !ray[c].is_zero() {
                total = total.add(matrix[r][c].mul(ray[c]));
            }
            c += 1;
        }
        out[r] = total;
        r += 1;
    }
    primitive_wide(&mut out);
    out
}

/// Orbit reduction with the group action evaluated inside the kernel in exact Wide arithmetic.
pub fn orbit_reduce_wide<const DIM: usize, const CAP: usize, const GENS: usize, const W: usize>(
    count: usize,
    rays: &[[Wide<W>; DIM]; CAP],
    matrices: &[[[Wide<W>; DIM]; DIM]; GENS],
) -> OrbitTable<CAP> {
    let mut table = OrbitTable::<CAP> {
        reps: [0u32; CAP],
        rep_count: 0,
        orbit_of: [u32::MAX; CAP],
        size_of: [0u32; CAP],
        complete: true,
    };
    let mut stack = [0u32; CAP];
    let mut start = 0usize;
    while start < count {
        if table.orbit_of[start] == u32::MAX {
            let id = table.rep_count as u32;
            table.reps[table.rep_count] = start as u32;
            table.rep_count += 1;
            let mut top = 0usize;
            stack[0] = start as u32;
            top += 1;
            table.orbit_of[start] = id;
            let mut size = 0u32;
            while top > 0 {
                top -= 1;
                let k = stack[top] as usize;
                size += 1;
                let mut gi = 0usize;
                while gi < GENS {
                    let image = apply_wide::<DIM, W>(&matrices[gi], &rays[k]);
                    let mut found = u32::MAX;
                    let mut j = 0usize;
                    while j < count {
                        if rays[j] == image {
                            found = j as u32;
                            break;
                        }
                        j += 1;
                    }
                    if found == u32::MAX {
                        table.complete = false;
                    } else if table.orbit_of[found as usize] == u32::MAX {
                        table.orbit_of[found as usize] = id;
                        if top < CAP {
                            stack[top] = found;
                            top += 1;
                        }
                    }
                    gi += 1;
                }
            }
            table.size_of[id as usize] = size;
        }
        start += 1;
    }
    table
}

/// Dot product of two Wide vectors (row · ray), exact in the fixed width.
pub fn dot_wide<const DIM: usize, const W: usize>(
    a: &[Wide<W>; DIM],
    b: &[Wide<W>; DIM],
) -> Wide<W> {
    let mut total = Wide::<W>::zero();
    let mut i = 0;
    while i < DIM {
        if !a[i].is_zero() && !b[i].is_zero() {
            total = total.add(a[i].mul(b[i]));
        }
        i += 1;
    }
    total
}

/// The double-description combination of two rays on opposite sides of a row:
/// `fresh = (a·p) q - (a·q) p`, then primitive. `dp` and `dq` are `a·p` and `a·q`.
pub fn combine_wide<const DIM: usize, const W: usize>(
    p: &[Wide<W>; DIM],
    q: &[Wide<W>; DIM],
    dp: Wide<W>,
    dq: Wide<W>,
) -> [Wide<W>; DIM] {
    let mut out = [Wide::<W>::zero(); DIM];
    let mut k = 0;
    while k < DIM {
        out[k] = dp.mul(q[k]).sub(dq.mul(p[k]));
        k += 1;
    }
    primitive_wide(&mut out);
    out
}

/// Sign of a Wide value: -1, 0 or 1.
pub fn sign_wide<const W: usize>(x: &Wide<W>) -> i32 {
    if x.is_zero() {
        0
    } else if x.neg {
        -1
    } else {
        1
    }
}

/// One double-description row step on a fixed-size ray arena with zero-set masks, in Wide arithmetic.
///
/// Adds the inequality `row >= 0` (at `row_index`): carries positive and zero rays (setting the row bit
/// on zeros), combines adjacent positive×negative pairs (`fresh = (row·p) q - (row·q) p`), unions
/// masks on duplicate rays, and writes the next state into `out_rays[..new_count]` / `out_masks`.
/// Returns `(new_count, complete)`; `complete == false` means the output arena `OUT` overflowed.
pub fn row_step_wide<
    const DIM: usize,
    const CAP: usize,
    const OUT: usize,
    const W: usize,
    const MWORDS: usize,
>(
    rays: &[[Wide<W>; DIM]; CAP],
    masks: &[[u64; MWORDS]; CAP],
    count: usize,
    row: &[Wide<W>; DIM],
    row_index: usize,
    out_rays: &mut [[Wide<W>; DIM]; OUT],
    out_masks: &mut [[u64; MWORDS]; OUT],
) -> (usize, bool) {
    let mut dots = [Wide::<W>::zero(); CAP];
    let mut signs = [0i8; CAP];
    let mut i = 0;
    while i < count {
        dots[i] = dot_wide::<DIM, W>(row, &rays[i]);
        signs[i] = sign_wide(&dots[i]) as i8;
        i += 1;
    }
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
        if live < OUT {
            out_rays[live] = ray;
            out_masks[live] = mask;
            live += 1;
        } else {
            complete = false;
        }
    };
    // positive and zero rays carry over (zeros get the row bit)
    i = 0;
    while i < count {
        if signs[i] >= 0 {
            let mut mask = masks[i];
            if signs[i] == 0 && row_index / 64 < MWORDS {
                mask[row_index / 64] |= 1u64 << (row_index % 64);
            }
            insert(rays[i], mask);
        }
        i += 1;
    }
    // adjacent opposite-sign pairs
    let mut tp = 0usize;
    while tp < count {
        if signs[tp] > 0 {
            let mut tn = 0usize;
            while tn < count {
                if signs[tn] < 0 {
                    let mut inter = [0u64; MWORDS];
                    let mut shared = 0u32;
                    let mut w = 0;
                    while w < MWORDS {
                        inter[w] = masks[tp][w] & masks[tn][w];
                        shared += inter[w].count_ones();
                        w += 1;
                    }
                    if (shared as usize) >= DIM.saturating_sub(2) {
                        // adjacent iff no third ray vanishes on everything both vanish on
                        let mut adjacent = true;
                        let mut other = 0usize;
                        while other < count {
                            if other != tp && other != tn {
                                let mut contains = true;
                                let mut w2 = 0;
                                while w2 < MWORDS {
                                    if inter[w2] & !masks[other][w2] != 0 {
                                        contains = false;
                                        break;
                                    }
                                    w2 += 1;
                                }
                                if contains {
                                    adjacent = false;
                                    break;
                                }
                            }
                            other += 1;
                        }
                        if adjacent {
                            let fresh =
                                combine_wide::<DIM, W>(&rays[tp], &rays[tn], dots[tp], dots[tn]);
                            let mut zero_ray = true;
                            let mut k = 0;
                            while k < DIM {
                                if !fresh[k].is_zero() {
                                    zero_ray = false;
                                    break;
                                }
                                k += 1;
                            }
                            if !zero_ray {
                                let mut mask = inter;
                                if row_index / 64 < MWORDS {
                                    mask[row_index / 64] |= 1u64 << (row_index % 64);
                                }
                                insert(fresh, mask);
                            }
                        }
                    }
                }
                tn += 1;
            }
        }
        tp += 1;
    }
    (live, complete)
}

/// Sweep a fixed-size row step through a list of rows (fixed arrays, no heap): carries the arena
/// forward with a caller-provided workspace, returning the final ray count. `complete` turns false on
/// overflow of the arena (or the workspace, which has the same capacity).
pub fn sweep_wide<const DIM: usize, const CAP: usize, const W: usize, const MWORDS: usize>(
    rays: &mut [[Wide<W>; DIM]; CAP],
    masks: &mut [[u64; MWORDS]; CAP],
    count: usize,
    rows: &[[Wide<W>; DIM]],
    row_offset: usize,
    work_rays: &mut [[Wide<W>; DIM]; CAP],
    work_masks: &mut [[u64; MWORDS]; CAP],
) -> (usize, bool) {
    let mut cur = count;
    let mut complete = true;
    let mut ri = 0usize;
    while ri < rows.len() {
        let (n, ok) = row_step_wide::<DIM, CAP, CAP, W, MWORDS>(
            rays,
            masks,
            cur,
            &rows[ri],
            row_offset + ri,
            work_rays,
            work_masks,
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

/// Total order on signed Wide integers (any fixed order works for canonical representatives).
pub fn cmp_wide<const W: usize>(a: &Wide<W>, b: &Wide<W>) -> i32 {
    let sa = if a.is_zero() {
        0
    } else if a.neg {
        -1
    } else {
        1
    };
    let sb = if b.is_zero() {
        0
    } else if b.neg {
        -1
    } else {
        1
    };
    if sa != sb {
        return if sa < sb { -1 } else { 1 };
    }
    if sa == 0 {
        return 0;
    }
    let m = Wide::<W>::cmp_mag(&a.mag, &b.mag);
    if sa > 0 { m } else { -m }
}

/// Lexicographic comparison of two rays in the fixed Wide order.
pub fn cmp_ray_wide<const DIM: usize, const W: usize>(
    a: &[Wide<W>; DIM],
    b: &[Wide<W>; DIM],
) -> i32 {
    let mut i = 0usize;
    while i < DIM {
        let c = cmp_wide(&a[i], &b[i]);
        if c != 0 {
            return c;
        }
        i += 1;
    }
    0
}

/// Canonical (lexicographically least) representative of a ray's orbit under the generator
/// matrices, computed by BFS in a caller-provided fixed workspace. Returns
/// `(canonical_ray, orbit_size, complete)`.
pub fn canonical_orbit_wide<
    const DIM: usize,
    const OC: usize,
    const GENS: usize,
    const W: usize,
>(
    ray: &[Wide<W>; DIM],
    matrices: &[[[Wide<W>; DIM]; DIM]; GENS],
    workspace: &mut [[Wide<W>; DIM]; OC],
) -> ([Wide<W>; DIM], usize, bool) {
    let mut count = 0usize;
    let mut complete = true;
    workspace[0] = *ray;
    count = 1;
    let mut best = *ray;
    let mut head = 0usize;
    while head < count {
        let mut gi = 0usize;
        while gi < GENS {
            let img = apply_wide::<DIM, W>(&matrices[gi], &workspace[head]);
            let mut found = false;
            let mut j = 0usize;
            while j < count {
                if workspace[j] == img {
                    found = true;
                    break;
                }
                j += 1;
            }
            if !found {
                if count < OC {
                    workspace[count] = img;
                    count += 1;
                } else {
                    complete = false;
                }
            }
            if cmp_ray_wide::<DIM, W>(&img, &best) < 0 {
                best = img;
            }
            gi += 1;
        }
        head += 1;
    }
    (best, count, complete)
}

/// Insert a ray into a fixed-size quotient state keyed by its canonical orbit representative.
/// If the canonical representative is already present, its mask is unioned; otherwise the
/// canonical ray, mask and orbit size are appended. Returns `(fresh, complete)`.
pub fn quotient_insert_wide<
    const DIM: usize,
    const CAP: usize,
    const OC: usize,
    const GENS: usize,
    const W: usize,
    const MWORDS: usize,
>(
    ray: &[Wide<W>; DIM],
    mask: [u64; MWORDS],
    matrices: &[[[Wide<W>; DIM]; DIM]; GENS],
    reps: &mut [[Wide<W>; DIM]; CAP],
    rep_masks: &mut [[u64; MWORDS]; CAP],
    rep_sizes: &mut [u32; CAP],
    count: &mut usize,
    workspace: &mut [[Wide<W>; DIM]; OC],
) -> (bool, bool) {
    let (canon, size, complete) =
        canonical_orbit_wide::<DIM, OC, GENS, W>(ray, matrices, workspace);
    let mut i = 0usize;
    while i < *count {
        if reps[i] == canon {
            let mut w = 0usize;
            while w < MWORDS {
                rep_masks[i][w] |= mask[w];
                w += 1;
            }
            return (false, complete);
        }
        i += 1;
    }
    if *count < CAP {
        let i = *count;
        reps[i] = canon;
        rep_masks[i] = mask;
        rep_sizes[i] = size as u32;
        *count += 1;
        (true, complete)
    } else {
        (false, false)
    }
}

/// Apply a row permutation to a zero-set mask: bit `p` moves to bit `perm[p]`.
pub fn permute_mask<const MWORDS: usize>(mask: &[u64; MWORDS], perm: &[usize]) -> [u64; MWORDS] {
    let mut out = [0u64; MWORDS];
    let mut w = 0usize;
    while w < MWORDS {
        let mut bits = mask[w];
        while bits != 0 {
            let b = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let p = w * 64 + b;
            if p < perm.len() {
                let q = perm[p];
                if q / 64 < MWORDS {
                    out[q / 64] |= 1u64 << (q % 64);
                }
            }
        }
        w += 1;
    }
    out
}

/// One quotient row step over an H-invariant quotient state, where `row` is fixed by H (so its
/// sign is constant on each H-orbit). `mats[h]` and `perms[h]` are the linear action and row
/// permutation of every element of H. Carries positive/zero orbit reps and enumerates adjacent
/// positive×negative pairs as `(rep_i, h·rep_j)` modulo the simultaneous H-action; fresh rays are
/// inserted by canonical orbit representative. Fixed arrays only; the group element list is the
/// caller's finite H.
pub fn quotient_row_step_wide<
    const DIM: usize,
    const CAP: usize,
    const OC: usize,
    const HORD: usize,
    const W: usize,
    const MWORDS: usize,
>(
    row: &[Wide<W>; DIM],
    row_index: usize,
    mats: &[[[Wide<W>; DIM]; DIM]; HORD],
    perms: &[&[usize]; HORD],
    reps: &[[Wide<W>; DIM]; CAP],
    rep_masks: &[[u64; MWORDS]; CAP],
    rep_sizes: &[u32; CAP],
    count: usize,
    out_reps: &mut [[Wide<W>; DIM]; CAP],
    out_masks: &mut [[u64; MWORDS]; CAP],
    out_sizes: &mut [u32; CAP],
    out_count: &mut usize,
    workspace: &mut [[Wide<W>; DIM]; OC],
) -> bool {
    let _ = rep_sizes;
    *out_count = 0usize;
    let mut complete = true;
    let mut dots = [Wide::<W>::zero(); CAP];
    let mut signs = [0i8; CAP];
    let mut i = 0usize;
    while i < count {
        dots[i] = dot_wide::<DIM, W>(row, &reps[i]);
        signs[i] = sign_wide(&dots[i]) as i8;
        i += 1;
    }
    // carry positive and zero representatives (row bit on zeros)
    i = 0;
    while i < count {
        if signs[i] >= 0 {
            let mut mask = rep_masks[i];
            if signs[i] == 0 && row_index / 64 < MWORDS {
                mask[row_index / 64] |= 1u64 << (row_index % 64);
            }
            let (_, ok) = quotient_insert_wide::<DIM, CAP, OC, HORD, W, MWORDS>(
                &reps[i], mask, mats, out_reps, out_masks, out_sizes, out_count, workspace,
            );
            complete &= ok;
        }
        i += 1;
    }
    // positive × negative orbit representatives; enumerate h·q for h in H
    let mut pi = 0usize;
    while pi < count {
        if signs[pi] > 0 {
            let mut ni = 0usize;
            while ni < count {
                if signs[ni] < 0 {
                    let mut hi = 0usize;
                    while hi < HORD {
                        let q = apply_wide::<DIM, W>(&mats[hi], &reps[ni]);
                        let qmask = permute_mask::<MWORDS>(&rep_masks[ni], perms[hi]);
                        let mut inter = [0u64; MWORDS];
                        let mut shared = 0u32;
                        let mut w = 0usize;
                        while w < MWORDS {
                            inter[w] = rep_masks[pi][w] & qmask[w];
                            shared += inter[w].count_ones();
                            w += 1;
                        }
                        if (shared as usize) >= DIM.saturating_sub(2) {
                            // witness scan over the full H-invariant state, row by row modulo H
                            let mut adjacent = true;
                            let mut ri = 0usize;
                            'witness: while ri < count {
                                let mut gi = 0usize;
                                while gi < HORD {
                                    let rimg = apply_wide::<DIM, W>(&mats[gi], &reps[ri]);
                                    if rimg != reps[pi] && rimg != q {
                                        let rmask =
                                            permute_mask::<MWORDS>(&rep_masks[ri], perms[gi]);
                                        let mut contains = true;
                                        let mut w2 = 0usize;
                                        while w2 < MWORDS {
                                            if inter[w2] & !rmask[w2] != 0 {
                                                contains = false;
                                                break;
                                            }
                                            w2 += 1;
                                        }
                                        if contains {
                                            adjacent = false;
                                            break 'witness;
                                        }
                                    }
                                    gi += 1;
                                }
                                ri += 1;
                            }
                            if adjacent {
                                let dq = dot_wide::<DIM, W>(row, &q);
                                let fresh = combine_wide::<DIM, W>(&reps[pi], &q, dots[pi], dq);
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
                                    let mut mask = inter;
                                    if row_index / 64 < MWORDS {
                                        mask[row_index / 64] |= 1u64 << (row_index % 64);
                                    }
                                    let (_, ok) =
                                        quotient_insert_wide::<DIM, CAP, OC, HORD, W, MWORDS>(
                                            &fresh, mask, mats, out_reps, out_masks, out_sizes,
                                            out_count, workspace,
                                        );
                                    complete &= ok;
                                }
                            }
                        }
                        hi += 1;
                    }
                }
                ni += 1;
            }
        }
        pi += 1;
    }
    complete
}

/// Fixed-size quotient state: canonical orbit representatives, their representative masks, and
/// orbit sizes. Bundles the parallel arrays so callers can compose insert/iterate steps cleanly.
pub struct QuotientState<const DIM: usize, const CAP: usize, const MWORDS: usize, const W: usize> {
    pub rays: [[Wide<W>; DIM]; CAP],
    pub masks: [[u64; MWORDS]; CAP],
    pub sizes: [u32; CAP],
    pub count: usize,
}

impl<const DIM: usize, const CAP: usize, const MWORDS: usize, const W: usize>
    QuotientState<DIM, CAP, MWORDS, W>
{
    pub fn empty() -> Self {
        Self {
            rays: [[Wide::zero(); DIM]; CAP],
            masks: [[0u64; MWORDS]; CAP],
            sizes: [0u32; CAP],
            count: 0,
        }
    }

    pub fn clear(&mut self) {
        self.count = 0;
    }

    /// Iterate over the populated orbit representatives as `(ray, mask, orbit_size)`.
    pub fn iter(&self) -> impl Iterator<Item = (&[Wide<W>; DIM], &[u64; MWORDS], u32)> {
        self.rays[..self.count]
            .iter()
            .zip(self.masks[..self.count].iter())
            .zip(self.sizes[..self.count].iter())
            .map(|((r, m), &s)| (r, m, s))
    }

    pub fn insert<const OC: usize, const GENS: usize>(
        &mut self,
        ray: &[Wide<W>; DIM],
        mask: [u64; MWORDS],
        matrices: &[[[Wide<W>; DIM]; DIM]; GENS],
        workspace: &mut [[Wide<W>; DIM]; OC],
    ) -> (bool, bool) {
        quotient_insert_wide::<DIM, CAP, OC, GENS, W, MWORDS>(
            ray,
            mask,
            matrices,
            &mut self.rays,
            &mut self.masks,
            &mut self.sizes,
            &mut self.count,
            workspace,
        )
    }
}

/// Expand orbit representatives into their full invariant ray set under the generator matrices
/// (fixed arrays, bounded BFS over the output arena). Returns `(rays, count, complete)`.
pub fn expand_orbits_wide<
    const DIM: usize,
    const CAP: usize,
    const OUT: usize,
    const W: usize,
    const GENS: usize,
>(
    reps: &[[Wide<W>; DIM]; CAP],
    rep_count: usize,
    matrices: &[[[Wide<W>; DIM]; DIM]; GENS],
    out: &mut [[Wide<W>; DIM]; OUT],
) -> (usize, bool) {
    let mut count = 0usize;
    let mut complete = true;
    let mut r = 0usize;
    while r < rep_count {
        let mut present = false;
        let mut j = 0usize;
        while j < count {
            if out[j] == reps[r] {
                present = true;
                break;
            }
            j += 1;
        }
        if !present {
            if count >= OUT {
                complete = false;
                break;
            }
            out[count] = reps[r];
            count += 1;
        }
        let mut head = 0usize; // walk all current output entries; new images append after count
        while head < count {
            let mut gi = 0usize;
            while gi < GENS {
                let img = apply_wide::<DIM, W>(&matrices[gi], &out[head]);
                let mut found = false;
                let mut q = 0usize;
                while q < count {
                    if out[q] == img {
                        found = true;
                        break;
                    }
                    q += 1;
                }
                if !found {
                    if count < OUT {
                        out[count] = img;
                        count += 1;
                    } else {
                        complete = false;
                        break;
                    }
                }
                gi += 1;
            }
            if !complete {
                break;
            }
            head += 1;
        }
        if !complete {
            break;
        }
        r += 1;
    }
    (count, complete)
}
