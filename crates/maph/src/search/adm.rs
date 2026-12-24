//! Unlimited-depth recursive ADM — the Rust port of the Haskell `Pebble.Adm` that closed the eight
//! ultra-symmetric classes of `(2,2,4,4)` (`#3, #6, #7, #8, #16, #17, #23, #24`), where the flat
//! Gale double description runs out of memory (`k = 80..192`) but the stabilisers are huge
//! (`|Stab_G(F)|` up to `41,472`).
//!
//! The method, one paragraph: to enumerate the facets of `conv(verts)` when `k = |verts| - rank`
//! is above the leaf cap, find ONE facet by exact polar tilting, then walk the facet-adjacency
//! graph by orbits under the stabiliser of `verts`: for each facet-orbit representative `F`,
//! enumerate the ridges of `F` (recursively, one rank down, modulo `Stab(F)`), pivot across each
//! ridge-orbit representative to the unique neighbouring facet, canonicalise it under the group,
//! and enqueue whatever has not been seen. Pyramid apexes are peeled first, which keeps the
//! recursion strictly decreasing in `k`. The port follows the Haskell statement for statement;
//! where the Haskell filtered full element lists, this uses Schreier stabiliser generators,
//! which fold the same orbits without enumerating them.
//!
//! The exact rational core — row reduction, nullspace vectors, the pivot across a sub-ridge, the
//! polar-tilting step — is written `const fn` over [`Frac`], whose arithmetic is itself `const`,
//! so the algebra is re-checked by the compiler on embedded fixtures at compile time (the tests
//! below const-evaluate a cube pivot); the drivers run the same functions at runtime.

use std::collections::{HashSet, VecDeque};

use super::facets::{
    affine_coordinates, behaviours, integer_ray, orbit_of_mask, tight_mask, vertex_generators,
};
use super::gale_dd::gale_constraints;
use super::pivot::{canonical_mask_hybrid, neighbour, ridges_with_retry, stabiliser_generators};
use crate::number::frac::Frac;
use rayon::prelude::*;
use std::io::Write as _;

/// The orbit-traversal cap the walk's own stabiliser machinery uses.
const TRAVERSAL_LIMIT: usize = 500_000;

/// A closed class's ADM report, the fields of the Haskell `RidgeAdmReport`.
#[derive(Clone, Debug)]
pub struct AdmReport {
    /// `|Stab_G(F)|`, the facet's stabiliser in the whole scenario group.
    pub stab_order: usize,
    /// How many `Stab_G(F)`-orbits of ridges the facet has.
    pub ridge_orbits: usize,
    /// How many ridges the facet has in total (orbit sizes summed).
    pub total_ridges: usize,
    /// The largest ridge, in vertices.
    pub max_ridge_verts: usize,
    /// The largest Gale dimension any leaf solve saw.
    pub max_sub_gale_k: usize,
    /// Which known classes the ridges swing to, sorted.
    pub classes_hit: Vec<usize>,
    /// Swung facets whose canonical form is not on the known list, if any.
    pub unlisted: Vec<Vec<i128>>,
    /// `false`: the recursion has no cap to exceed, so a finished run is always complete.
    pub truncated: bool,
}

// ---------------------------------------------------------------------------
// The exact rational core. Every function here is `const fn`: no allocation,
// no traits, only `Frac`'s own const arithmetic and loops over slices.
// ---------------------------------------------------------------------------

/// Reduced echelon form of `work` — `rows` rows of `dim` fractions laid out contiguously —
/// computed in place. The pivot column of pivot row `i` lands in `pivots[i]`, and the rank is
/// returned. `pivots` must have room for `rows` entries.
pub const fn rref_flat(work: &mut [Frac], rows: usize, dim: usize, pivots: &mut [usize]) -> usize {
    let mut rank = 0usize;
    let mut col = 0usize;
    while col < dim && rank < rows {
        let mut swap_with = rank;
        while swap_with < rows && work[swap_with * dim + col].is_zero() {
            swap_with += 1;
        }
        if swap_with == rows {
            col += 1;
            continue;
        }
        if swap_with != rank {
            let mut j = 0usize;
            while j < dim {
                let tmp = work[rank * dim + j];
                work[rank * dim + j] = work[swap_with * dim + j];
                work[swap_with * dim + j] = tmp;
                j += 1;
            }
        }
        let mut other = 0usize;
        while other < rows {
            if other != rank && !work[other * dim + col].is_zero() {
                let factor = work[other * dim + col].div(&work[rank * dim + col]);
                let mut k = col;
                while k < dim {
                    let product = factor.mul(&work[rank * dim + k]);
                    work[other * dim + k] = work[other * dim + k].sub(&product);
                    k += 1;
                }
            }
            other += 1;
        }
        // normalize the pivot row so its pivot entry is one: the nullspace read-off in
        // `nulls_of_reduced` quotes `-work[p][f]` against a unit pivot
        let pivot_value = work[rank * dim + col];
        let mut k = col;
        while k < dim {
            work[rank * dim + k] = work[rank * dim + k].div(&pivot_value);
            k += 1;
        }
        pivots[rank] = col;
        rank += 1;
        col += 1;
    }
    rank
}

/// The nullspace basis of an `rref_flat` result: one exact vector per free column, written into
/// `out` contiguously (`out.len()` must be a multiple of `dim`). Returns the vector count. The
/// vector for free column `f` is `1` at `f`, `-work[p][f]` at each pivot column `pivots[p]`, zero
/// elsewhere — the standard read-off of a reduced echelon form.
pub const fn nulls_of_reduced(
    work: &[Frac],
    rank: usize,
    dim: usize,
    pivots: &[usize],
    out: &mut [Frac],
) -> usize {
    let capacity = out.len() / dim;
    let mut written = 0usize;
    let mut free = 0usize;
    while free < dim && written < capacity {
        let mut is_pivot = false;
        let mut p = 0usize;
        while p < rank {
            if pivots[p] == free {
                is_pivot = true;
            }
            p += 1;
        }
        if !is_pivot {
            let base = written * dim;
            let mut j = 0usize;
            while j < dim {
                out[base + j] = Frac::zero();
                j += 1;
            }
            out[base + free] = Frac::one();
            let mut p = 0usize;
            while p < rank {
                let cell = work[p * dim + free];
                if !cell.is_zero() {
                    out[base + pivots[p]] = Frac::new(-cell.numerator(), cell.denominator());
                }
                p += 1;
            }
            written += 1;
        }
        free += 1;
    }
    written
}

/// The exact inner product of the `d` entries at `off_c` and the `d` entries at `off_r`. Range
/// slicing is not const-stable, so offsets are passed instead of subslices.
const fn dot_at(buf_c: &[Frac], off_c: usize, buf_r: &[Frac], off_r: usize, d: usize) -> Frac {
    let mut acc = Frac::zero();
    let mut j = 0usize;
    while j < d {
        acc = acc.add(&buf_c[off_c + j].mul(&buf_r[off_r + j]));
        j += 1;
    }
    acc
}

/// The homogeneous rows of one level of the recursion, gathered contiguously: row `i` of `out`
/// is `[1 : coords[verts[i]]]`. The caller sizes `out` to `verts.len() * d`.
const fn gather_rows(coords: &[&[Frac]], verts: &[usize], d: usize, out: &mut [Frac]) {
    let mut i = 0usize;
    while i < verts.len() {
        let v = verts[i];
        let base = i * d;
        out[base] = Frac::one();
        let mut j = 1usize;
        while j < d && j - 1 < coords[v].len() {
            out[base + j] = coords[v][j - 1];
            j += 1;
        }
        i += 1;
    }
}

/// `rows[which[i]]` for `i < count`, copied contiguously to `out` at `out_off` (`count * d`
/// fractions). Range slicing is not const-stable, so the count and offset are passed instead.
const fn copy_subrows_count(
    rows: &[Frac],
    which: &[usize],
    count: usize,
    d: usize,
    out: &mut [Frac],
    out_off: usize,
) {
    let mut i = 0usize;
    while i < count {
        let src = which[i] * d;
        let dst = out_off + i * d;
        let mut j = 0usize;
        while j < d {
            out[dst + j] = rows[src + j];
            j += 1;
        }
        i += 1;
    }
}

/// `rows[i]` for `i` in `which`, copied contiguously into `out` (`which.len() * d` fractions).
const fn copy_subrows(rows: &[Frac], which: &[usize], d: usize, out: &mut [Frac]) {
    copy_subrows_count(rows, which, which.len(), d, out, 0);
}

/// Pebble.Adm's `pivotFaceGeneric`: the facet across a ridge, exact at any rank.
///
/// `rows` is every vertex of the *current* polytope as a homogeneous row (`rows_count` rows of
/// `d` fractions, contiguous), `r` the homogeneous rank of that polytope, `face` the row indices
/// of one of its facets (rank `r - 1`) and `sub` the row indices of one of that facet's ridges
/// (rank `r - 2`). The neighbour across `sub` is the set of vertices the tilted hyperplane
///
/// ```text
/// h_next = lam* . h_F + u,   lam* = max { -(u.v) / (h_F.v) : v outside the facet }
/// ```
///
/// vanishes on, where `h_F` spans the facet's nullspace (zero on it, positive outside) and `u`
/// spans the ridge's extra nullspace direction (zero on it, positive on the facet). The
/// neighbour's row indices land in `out` (room for `rows_count`); the count is returned, or
/// `None` when the ranks are not a facet and its ridge. Scratch: `work_face` and `work_sub`
/// (`rows_count * d` each), `pivots` (room for `d`), `null_face` and `null_sub` (`d * d` each),
/// `h` and `u` (`d` each).
pub const fn pivot_face_generic(
    rows: &[Frac],
    rows_count: usize,
    d: usize,
    r: usize,
    face: &[usize],
    sub: &[usize],
    work_face: &mut [Frac],
    work_sub: &mut [Frac],
    pivots: &mut [usize],
    null_face: &mut [Frac],
    null_sub: &mut [Frac],
    h: &mut [Frac],
    u: &mut [Frac],
    out: &mut [usize],
) -> Option<usize> {
    if face.is_empty() || sub.is_empty() || face.len() == rows_count {
        return None;
    }
    // the first vertex outside the facet, and the first facet vertex outside the ridge
    let mut v_out: Option<usize> = None;
    let mut i = 0usize;
    while i < rows_count && v_out.is_none() {
        let mut in_face = false;
        let mut j = 0usize;
        while j < face.len() {
            if face[j] == i {
                in_face = true;
            }
            j += 1;
        }
        if !in_face {
            v_out = Some(i);
        }
        i += 1;
    }
    let v_out = match v_out {
        Some(v) => v,
        None => return None,
    };
    let mut v_c: Option<usize> = None;
    let mut i = 0usize;
    while i < face.len() && v_c.is_none() {
        let mut in_sub = false;
        let mut j = 0usize;
        while j < sub.len() {
            if sub[j] == face[i] {
                in_sub = true;
            }
            j += 1;
        }
        if !in_sub {
            v_c = Some(face[i]);
        }
        i += 1;
    }
    let v_c = match v_c {
        Some(v) => v,
        None => return None,
    };

    // the facet's nullspace: reduce a copy of its rows, read the basis off the echelon form
    copy_subrows(rows, face, d, work_face);
    let face_rank = rref_flat(work_face, face.len(), d, pivots);
    if face_rank != r - 1 {
        return None;
    }
    let nulls_face = nulls_of_reduced(work_face, face_rank, d, pivots, null_face);

    // `h`: the first facet-nullspace vector nonzero at the outside vertex, sign-fixed positive
    let mut found_h = false;
    let mut idx = 0usize;
    while idx < nulls_face && !found_h {
        let base = idx * d;
        let value = dot_at(null_face, base, rows, v_out * d, d);
        if !value.is_zero() {
            let flip = value.numerator() < 0;
            let mut j = 0usize;
            while j < d {
                h[j] = null_face[base + j];
                if flip {
                    h[j] = Frac::new(-h[j].numerator(), h[j].denominator());
                }
                j += 1;
            }
            found_h = true;
        }
        idx += 1;
    }
    if !found_h {
        return None;
    }
    // invariant: `h` vanishes on the facet and is positive outside it
    {
        let mut i = 0usize;
        while i < face.len() {
            let value = dot_at(h, 0, rows, face[i] * d, d);
            assert!(value.is_zero(), "h does not vanish on the facet");
            i += 1;
        }
        let mut i = 0usize;
        while i < rows_count {
            let mut in_face = false;
            let mut j = 0usize;
            while j < face.len() {
                if face[j] == i {
                    in_face = true;
                }
                j += 1;
            }
            if !in_face {
                let value = dot_at(h, 0, rows, i * d, d);
                assert!(value.numerator() > 0, "h is not positive outside the facet");
            }
            i += 1;
        }
    }

    // the ridge's nullspace: reduce a copy of its rows, read the basis off the echelon form
    copy_subrows(rows, sub, d, work_sub);
    let sub_rank = rref_flat(work_sub, sub.len(), d, pivots);
    if sub_rank != r - 2 {
        return None;
    }
    let nulls_sub = nulls_of_reduced(work_sub, sub_rank, d, pivots, null_sub);

    // `u`: the first ridge-nullspace vector nonzero at the facet vertex outside the ridge
    let mut found_u = false;
    let mut idx = 0usize;
    while idx < nulls_sub && !found_u {
        let base = idx * d;
        let value = dot_at(null_sub, base, rows, v_c * d, d);
        if !value.is_zero() {
            let flip = value.numerator() < 0;
            let mut j = 0usize;
            while j < d {
                u[j] = null_sub[base + j];
                if flip {
                    u[j] = Frac::new(-u[j].numerator(), u[j].denominator());
                }
                j += 1;
            }
            found_u = true;
        }
        idx += 1;
    }
    if !found_u {
        return None;
    }
    // invariant: `u` vanishes on the ridge
    {
        let mut i = 0usize;
        while i < sub.len() {
            let value = dot_at(u, 0, rows, sub[i] * d, d);
            assert!(value.is_zero(), "u does not vanish on the ridge");
            i += 1;
        }
    }

    // the exact cone boundary: the largest step that keeps every vertex nonnegative
    let mut lam_star: Option<Frac> = None;
    let mut i = 0usize;
    while i < rows_count {
        let mut in_face = false;
        let mut j = 0usize;
        while j < face.len() {
            if face[j] == i {
                in_face = true;
            }
            j += 1;
        }
        if !in_face {
            let hv = dot_at(h, 0, rows, i * d, d);
            let uv = dot_at(u, 0, rows, i * d, d);
            let step = Frac::new(-uv.numerator(), uv.denominator()).div(&hv);
            lam_star = Some(match lam_star {
                None => step,
                Some(best) => {
                    if step.sub(&best).numerator() > 0 {
                        step
                    } else {
                        best
                    }
                }
            });
        }
        i += 1;
    }
    let lam = match lam_star {
        Some(l) => l,
        None => return None,
    };

    // `h_next = lam* . h + u`; the neighbour is everything it vanishes on
    let mut count = 0usize;
    let mut i = 0usize;
    while i < rows_count {
        let mut value = Frac::zero();
        let mut j = 0usize;
        while j < d {
            value = value.add(&lam.mul(&h[j]).mul(&rows[i * d + j]));
            value = value.add(&u[j].mul(&rows[i * d + j]));
            j += 1;
        }
        if value.is_zero() {
            out[count] = i;
            count += 1;
        }
        i += 1;
    }
    if count == 0 || count == rows_count {
        return None;
    }
    // invariant: the neighbour contains the whole ridge
    {
        let mut s = 0usize;
        while s < sub.len() {
            let mut found = false;
            let mut o = 0usize;
            while o < count {
                if out[o] == sub[s] {
                    found = true;
                }
                o += 1;
            }
            assert!(found, "the pivot lost a ridge vertex");
            s += 1;
        }
    }
    Some(count)
}

/// Pebble.Adm's `seedFacetOf`: one exposed facet of `conv(verts)` by exact polar tilting.
///
/// The tilt vector starts along the first non-constant coordinate, scaled so `c . xBar == 1` at
/// the exact centroid; every step adds `t* . u` where `u` vanishes on the current tight set *and*
/// on `xBar` (so the pin survives), and `t*` is the exact distance to the next vertex the tilt
/// runs into. The tight set strictly grows, so the loop ends at a face of rank `r - 1` — a facet.
/// Its row indices land in `out`; the count is returned, or `None` on a degenerate input.
///
/// Scratch: `work` (`(rows_count + 1) * d`), `pivots` (`d`), `nulls` (`d * d`), `c` (`d`),
/// `u` (`d`), `xbar` (`d`), `slacks` (`rows_count`).
pub const fn seed_facet_of(
    rows: &[Frac],
    rows_count: usize,
    d: usize,
    r: usize,
    work: &mut [Frac],
    pivots: &mut [usize],
    nulls: &mut [Frac],
    c: &mut [Frac],
    u: &mut [Frac],
    xbar: &mut [Frac],
    slacks: &mut [Frac],
    out: &mut [usize],
) -> Option<usize> {
    if rows_count == 0 || d < 2 {
        return None;
    }
    // the centroid, pinned: `c . xBar == 1` from the first step onward
    let mut j = 0usize;
    while j < d {
        let mut sum = Frac::zero();
        let mut i = 0usize;
        while i < rows_count {
            sum = sum.add(&rows[i * d + j]);
            i += 1;
        }
        xbar[j] = sum.div(&Frac::new(rows_count as i128, 1));
        j += 1;
    }

    // the initial tilt: the first non-constant coordinate, shifted to min 0, scaled to pin 1
    let mut pinned = false;
    let mut coord = 1usize;
    while coord < d && !pinned {
        let mut lo = rows[coord];
        let mut hi = rows[coord];
        let mut i = 1usize;
        while i < rows_count {
            let value = rows[i * d + coord];
            if value.sub(&lo).numerator() < 0 {
                lo = value;
            }
            if value.sub(&hi).numerator() > 0 {
                hi = value;
            }
            i += 1;
        }
        if hi.sub(&lo).numerator() != 0 {
            // the tilt `e_coord - lo . e_0`, scaled so that `c . xBar == 1`
            let mut k = 0usize;
            while k < d {
                if k == 0 {
                    c[k] = Frac::new(-lo.numerator(), lo.denominator());
                } else if k == coord {
                    c[k] = Frac::one();
                } else {
                    c[k] = Frac::zero();
                }
                k += 1;
            }
            let mut mean = Frac::zero();
            k = 0;
            while k < d {
                mean = mean.add(&c[k].mul(&xbar[k]));
                k += 1;
            }
            if !mean.is_zero() {
                let scaled = Frac::one().div(&mean);
                let mut k2 = 0usize;
                while k2 < d {
                    c[k2] = c[k2].mul(&scaled);
                    k2 += 1;
                }
                pinned = true;
            }
        }
        coord += 1;
    }
    if !pinned {
        return None; // every coordinate constant: no polytope to tilt against
    }
    // invariant: the initial tilt is nonnegative on every vertex
    {
        let mut i = 0usize;
        while i < rows_count {
            let value = dot_at(c, 0, rows, i * d, d);
            assert!(
                value.numerator() >= 0,
                "the initial tilt is negative at a vertex"
            );
            i += 1;
        }
    }

    let mut guard = 0usize;
    while guard <= rows_count + d {
        guard += 1;
        // slacks of the current tilt
        let mut i = 0usize;
        while i < rows_count {
            slacks[i] = dot_at(c, 0, rows, i * d, d);
            i += 1;
        }
        // the tight set, and its rank
        let mut tight = 0usize;
        i = 0;
        while i < rows_count {
            if slacks[i].is_zero() {
                out[tight] = i;
                tight += 1;
            }
            i += 1;
        }
        copy_subrows_count(rows, out, tight, d, work, 0);
        let rank = rref_flat(work, tight, d, pivots);
        if rank == r - 1 && tight < rows_count {
            return Some(tight);
        }
        // otherwise tilt again: `u` must vanish on the tight set AND on the centroid
        let mut w = 0usize;
        while w < d {
            work[w] = xbar[w];
            w += 1;
        }
        copy_subrows_count(rows, out, tight, d, work, d);
        let combined = rref_flat(work, tight + 1, d, pivots);
        let nulls_written = nulls_of_reduced(work, combined, d, pivots, nulls);
        // a `u` that moves some vertex with positive slack
        let mut chosen: Option<usize> = None;
        let mut idx = 0usize;
        while idx < nulls_written && chosen.is_none() {
            let base = idx * d;
            let mut i2 = 0usize;
            while i2 < rows_count {
                if slacks[i2].numerator() > 0 {
                    let value = dot_at(nulls, base, rows, i2 * d, d);
                    if !value.is_zero() {
                        chosen = Some(idx);
                    }
                }
                i2 += 1;
            }
            idx += 1;
        }
        let idx = match chosen {
            Some(x) => x,
            None => return None,
        };
        let base = idx * d;
        let mut k = 0usize;
        while k < d {
            u[k] = nulls[base + k];
            k += 1;
        }
        // sign-fix: some positive-slack vertex must come DOWN to zero
        let mut has_negative = false;
        let mut i2 = 0usize;
        while i2 < rows_count && !has_negative {
            if slacks[i2].numerator() > 0 {
                let value = dot_at(u, 0, rows, i2 * d, d);
                if value.numerator() < 0 {
                    has_negative = true;
                }
            }
            i2 += 1;
        }
        if !has_negative {
            let mut k = 0usize;
            while k < d {
                u[k] = Frac::new(-u[k].numerator(), u[k].denominator());
                k += 1;
            }
        }
        // invariant: `u` vanishes on the tight set and on the pinned centroid
        {
            let mut i2 = 0usize;
            while i2 < tight {
                let v = out[i2];
                let value = dot_at(u, 0, rows, v * d, d);
                assert!(value.is_zero(), "u does not vanish on the tight set");
                i2 += 1;
            }
            let pinned_value = dot_at(u, 0, xbar, 0, d);
            assert!(
                pinned_value.is_zero(),
                "u does not vanish on the centroid: the pin is lost"
            );
        }
        // t* = min { s / (-u.v) : s > 0, u.v < 0 }: the exact next contact
        let mut t_star: Option<Frac> = None;
        i2 = 0;
        while i2 < rows_count {
            if slacks[i2].numerator() > 0 {
                let value = dot_at(u, 0, rows, i2 * d, d);
                if value.numerator() < 0 {
                    let step = slacks[i2].div(&Frac::new(-value.numerator(), value.denominator()));
                    t_star = Some(match t_star {
                        None => step,
                        Some(best) => {
                            if step.sub(&best).numerator() < 0 {
                                step
                            } else {
                                best
                            }
                        }
                    });
                }
            }
            i2 += 1;
        }
        let t = match t_star {
            Some(t) => t,
            None => return None,
        };
        let mut k = 0usize;
        while k < d {
            c[k] = c[k].add(&t.mul(&u[k]));
            k += 1;
        }
        // invariant: the tilt stays nonnegative on every vertex — `t*` is the exact contact step
        {
            let mut i3 = 0usize;
            while i3 < rows_count {
                let value = dot_at(c, 0, rows, i3 * d, d);
                assert!(
                    value.numerator() >= 0,
                    "the tilt went negative at a vertex: the contact step overshot"
                );
                i3 += 1;
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// The drivers: the same mathematics, run at recursion depth.
// ---------------------------------------------------------------------------

/// One level's worth of exact scratch, sized once per report and shared down the recursion —
/// no level's const call outlives the child it recurses into, so the buffers never collide.
struct CoreScratch {
    /// the current polytope's homogeneous rows, gathered contiguously
    level: Vec<Frac>,
    face: Vec<Frac>,
    sub: Vec<Frac>,
    work: Vec<Frac>,
    pivots: Vec<usize>,
    nulls_a: Vec<Frac>,
    nulls_b: Vec<Frac>,
    h: Vec<Frac>,
    u: Vec<Frac>,
    c: Vec<Frac>,
    xbar: Vec<Frac>,
    slacks: Vec<Frac>,
    out_idx: Vec<usize>,
    /// the swing direction pair and its integer scratch
    h_int: Vec<i128>,
    u_int: Vec<i128>,
    int_rows: Vec<i128>,
    int_dens: Vec<i128>,
    /// integer copies of the face and ridge rows, their nulls, and the swing direction
    work_int_face: Vec<i128>,
    work_int_sub: Vec<i128>,
    dens_int_face: Vec<i128>,
    dens_int_sub: Vec<i128>,
    nulls_int_face: Vec<i128>,
    nulls_int_sub: Vec<i128>,
    nulls_dens_face: Vec<i128>,
    nulls_dens_sub: Vec<i128>,
}

impl CoreScratch {
    fn new(m: usize, d: usize) -> Self {
        Self {
            level: vec![Frac::zero(); m * d],
            face: vec![Frac::zero(); m * d],
            sub: vec![Frac::zero(); m * d],
            work: vec![Frac::zero(); (m + 1) * d],
            pivots: vec![0usize; d],
            nulls_a: vec![Frac::zero(); d * d],
            nulls_b: vec![Frac::zero(); d * d],
            h: vec![Frac::zero(); d],
            u: vec![Frac::zero(); d],
            c: vec![Frac::zero(); d],
            xbar: vec![Frac::zero(); d],
            slacks: vec![Frac::zero(); m],
            out_idx: vec![0usize; m],
            int_rows: vec![0i128; m * d],
            int_dens: vec![0i128; m],
            h_int: vec![0i128; d],
            u_int: vec![0i128; d],
            work_int_face: vec![0i128; m * d],
            work_int_sub: vec![0i128; m * d],
            dens_int_face: vec![0i128; m],
            dens_int_sub: vec![0i128; m],
            nulls_int_face: vec![0i128; d * d],
            nulls_int_sub: vec![0i128; d * d],
            nulls_dens_face: vec![0i128; d],
            nulls_dens_sub: vec![0i128; d],
        }
    }
}

/// The exact mask of a vertex subset over the whole scenario (`ceil(n / 64)` words).
fn subset_mask(verts: &[usize], n: usize) -> Vec<u64> {
    let words = n.div_ceil(64);
    let mut mask = vec![0u64; words];
    for &v in verts {
        mask[v / 64] |= 1u64 << (v % 64);
    }
    mask
}

/// Is `small` a subset of `big`, as index lists?
fn is_subset(small: &[usize], big: &[usize]) -> bool {
    small.iter().all(|s| big.contains(s))
}

/// Pebble.Adm's `facetsOfPolytopeAdm`: every facet of `conv(verts)` — `verts` a list of vertex
/// indices of homogeneous rank `r` — as orbit representatives under `group` (generators over the
/// `n` scenario vertices), plus the total facet count and the largest leaf `k` seen.
///
/// Returns `(orbit representatives, total facets, max leaf k)`. The recursion is exact and
/// unbounded in depth: pyramid apexes are peeled first, so every step strictly decreases `k`.
// thread-local scratch pool: each wave worker reuses one exact scratch across faces
// instead of zeroing ~1.5MB of fractions per face.
thread_local! {
    static SCRATCH_POOL: std::cell::RefCell<Vec<CoreScratch>> =
        const { std::cell::RefCell::new(Vec::new()) };
}
fn pooled_scratch(m: usize, d: usize) -> CoreScratch {
    SCRATCH_POOL.with(|pool| {
        let mut pool = pool.borrow_mut();
        while let Some(scratch) = pool.last() {
            if scratch.level.len() >= m * d {
                return pool.pop().expect("the pool is nonempty");
            }
            pool.pop();
        }
        CoreScratch::new(m, d)
    })
}
fn return_scratch(scratch: CoreScratch) {
    SCRATCH_POOL.with(|pool| pool.borrow_mut().push(scratch));
}

/// The fraction core's own reduction, exposed for the integer row core's cross-agreement
/// tests — the two reductions must agree on rank and pivot columns for identical input.
pub fn rref_flat_public(work: &mut [Frac], rows: usize, dim: usize, pivots: &mut [usize]) -> usize {
    rref_flat(work, rows, dim, pivots)
}

/// One memoised closure: the orbit representatives, the orbit-size total, and the level's
/// largest leaf `k`, keyed by the face's absolute vertex mask.
#[derive(serde::Serialize, serde::Deserialize)]
struct MemoEntry {
    face: Vec<u64>,
    reps: Vec<Vec<usize>>,
    total: usize,
    max_k: usize,
}

/// An incremental closure memo: one JSONL line per completed closure, so a killed run
/// resumes with only its in-flight wave lost — the replayed skeleton pulls every finished
/// subtree from the log instead of recursing. The key (a face's vertex mask) is
/// deterministic for a given class, so the log is valid across runs and reboots.
pub struct ClosureMemo {
    entries:
        std::sync::RwLock<std::collections::HashMap<Vec<u64>, (Vec<Vec<usize>>, usize, usize)>>,
    log: std::sync::Mutex<Option<std::fs::File>>,
}

impl ClosureMemo {
    /// Open (creating if absent) the memo at `path`, loading every well-formed line; a torn
    /// final line from a killed run is skipped, not fatal.
    pub fn open(path: &std::path::Path) -> std::io::Result<Self> {
        let mut entries = std::collections::HashMap::new();
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                if line.trim().is_empty() {
                    continue;
                }
                if let Ok(entry) = serde_json::from_str::<MemoEntry>(line) {
                    entries.insert(entry.face, (entry.reps, entry.total, entry.max_k));
                }
            }
        }
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map(Some)?;
        Ok(Self {
            entries: std::sync::RwLock::new(entries),
            log: std::sync::Mutex::new(log),
        })
    }

    /// How many closures the memo carries.
    pub fn len(&self) -> usize {
        self.entries.read().expect("memo lock").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn get(&self, face: &[u64]) -> Option<(Vec<Vec<usize>>, usize, usize)> {
        self.entries.read().expect("memo lock").get(face).cloned()
    }

    fn put(&self, face: &[u64], reps: &[Vec<usize>], total: usize, max_k: usize) {
        self.entries
            .write()
            .expect("memo lock")
            .insert(face.to_vec(), (reps.to_vec(), total, max_k));
        if let Ok(mut log) = self.log.lock() {
            if let Some(file) = log.as_mut() {
                let entry = MemoEntry {
                    face: face.to_vec(),
                    reps: reps.to_vec(),
                    total,
                    max_k,
                };
                let _ = serde_json::to_writer(&mut *file, &entry);
                let _ = std::io::Write::write_all(file, b"\n");
                let _ = file.flush();
            }
        }
    }
}

/// `Pebble.Adm`'s `facetsOfPolytopeAdm`, memo-wrapped: every completed closure — leaf, peel
/// or internal — is keyed by its vertex mask and logged as it finishes, and a repeat call
/// returns the logged result instead of recursing. The mathematics is untouched: the body
/// below is the original driver, called only on a memo miss.
/// The integer-row pivot: the same mathematics as [`pivot_face_generic`], with the level's
/// rows gathered once as integers so every sign test below is a pure `i128` mul-add — the
/// sign of a rational dot is the sign of its integer numerator, because the denominators
/// are positive. The exact contact step `lam*` is kept as an unreduced `(num, den)` pair
/// and compared by cross-multiplication, so the whole event spends no gcd at all.
///
/// Scratch: `work_*`/`dens_*` (`rows_count x d` and `rows_count`), `nulls_*` (`d x d` and
/// `d`), `h`/`u` (`d`), `pivots` (`d`), `out` (`rows_count`). The `h`/`u` buffers are the
/// swing direction pair: after the contact step, `u` receives `lam*·h + u` in place.
pub fn pivot_face_integer(
    row_nums: &[i128],
    row_dens: &[i128],
    rows_count: usize,
    d: usize,
    r: usize,
    face: &[usize],
    sub: &[usize],
    work_face_nums: &mut [i128],
    work_face_dens: &mut [i128],
    work_sub_nums: &mut [i128],
    work_sub_dens: &mut [i128],
    nulls_face_nums: &mut [i128],
    nulls_face_dens: &mut [i128],
    nulls_sub_nums: &mut [i128],
    nulls_sub_dens: &mut [i128],
    h: &mut [i128],
    u: &mut [i128],
    pivots: &mut [usize],
    out: &mut [usize],
) -> Option<usize> {
    if face.is_empty() || sub.is_empty() || face.len() == rows_count {
        return None;
    }
    // the first vertex outside the facet, and the first facet vertex outside the ridge
    let mut v_out: Option<usize> = None;
    let mut i = 0usize;
    while i < rows_count && v_out.is_none() {
        let mut in_face = false;
        let mut j = 0usize;
        while j < face.len() {
            if face[j] == i {
                in_face = true;
            }
            j += 1;
        }
        if !in_face {
            v_out = Some(i);
        }
        i += 1;
    }
    let v_out = v_out?;
    let mut v_c: Option<usize> = None;
    let mut i = 0usize;
    while i < face.len() && v_c.is_none() {
        let mut in_sub = false;
        let mut j = 0usize;
        while j < sub.len() {
            if sub[j] == face[i] {
                in_sub = true;
            }
            j += 1;
        }
        if !in_sub {
            v_c = Some(face[i]);
        }
        i += 1;
    }
    let v_c = v_c?;

    // the facet's nullspace over integer rows
    for (i, &f) in face.iter().enumerate() {
        for k in 0..d {
            work_face_nums[i * d + k] = row_nums[f * d + k];
        }
        work_face_dens[i] = row_dens[f];
    }
    let face_rank =
        super::integer_rows::rref_integer(work_face_nums, work_face_dens, face.len(), d, pivots);
    if face_rank != r - 1 {
        return None;
    }
    let nulls_face = super::integer_rows::integer_nulls(
        work_face_nums,
        face_rank,
        d,
        &pivots[..face_rank],
        nulls_face_nums,
        nulls_face_dens,
    );

    // `h`: the first facet-nullspace vector nonzero at the outside vertex, sign-fixed
    // positive there — the sign of a dot is the sign of its integer numerator
    let mut found_h = false;
    let mut h_den: i128 = 1;
    let mut idx = 0usize;
    while idx < nulls_face && !found_h {
        let base = idx * d;
        let value = super::integer_rows::dot_int(
            &nulls_face_nums[base..base + d],
            &row_nums[v_out * d..v_out * d + d],
        );
        if value != 0 {
            let flip = value < 0;
            let mut j = 0usize;
            while j < d {
                h[j] = nulls_face_nums[base + j];
                if flip {
                    h[j] = h[j].checked_neg().expect("a pivot vector overflowed");
                }
                j += 1;
            }
            h_den = nulls_face_dens[idx];
            found_h = true;
        }
        idx += 1;
    }
    if !found_h {
        return None;
    }
    // invariant: `h` vanishes on the facet and is positive outside it — pure integer signs
    for &f in face {
        let value = super::integer_rows::dot_int(h, &row_nums[f * d..f * d + d]);
        assert_eq!(value, 0, "h does not vanish on the facet");
    }
    for i in 0..rows_count {
        if !face.contains(&i) {
            let value = super::integer_rows::dot_int(h, &row_nums[i * d..i * d + d]);
            assert!(value > 0, "h is not positive outside the facet");
        }
    }

    // the ridge's nullspace
    for (i, &s) in sub.iter().enumerate() {
        for k in 0..d {
            work_sub_nums[i * d + k] = row_nums[s * d + k];
        }
        work_sub_dens[i] = row_dens[s];
    }
    let sub_rank =
        super::integer_rows::rref_integer(work_sub_nums, work_sub_dens, sub.len(), d, pivots);
    if sub_rank != r - 2 {
        return None;
    }
    let nulls_sub = super::integer_rows::integer_nulls(
        work_sub_nums,
        sub_rank,
        d,
        &pivots[..sub_rank],
        nulls_sub_nums,
        nulls_sub_dens,
    );

    // `u`: the first ridge-nullspace vector nonzero at the facet vertex outside the ridge
    let mut found_u = false;
    let mut u_den: i128 = 1;
    let mut idx = 0usize;
    while idx < nulls_sub && !found_u {
        let base = idx * d;
        let value = super::integer_rows::dot_int(
            &nulls_sub_nums[base..base + d],
            &row_nums[v_c * d..v_c * d + d],
        );
        if value != 0 {
            let flip = value < 0;
            let mut j = 0usize;
            while j < d {
                u[j] = nulls_sub_nums[base + j];
                if flip {
                    u[j] = u[j].checked_neg().expect("a pivot vector overflowed");
                }
                j += 1;
            }
            u_den = nulls_sub_dens[idx];
            found_u = true;
        }
        idx += 1;
    }
    if !found_u {
        return None;
    }
    for &s in sub {
        let value = super::integer_rows::dot_int(u, &row_nums[s * d..s * d + d]);
        assert_eq!(value, 0, "u does not vanish on the ridge");
    }

    // the exact cone boundary as an unreduced rational pair: the step for row `i` is
    // `-uv/hv = -(E_i · h_den) / (u_den · D_i)` with `D_i > 0` outside the facet, so the
    // LARGEST step compares by cross-multiplication and no gcd is spent
    let mut lam: Option<(i128, i128)> = None;
    for i in 0..rows_count {
        if !face.contains(&i) {
            let d_i = super::integer_rows::dot_int(h, &row_nums[i * d..i * d + d]);
            let e_i = super::integer_rows::dot_int(u, &row_nums[i * d..i * d + d]);
            let num = e_i
                .checked_mul(h_den)
                .and_then(|x| x.checked_neg())
                .expect("a pivot step overflowed");
            let den = u_den.checked_mul(d_i).expect("a pivot step overflowed");
            lam = Some(match lam {
                None => (num, den),
                Some((best_num, best_den)) => {
                    let left = num.checked_mul(best_den).expect("a pivot step overflowed");
                    let right = best_num.checked_mul(den).expect("a pivot step overflowed");
                    if left > right {
                        (num, den)
                    } else {
                        (best_num, best_den)
                    }
                }
            });
        }
    }
    let (lam_num, lam_den) = lam?;

    // `h_next = lam* . h + u` in place: the neighbour is everything it vanishes on, and
    // the positive shared denominator `(lam_den · h_den · u_den)` never changes a zero
    for j in 0..d {
        let left = lam_num
            .checked_mul(h[j])
            .and_then(|x| x.checked_mul(u_den))
            .expect("a pivot direction overflowed");
        let right = lam_den
            .checked_mul(h_den)
            .and_then(|x| x.checked_mul(u[j]))
            .expect("a pivot direction overflowed");
        u[j] = left
            .checked_add(right)
            .expect("a pivot direction overflowed");
    }
    let mut count = 0usize;
    for i in 0..rows_count {
        let value = super::integer_rows::dot_int(u, &row_nums[i * d..i * d + d]);
        if value == 0 {
            out[count] = i;
            count += 1;
        }
    }
    if count == 0 || count == rows_count {
        return None;
    }
    // invariant: the neighbour contains the whole ridge
    for &s in sub {
        assert!(out[..count].contains(&s), "the pivot lost a ridge vertex");
    }
    Some(count)
}

fn facets_of_polytope_adm(
    leaf_max_k: usize,
    r: usize,
    verts: &[usize],
    coords: &[&[Frac]],
    int_rows: &[Vec<i128>],
    d: usize,
    n: usize,
    group: &[Vec<usize>],
    scratch: &mut CoreScratch,
    memo: Option<&ClosureMemo>,
) -> (Vec<Vec<usize>>, usize, usize) {
    let key = subset_mask(verts, n);
    if let Some((reps, total, max_k)) = memo.and_then(|m| m.get(&key)) {
        return (reps, total, max_k);
    }
    let result = facets_of_polytope_adm_uncached(
        leaf_max_k, r, verts, coords, int_rows, d, n, group, scratch, memo,
    );
    if let Some(m) = memo {
        m.put(&key, &result.0, result.1, result.2);
    }
    result
}

fn facets_of_polytope_adm_uncached(
    leaf_max_k: usize,
    r: usize,
    verts: &[usize],
    coords: &[&[Frac]],
    int_rows: &[Vec<i128>],
    d: usize,
    n: usize,
    group: &[Vec<usize>],
    scratch: &mut CoreScratch,
    memo: Option<&ClosureMemo>,
) -> (Vec<Vec<usize>>, usize, usize) {
    let cur_k = verts.len().saturating_sub(r);
    if cur_k <= leaf_max_k || group.is_empty() {
        // the leaf: the flat double description already in `search`, folded into orbits
        let faces = ridges_with_retry(verts, int_rows, None, 1)
            .expect("no cap means no attempt is abandoned");
        return fold_orbits(faces, group, n, cur_k);
    }

    // pyramid apex peeling: a vertex whose Gale column is zero is an apex of the whole set
    let subset_rows: Vec<Vec<Frac>> = verts
        .iter()
        .map(|&v| {
            let mut row = Vec::with_capacity(d);
            row.push(Frac::one());
            row.extend_from_slice(coords[v]);
            row
        })
        .collect();
    let eqs = gale_constraints(&subset_rows);
    let mut apexes = Vec::new();
    let mut base = Vec::new();
    for (i, &v) in verts.iter().enumerate() {
        if eqs.iter().all(|eq| eq[i] == 0) {
            apexes.push(v);
        } else {
            base.push(v);
        }
    }
    if !apexes.is_empty() {
        // every apex alone makes a facet; the rest are the base's facets lifted by the apexes
        let (base_reps, _, base_max_k) = facets_of_polytope_adm(
            leaf_max_k,
            r - apexes.len(),
            &base,
            coords,
            int_rows,
            d,
            n,
            group,
            scratch,
            memo,
        );
        let mut lifted: Vec<Vec<usize>> = base_reps
            .into_iter()
            .map(|mut f| {
                f.extend_from_slice(&apexes);
                f.sort_unstable();
                f
            })
            .collect();
        for &a in &apexes {
            let face: Vec<usize> = verts.iter().copied().filter(|&v| v != a).collect();
            lifted.push(face);
        }
        return fold_orbits(lifted, group, n, base_max_k);
    }

    // no apexes: seed by exact polar tilting, then walk facet adjacency by orbits. The const
    // core speaks in level-relative indices (positions in `verts`); `position` maps absolute
    // scenario vertices to them, and every output is mapped back through `verts`.
    let mut position = vec![usize::MAX; n];
    for (i, &v) in verts.iter().enumerate() {
        position[v] = i;
    }
    gather_rows(coords, verts, d, &mut scratch.level);
    let seed_count = seed_facet_of(
        &scratch.level,
        verts.len(),
        d,
        r,
        &mut scratch.work,
        &mut scratch.pivots,
        &mut scratch.nulls_a,
        &mut scratch.c,
        &mut scratch.u,
        &mut scratch.xbar,
        &mut scratch.slacks,
        &mut scratch.out_idx,
    );
    let seed_count = match seed_count {
        Some(c) => c,
        None => return (Vec::new(), 0, cur_k),
    };
    let seed: Vec<usize> = scratch.out_idx[..seed_count]
        .iter()
        .map(|&i| verts[i])
        .collect();

    let mut seen: HashSet<Vec<u64>> = HashSet::new();
    let mut reps: Vec<Vec<usize>> = Vec::new();
    let mut total = 0usize;
    let mut max_k = 0usize;
    let mut queue: VecDeque<Vec<usize>> = VecDeque::new();

    let seed_mask = subset_mask(&seed, n);
    let seed_orbit = orbit_of_mask(&seed_mask, group, n);
    seen.insert(seed_orbit[0].clone());
    reps.push(seed.clone());
    total += seed_orbit.len();
    queue.push_back(seed);

    // the level rows are identical for every face in every wave — gather them once and share
    // them read-only with every pivot; the pivot never writes its input rows.
    gather_rows(coords, verts, d, &mut scratch.level);
    let level_rows: &[Frac] = &scratch.level;
    // the integer twins: once per call, shared read-only — every sign test below the pivot
    // is then a pure `i128` mul-add
    super::integer_rows::gather_integer_rows(
        coords,
        verts,
        d,
        &mut scratch.int_rows,
        &mut scratch.int_dens,
    );
    let level_int_rows: &[i128] = &scratch.int_rows;
    let level_int_dens: &[i128] = &scratch.int_dens;

    // the BFS runs in waves on the thread pool: each face's stabiliser search, child
    // recursion and pivot sweep are independent, so a whole wave runs in parallel and the
    // orbit ledger folds the neighbours serially after the join. The per-event rank
    // re-check is a debug-only assert: the pivot guarantees the neighbour's rank, and the
    // flat-agreement tests still enforce it on every debug build.
    while !queue.is_empty() {
        let wave: Vec<Vec<usize>> = queue.drain(..).collect();
        let position_ref = &position;
        let discovered: Vec<Option<(Vec<(Vec<usize>, Vec<u64>, usize)>, usize)>> = wave
            .into_par_iter()
            .map(|face| {
                let mut local = pooled_scratch(verts.len(), d);
                let face_mask = subset_mask(&face, n);
                let stab = stabiliser_generators(&face_mask, group, n, TRAVERSAL_LIMIT)
                    .unwrap_or_default();
                let (sub_reps, _, sub_max_k) = facets_of_polytope_adm(
                    leaf_max_k,
                    r - 1,
                    &face,
                    coords,
                    int_rows,
                    d,
                    n,
                    &stab,
                    &mut local,
                    memo,
                );
                let face_rel: Vec<usize> = face.iter().map(|&v| position_ref[v]).collect();
                let mut found: Vec<(Vec<usize>, Vec<u64>, usize)> = Vec::new();
                for sub in &sub_reps {
                    let sub_rel: Vec<usize> = sub.iter().map(|&v| position_ref[v]).collect();
                    let next_count = pivot_face_integer(
                        level_int_rows,
                        level_int_dens,
                        verts.len(),
                        d,
                        r,
                        &face_rel,
                        &sub_rel,
                        &mut local.work_int_face,
                        &mut local.dens_int_face,
                        &mut local.work_int_sub,
                        &mut local.dens_int_sub,
                        &mut local.nulls_int_face,
                        &mut local.nulls_dens_face,
                        &mut local.nulls_int_sub,
                        &mut local.nulls_dens_sub,
                        &mut local.h_int,
                        &mut local.u_int,
                        &mut local.pivots,
                        &mut local.out_idx,
                    );
                    if let Some(count) = next_count {
                        let mut frac_out = vec![0usize; verts.len()];
                        let frac_count = pivot_face_generic(
                            level_rows,
                            verts.len(),
                            d,
                            r,
                            &face_rel,
                            &sub_rel,
                            &mut local.face,
                            &mut local.sub,
                            &mut local.pivots,
                            &mut local.nulls_a,
                            &mut local.nulls_b,
                            &mut local.h,
                            &mut local.u,
                            &mut frac_out,
                        );
                        if frac_count.map(|c| &frac_out[..c]) != Some(&local.out_idx[..count]) {
                            eprintln!(
                                "[pivot-diff] face {} sub {}: int {:?} frac {:?}",
                                face.len(),
                                sub.len(),
                                &local.out_idx[..count],
                                frac_count.map(|c| &frac_out[..c])
                            );
                            // the parallelism census: h's must be positive multiples
                            let mut ratios: Vec<String> = Vec::new();
                            let mut j = 0usize;
                            while j < d {
                                let mine = Frac::new(local.h_int[j], 1);
                                if local.h[j].is_zero() {
                                    ratios.push(format!("{}:frac0", j));
                                } else {
                                    let r = mine.div(&local.h[j]);
                                    ratios.push(format!(
                                        "{}:{}/{}",
                                        j,
                                        r.numerator(),
                                        r.denominator()
                                    ));
                                }
                                j += 1;
                            }
                            eprintln!("[pivot-diff] h_int/h_frac ratios: {}", ratios.join(","));
                            let mut unext: Vec<String> = Vec::new();
                            let mut j = 0usize;
                            while j < d {
                                unext.push(format!("{}", local.u_int[j]));
                                j += 1;
                            }
                            eprintln!("[pivot-diff] h_next(int) = {}", unext.join(","));
                            let mut uf: Vec<String> = Vec::new();
                            let mut j = 0usize;
                            while j < d {
                                uf.push(format!(
                                    "{}/{}",
                                    local.u[j].numerator(),
                                    local.u[j].denominator()
                                ));
                                j += 1;
                            }
                            eprintln!("[pivot-diff] u(frac) = {}", uf.join(","));
                            panic!("the two pivots diverged");
                        }
                    }
                    if let Some(count) = next_count {
                        let next: Vec<usize> =
                            local.out_idx[..count].iter().map(|&i| verts[i]).collect();
                        if is_subset(&next, verts) {
                            #[cfg(debug_assertions)]
                            {
                                gather_rows(coords, &next, d, &mut local.face);
                                let next_rank =
                                    rref_flat(&mut local.face, next.len(), d, &mut local.pivots);
                                assert_eq!(next_rank, r - 1, "a pivot neighbour lost its rank");
                            }
                            let mask = subset_mask(&next, n);
                            let orbit = orbit_of_mask(&mask, group, n);
                            found.push((next, orbit[0].clone(), orbit.len()));
                        }
                    }
                }
                return_scratch(local);
                Some((found, sub_max_k))
            })
            .collect();
        for entry in discovered {
            let (found, sub_max_k) = entry.expect("every wave face yields its entry");
            max_k = max_k.max(sub_max_k);
            for (next, canon, orbit_len) in found {
                if seen.insert(canon) {
                    total += orbit_len;
                    reps.push(next.clone());
                    queue.push_back(next);
                }
            }
        }
    }
    (reps, total, max_k)
}

/// Fold a list of faces (as vertex subsets) into orbit representatives under `group`, carrying
/// the total count; `max_k` passes through.
fn fold_orbits(
    faces: Vec<Vec<usize>>,
    group: &[Vec<usize>],
    n: usize,
    max_k: usize,
) -> (Vec<Vec<usize>>, usize, usize) {
    if group.is_empty() {
        let total = faces.len();
        return (faces, total, max_k);
    }
    let mut seen: HashSet<Vec<u64>> = HashSet::new();
    let mut reps: Vec<Vec<usize>> = Vec::new();
    let mut total = 0usize;
    for face in faces {
        let mask = subset_mask(&face, n);
        let orbit = orbit_of_mask(&mask, group, n);
        if seen.insert(orbit[0].clone()) {
            total += orbit.len();
            reps.push(face);
        }
    }
    (reps, total, max_k)
}

/// The scenario group's order from its generators: setting relabels, per-setting outcome
/// relabels, and the party exchange when the scenario is symmetric.
pub fn group_order(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> usize {
    fn factorial(k: usize) -> usize {
        (1..=k).product()
    }
    let mut order = factorial(settings_a)
        * factorial(outcomes_a).pow(settings_a as u32)
        * factorial(settings_b)
        * factorial(outcomes_b).pow(settings_b as u32);
    if settings_a == settings_b && outcomes_a == outcomes_b {
        order *= 2;
    }
    order
}

/// Pebble.Adm's `closeFacetByRecursiveAdm`: the unlimited-depth ADM closure of one facet class.
///
/// `ray` is the class's facet ray (integer coefficients over the homogeneous coordinates); the
/// ridge orbits are enumerated modulo `Stab_G(F)`, each ridge-orbit representative is swung to
/// its neighbouring facet, and that facet's canonical form is looked up in `known` (`(class id,
/// canonical mask)` pairs). A neighbouring facet that is not on the list lands in
/// `report.unlisted` — the class #35 detector, in the Haskell's terms.
///
/// Setting the `ADM_MEMO` environment variable to a path opens an incremental closure log
/// there: every completed closure is appended as it finishes, and re-running with the same
/// path resumes from it — a killed run loses only its in-flight wave.
pub fn close_facet_by_recursive_adm(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    leaf_max_k: usize,
    ray: &[i128],
    known: &[(usize, Vec<u64>)],
) -> AdmReport {
    let memo = match std::env::var("ADM_MEMO") {
        Ok(path) => match ClosureMemo::open(std::path::Path::new(&path)) {
            Ok(memo) => Some(memo),
            Err(error) => {
                eprintln!("maph: ADM_MEMO {path} unusable ({error}); running without a memo");
                None
            }
        },
        Err(_) => None,
    };
    close_facet_by_recursive_adm_with_memo(
        settings_a,
        outcomes_a,
        settings_b,
        outcomes_b,
        leaf_max_k,
        ray,
        known,
        memo.as_ref(),
    )
}

/// [`close_facet_by_recursive_adm`] with an explicit closure memo, for tests and callers
/// that manage the log themselves.
pub fn close_facet_by_recursive_adm_with_memo(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    leaf_max_k: usize,
    ray: &[i128],
    known: &[(usize, Vec<u64>)],
    memo: Option<&ClosureMemo>,
) -> AdmReport {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let (coords, dim) = affine_coordinates(&vertices);
    let d = dim + 1;
    let coords_ref: Vec<&[Frac]> = coords.iter().map(|c| c.as_slice()).collect();

    // integer homogeneous rows for the leaf double description, exact rows for the swing
    let int_rows: Vec<Vec<i128>> = coords
        .iter()
        .map(|x| {
            let mut row = x.clone();
            row.push(Frac::one());
            integer_ray(&row)
        })
        .collect();
    let frac_rows: Vec<Vec<Frac>> = coords
        .iter()
        .map(|x| {
            // the walk's own row convention: affine coordinates with the constant appended, so a
            // facet ray's entry `k` lines up with the same entry of a vertex row
            let mut row = x.clone();
            row.push(Frac::one());
            row
        })
        .collect();

    let mask_f = tight_mask(ray, &coords);
    let tight: Vec<usize> = (0..n)
        .filter(|&i| (mask_f[i / 64] >> (i % 64)) & 1 == 1)
        .collect();

    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let orbit_f = orbit_of_mask(&mask_f, &generators, n);
    let stab_order = group_order(settings_a, outcomes_a, settings_b, outcomes_b) / orbit_f.len();
    let stab = stabiliser_generators(&mask_f, &generators, n, TRAVERSAL_LIMIT).unwrap_or_default();

    let mut scratch = CoreScratch::new(tight.len(), d);
    let (ridge_reps, total_ridges, max_leaf_k) = facets_of_polytope_adm(
        leaf_max_k,
        d - 1,
        &tight,
        &coords_ref,
        &int_rows,
        d,
        n,
        &stab,
        &mut scratch,
        memo,
    );

    // swing each ridge-orbit representative across to its neighbouring facet and classify it
    let mut hits: HashSet<usize> = HashSet::new();
    let mut unlisted: Vec<Vec<i128>> = Vec::new();
    let mut max_ridge_verts = 0usize;
    for ridge in &ridge_reps {
        // a swing needs the ridge's rows to leave a 2-dimensional null space: rank exactly d - 2
        gather_rows(&coords_ref, ridge, d, &mut scratch.level);
        let ridge_rank = rref_flat(&mut scratch.level, ridge.len(), d, &mut scratch.pivots);
        assert_eq!(
            ridge_rank,
            d - 2,
            "a ridge representative of rank {ridge_rank} (want {}), {} of {} tight vertices",
            d - 2,
            ridge.len(),
            tight.len()
        );
        max_ridge_verts = max_ridge_verts.max(ridge.len());
        let ray_next = neighbour(ridge, &frac_rows, ray, d);
        // `tight_mask` asserts the ray is nonnegative on every vertex: the certification
        let mask_next = tight_mask(&ray_next, &coords);
        let canon_next =
            canonical_mask_hybrid(settings_a, outcomes_a, settings_b, outcomes_b, &mask_next);
        match known.iter().find(|(_, canon)| *canon == canon_next) {
            Some(&(class, _)) => {
                hits.insert(class);
            }
            None => unlisted.push(ray_next),
        }
    }
    let mut classes_hit: Vec<usize> = hits.into_iter().collect();
    classes_hit.sort_unstable();

    AdmReport {
        stab_order,
        ridge_orbits: ridge_reps.len(),
        total_ridges,
        max_ridge_verts,
        max_sub_gale_k: max_leaf_k,
        classes_hit,
        unlisted,
        truncated: false,
    }
}

#[cfg(test)]
mod peel_probe {
    use super::super::pivot::gift_wrap_classes;
    use super::*;

    /// The recursion against the flat double description on a pyramid-carrying face of the
    /// `(2,2,3,3)` positivity class: every facet the flat path finds, the recursion must find,
    /// and in the same orbit count.
    #[test]
    fn the_peel_matches_the_flat_leaf_on_a_pyramid_facet() {
        let (sa, oa, sb, ob) = (2, 3, 2, 3);
        let classes = gift_wrap_classes(sa, oa, sb, ob);
        let vertices = behaviours(sa, oa, sb, ob);
        let n = vertices.len();
        let (coords, dim) = affine_coordinates(&vertices);
        let d = dim + 1;
        let coords_ref: Vec<&[Frac]> = coords.iter().map(|c| c.as_slice()).collect();
        let int_rows: Vec<Vec<i128>> = coords
            .iter()
            .map(|x| {
                let mut row = x.clone();
                row.push(Frac::one());
                integer_ray(&row)
            })
            .collect();

        // the positivity class: the most tight vertices
        let tight_of_class = |ray: &[i128]| -> usize {
            coords
                .iter()
                .filter(|point| {
                    let mut dot = ray[dim];
                    for (j, x) in point.iter().enumerate() {
                        dot += ray[j] * x.numerator();
                    }
                    dot == 0
                })
                .count()
        };
        let ray = classes
            .iter()
            .max_by_key(|class| tight_of_class(class))
            .expect("a class exists");
        let tight: Vec<usize> = (0..n)
            .filter(|&v| {
                let mut dot = ray[dim];
                for (j, x) in coords[v].iter().enumerate() {
                    dot += ray[j] * x.numerator();
                }
                dot == 0
            })
            .collect();
        assert_eq!(tight.len(), n - 9, "the positivity class");

        // one of its flat faces, the smallest: a pyramid-carrying ridge
        let faces = ridges_with_retry(&tight, &int_rows, None, 1).expect("flat");
        let face: Vec<usize> = faces.iter().min_by_key(|f| f.len()).unwrap().clone();

        // ground truth: the flat facets of conv(face)
        let ground = ridges_with_retry(&face, &int_rows, None, 1).expect("flat on the face");
        let ground_total = ground.len();

        // the same enumeration through the recursion, leaf cap small enough to peel
        let generators = vertex_generators(sa, oa, sb, ob);
        let group = stabiliser_generators(&subset_mask(&face, n), &generators, n, TRAVERSAL_LIMIT)
            .unwrap_or_default();
        let mut scratch = CoreScratch::new(face.len(), d);
        let (mine_reps, mine_total, _) = facets_of_polytope_adm(
            5,
            d - 2,
            &face,
            &coords_ref,
            &int_rows,
            d,
            n,
            &group,
            &mut scratch,
            None,
        );

        // every rep the recursion found must be a genuine flat facet (up to the face stabiliser)
        let ground_masks: HashSet<Vec<u64>> = ground
            .iter()
            .map(|g| subset_mask(g, n))
            .chain(mine_reps.iter().map(|m| subset_mask(m, n)))
            .map(|mask| {
                let orbit = orbit_of_mask(&mask, &group, n);
                orbit[0].clone()
            })
            .collect();
        let mut mine_canonical: Vec<Vec<u64>> = mine_reps
            .iter()
            .map(|m| {
                let orbit = orbit_of_mask(&subset_mask(m, n), &group, n);
                orbit[0].clone()
            })
            .collect();
        mine_canonical.sort();
        mine_canonical.dedup();
        for canon in &mine_canonical {
            assert!(
                ground_masks.contains(canon),
                "the recursion invented a facet the flat path never found"
            );
        }
        assert_eq!(
            mine_total, ground_total,
            "the peel's facet total against the flat leaf"
        );
    }

    /// The seed on the class's own tight set must be one of the flat path's facets: a tilt that
    /// stops on a set the flat double description never found is not a facet at all.
    #[test]
    fn the_seed_lands_on_a_flat_facet() {
        let (sa, oa, sb, ob) = (2, 3, 2, 3);
        let classes = gift_wrap_classes(sa, oa, sb, ob);
        let vertices = behaviours(sa, oa, sb, ob);
        let n = vertices.len();
        let (coords, dim) = affine_coordinates(&vertices);
        let d = dim + 1;
        let coords_ref: Vec<&[Frac]> = coords.iter().map(|c| c.as_slice()).collect();
        let int_rows: Vec<Vec<i128>> = coords
            .iter()
            .map(|x| {
                let mut row = x.clone();
                row.push(Frac::one());
                integer_ray(&row)
            })
            .collect();
        let tight_of_class = |ray: &[i128]| -> usize {
            coords
                .iter()
                .filter(|point| {
                    let mut dot = ray[dim];
                    for (j, x) in point.iter().enumerate() {
                        dot += ray[j] * x.numerator();
                    }
                    dot == 0
                })
                .count()
        };
        let ray = classes
            .iter()
            .max_by_key(|class| tight_of_class(class))
            .expect("a class exists");
        let tight: Vec<usize> = (0..n)
            .filter(|&v| {
                let mut dot = ray[dim];
                for (j, x) in coords[v].iter().enumerate() {
                    dot += ray[j] * x.numerator();
                }
                dot == 0
            })
            .collect();
        assert_eq!(tight.len(), n - 9, "the positivity class");

        let faces = ridges_with_retry(&tight, &int_rows, None, 1).expect("flat");
        let face_masks: HashSet<Vec<u64>> = faces.iter().map(|f| subset_mask(f, n)).collect();

        let mut scratch = CoreScratch::new(tight.len(), d);
        gather_rows(&coords_ref, &tight, d, &mut scratch.level);
        let seed_count = seed_facet_of(
            &scratch.level,
            tight.len(),
            d,
            d - 1,
            &mut scratch.work,
            &mut scratch.pivots,
            &mut scratch.nulls_a,
            &mut scratch.c,
            &mut scratch.u,
            &mut scratch.xbar,
            &mut scratch.slacks,
            &mut scratch.out_idx,
        )
        .expect("a seed facet");
        let seed: Vec<usize> = scratch.out_idx[..seed_count]
            .iter()
            .map(|&i| tight[i])
            .collect();
        assert!(
            face_masks.contains(&subset_mask(&seed, n)),
            "the tilt landed on a set the flat path never found: {} vertices",
            seed.len()
        );
    }
}
