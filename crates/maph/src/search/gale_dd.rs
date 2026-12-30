//! Exact Gale-Dual Double Description, outer-box No-Signaling vertex enumeration, and
//! pairwise incidence conservation audits over generic power-of-two bitmasks ([`Pow2Mask`]).
//!
//! This module collapses the exact certification pipeline originally prototyped in Pebble into
//! pure `#![forbid(unsafe_code)]` Rust inside `maph::search`, ready to be driven from the CLI
//! (`maph gale`) and compared bit-for-bit against the Haskell/Metal certificate numbers:
//!
//! 1. **Exact Gale constraints** (`gale_constraints`): given `m` homogenised tight vertices of
//!    rank `r`, computes a primitive integer basis for the `k = m - r` affine dependencies
//!    (`G^T s = 0`).
//! 2. **Generic power-of-two Gale-Dual DD** (`gale_dual_dd`): starts from the `m` unit basis rays
//!    of `s >= 0`, automatically peels pyramid apexes (zero columns of `G^T`), selects the
//!    smallest power-of-two [`Pow2Mask`] (`2, 4, 8, 16, 32, 64` 64-bit words), packs the
//!    coprime-stride OR hologram into the top padding word whenever `m_base <= (W - 1) * 64`,
//!    and cuts by the `k` Gale equations using transposed 32-ray zero-bit slices (`zero_bit32`)
//!    and parallel `rayon` pair screening with exact `i128` ray synthesis.
//! 3. **No-Signaling outer-box polytope** (`ns_vertices`): builds the exact integer Gale
//!    constraints of the No-Signaling polytope `NS(s_a, o_a, s_b, o_b)` (whose facets are the
//!    positivity inequalities `p(a, b | x, y) >= 0` in Collins-Gisin coordinates) and runs
//!    `gale_dual_dd` directly to enumerate all extreme points (e.g. `204,160` vertices for
//!    `(2,2,4,4)`).
//! 4. **528-pair incidence conservation audit** (`audit_checkpoint`): given a `maph` checkpoint
//!    file (e.g. `cert/bell_2244_34classes.masks`), computes exact stabiliser/orbit sizes,
//!    enumerates exact ridges for every non-positivity class (loading precomputed ridge files
//!    when provided or solving on the fly with Gale DD), folds ridges into `Stab_G(F)`-orbits,
//!    swings across every orbit representative in exact `Frac` arithmetic, and verifies
//!    `|Orbit(i)| * N_{i->j} == |Orbit(j)| * N_{j->i}` across every pair plus exact divisibility
//!    of the induced positivity-class ridge count.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::time::Instant;

use rayon::prelude::*;

use crate::Frac;
use crate::search::facets::{affine_coordinates, behaviours, tight_mask, vertex_generators};
use crate::search::group::{compose, order_from_generators};
use crate::search::pivot::{Canonicaliser, neighbour, stabiliser_generators_of};
use crate::structure::pow2_mask::{Pow2, Pow2Mask, Words, words_for_bits};

/// The W-erased screen/adjacency delegate — the bridge the GPU rides through.
///
/// The DD's cut loop (the candidate-pair screen plus the adjacency test) is
/// const-generic over [`Pow2Mask<W>`], and this core crate cannot depend on the
/// GPU crate (maph-gpu is workspace-excluded and owns every `unsafe`), so the
/// bridge runs the other way: the core defines this trait, maph-gpu implements
/// it, and the walk carries `Option<&dyn ScreenAdjDelegate>` through the DD.
/// `None` — the default everywhere — is the inline CPU path, byte-identical.
///
/// Object-safe by construction: every method takes `&self` and plain slices, and
/// the mask width `W` is a runtime argument (the GPU's per-width pipeline cache
/// is keyed by the runtime width already, so the trait erases the const
/// parameter rather than mirroring it). The exactness contract rides in the
/// name: the exact i128 ray synthesis never crosses — the delegate covers only
/// the screen (the candidate-pair filter) and the adjacency (the coplanarity
/// test), both with proven set semantics; the DD treats their outputs as sets.
pub trait ScreenAdjDelegate: Send + Sync {
    /// The regime switch: the GPU takes a cut when its candidate-pair space
    /// (`|pos| * |neg|`) reaches this many pairs. The measured crossover puts
    /// the small pools (<= 2112 candidates) at CPU microseconds against GPU
    /// dispatch overhead, and the giant cuts (~10^11 pair spaces) at CPU
    /// minutes; 10^8 pairs is the principled default — the GPU wins only the
    /// giant pools.
    fn min_pairs(&self) -> u128;

    /// One cut's screen + adjacency, over the cut's bucket-sorted state:
    ///
    /// - `words`: the mask width `W` (a runtime argument),
    /// - `pos` / `neg`: the support masks, `words` u64s each,
    /// - `pos_ray_idx` / `neg_ray_idx`: the global ray indices that address the
    ///   `zero_bit32` table (the pair's own two rays in the witness scan),
    /// - `has_holo`: whether the top word carries the coprime-stride hologram,
    /// - `max_union`: the dimension-2 filter (`u_pop > max_union` dies),
    /// - `pop_end`: the bucket budget — `pop_end[u]` = the number of rays with
    ///   popcount `<= u`, so witnesses hide only among the first `pop_end[u]`,
    /// - `zero_bit32` / `rw_stride`: the transposed zero-bit table,
    ///   `[bit * rw_stride + ray_word]`,
    /// - `m_base`: the compacted data-bit count of the masks.
    ///
    /// Returns the adjacent pairs as `(pos_index, neg_index)` into the passed
    /// slices. The DD treats them as a set; a delegate that returns them sorted
    /// by `(pi, ni)` — the CPU rayon collect's order — keeps the pool's arrival
    /// order, and with it the whole walk's checkpoint, bit-reproducible across
    /// the bridge.
    fn screen_adj(
        &self,
        words: usize,
        pos: &[&[u64]],
        neg: &[&[u64]],
        pos_ray_idx: &[usize],
        neg_ray_idx: &[usize],
        has_holo: bool,
        max_union: u32,
        pop_end: &[usize],
        zero_bit32: &[u32],
        rw_stride: usize,
        m_base: usize,
    ) -> Result<Vec<(u32, u32)>, String>;
}

/// The cut loop's adjacency regime.
///
/// - [`AdjacencyMode::Brute`] — the historical path: every cut brute-enumerates
///   the whole `|pos| x |neg|` candidate-pair space through the certified
///   union-popcount filter and the `zero_bit32` witness scan. Byte-identical
///   to the pre-list-DD core; the default everywhere.
/// - [`AdjacencyMode::Maintained`] — the cdd/Fukuda incremental adjacency
///   lists (Fukuda & Prodon, *The double description method revisited*, 1996,
///   §4): the FIRST cut computes the full pairwise adjacency by the brute
///   screen once (the bootstrap), and every later cut MAINTAINS the lists
///   across the pool churn by the crossing rules instead of re-screening.
///   The pos-neg candidates the lists nominate are still exact-verified by
///   the same coplanarity test before they synthesize, so a false-positive
///   list edge can never reach the pool; a false-negative list edge would
///   corrupt the walk — which is what the parity instrument and the byte
///   gates certify against.
/// - [`AdjacencyMode::Parity`] — [`AdjacencyMode::Maintained`] PLUS the
///   instrument: every cut also runs the full O(n^2) brute adjacency screen
///   and asserts the maintained graph EQUALS it as sets — the self-parity
///   gate. Small scenarios only (the oracle is O(n^2) per cut).
///
/// Composition with the GPU bridge: the delegate serves the brute screen,
/// and the maintained lists REPLACE the brute screen — so in
/// [`AdjacencyMode::Maintained`] / [`AdjacencyMode::Parity`] the delegate's
/// screen is bypassed and the extraction runs CPU-side off the lists. The
/// delegate stays fully live in [`AdjacencyMode::Brute`]; the trait is
/// unchanged (maph-gpu is untouched).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdjacencyMode {
    /// The rayon/delegate brute screen — the historical path, byte-identical.
    Brute,
    /// The cdd/Fukuda maintained lists, exact-verified at consumption.
    Maintained,
    /// [`AdjacencyMode::Maintained`] plus the per-cut full-brute parity assert.
    Parity,
}

/// The pair-space counters of one DD run — the honest numbers that size the
/// screen-to-lists claim. `brute_pair_touches` sums `|pos| * |neg|` over the
/// cuts: what the brute regime touches, and what the maintained regime WOULD
/// have touched. `list_pair_touches` sums the pos-neg candidates the
/// maintained lists nominate (each exact-verified). Their ratio is the
/// measured reduction; `hits` is the screen-to-hit denominator.
#[derive(Debug, Clone, Default)]
pub struct DdStats {
    /// Sum over cuts of `|pos| * |neg|` — the brute screen's pair space.
    pub brute_pair_touches: u128,
    /// Of those, the pair space spent on regime-switch fallback cuts (the
    /// brute screen running because the exactified lists would cost more).
    pub fallback_brute_touches: u128,
    /// Sum over cuts of the pos-neg candidates the lists nominated.
    pub list_pair_touches: u128,
    /// Sum over cuts of the exact-verified adjacent pos-neg pairs (the hits).
    pub hits: u128,
    /// List-nominated candidates the exact test rejected (graph-drift
    /// evidence; expected 0 while the lists stay certified).
    pub candidate_rejects: u64,
    /// Rule 1's popcount-filter evaluations (survivor pairs, per cut).
    pub rule1_pairs: u64,
    /// Rule 2's popcount-filter evaluations ((new ray, survivor) pairs).
    pub rule2_pairs: u64,
    /// Rule 3's candidate evaluations (shared-parent new-ray pairs).
    pub rule3_pairs: u64,
    /// The rule-update adjacency probes (list scans across the churn).
    pub update_probes: u128,
    /// The largest maintained-graph edge count seen (undirected, doubled).
    pub graph_edge_max: u64,
}

/// The certified adjacency test for one candidate pair, factored verbatim
/// from the brute screen's inner body so the brute path, the bootstrap, the
/// maintained regime's exact verification, and the parity instrument all run
/// the SAME predicate: `popcount(supp(p) | supp(n)) <= max_u` AND no third
/// current ray's support is contained in the union (the `zero_bit32` witness
/// scan). `z_bits` is the caller's scratch (reused across calls).
#[inline]
fn pair_adjacent<const W: usize>(
    pm: &Pow2Mask<W>,
    nm: &Pow2Mask<W>,
    rp: usize,
    rn: usize,
    has_holo: bool,
    max_u: usize,
    pop_end: &[usize],
    zero_bit32: &[u32],
    rw_stride: usize,
    n_real_words: usize,
    last_word_mask: u64,
    z_bits: &mut Vec<usize>,
) -> bool
where
    Words<W>: Pow2,
{
    let u = pm.union(nm);
    let u_pop = u.popcount_real(has_holo) as usize;
    if u_pop > max_u {
        return false;
    }
    let lim = pop_end[u_pop];
    if lim == 0 {
        return true;
    }
    z_bits.clear();
    // Check hologram zero-bits first (each kills witnesses across multiple coordinates!)
    if has_holo {
        let mut inv = !u.w[W - 1];
        let base = (W - 1) * 64;
        while inv != 0 {
            z_bits.push(base + inv.trailing_zeros() as usize);
            inv &= inv - 1;
        }
    }
    for wi in 0..n_real_words {
        let mut inv = !u.w[wi];
        if wi + 1 == n_real_words {
            inv &= last_word_mask;
        }
        let base = wi * 64;
        while inv != 0 {
            z_bits.push(base + inv.trailing_zeros() as usize);
            inv &= inv - 1;
        }
    }

    let wp = rp >> 5;
    let bp = 1u32 << (rp & 31);
    let wn = rn >> 5;
    let bn = 1u32 << (rn & 31);
    let n_rw = lim.div_ceil(32);
    let last_bits = lim & 31;
    let last_mask = if last_bits == 0 {
        u32::MAX
    } else {
        (1u32 << last_bits) - 1
    };

    for w in 0..n_rw {
        let mut cand = if w + 1 == n_rw { last_mask } else { u32::MAX };
        if w == wp {
            cand &= !bp;
        }
        if w == wn {
            cand &= !bn;
        }
        for &zb in z_bits.iter() {
            cand &= zero_bit32[zb * rw_stride + w];
            if cand == 0 {
                break;
            }
        }
        if cand != 0 {
            return false;
        }
    }
    true
}

/// The full O(n^2) adjacency screen over the current pool: the brute
/// bootstrap at the first cut and the parity instrument's oracle. Returns the
/// symmetric adjacency lists in pool-index space, each ascending.
fn brute_full_adjacency<const W: usize>(
    masks: &[Pow2Mask<W>],
    n_rays: usize,
    has_holo: bool,
    max_u: usize,
    pop_end: &[usize],
    zero_bit32: &[u32],
    rw_stride: usize,
    n_real_words: usize,
    last_word_mask: u64,
) -> Vec<Vec<u32>>
where
    Words<W>: Pow2,
{
    let pairs: Vec<(u32, u32)> = (0..n_rays)
        .into_par_iter()
        .flat_map_iter(|i| {
            let pm = masks[i];
            let mut local = Vec::new();
            let mut z_bits: Vec<usize> = Vec::with_capacity(W * 64);
            for j in (i + 1)..n_rays {
                if pair_adjacent(
                    &pm,
                    &masks[j],
                    i,
                    j,
                    has_holo,
                    max_u,
                    pop_end,
                    zero_bit32,
                    rw_stride,
                    n_real_words,
                    last_word_mask,
                    &mut z_bits,
                ) {
                    local.push((i as u32, j as u32));
                }
            }
            local
        })
        .collect();
    let mut adj = vec![Vec::new(); n_rays];
    for (a, b) in pairs {
        adj[a as usize].push(b);
        adj[b as usize].push(a);
    }
    for lst in &mut adj {
        lst.sort_unstable();
    }
    adj
}

/// Result of an exact Gale-Dual Double Description run.
#[derive(Debug, Clone)]
pub struct GaleResult {
    /// Total number of columns `m` of the input Gale matrix.
    pub m: usize,
    /// Number of Gale equality constraints `k`.
    pub k: usize,
    /// Number of pyramid apexes (all-zero columns of `G^T`).
    pub apexes: usize,
    /// Number of non-apex base columns (`m - apexes`).
    pub m_base: usize,
    /// Power-of-two 64-bit word width chosen for [`Pow2Mask`].
    pub mask_words: usize,
    /// Whether the top 64-bit padding word held the coprime-stride OR hologram.
    pub has_holo: bool,
    /// Whether the run stopped early at `ray_cap`.
    pub capped: bool,
    /// Exact ridge-complement (or NS-vertex-support) bitmasks, each `mask_words` 64-bit words.
    pub masks: Vec<Vec<u64>>,
    /// Exact primitive non-negative integer ray vectors on the original `m` coordinates.
    pub rays: Vec<Vec<i128>>,
    /// Wall-clock duration in seconds.
    pub elapsed_s: f64,
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    if a < 0 {
        a = -a;
    }
    if b < 0 {
        b = -b;
    }
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn lcm_i128(a: i128, b: i128) -> i128 {
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd_i128(a, b)) * b
    }
}

/// Exact rational RREF on an `nrows x ncols` matrix; returns `(reduced_matrix, pivot_columns)`.
fn rref_frac(rows: &[Vec<Frac>], ncols: usize) -> (Vec<Vec<Frac>>, Vec<usize>) {
    let mut mat = rows.to_vec();
    let nrows = mat.len();
    let mut pivots = Vec::new();
    let mut r = 0usize;
    for c in 0..ncols {
        if r >= nrows {
            break;
        }
        let Some(piv) = (r..nrows).find(|&i| !mat[i][c].is_zero()) else {
            continue;
        };
        mat.swap(r, piv);
        let pv = mat[r][c];
        for cell in &mut mat[r] {
            *cell = cell.div(&pv);
        }
        let prow = mat[r].clone();
        for (i, row) in mat.iter_mut().enumerate() {
            if i != r && !row[c].is_zero() {
                let fac = row[c];
                for (cell, lead) in row.iter_mut().zip(prow.iter()) {
                    if !lead.is_zero() {
                        *cell = cell.sub(&fac.mul(lead));
                    }
                }
            }
        }
        pivots.push(c);
        r += 1;
    }
    (mat, pivots)
}

/// Exact primitive integer right-nullspace basis of an `nrows x ncols` rational matrix.
/// Each returned vector has length `ncols` and `gcd == 1`.
pub fn exact_nullspace_int(rows: &[Vec<Frac>], ncols: usize) -> Vec<Vec<i128>> {
    let (reduced, pivots) = rref_frac(rows, ncols);
    let mut is_piv = vec![false; ncols];
    for &p in &pivots {
        is_piv[p] = true;
    }
    let mut out = Vec::new();
    for free in 0..ncols {
        if is_piv[free] {
            continue;
        }
        let mut vec = vec![Frac::zero(); ncols];
        vec[free] = Frac::one();
        for (pr, &pc) in pivots.iter().enumerate() {
            vec[pc] = reduced[pr][free].neg();
        }
        let mut den = 1i128;
        for x in &vec {
            den = lcm_i128(den, x.denominator());
        }
        let mut ints: Vec<i128> = vec
            .iter()
            .map(|x| x.numerator() * (den / x.denominator()))
            .collect();
        let mut g = 0i128;
        for &v in &ints {
            g = gcd_i128(g, v);
        }
        if g > 1 {
            for v in &mut ints {
                *v /= g;
            }
        }
        out.push(ints);
    }
    out
}

/// Compute the exact integer Gale constraint matrix `G^T` (`k x m`) for a set of homogenised
/// rows (`m x dim`): every vector `s` in `im(V)` satisfies `G^T s = 0`.
pub fn gale_constraints(homogenised_rows: &[Vec<Frac>]) -> Vec<Vec<i128>> {
    let m = homogenised_rows.len();
    if m == 0 {
        return Vec::new();
    }
    let dim = homogenised_rows[0].len();
    let mut vt = vec![vec![Frac::zero(); m]; dim];
    for (i, row) in homogenised_rows.iter().enumerate() {
        for (j, &val) in row.iter().enumerate() {
            vt[j][i] = val;
        }
    }
    exact_nullspace_int(&vt, m)
}

/// Hologram policy for Gale-Dual DD.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HoloPolicy {
    /// Enable the top-word coprime-stride OR hologram whenever the tightest power-of-two
    /// `Pow2Mask<W>` already leaves a spare 64-bit word free (`m_base <= (W - 1) * 64`).
    #[default]
    Auto,
    /// Guarantee a spare 64-bit hologram word, promoting `W` to the next power of two when
    /// `m_base > (W - 1) * 64` (e.g. `m_base = 128`: `Mask128` → `Mask256`).
    Force,
    /// Disable the hologram even when a spare top word is free (useful for clean A/B benchmarks).
    Off,
}

/// Exact integer Gale-Dual DD monomorphised on a power-of-two [`Pow2Mask<W>`] with
/// transposed 32-ray zero-bit slices, optional coprime-stride OR hologram in `w[W - 1]`,
/// and parallel `rayon` pair screening.
fn gale_dual_dd_fixed<const W: usize>(
    m: usize,
    eqs0: &[Vec<i128>],
    ray_cap: usize,
    want_rays: bool,
    holo: HoloPolicy,
    mut trace: Option<&mut Vec<Vec<Pow2Mask<W>>>>,
    delegate: Option<&dyn ScreenAdjDelegate>,
    mode: AdjacencyMode,
    mut stats: Option<&mut DdStats>,
) -> Result<GaleResult, String>
where
    Words<W>: Pow2,
{
    let t0 = Instant::now();
    let k = eqs0.len();

    // 1. Peel pyramid apexes (all-zero columns in G^T)
    let mut apex_cols = Vec::new();
    let mut base_cols = Vec::new();
    for j in 0..m {
        if eqs0.iter().all(|row| row[j] == 0) {
            apex_cols.push(j);
        } else {
            base_cols.push(j);
        }
    }
    let m_base = base_cols.len();
    let has_holo = holo != HoloPolicy::Off && m_base > 0 && m_base <= Pow2Mask::<W>::HOLO_CAP;
    let eqs: Vec<Vec<i128>> = eqs0
        .iter()
        .map(|row| base_cols.iter().map(|&j| row[j]).collect())
        .collect();

    // 2. Start from the `m_base` unit rays of the positive orthant `s >= 0`
    let mut masks: Vec<Pow2Mask<W>> = (0..m_base)
        .map(|i| {
            let mut u = Pow2Mask::<W>::bit(i);
            if has_holo {
                u = u.with_coprime_holo(m_base);
            }
            u
        })
        .collect();
    let mut pool: Vec<i128> = vec![0; m_base * m_base];
    for i in 0..m_base {
        pool[i * m_base + i] = 1;
    }

    let mut used = vec![false; k];
    let mut capped = false;
    let mask_bits = Pow2Mask::<W>::BITS;
    let started = std::time::Instant::now();
    // ---- the list-DD state (Maintained/Parity modes) ----
    // The maintained adjacency graph, in CURRENT pool-index space: `adj[i]`
    // is the sorted list of pool indices adjacent to ray `i` under the
    // certified coplanarity predicate at the graph's build time. Empty until
    // the first cut's bootstrap.
    let list_mode = mode != AdjacencyMode::Brute;
    let mut adj: Vec<Vec<u32>> = Vec::new();
    let mut graph_ready = false;
    let mut hits_prev: u128 = 0;

    for step in 0..k {
        let n_rays = masks.len();
        if n_rays == 0 {
            break;
        }
        // The informational telemetry: the DD's intermediate peak is the one
        // quantity no law predicts yet, so every step reports itself. The
        // wall's position is data, not a silent 57 minutes.
        eprintln!(
            "dd: step {}/{} rays={} elapsed={:.1}s",
            step + 1,
            k,
            n_rays,
            started.elapsed().as_secs_f64()
        );
        if let Some(buf) = trace.as_deref_mut() {
            buf.push(masks.clone());
        }

        // Bucket-sort rays by real popcount so `pop_end[u_pop]` bounds all possible witnesses
        let raw_pop: Vec<usize> = masks
            .iter()
            .map(|mk| mk.popcount_real(has_holo) as usize)
            .collect();
        let mut counts = vec![0usize; mask_bits + 2];
        for &p in &raw_pop {
            counts[p + 1] += 1;
        }
        for p in 1..=mask_bits + 1 {
            counts[p] += counts[p - 1];
        }
        let mut pop_end = vec![0usize; mask_bits + 1];
        for p in 0..=mask_bits {
            pop_end[p] = counts[p + 1];
        }
        let mut s_masks = vec![Pow2Mask::<W>::zero(); n_rays];
        let mut s_pool = vec![0i128; n_rays * m_base];
        // `dst_of[i]` = the ray's new index after the popcount sort — the
        // churn bridge's first half: the maintained graph rides the SAME
        // permutation (no content hashes needed; the pool rebuild is the
        // second half, with its own explicit map).
        let mut dst_of = vec![0u32; n_rays];
        for i in 0..n_rays {
            let dst = counts[raw_pop[i]];
            counts[raw_pop[i]] += 1;
            dst_of[i] = dst as u32;
            s_masks[dst] = masks[i];
            s_pool[dst * m_base..(dst + 1) * m_base]
                .copy_from_slice(&pool[i * m_base..(i + 1) * m_base]);
        }
        masks = s_masks;
        pool = s_pool;
        // The graph rides the permutation: remap every edge into the sorted
        // index space, re-sorting each list (a permutation map is not
        // monotone). No-op until the bootstrap.
        if list_mode && graph_ready {
            let mut s_adj: Vec<Vec<u32>> = vec![Vec::new(); n_rays];
            for i in 0..n_rays {
                s_adj[dst_of[i] as usize] = adj[i].iter().map(|&x| dst_of[x as usize]).collect();
            }
            for lst in &mut s_adj {
                lst.sort_unstable();
            }
            adj = s_adj;
        }

        // Pick the remaining equation minimising |P| * |N| (ties broken by |P| + |N|)
        let mut best_eq = 0usize;
        let mut best_prod = u128::MAX;
        let mut best_sum = usize::MAX;
        for (r, row) in eqs.iter().enumerate() {
            if used[r] {
                continue;
            }
            let (mut np, mut nn) = (0usize, 0usize);
            for i in 0..n_rays {
                let v = &pool[i * m_base..(i + 1) * m_base];
                let mut dot = 0i128;
                for j in 0..m_base {
                    dot += row[j] * v[j];
                }
                if dot > 0 {
                    np += 1;
                } else if dot < 0 {
                    nn += 1;
                }
            }
            let prod = (np as u128) * (nn as u128);
            if prod < best_prod || (prod == best_prod && (np + nn) < best_sum) {
                best_prod = prod;
                best_sum = np + nn;
                best_eq = r;
            }
        }
        used[best_eq] = true;

        let h = &eqs[best_eq];
        let mut zeros: Vec<usize> = Vec::new();
        let mut pos: Vec<(usize, i128)> = Vec::new();
        let mut neg: Vec<(usize, i128)> = Vec::new();
        for i in 0..n_rays {
            let v = &pool[i * m_base..(i + 1) * m_base];
            let mut dot = 0i128;
            for j in 0..m_base {
                dot += h[j] * v[j];
            }
            if dot == 0 {
                zeros.push(i);
            } else if dot > 0 {
                pos.push((i, dot));
            } else {
                neg.push((i, dot));
            }
        }

        // Build transposed 32-ray zero-bit table `zero_bit32[bit * rw_stride + word]`:
        // bit `r` is 1 iff ray `r` has 0 at coordinate (or hologram slot) `bit`.
        let n_rw32 = n_rays.div_ceil(32);
        let rw_stride = (n_rw32 + 3) & !3;
        let zb_rows = if has_holo { mask_bits } else { m_base };
        let mut zero_bit32 = vec![u32::MAX; zb_rows * rw_stride];
        let active_words = if has_holo { W } else { m_base.div_ceil(64) };
        for (r, mk) in masks.iter().enumerate() {
            let rw = r >> 5;
            let clr = !(1u32 << (r & 31));
            for wi in 0..active_words {
                let mut x = mk.w[wi];
                let base = wi * 64;
                while x != 0 {
                    let b = x.trailing_zeros() as usize;
                    let idx = base + b;
                    if idx < zb_rows {
                        zero_bit32[idx * rw_stride + rw] &= clr;
                    }
                    x &= x - 1;
                }
            }
        }

        let max_u = step + 2;
        let pos_masks: Vec<Pow2Mask<W>> = pos.iter().map(|&(i, _)| masks[i]).collect();
        let neg_masks: Vec<Pow2Mask<W>> = neg.iter().map(|&(i, _)| masks[i]).collect();
        let n_real_words = m_base.div_ceil(64);
        let last_word_mask = if m_base % 64 == 0 {
            u64::MAX
        } else {
            (1u64 << (m_base % 64)) - 1
        };

        // Screen & verify adjacent (p, n) pairs — the regime switch. When a
        // delegate is attached and this cut's candidate-pair space crosses the
        // delegate's threshold, the screen and the adjacency hop across the
        // bridge (the delegate marshals, dispatches, and returns the adjacent
        // pairs sorted by (pi, ni) — the CPU collect's order — so the pool's
        // arrival order, and with it the whole walk's checkpoint, is
        // bit-reproducible across the bridge). The exact i128 synthesis below
        // never crosses. No delegate, or a cut under the threshold: the inline
        // CPU path, byte-identical.
        //
        // In the list modes the maintained lists REPLACE the brute screen
        // (that replacement is the three-orders-of-magnitude point): the
        // first cut bootstraps the full pairwise graph by the brute screen
        // once, and every later cut nominates its pos-neg candidates from
        // the lists and exact-verifies each one — so only a false-negative
        // list edge could corrupt the walk, which the parity instrument and
        // the byte gates certify against. The delegate's screen is bypassed
        // in these modes.
        //
        // THE REGIME SWITCH (the honest hybrid): keeping the graph exact
        // costs O(|Z|^2 + hits x |Z|) per cut — the survivor part's
        // exactification is the price of the resurrection case (see the
        // update block). At degenerate giant cuts that price exceeds the
        // brute screen it would spare, so the cut falls back to the brute
        // screen and the graph goes stale (re-bootstrapped at a later cut
        // only when THAT also breaks even). The bootstrap itself is the
        // first cut's unconditional investment: its O(n^2) is bounded by
        // the walk guardrail (<= 256 vertices), and its payee is the walk's
        // future, not cut 1's pair space. Parity mode always lists (the
        // instrument certifies the graph at every cut).
        let brute_pairs = (pos.len() as u128) * (neg.len() as u128);
        let use_lists = if !list_mode {
            false
        } else if mode == AdjacencyMode::Parity {
            true
        } else if graph_ready {
            // STEADY STATE: the cut's exactification (rule 1's |Z|^2 plus
            // rule 2's hits x |Z|, estimated on the previous cut's hits)
            // against the brute screen it would spare — pure break-even.
            let zc = zeros.len() as u128;
            zc * zc / 2 + zc * hits_prev + hits_prev * hits_prev / 2 <= brute_pairs
        } else if step == 0 {
            // THE BOOTSTRAP INVESTMENT: the first cut builds the full
            // pairwise graph unconditionally — the O(n^2) is bounded by the
            // walk guardrail (<= 256 vertices => <= 32k pairs here) and its
            // payee is the whole walk's future, not this cut's pair space
            // (at q8 the first cut's pair space is single digits while the
            // giant cuts later reach 6.5e7 — judging the bootstrap against
            // cut 1 alone is the myopia that kills it).
            true
        } else {
            // STALE (a fallback happened): re-bootstrapping mid-walk is a
            // per-cut investment judged against THIS cut's brute screen —
            // the conservative rule.
            let zc = zeros.len() as u128;
            (n_rays as u128 * n_rays as u128) / 2
                + zc * zc / 2
                + zc * hits_prev
                + hits_prev * hits_prev / 2
                <= brute_pairs
        };
        let adj_pairs: Vec<(usize, usize)> = if use_lists {
            if !graph_ready {
                // THE BOOTSTRAP: the first cut computes the FULL pairwise
                // adjacency by the brute screen once — the one O(n^2) spend
                // the whole walk pays; from here the lists are maintained.
                adj = brute_full_adjacency(
                    &masks,
                    n_rays,
                    has_holo,
                    max_u,
                    &pop_end,
                    &zero_bit32,
                    rw_stride,
                    n_real_words,
                    last_word_mask,
                );
                graph_ready = true;
            } else if mode == AdjacencyMode::Parity {
                // THE SELF-PARITY GATE: the full brute oracle over the same
                // pool, asserted EQUAL to the maintained graph as sets — per
                // cut. A mismatch names the step and the offending edges and
                // refuses to continue (the honest wall).
                let oracle = brute_full_adjacency(
                    &masks,
                    n_rays,
                    has_holo,
                    max_u,
                    &pop_end,
                    &zero_bit32,
                    rw_stride,
                    n_real_words,
                    last_word_mask,
                );
                let mut bad: Vec<String> = Vec::new();
                for i in 0..n_rays {
                    if adj[i] != oracle[i] {
                        let missing: Vec<u32> = oracle[i]
                            .iter()
                            .filter(|x| adj[i].binary_search(x).is_err())
                            .copied()
                            .collect();
                        let extra: Vec<u32> = adj[i]
                            .iter()
                            .filter(|x| oracle[i].binary_search(x).is_err())
                            .copied()
                            .collect();
                        bad.push(format!(
                            "ray {i} mask {:x?} missing {missing:?} (their masks {:x?}) extra {extra:?}",
                            masks[i].w,
                            missing.iter().map(|&j| masks[j as usize].w).collect::<Vec<_>>()
                        ));
                    }
                }
                if !bad.is_empty() {
                    panic!(
                        "dd list-maint parity FAILED at step {}/{}: {} of {} rays differ\n{}",
                        step + 1,
                        k,
                        bad.len(),
                        n_rays,
                        bad.join("\n")
                    );
                }
            }

            // The extraction: for each pos ray, its graph neighbours that sit
            // in the neg bucket are the candidates; every candidate is then
            // exact-verified by the SAME coplanarity test the brute screen
            // runs, so a false-positive list edge costs one test and never
            // reaches the pool. Pairs emitted sorted by (pi, ni) — the brute
            // collect's order — keeping the pool's arrival order (and with it
            // the whole walk's checkpoint) byte-reproducible.
            let mut neg_idx_of = vec![u32::MAX; n_rays];
            for (ni, &(i, _)) in neg.iter().enumerate() {
                neg_idx_of[i] = ni as u32;
            }
            let mut scratch: Vec<usize> = Vec::with_capacity(mask_bits);
            let mut hits: Vec<(usize, usize)> = Vec::new();
            let mut cands = 0u128;
            let mut rejects = 0u64;
            for (pi, &(rp, _)) in pos.iter().enumerate() {
                for &x in &adj[rp] {
                    let ni = neg_idx_of[x as usize];
                    if ni == u32::MAX {
                        continue;
                    }
                    cands += 1;
                    if pair_adjacent(
                        &masks[rp],
                        &masks[x as usize],
                        rp,
                        x as usize,
                        has_holo,
                        max_u,
                        &pop_end,
                        &zero_bit32,
                        rw_stride,
                        n_real_words,
                        last_word_mask,
                        &mut scratch,
                    ) {
                        hits.push((pi, ni as usize));
                    } else {
                        rejects += 1;
                    }
                }
            }
            hits.sort_unstable();
            if let Some(s) = stats.as_deref_mut() {
                s.brute_pair_touches += (pos.len() as u128) * (neg.len() as u128);
                s.list_pair_touches += cands;
                s.hits += hits.len() as u128;
                s.candidate_rejects += rejects;
                s.graph_edge_max = s
                    .graph_edge_max
                    .max(adj.iter().map(|l| l.len() as u64).sum::<u64>());
            }
            eprintln!(
                "dd: list step {}/{} rays={} pos={} neg={} cands={} hits={} rejects={} edges={}",
                step + 1,
                k,
                n_rays,
                pos.len(),
                neg.len(),
                cands,
                hits.len(),
                rejects,
                adj.iter().map(|l| l.len()).sum::<usize>()
            );
            hits
        } else {
            // THE FALLBACK: the brute screen for this cut; the maintained
            // graph goes stale (its exactification here would cost more
            // than the screen it spares) — re-bootstrapped later only when
            // that also breaks even.
            if list_mode {
                graph_ready = false;
                eprintln!(
                    "dd: brute-fallback step {}/{} pairs={}",
                    step + 1,
                    k,
                    brute_pairs
                );
            }
            match delegate {
                Some(delegate)
                    if (pos.len() as u128) * (neg.len() as u128) >= delegate.min_pairs() =>
                {
                    let pos_refs: Vec<&[u64]> = pos_masks.iter().map(|m| &m.w[..]).collect();
                    let neg_refs: Vec<&[u64]> = neg_masks.iter().map(|m| &m.w[..]).collect();
                    let pos_idx: Vec<usize> = pos.iter().map(|&(i, _)| i).collect();
                    let neg_idx: Vec<usize> = neg.iter().map(|&(i, _)| i).collect();
                    let gpu_t0 = std::time::Instant::now();
                    let gpu_pairs: Vec<(u32, u32)> = delegate
                        .screen_adj(
                            W,
                            &pos_refs,
                            &neg_refs,
                            &pos_idx,
                            &neg_idx,
                            has_holo,
                            max_u as u32,
                            &pop_end,
                            &zero_bit32,
                            rw_stride,
                            m_base,
                        )
                        .map_err(|e| format!("the GPU delegate, step {}/{}: {e}", step + 1, k))?;
                    eprintln!(
                        "dd: gpu step {}/{} pairs={} adjacent={} gpu={:.1}s",
                        step + 1,
                        k,
                        (pos.len() as u128) * (neg.len() as u128),
                        gpu_pairs.len(),
                        gpu_t0.elapsed().as_secs_f64()
                    );
                    gpu_pairs
                        .into_iter()
                        .map(|(a, b)| (a as usize, b as usize))
                        .collect()
                }
                _ => (0..pos.len())
                    .into_par_iter()
                    .flat_map_iter(|pi| {
                        let pm = pos_masks[pi];
                        let rp = pos[pi].0;
                        let wp = rp >> 5;
                        let bp = 1u32 << (rp & 31);
                        let mut local = Vec::new();
                        let mut z_bits = Vec::with_capacity(mask_bits);

                        for (ni, &nm) in neg_masks.iter().enumerate() {
                            let u = pm.union(&nm);
                            let u_pop = u.popcount_real(has_holo) as usize;
                            if u_pop > max_u {
                                continue;
                            }
                            let lim = pop_end[u_pop];
                            if lim == 0 {
                                local.push((pi, ni));
                                continue;
                            }
                            z_bits.clear();
                            // Check hologram zero-bits first (each kills witnesses across multiple coordinates!)
                            if has_holo {
                                let mut inv = !u.w[W - 1];
                                let base = (W - 1) * 64;
                                while inv != 0 {
                                    z_bits.push(base + inv.trailing_zeros() as usize);
                                    inv &= inv - 1;
                                }
                            }
                            for wi in 0..n_real_words {
                                let mut inv = !u.w[wi];
                                if wi + 1 == n_real_words {
                                    inv &= last_word_mask;
                                }
                                let base = wi * 64;
                                while inv != 0 {
                                    z_bits.push(base + inv.trailing_zeros() as usize);
                                    inv &= inv - 1;
                                }
                            }

                            let rn = neg[ni].0;
                            let wn = rn >> 5;
                            let bn = 1u32 << (rn & 31);
                            let n_rw = lim.div_ceil(32);
                            let last_bits = lim & 31;
                            let last_mask = if last_bits == 0 {
                                u32::MAX
                            } else {
                                (1u32 << last_bits) - 1
                            };

                            let mut adj = true;
                            for w in 0..n_rw {
                                let mut cand = if w + 1 == n_rw { last_mask } else { u32::MAX };
                                if w == wp {
                                    cand &= !bp;
                                }
                                if w == wn {
                                    cand &= !bn;
                                }
                                for &zb in &z_bits {
                                    cand &= zero_bit32[zb * rw_stride + w];
                                    if cand == 0 {
                                        break;
                                    }
                                }
                                if cand != 0 {
                                    adj = false;
                                    break;
                                }
                            }
                            if adj {
                                local.push((pi, ni));
                            }
                        }
                        local
                    })
                    .collect(),
            }
        };
        // the route bookkeeping: the next list decision's rule-2 estimate
        // rides the actual hits count, whichever route produced them; the
        // fallback's brute touches count here (the list arm counts its own)
        if list_mode {
            hits_prev = adj_pairs.len() as u128;
            if !use_lists {
                if let Some(s) = stats.as_deref_mut() {
                    s.brute_pair_touches += brute_pairs;
                    s.fallback_brute_touches += brute_pairs;
                    s.hits += adj_pairs.len() as u128;
                }
            }
        }

        // Synthesize next rays in exact i128 arithmetic — directly into
        // the exact-capacity pool: no per-pair Vecs, no Vec-of-Vecs
        // collect, no copy pass. Each adjacent pair owns one disjoint
        // m_base slot (rayon proves the disjointness via the chunks), and
        // its mask lands in the pre-sized mask array at the same offset.
        let next_n = zeros.len() + adj_pairs.len();
        let mut next_masks = Vec::with_capacity(next_n);
        let mut next_pool = vec![0i128; next_n * m_base];
        for (dst, &src) in zeros.iter().enumerate() {
            next_masks.push(masks[src]);
            next_pool[dst * m_base..(dst + 1) * m_base]
                .copy_from_slice(&pool[src * m_base..(src + 1) * m_base]);
        }
        let synth_base = zeros.len();
        let mut synth_masks = vec![Pow2Mask::<W>::zero(); adj_pairs.len()];
        next_pool
            .par_chunks_exact_mut(m_base)
            .skip(synth_base)
            .zip(adj_pairs.par_iter())
            .zip(synth_masks.par_iter_mut())
            .for_each(|((out, &(pi, ni)), smk)| {
                let (rp, dp) = pos[pi];
                let (rn, dn) = neg[ni];
                let a = -dn;
                let b = dp;
                let vp = &pool[rp * m_base..(rp + 1) * m_base];
                let vn = &pool[rn * m_base..(rn + 1) * m_base];
                *smk = pos_masks[pi].union(&neg_masks[ni]);
                let mut g = 0i128;
                for j in 0..m_base {
                    let val = a
                        .checked_mul(vp[j])
                        .and_then(|x| b.checked_mul(vn[j]).and_then(|y| x.checked_add(y)))
                        .expect("exact i128 ray synthesis overflowed");
                    out[j] = val;
                    if val != 0 {
                        g = gcd_i128(g, val);
                    }
                }
                if g > 1 {
                    for x in out.iter_mut() {
                        *x /= g;
                    }
                }
            });
        next_masks.extend(synth_masks);

        if !list_mode {
            if let Some(s) = stats.as_deref_mut() {
                s.brute_pair_touches += (pos.len() as u128) * (neg.len() as u128);
                s.hits += adj_pairs.len() as u128;
            }
        }

        if next_masks.len() > ray_cap {
            masks = next_masks;
            pool = next_pool;
            capped = true;
            break;
        }

        // ---- the Fukuda-Prodon list update across the churn ----
        //
        // The new pool R' = Z ∪ {r*(p, n) : (p, n) adjacent in the old
        // graph, p ∈ P, n ∈ N}; the new graph's edges (Fukuda & Prodon,
        // `The double description method revisited`, 1996, §4 — the
        // crossing rules cdd/lib maintains incrementally):
        //
        //   rule 1 — two survivors z, z' ∈ Z stay adjacent iff they were.
        //   rule 2 — a new ray r*(p, n) is adjacent to a survivor z iff
        //            p ~ z AND n ~ z in the old graph.
        //   rule 3 — two new rays sharing a parent are adjacent iff their
        //            other parents were adjacent in the old graph (p ~ p'
        //            when sharing n, n ~ n' when sharing p); new rays with
        //            no shared parent are never adjacent.
        //
        // THE CHURN BRIDGE: the graph is rebuilt directly in the new pool's
        // index space — a survivor z maps to its position in `zeros`, hit k
        // maps to `zeros.len() + k` — so ray identity rides the pos/neg
        // drop and the bucket re-sort on two explicit maps, no content
        // hashes: the maps ARE the identity.
        //
        // THE GROWN-FILTER BOUNDARY (the certified slice of rule 1):
        // `max_u` grows by one per cut, so a survivor pair whose union
        // popcount equals the NEW maximum was non-adjacent at the old one
        // ONLY by the filter — re-verified here by the exact coplanarity
        // test (both endpoints are still in the pool, so the `zero_bit32`
        // witness scan applies). Known documented gap: a rule premise
        // (rule 2's p ~ z, rule 3's n ~ n') that is false in the graph
        // while true under the grown filter, or false via a dropped
        // witness, would under-generate — the parity instrument and the
        // byte gates are the arbiter of whether that gap fires on real
        // rungs.
        if list_mode && graph_ready && step + 1 < k {
            let max_u_next = step + 3;
            let dd_debug = std::env::var("MAPH_DD_DEBUG").is_ok();
            if dd_debug {
                eprintln!(
                    "DDDBG CLASS {step} zeros={zeros:?} pos={:?} neg={:?}",
                    pos.iter().map(|&(i, _)| i).collect::<Vec<_>>(),
                    neg.iter().map(|&(i, _)| i).collect::<Vec<_>>(),
                );
                eprintln!(
                    "DDDBG POOL {step} {}",
                    masks
                        .iter()
                        .map(|m| format!("{:x?}", m.w))
                        .collect::<Vec<_>>()
                        .join(" ")
                );
                eprintln!(
                    "DDDBG PREVGRAPH {step} {:?}",
                    adj.iter().map(|l| l.clone()).collect::<Vec<_>>()
                );
                eprintln!(
                    "DDDBG HITS {step} {:?}",
                    adj_pairs
                        .iter()
                        .map(|&(pi, ni)| (pos[pi].0, neg[ni].0))
                        .collect::<Vec<_>>()
                );
            }
            let mut new_adj: Vec<Vec<u32>> = vec![Vec::new(); next_n];

            // ---- THE CORRECTED WITNESS TABLE over R' = Z ∪ new ----
            //
            // The new pool's adjacency predicate counts witnesses among R'
            // ONLY: the dropped crossing rays (P ∪ N) must not witness, and
            // the new rays must. The pool's `zero_bit32` table has columns
            // for all of them mixed, so the update builds its own table:
            // one column per survivor (its pool mask) and one per new ray
            // (its parent-union mask), ordered by real popcount with a
            // prefix bound — the same shape as `zero_bit32` + `pop_end`,
            // corrected for R'. This is what makes the survivor-part of
            // the graph exact: the naive "copy the Z∩Z edges" rule is NOT
            // — a dropped crossing ray can be a survivor pair's only old
            // witness (the resurrection case, observed live at (2,2,2,3)
            // cut 2) and a new ray can witness a previously-adjacent pair.
            let zcols = zeros.len();
            let scols = adj_pairs.len();
            let n_cols = zcols + scols;
            let mut col_masks: Vec<Pow2Mask<W>> = Vec::with_capacity(n_cols);
            for &z in zeros.iter() {
                col_masks.push(masks[z]);
            }
            for &(pi, ni) in adj_pairs.iter() {
                col_masks.push(pos_masks[pi].union(&neg_masks[ni]));
            }
            let col_pops: Vec<usize> = col_masks
                .iter()
                .map(|m| m.popcount_real(has_holo) as usize)
                .collect();
            // popcount order (stable) + the inverse map + the prefix bound
            let mut order: Vec<u32> = (0..n_cols as u32).collect();
            order.sort_by_key(|&c| col_pops[c as usize]);
            let mut pos_of = vec![0u32; n_cols];
            for (p, &c) in order.iter().enumerate() {
                pos_of[c as usize] = p as u32;
            }
            let mut cw_counts = vec![0usize; mask_bits + 2];
            for &p in &col_pops {
                cw_counts[p + 1] += 1;
            }
            for p in 1..=mask_bits + 1 {
                cw_counts[p] += cw_counts[p - 1];
            }
            let cw_prefix: Vec<usize> = cw_counts[..mask_bits + 1].to_vec();

            let n_cw32 = n_cols.div_ceil(32);
            let cw_stride = (n_cw32 + 3) & !3;
            let mut table2 = vec![u32::MAX; zb_rows * cw_stride];
            for (p, &c) in order.iter().enumerate() {
                let mk = &col_masks[c as usize];
                let cw = p >> 5;
                let cb = 1u32 << (p & 31);
                for wi in 0..active_words {
                    let mut x = mk.w[wi];
                    let base = wi * 64;
                    while x != 0 {
                        let b = base + x.trailing_zeros() as usize;
                        if b < zb_rows {
                            table2[b * cw_stride + cw] &= !cb;
                        }
                        x &= x - 1;
                    }
                }
            }

            // The exact R'-predicate for two R'-rays given by their column
            // masks and their OWN order positions (excluded as self):
            // `popcount(supp(a) | supp(b)) <= max_u_next` and no third R'
            // column's support inside the union.
            let mut cw_z_bits: Vec<usize> = Vec::with_capacity(mask_bits);
            let mut adjacent_in_rprime =
                |ca: &Pow2Mask<W>, cb: &Pow2Mask<W>, ea: u32, eb: u32| -> bool {
                    let u = ca.union(cb);
                    let u_pop = u.popcount_real(has_holo) as usize;
                    if u_pop > max_u_next {
                        return false;
                    }
                    cw_z_bits.clear();
                    if has_holo {
                        let mut inv = !u.w[W - 1];
                        let base = (W - 1) * 64;
                        while inv != 0 {
                            cw_z_bits.push(base + inv.trailing_zeros() as usize);
                            inv &= inv - 1;
                        }
                    }
                    for wi in 0..n_real_words {
                        let mut inv = !u.w[wi];
                        if wi + 1 == n_real_words {
                            inv &= last_word_mask;
                        }
                        let base = wi * 64;
                        while inv != 0 {
                            cw_z_bits.push(base + inv.trailing_zeros() as usize);
                            inv &= inv - 1;
                        }
                    }
                    let n_active = cw_prefix[u_pop];
                    let n_rw2 = n_active.div_ceil(32);
                    let last_bits2 = n_active & 31;
                    let last_mask2 = if last_bits2 == 0 {
                        u32::MAX
                    } else {
                        (1u32 << last_bits2) - 1
                    };
                    let wa = ea as usize >> 5;
                    let ba = 1u32 << (ea & 31);
                    let wb = eb as usize >> 5;
                    let bb = 1u32 << (eb & 31);
                    for w in 0..n_rw2 {
                        let mut cand = if w + 1 == n_rw2 { last_mask2 } else { u32::MAX };
                        if w == wa {
                            cand &= !ba;
                        }
                        if w == wb {
                            cand &= !bb;
                        }
                        for &zb in cw_z_bits.iter() {
                            cand &= table2[zb * cw_stride + w];
                            if cand == 0 {
                                break;
                            }
                        }
                        if cand != 0 {
                            return false;
                        }
                    }
                    true
                };

            // rule 1, exact: every survivor pair through the R'-predicate.
            // Cost: O(|Z|^2) popcount filters — the honest price of the
            // survivor part's exactness (the crossing rules' copy is not
            // exact under degeneracy).
            let mut r1_pairs = 0u64;
            for a in 0..zcols {
                for b in (a + 1)..zcols {
                    r1_pairs += 1;
                    if adjacent_in_rprime(&col_masks[a], &col_masks[b], pos_of[a], pos_of[b]) {
                        new_adj[a].push(b as u32);
                        new_adj[b].push(a as u32);
                    }
                }
            }
            // rule 2, exact: every (new ray, survivor) pair through the
            // R'-predicate. Cost: O(hits x |Z|) filters.
            let mut r2_pairs = 0u64;
            for k in 0..scols {
                let d1 = zcols + k;
                for d in 0..zcols {
                    r2_pairs += 1;
                    if adjacent_in_rprime(&col_masks[d1], &col_masks[d], pos_of[d1], pos_of[d]) {
                        new_adj[d1].push(d as u32);
                        new_adj[d].push(d1 as u32);
                    }
                }
            }
            // rule 3: new rays sharing a parent — the candidates come from
            // the crossing rule (shared pos parent: other parents adjacent
            // in the old graph; shared neg parent: symmetric; no shared
            // parent: no edge — Fukuda & Prodon 1996, §4), and every
            // candidate is then exact-tested through the R'-predicate, so
            // the rule is sound regardless; its completeness rests on the
            // shared-parent necessity and is what the parity instrument
            // arbitrates.
            let mut r3_pairs = 0u64;
            let mut probes = 0u128;
            {
                // (a) shared pos parent — adj_pairs is sorted by (pi, ni),
                // so each parent's hits are contiguous
                let mut g0 = 0usize;
                while g0 < adj_pairs.len() {
                    let mut g1 = g0;
                    let pi0 = adj_pairs[g0].0;
                    while g1 < adj_pairs.len() && adj_pairs[g1].0 == pi0 {
                        g1 += 1;
                    }
                    if g1 - g0 > 1 {
                        let mut gset: HashMap<u32, u32> = HashMap::with_capacity(g1 - g0);
                        for k_i in g0..g1 {
                            gset.insert(neg[adj_pairs[k_i].1].0 as u32, k_i as u32);
                        }
                        for k_i in g0..g1 {
                            let rn = neg[adj_pairs[k_i].1].0;
                            for &x in &adj[rn] {
                                probes += 1;
                                if let Some(&k2) = gset.get(&x) {
                                    r3_pairs += 1;
                                    let d1 = zcols + k_i;
                                    let d2 = zcols + k2 as usize;
                                    if adjacent_in_rprime(
                                        &col_masks[d1],
                                        &col_masks[d2],
                                        pos_of[d1],
                                        pos_of[d2],
                                    ) {
                                        new_adj[d1].push(d2 as u32);
                                        new_adj[d2].push(d1 as u32);
                                    }
                                }
                            }
                        }
                    }
                    g0 = g1;
                }
                // (b) shared neg parent
                let mut nmap: HashMap<u32, Vec<u32>> = HashMap::new();
                for (k_i, &(_, ni)) in adj_pairs.iter().enumerate() {
                    nmap.entry(neg[ni].0 as u32).or_default().push(k_i as u32);
                }
                for (_rn, ks) in nmap {
                    if ks.len() > 1 {
                        let mut pset: HashMap<u32, u32> = HashMap::with_capacity(ks.len());
                        for &kk in &ks {
                            pset.insert(pos[adj_pairs[kk as usize].0].0 as u32, kk);
                        }
                        for &kk in &ks {
                            let rp = pos[adj_pairs[kk as usize].0].0;
                            for &x in &adj[rp] {
                                probes += 1;
                                if let Some(&k2) = pset.get(&x) {
                                    r3_pairs += 1;
                                    let d1 = zcols + kk as usize;
                                    let d2 = zcols + k2 as usize;
                                    if adjacent_in_rprime(
                                        &col_masks[d1],
                                        &col_masks[d2],
                                        pos_of[d1],
                                        pos_of[d2],
                                    ) {
                                        new_adj[d1].push(d2 as u32);
                                        new_adj[d2].push(d1 as u32);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for lst in &mut new_adj {
                lst.sort_unstable();
                lst.dedup();
            }
            if dd_debug {
                eprintln!(
                    "DDDBG NEWGRAPH {step} {:?}",
                    new_adj.iter().map(|l| l.clone()).collect::<Vec<_>>()
                );
            }
            if let Some(s) = stats.as_deref_mut() {
                s.rule1_pairs += r1_pairs;
                s.rule2_pairs += r2_pairs;
                s.rule3_pairs += r3_pairs;
                s.update_probes += probes;
                s.graph_edge_max = s
                    .graph_edge_max
                    .max(new_adj.iter().map(|l| l.len() as u64).sum::<u64>());
            }
            adj = new_adj;
        }
        masks = next_masks;
        pool = next_pool;
    }

    // 3. Reconstruct masks (and optional ray vectors) on the original `m` coordinates
    let mut out_masks = Vec::with_capacity(apex_cols.len() + masks.len());
    let mut out_rays = if want_rays {
        Vec::with_capacity(apex_cols.len() + masks.len())
    } else {
        Vec::new()
    };

    for &col in &apex_cols {
        out_masks.push(Pow2Mask::<W>::bit(col).w.to_vec());
        if want_rays {
            let mut v = vec![0i128; m];
            v[col] = 1;
            out_rays.push(v);
        }
    }
    for (idx, mk) in masks.iter().enumerate() {
        let mut lm = Pow2Mask::<W>::zero();
        for (bi, &orig) in base_cols.iter().enumerate() {
            if mk.test(bi) {
                lm.w[orig / 64] |= 1u64 << (orig % 64);
            }
        }
        out_masks.push(lm.w.to_vec());
        if want_rays {
            let mut v = vec![0i128; m];
            for (bi, &orig) in base_cols.iter().enumerate() {
                v[orig] = pool[idx * m_base + bi];
            }
            out_rays.push(v);
        }
    }

    Ok(GaleResult {
        m,
        k,
        apexes: apex_cols.len(),
        m_base,
        mask_words: W,
        has_holo,
        capped,
        masks: out_masks,
        rays: out_rays,
        elapsed_s: t0.elapsed().as_secs_f64(),
    })
}

/// Dispatch exact Gale-Dual DD to the smallest power-of-two [`Pow2Mask`] (`2..=64` words)
/// covering `m` coordinates with default [`HoloPolicy::Auto`].
pub fn gale_dual_dd(
    m: usize,
    eqs: &[Vec<i128>],
    ray_cap: usize,
    want_rays: bool,
) -> Result<GaleResult, String> {
    gale_dual_dd_with_holo(m, eqs, ray_cap, want_rays, HoloPolicy::Auto)
}

/// Dispatch exact Gale-Dual DD with an explicit [`HoloPolicy`] (`Auto`, `Force`, or `Off`).
///
/// With `HoloPolicy::Force`, when the non-apex active width `m_base` leaves no spare 64-bit word
/// in the tightest power-of-two mask (e.g. `m_base = 128` in `Mask128`), `W` is promoted to the
/// next power of two (`Mask256`) so the coprime-stride OR hologram is enabled.
pub fn gale_dual_dd_with_holo(
    m: usize,
    eqs: &[Vec<i128>],
    ray_cap: usize,
    want_rays: bool,
    holo: HoloPolicy,
) -> Result<GaleResult, String> {
    gale_dual_dd_with_holo_delegate(m, eqs, ray_cap, want_rays, holo, None)
}

/// Dispatch exact Gale-Dual DD with an explicit [`HoloPolicy`] and an optional
/// [`ScreenAdjDelegate`] — the GPU bridge's entry point. The delegate takes the
/// screen and the adjacency on the cuts whose candidate-pair space crosses its
/// [`ScreenAdjDelegate::min_pairs`] threshold; the bucket sorts, the hologram
/// policy and the exact i128 ray synthesis all stay on the CPU either way.
/// `None` is the plain [`gale_dual_dd_with_holo`] run, byte-identical.
pub fn gale_dual_dd_with_holo_delegate(
    m: usize,
    eqs: &[Vec<i128>],
    ray_cap: usize,
    want_rays: bool,
    holo: HoloPolicy,
    delegate: Option<&dyn ScreenAdjDelegate>,
) -> Result<GaleResult, String> {
    gale_dual_dd_with_holo_delegate_mode(
        m,
        eqs,
        ray_cap,
        want_rays,
        holo,
        delegate,
        AdjacencyMode::Brute,
        None,
    )
}

/// Dispatch exact Gale-Dual DD with an explicit [`HoloPolicy`], an optional
/// [`ScreenAdjDelegate`], an explicit [`AdjacencyMode`] and an optional
/// [`DdStats`] sink — the list-DD prototype's entry point. In
/// [`AdjacencyMode::Maintained`] / [`AdjacencyMode::Parity`] the maintained
/// lists replace the brute screen (the delegate's screen is bypassed there);
/// in [`AdjacencyMode::Brute`] this is exactly
/// [`gale_dual_dd_with_holo_delegate`].
pub fn gale_dual_dd_with_holo_delegate_mode(
    m: usize,
    eqs: &[Vec<i128>],
    ray_cap: usize,
    want_rays: bool,
    holo: HoloPolicy,
    delegate: Option<&dyn ScreenAdjDelegate>,
    mode: AdjacencyMode,
    stats: Option<&mut DdStats>,
) -> Result<GaleResult, String> {
    let m_base = (0..m)
        .filter(|&j| eqs.iter().any(|row| row[j] != 0))
        .count();
    let base_w = words_for_bits(m);
    let w = match holo {
        HoloPolicy::Force if m_base > 0 => base_w.max(
            crate::structure::pow2_mask::words_for_bits_with_holo(m_base),
        ),
        _ => base_w,
    };
    match w {
        2 => gale_dual_dd_laddered::<2>(m, eqs, ray_cap, want_rays, holo, delegate, mode, stats),
        4 => gale_dual_dd_laddered::<4>(m, eqs, ray_cap, want_rays, holo, delegate, mode, stats),
        8 => gale_dual_dd_laddered::<8>(m, eqs, ray_cap, want_rays, holo, delegate, mode, stats),
        16 => gale_dual_dd_laddered::<16>(m, eqs, ray_cap, want_rays, holo, delegate, mode, stats),
        32 => gale_dual_dd_laddered::<32>(m, eqs, ray_cap, want_rays, holo, delegate, mode, stats),
        64 => gale_dual_dd_laddered::<64>(m, eqs, ray_cap, want_rays, holo, delegate, mode, stats),
        w => Err(format!(
            "Gale matrix width m={m} (m_base={m_base}, holo={holo:?}) needs {w} words (>{} bits), exceeding Pow2Mask<64>",
            64 * 64
        )),
    }
}

/// The orbit-census instrument: run the exact DD with per-step mask
/// snapshots returned. Diagnostic only — the snapshots are the
/// intermediate ray sets whose orbit structure the orbit-wise DD would
/// exploit. Small rungs only: the snapshots are full copies.
pub fn gale_dual_dd_traced<const W: usize>(
    m: usize,
    eqs: &[Vec<i128>],
    ray_cap: usize,
    want_rays: bool,
    holo: HoloPolicy,
) -> Result<(GaleResult, Vec<Vec<Pow2Mask<W>>>), String>
where
    Words<W>: Pow2,
{
    let mut buf: Vec<Vec<Pow2Mask<W>>> = Vec::new();
    let r = gale_dual_dd_fixed::<W>(
        m,
        eqs,
        ray_cap,
        want_rays,
        holo,
        Some(&mut buf),
        None,
        AdjacencyMode::Brute,
        None,
    )?;
    Ok((r, buf))
}

/// The restart ladder, ported from the leaf DD (`ridges_with_retry`'s ladder):
/// the natural constraint order first, then seeded shuffles — each restart buys
/// a different intermediate polytope, so a cap death on one order need not kill
/// the run. The final facet set is order-invariant; only the intermediates move.
/// Honest cost: a losing attempt still runs to its cap, so the ladder multiplies
/// the wall-time by at most the attempt count when every order caps.
fn gale_dual_dd_laddered<const W: usize>(
    m: usize,
    eqs: &[Vec<i128>],
    ray_cap: usize,
    want_rays: bool,
    holo: HoloPolicy,
    delegate: Option<&dyn ScreenAdjDelegate>,
    mode: AdjacencyMode,
    mut stats: Option<&mut DdStats>,
) -> Result<GaleResult, String>
where
    Words<W>: Pow2,
{
    let mut eqs_v: Vec<Vec<i128>> = eqs.to_vec();
    let mut attempt = 0u64;
    loop {
        let r = gale_dual_dd_fixed::<W>(
            m,
            &eqs_v,
            ray_cap,
            want_rays,
            holo,
            None,
            delegate,
            mode,
            stats.as_deref_mut(),
        )?;
        if !r.capped || attempt >= 4 {
            return Ok(r);
        }
        let mut state = attempt
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        for i in (1..eqs_v.len()).rev() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let j = (state >> 33) as usize % (i + 1);
            eqs_v.swap(i, j);
        }
        attempt += 1;
    }
}
/// Exact No-Signaling polytope `NS(s_a, o_a, s_b, o_b)` vertex enumeration via Gale-Dual DD!
///
/// The No-Signaling polytope has `m = s_a * s_b * o_a * o_b` non-negative probability entries
/// `p(a, b | x, y) >= 0` subject to normalisation (`sum_{a,b} p(a,b|x,y) = 1`) and
/// No-Signaling marginal equality (`sum_b p(a,b|x,y) = sum_b p(a,b|x,0)` and
/// `sum_a p(a,b|x,y) = sum_a p(a,b|0,y)`).
///
/// Homogenising the `m` positivity inequalities in `(D + 1)` Collins-Gisin coordinates yields
/// a Gale matrix with `k = m - (D + 1)` rows (e.g., `m = 64, D + 1 = 49, k = 15` for `(2,2,4,4)`).
/// Running `gale_dual_dd` on those `k` rows enumerates 100% of the extreme points of `NS`!
pub fn ns_gale_constraints(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> (usize, usize, Vec<Vec<i128>>) {
    let m = settings_a * settings_b * outcomes_a * outcomes_b;
    let cell = |x: usize, y: usize, a: usize, b: usize| -> usize {
        ((x * settings_b + y) * outcomes_a + a) * outcomes_b + b
    };

    // Build exact linear equality system on `p in R^m`:
    //   1. Normalisation: sum_{a,b} p(a,b|x,y) - sum_{a,b} p(a,b|0,0) = 0  for (x,y) != (0,0)
    //   2. Alice No-Signaling: sum_b p(a,b|x,y) - sum_b p(a,b|x,0) = 0     for y > 0, a < o_a - 1
    //   3. Bob No-Signaling:   sum_a p(a,b|x,y) - sum_a p(a,b|0,y) = 0     for x > 0, b < o_b - 1
    let mut rows: Vec<Vec<Frac>> = Vec::new();
    for x in 0..settings_a {
        for y in 0..settings_b {
            if x == 0 && y == 0 {
                continue;
            }
            let mut r = vec![Frac::zero(); m];
            for a in 0..outcomes_a {
                for b in 0..outcomes_b {
                    r[cell(x, y, a, b)] = Frac::one();
                    r[cell(0, 0, a, b)] = Frac::new(-1, 1);
                }
            }
            rows.push(r);
        }
    }
    for x in 0..settings_a {
        for y in 1..settings_b {
            for a in 0..outcomes_a.saturating_sub(1) {
                let mut r = vec![Frac::zero(); m];
                for b in 0..outcomes_b {
                    r[cell(x, y, a, b)] = Frac::one();
                    r[cell(x, 0, a, b)] = Frac::new(-1, 1);
                }
                rows.push(r);
            }
        }
    }
    for x in 1..settings_a {
        for y in 0..settings_b {
            for b in 0..outcomes_b.saturating_sub(1) {
                let mut r = vec![Frac::zero(); m];
                for a in 0..outcomes_a {
                    r[cell(x, y, a, b)] = Frac::one();
                    r[cell(0, y, a, b)] = Frac::new(-1, 1);
                }
                rows.push(r);
            }
        }
    }

    // Reduce to an exact row-independent integer basis of the homogeneous NS cone
    let (reduced, pivots) = rref_frac(&rows, m);
    let mut eqs = Vec::with_capacity(pivots.len());
    for pr in 0..pivots.len() {
        let mut den = 1i128;
        for x in &reduced[pr] {
            den = lcm_i128(den, x.denominator());
        }
        let mut ints: Vec<i128> = reduced[pr]
            .iter()
            .map(|x| x.numerator() * (den / x.denominator()))
            .collect();
        let mut g = 0i128;
        for &v in &ints {
            g = gcd_i128(g, v);
        }
        if g > 1 {
            for v in &mut ints {
                *v /= g;
            }
        }
        eqs.push(ints);
    }
    let dim = m - eqs.len() - 1;
    (m, dim, eqs)
}

/// Summary of an exact `NS(s_a, o_a, s_b, o_b)` vertex enumeration.
#[derive(Debug, Clone)]
pub struct NsSummary {
    pub scenario: (usize, usize, usize, usize),
    pub m: usize,
    pub dim: usize,
    pub k: usize,
    pub total_vertices: usize,
    pub support_histogram: BTreeMap<u32, usize>,
    pub elapsed_s: f64,
    pub capped: bool,
}

/// Enumerate all extreme points of `NS(s_a, o_a, s_b, o_b)` using exact Gale-Dual DD.
pub fn enumerate_ns_vertices(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    ray_cap: usize,
) -> Result<NsSummary, String> {
    enumerate_ns_vertices_with_holo(
        settings_a,
        outcomes_a,
        settings_b,
        outcomes_b,
        ray_cap,
        HoloPolicy::Auto,
    )
}

/// Enumerate all extreme points of `NS(s_a, o_a, s_b, o_b)` with an explicit [`HoloPolicy`].
pub fn enumerate_ns_vertices_with_holo(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    ray_cap: usize,
    holo: HoloPolicy,
) -> Result<NsSummary, String> {
    let (m, dim, eqs) = ns_gale_constraints(settings_a, outcomes_a, settings_b, outcomes_b);
    let res = gale_dual_dd_with_holo(m, &eqs, ray_cap, false, holo)?;
    let mut hist: BTreeMap<u32, usize> = BTreeMap::new();
    for mk in &res.masks {
        let pop: u32 = mk.iter().map(|w| w.count_ones()).sum();
        *hist.entry(pop).or_insert(0) += 1;
    }
    Ok(NsSummary {
        scenario: (settings_a, outcomes_a, settings_b, outcomes_b),
        m,
        dim,
        k: res.k,
        total_vertices: res.masks.len(),
        support_histogram: hist,
        elapsed_s: res.elapsed_s,
        capped: res.capped,
    })
}

/// One class's row in a checkpoint stability & conservation audit.
#[derive(Debug, Clone)]
pub struct ClassAuditRow {
    pub class_id: usize,
    pub tight_count: usize,
    pub gale_k: usize,
    pub stab_order: usize,
    pub orbit_size: usize,
    pub is_positivity: bool,
    pub ridge_count: usize,
    pub stab_orbits: usize,
    pub bad_swings: usize,
}

/// Full double-counting incidence conservation audit summary.
#[derive(Debug, Clone)]
pub struct ConservationAudit {
    pub scenario: (usize, usize, usize, usize),
    pub group_order: usize,
    pub class_count: usize,
    pub total_facets: usize,
    pub positivity_class: Option<usize>,
    pub pairs_checked: usize,
    pub mismatches: usize,
    pub total_bad_swings: usize,
    pub total_rep_ridges: usize,
    pub total_stab_orbits: usize,
    pub global_same_class: u128,
    pub global_cross_class: u128,
    pub global_to_positivity: u128,
    pub pos_ridges_per_facet: Option<u128>,
    pub elapsed_s: f64,
    pub classes: Vec<ClassAuditRow>,
}

/// Parse a `maph class walk checkpoint v1` file (returning scenario, `out` rays, and `seen` canonical masks).
#[allow(clippy::type_complexity)]
pub fn parse_checkpoint_file(
    path: &Path,
) -> Result<((usize, usize, usize, usize), Vec<Vec<i128>>, Vec<Vec<u64>>), String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
    parse_checkpoint_text(&text)
}

/// Parse an already-read checkpoint: the web build embeds the file, so
/// the text parser has to be reachable without a filesystem.
pub fn parse_checkpoint_text(
    text: &str,
) -> Result<((usize, usize, usize, usize), Vec<Vec<i128>>, Vec<Vec<u64>>), String> {
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| "empty checkpoint file".to_string())?;
    if !header.starts_with("maph class walk checkpoint") {
        return Err(format!("unexpected checkpoint header: {header}"));
    }
    let scen_line = lines
        .next()
        .ok_or_else(|| "missing scenario line".to_string())?;
    let scen_parts: Vec<&str> = scen_line.split_whitespace().collect();
    if scen_parts.len() != 5 || scen_parts[0] != "scenario" {
        return Err(format!("malformed scenario line: {scen_line}"));
    }
    let sa: usize = scen_parts[1].parse().map_err(|e| format!("sa: {e}"))?;
    let oa: usize = scen_parts[2].parse().map_err(|e| format!("oa: {e}"))?;
    let sb: usize = scen_parts[3].parse().map_err(|e| format!("sb: {e}"))?;
    let ob: usize = scen_parts[4].parse().map_err(|e| format!("ob: {e}"))?;

    let mut rays = Vec::new();
    let mut seen_masks = Vec::new();
    while let Some(line) = lines.next() {
        let mut parts = line.split_whitespace();
        let Some(tag) = parts.next() else { continue };
        let count: usize = parts
            .next()
            .ok_or_else(|| format!("missing count for `{tag}`"))?
            .parse()
            .map_err(|e| format!("count for `{tag}`: {e}"))?;
        for _ in 0..count {
            let row = lines
                .next()
                .ok_or_else(|| format!("truncated `{tag}` section"))?;
            if tag == "out" {
                let ray = row
                    .split_whitespace()
                    .map(|x| {
                        x.parse::<i128>()
                            .map_err(|e| format!("ray coeff `{x}`: {e}"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                rays.push(ray);
            } else if tag == "seen" {
                let mask = row
                    .split_whitespace()
                    .map(|h| u64::from_str_radix(h, 16).map_err(|e| format!("seen hex `{h}`: {e}")))
                    .collect::<Result<Vec<_>, _>>()?;
                seen_masks.push(mask);
            }
        }
    }
    Ok(((sa, oa, sb, ob), rays, seen_masks))
}

/// Reconstruct an exact primitive integer facet ray directly from its tight-vertex bitmask.
pub fn ray_from_tight_mask(mask: &[u64], hom_rows: &[Vec<Frac>]) -> Result<Vec<i128>, String> {
    let n = hom_rows.len();
    let dim = hom_rows[0].len();
    let mut sub = Vec::new();
    for (i, row) in hom_rows.iter().enumerate().take(n) {
        if mask
            .get(i / 64)
            .is_some_and(|&w| ((w >> (i % 64)) & 1) == 1)
        {
            sub.push(row.clone());
        }
    }
    let basis = exact_nullspace_int(&sub, dim);
    if basis.len() != 1 {
        return Err(format!(
            "tight mask did not determine a unique facet (nullity={})",
            basis.len()
        ));
    }
    let mut ray = basis[0].clone();
    let neg = hom_rows.iter().any(|row| {
        let mut s = Frac::zero();
        for (a, &b) in row.iter().zip(ray.iter()) {
            if b != 0 {
                s = s.add(&a.mul(&Frac::new(b, 1)));
            }
        }
        s.numerator() < 0
    });
    if neg {
        for x in &mut ray {
            *x = -*x;
        }
    }
    Ok(ray)
}

#[allow(clippy::type_complexity)]
pub fn checkpoint_classes(
    ckpt_path: &Path,
) -> Result<
    (
        (usize, usize, usize, usize),
        Vec<Vec<Frac>>,
        Vec<Vec<Frac>>,
        usize,
        Vec<(Vec<i128>, Vec<u64>)>,
    ),
    String,
> {
    let ((sa, oa, sb, ob), out_rays, seen_masks) = parse_checkpoint_file(ckpt_path)?;
    let vertices = behaviours(sa, oa, sb, ob);
    let (coordinates, dim) = affine_coordinates(&vertices);
    let hom_rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let classes = if !seen_masks.is_empty() {
        let mut out = Vec::with_capacity(seen_masks.len());
        for mk in seen_masks {
            let ray = ray_from_tight_mask(&mk, &hom_rows)?;
            let tight = tight_mask(&ray, &coordinates);
            out.push((ray, tight));
        }
        out
    } else {
        out_rays
            .into_iter()
            .map(|r| {
                let tight = tight_mask(&r, &coordinates);
                (r, tight)
            })
            .collect()
    };
    Ok(((sa, oa, sb, ob), coordinates, hom_rows, dim, classes))
}

fn load_ridge_complement_masks(path: &Path) -> Result<Vec<Vec<u64>>, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
    let mut out = Vec::new();
    for line in text.lines() {
        let ws: Vec<&str> = line.split_whitespace().collect();
        if ws.is_empty() {
            continue;
        }
        let words = ws
            .iter()
            .map(|h| u64::from_str_radix(h, 16).map_err(|e| format!("hex `{h}`: {e}")))
            .collect::<Result<Vec<_>, _>>()?;
        out.push(words);
    }
    Ok(out)
}

/// Compute the exact stabiliser elements of a facet mask using the grid group when available
/// (instant — <50ms even for 1.3M-orbit classes!), falling back to `stabiliser_generators_of`.
/// Returns `(stab_order, orbit_size, stab_generators)`.
fn stabiliser_and_orbit(
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
    mask: &[u64],
    g_order: usize,
) -> (usize, usize, Vec<Vec<usize>>) {
    let n = oa.pow(sa as u32) * ob.pow(sb as u32);
    if let Some(grid) = crate::search::facets::grid_group(sa, oa, sb, ob) {
        let fa_n = oa.pow(sa as u32);
        let fb_n = ob.pow(sb as u32);
        let can_swap = sa == sb && oa == ob;
        let row_mask = if fb_n == 64 {
            u64::MAX
        } else {
            (1u64 << fb_n) - 1
        };
        let mut rows = vec![0u64; fa_n];
        for (fa, slot) in rows.iter_mut().enumerate() {
            let bit = fa * fb_n;
            *slot = (mask[bit / 64] >> (bit % 64)) & row_mask;
        }
        let mut transposed = vec![0u64; fb_n];
        if can_swap {
            for (fa, &r) in rows.iter().enumerate() {
                let mut x = r;
                while x != 0 {
                    let b = x.trailing_zeros() as usize;
                    transposed[b] |= 1u64 << fa;
                    x &= x - 1;
                }
            }
        }
        let row_pops: Vec<u32> = rows.iter().map(|r| r.count_ones()).collect();
        let tr_pops: Vec<u32> = transposed.iter().map(|r| r.count_ones()).collect();
        let apply_col = |r: u64, perm: &[u16]| -> u64 {
            let mut out = 0u64;
            let mut x = r;
            while x != 0 {
                let b = x.trailing_zeros() as usize;
                out |= 1u64 << perm[b];
                x &= x - 1;
            }
            out
        };
        let g_rows = grid.rows();
        let g_cols = grid.cols();
        let mut stab_perms: Vec<Vec<usize>> = Vec::new();
        let mut scan_pass = |src_rows: &[u64], src_pops: &[u32], swapped: bool| {
            for rp in g_rows {
                if (0..fa_n).any(|fa| src_pops[fa] != row_pops[rp[fa] as usize]) {
                    continue;
                }
                for cp in g_cols {
                    let ok =
                        (0..fa_n).all(|fa| apply_col(src_rows[fa], cp) == rows[rp[fa] as usize]);
                    if ok {
                        let mut perm = vec![0usize; n];
                        for fa in 0..fa_n {
                            for fb in 0..fb_n {
                                let v = fa * fb_n + fb;
                                let (fa1, fb1) = if swapped { (fb, fa) } else { (fa, fb) };
                                let nfa = rp[fa1] as usize;
                                let nfb = cp[fb1] as usize;
                                perm[v] = nfa * fb_n + nfb;
                            }
                        }
                        stab_perms.push(perm);
                    }
                }
            }
        };
        scan_pass(&rows, &row_pops, false);
        if can_swap {
            scan_pass(&transposed, &tr_pops, true);
        }
        let stab = stab_perms.len().max(1);
        let orb = g_order / stab;
        return (stab, orb, stab_perms);
    }
    if let Some(gens) = stabiliser_generators_of(sa, oa, sb, ob, mask) {
        let stab = order_from_generators(&gens, n);
        let orb = g_order / stab;
        return (stab, orb, gens);
    }
    let gens = vertex_generators(sa, oa, sb, ob);
    let mut seen: BTreeSet<Vec<u64>> = BTreeSet::new();
    let mut stack = vec![mask.to_vec()];
    seen.insert(mask.to_vec());
    let words = mask.len();
    while let Some(cur) = stack.pop() {
        for g in &gens {
            let mut img = vec![0u64; words];
            for i in 0..n {
                if (cur[i / 64] >> (i % 64)) & 1 == 1 {
                    let j = g[i];
                    img[j / 64] |= 1u64 << (j % 64);
                }
            }
            if seen.insert(img.clone()) {
                stack.push(img);
            }
        }
    }
    let orb = seen.len();
    (g_order / orb, orb, Vec::new())
}

/// Fold ridge vertex masks into exact orbits under `stab_gens` (BFS over generators).
/// Returns `(representative_ridge_index, orbit_size)` pairs.
fn fold_ridge_orbits(
    ridge_masks: &[Vec<u64>],
    stab_gens: &[Vec<usize>],
    n: usize,
) -> Vec<(usize, usize)> {
    let words = n.div_ceil(64);
    let mut seen: HashMap<Vec<u64>, bool> = HashMap::with_capacity(ridge_masks.len() * 2);
    let mut out = Vec::new();
    let mut img = vec![0u64; words];
    for (idx, rm) in ridge_masks.iter().enumerate() {
        if seen.contains_key(rm) {
            continue;
        }
        // BFS the full Stab-orbit of `rm`
        let mut queue = vec![rm.clone()];
        seen.insert(rm.clone(), true);
        let mut orb_sz = 1usize;
        let mut head = 0usize;
        while head < queue.len() {
            let cur = queue[head].clone();
            head += 1;
            for g in stab_gens {
                img.fill(0);
                for (wi, &w) in cur.iter().enumerate() {
                    let mut bits = w;
                    while bits != 0 {
                        let b = bits.trailing_zeros() as usize;
                        let v = wi * 64 + b;
                        if v < n {
                            let to = g[v];
                            img[to / 64] |= 1u64 << (to % 64);
                        }
                        bits &= bits - 1;
                    }
                }
                if !seen.contains_key(&img) {
                    seen.insert(img.clone(), true);
                    queue.push(img.clone());
                    orb_sz += 1;
                }
            }
        }
        out.push((idx, orb_sz));
    }
    out
}

/// Exact group order `|G| = sa! * sb! * (oa!)^sa * (ob!)^sb * (2 if sa==sb && oa==ob else 1)`.
pub fn scenario_group_order(sa: usize, oa: usize, sb: usize, ob: usize) -> usize {
    let fact = |k: usize| -> usize { (1..=k).product::<usize>().max(1) };
    let mut g = fact(sa) * fact(sb) * fact(oa).pow(sa as u32) * fact(ob).pow(sb as u32);
    if sa == sb && oa == ob {
        g *= 2;
    }
    g
}

/// Compute exact stabiliser/orbit census for every class in a checkpoint file (`maph gale stab`).
pub fn stabiliser_census(path: &Path) -> Result<(usize, Vec<ClassAuditRow>), String> {
    let ((sa, oa, sb, ob), _coords, hom_rows, dim, classes) = checkpoint_classes(path)?;
    let n = hom_rows.len();
    let g_order = scenario_group_order(sa, oa, sb, ob);
    let pos_tight = n - n / (oa * ob);

    let mut rows = Vec::with_capacity(classes.len());
    for (idx, (_ray, mask)) in classes.iter().enumerate() {
        let m: usize = mask.iter().map(|w| w.count_ones() as usize).sum();
        let (stab, orb, _) = stabiliser_and_orbit(sa, oa, sb, ob, mask, g_order);
        rows.push(ClassAuditRow {
            class_id: idx + 1,
            tight_count: m,
            gale_k: m.saturating_sub(dim),
            stab_order: stab,
            orbit_size: orb,
            is_positivity: m == pos_tight,
            ridge_count: 0,
            stab_orbits: 0,
            bad_swings: 0,
        });
    }
    Ok((g_order, rows))
}

/// Dump the exact integer Gale matrix (`m k` + `k` rows) for 1-based class `class_id` in `ckpt_path`.
pub fn dump_gale_matrix(ckpt_path: &Path, class_id: usize) -> Result<String, String> {
    let (_scen, _coords, hom_rows, _dim, classes) = checkpoint_classes(ckpt_path)?;
    if class_id == 0 || class_id > classes.len() {
        return Err(format!(
            "class_id {class_id} out of range 1..={}",
            classes.len()
        ));
    }
    let mask = &classes[class_id - 1].1;
    let mut tight_rows = Vec::new();
    for (i, row) in hom_rows.iter().enumerate() {
        if (mask[i / 64] >> (i % 64)) & 1 == 1 {
            tight_rows.push(row.clone());
        }
    }
    let eqs = gale_constraints(&tight_rows);
    let mut out = format!("{} {}\n", tight_rows.len(), eqs.len());
    for row in eqs {
        for (j, x) in row.iter().enumerate() {
            if j > 0 {
                out.push(' ');
            }
            out.push_str(&x.to_string());
        }
        out.push('\n');
    }
    Ok(out)
}

/// Full pairwise double-counting incidence conservation audit across all non-positivity classes
/// of a checkpoint (`maph gale audit`), matching Pebble's `--mace audit-matrix`!
///
/// If `ridges_dir` is provided and contains `ridges_<class_id>.txt` (e.g. from `gale_metal` for
/// high-codimension mega-classes), those exact ridge-complement masks are loaded; every other
/// non-positivity class is solved on the fly with exact Rust Gale-Dual DD!
pub fn audit_checkpoint(
    ckpt_path: &Path,
    ridges_dir: Option<&Path>,
    ray_cap: usize,
) -> Result<ConservationAudit, String> {
    let t0 = Instant::now();
    let ((sa, oa, sb, ob), coordinates, hom_rows, dim, classes) = checkpoint_classes(ckpt_path)?;
    let n = hom_rows.len();
    let d = dim + 1;
    let g_order = scenario_group_order(sa, oa, sb, ob);
    let pos_tight = n - n / (oa * ob);
    let canon = Canonicaliser::new(sa, oa, sb, ob);

    let mut canon_to_class: HashMap<Vec<u64>, usize> = HashMap::new();
    for (idx, (_ray, mk)) in classes.iter().enumerate() {
        let cm = canon.mask(mk);
        canon_to_class.insert(cm, idx + 1);
    }

    let mut positivity_class = None;
    let mut class_rows = Vec::with_capacity(classes.len());
    let mut incidence: HashMap<usize, HashMap<usize, u128>> = HashMap::new();
    let mut total_bad = 0usize;
    let mut total_rep_ridges = 0usize;
    let mut total_stab_orbits = 0usize;
    let words = n.div_ceil(64);

    for (idx, (ray, mask)) in classes.iter().enumerate() {
        let cid = idx + 1;
        let tight: Vec<usize> = (0..n)
            .filter(|&i| (mask[i / 64] >> (i % 64)) & 1 == 1)
            .collect();
        let m = tight.len();
        let is_pos = m == pos_tight;
        let (stab, orb, stab_gens) = stabiliser_and_orbit(sa, oa, sb, ob, mask, g_order);

        if is_pos {
            positivity_class = Some(cid);
            class_rows.push(ClassAuditRow {
                class_id: cid,
                tight_count: m,
                gale_k: m.saturating_sub(dim),
                stab_order: stab,
                orbit_size: orb,
                is_positivity: true,
                ridge_count: 0,
                stab_orbits: 0,
                bad_swings: 0,
            });
            continue;
        }

        // Load precomputed exact ridges if present in `ridges_dir`, else solve with exact Gale DD
        let comp_masks: Vec<Vec<u64>> = if let Some(dir) = ridges_dir {
            let p = dir.join(format!("ridges_{cid}.txt"));
            if p.exists() {
                load_ridge_complement_masks(&p)?
            } else {
                let sub: Vec<Vec<Frac>> = tight.iter().map(|&v| hom_rows[v].clone()).collect();
                let eqs = gale_constraints(&sub);
                let res = gale_dual_dd(m, &eqs, ray_cap, false)?;
                if res.capped {
                    return Err(format!("class #{cid} hit ray_cap {ray_cap} during Gale DD"));
                }
                res.masks
            }
        } else {
            let sub: Vec<Vec<Frac>> = tight.iter().map(|&v| hom_rows[v].clone()).collect();
            let eqs = gale_constraints(&sub);
            let res = gale_dual_dd(m, &eqs, ray_cap, false)?;
            if res.capped {
                return Err(format!("class #{cid} hit ray_cap {ray_cap} during Gale DD"));
            }
            res.masks
        };

        // Convert complement masks (on 0..m) into ridge vertex masks (on 0..n)
        let mut ridge_verts: Vec<Vec<usize>> = Vec::with_capacity(comp_masks.len());
        let mut ridge_masks: Vec<Vec<u64>> = Vec::with_capacity(comp_masks.len());
        for cm in &comp_masks {
            let mut rv = Vec::with_capacity(m);
            let mut rm = vec![0u64; words];
            for (pos_i, &v) in tight.iter().enumerate() {
                let in_comp = cm
                    .get(pos_i / 64)
                    .is_some_and(|&w| ((w >> (pos_i % 64)) & 1) == 1);
                if !in_comp {
                    rv.push(v);
                    rm[v / 64] |= 1u64 << (v % 64);
                }
            }
            ridge_verts.push(rv);
            ridge_masks.push(rm);
        }

        // Fold into exact Stab_G(F)-orbits; if stab_gens is empty (trivial stabiliser), each ridge is its own orbit
        let orbs: Vec<(usize, usize)> = if stab_gens.len() <= 1 {
            (0..ridge_masks.len()).map(|i| (i, 1)).collect()
        } else if stab_gens.len() == stab {
            // Fast direct orbit fold when `stab_gens` is already the full stabiliser subgroup!
            let mut seen: HashMap<Vec<u64>, bool> = HashMap::with_capacity(ridge_masks.len() * 2);
            let mut out = Vec::new();
            let mut img = vec![0u64; words];
            for (ri, rm) in ridge_masks.iter().enumerate() {
                if seen.contains_key(rm) {
                    continue;
                }
                let mut orb_sz = 0usize;
                for g in &stab_gens {
                    img.fill(0);
                    for (wi, &w) in rm.iter().enumerate() {
                        let mut bits = w;
                        while bits != 0 {
                            let b = bits.trailing_zeros() as usize;
                            let v = wi * 64 + b;
                            if v < n {
                                let to = g[v];
                                img[to / 64] |= 1u64 << (to % 64);
                            }
                            bits &= bits - 1;
                        }
                    }
                    if !seen.contains_key(&img) {
                        seen.insert(img.clone(), true);
                        orb_sz += 1;
                    }
                }
                out.push((ri, orb_sz));
            }
            out
        } else {
            let mut gens_sym = stab_gens.clone();
            for g in &stab_gens {
                let mut inv = vec![0usize; n];
                for (i, &to) in g.iter().enumerate() {
                    inv[to] = i;
                }
                if compose(g, &inv).iter().enumerate().all(|(i, &v)| i == v) {
                    gens_sym.push(inv);
                }
            }
            fold_ridge_orbits(&ridge_masks, &gens_sym, n)
        };

        // Swing across every orbit representative in parallel across all cores!
        let swung: Vec<(Option<usize>, usize)> = orbs
            .par_iter()
            .map(|&(ri, r_orb_sz)| {
                let other = neighbour(&ridge_verts[ri], &hom_rows, ray, d);
                let other_mask = tight_mask(&other, &coordinates);
                let other_canon = canon.mask(&other_mask);
                (canon_to_class.get(&other_canon).copied(), r_orb_sz)
            })
            .collect();
        let mut counts: HashMap<usize, u128> = HashMap::new();
        let mut bad = 0usize;
        for (target, r_orb_sz) in swung {
            match target {
                Some(target_cid) => {
                    *counts.entry(target_cid).or_insert(0) += r_orb_sz as u128;
                }
                None => {
                    bad += 1;
                }
            }
        }

        total_bad += bad;
        total_rep_ridges += comp_masks.len();
        total_stab_orbits += orbs.len();
        incidence.insert(cid, counts);
        class_rows.push(ClassAuditRow {
            class_id: cid,
            tight_count: m,
            gale_k: m.saturating_sub(dim),
            stab_order: stab,
            orbit_size: orb,
            is_positivity: false,
            ridge_count: comp_masks.len(),
            stab_orbits: orbs.len(),
            bad_swings: bad,
        });
    }

    let orb_of: HashMap<usize, u128> = class_rows
        .iter()
        .map(|r| (r.class_id, r.orbit_size as u128))
        .collect();
    let non_pos: Vec<usize> = class_rows
        .iter()
        .filter(|r| !r.is_positivity)
        .map(|r| r.class_id)
        .collect();

    let mut pairs_checked = 0usize;
    let mut mismatches = 0usize;
    let mut global_cross = 0u128;
    for a in 0..non_pos.len() {
        for b in (a + 1)..non_pos.len() {
            let i = non_pos[a];
            let j = non_pos[b];
            pairs_checked += 1;
            let nij = incidence
                .get(&i)
                .and_then(|m| m.get(&j))
                .copied()
                .unwrap_or(0);
            let nji = incidence
                .get(&j)
                .and_then(|m| m.get(&i))
                .copied()
                .unwrap_or(0);
            let lhs = orb_of[&i] * nij;
            let rhs = orb_of[&j] * nji;
            if lhs != rhs {
                mismatches += 1;
            }
            global_cross += lhs;
        }
    }

    let global_same: u128 = non_pos
        .iter()
        .map(|&i| {
            let nii = incidence
                .get(&i)
                .and_then(|m| m.get(&i))
                .copied()
                .unwrap_or(0);
            orb_of[&i] * nii
        })
        .sum();

    let (global_to_pos, pos_per_facet) = if let Some(pid) = positivity_class {
        let tot: u128 = non_pos
            .iter()
            .map(|&i| {
                let nip = incidence
                    .get(&i)
                    .and_then(|m| m.get(&pid))
                    .copied()
                    .unwrap_or(0);
                orb_of[&i] * nip
            })
            .sum();
        let pos_orb = orb_of[&pid];
        let per = if pos_orb > 0 && tot % pos_orb == 0 {
            Some(tot / pos_orb)
        } else {
            None
        };
        (tot, per)
    } else {
        (0, None)
    };

    let total_facets: usize = class_rows.iter().map(|r| r.orbit_size).sum();

    Ok(ConservationAudit {
        scenario: (sa, oa, sb, ob),
        group_order: g_order,
        class_count: class_rows.len(),
        total_facets,
        positivity_class,
        pairs_checked,
        mismatches,
        total_bad_swings: total_bad,
        total_rep_ridges,
        total_stab_orbits,
        global_same_class: global_same,
        global_cross_class: global_cross,
        global_to_positivity: global_to_pos,
        pos_ridges_per_facet: pos_per_facet,
        elapsed_s: t0.elapsed().as_secs_f64(),
        classes: class_rows,
    })
}

/// One facet class found by the walk: the representative's canonical mask,
/// its orbit size, and its tight count.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct WalkClass {
    pub id: usize,
    pub m: usize,
    pub orbit: usize,
}

/// The whole walk's report.
#[derive(Debug, Clone, serde::Serialize)]
pub struct WalkReport {
    pub scenario: (usize, usize, usize, usize),
    pub group_order: usize,
    pub vertices: usize,
    pub affine_dim: usize,
    pub gale_rows: usize,
    pub facets: usize,
    pub capped: bool,
    pub elapsed_s: f64,
    pub classes: Vec<WalkClass>,
    /// the representative facet rays, one per class, in Collins-Gisin
    /// homogeneous coordinates
    pub rays: Vec<Vec<i128>>,
    /// the representative tight masks, one per class
    pub masks: Vec<Vec<u64>>,
}

/// Walk a scenario's local polytope to its facet classes, exactly: enumerate
/// the deterministic behaviours, lift them to homogeneous Collins-Gisin
/// coordinates, take the integer nullspace of the vertex matrix (the gale
/// rows over vertex indices), run the exact DD over it — every extreme
/// slack-vector's zero set is a facet's tight-vertex mask — and group the
/// masks into classes under the scenario group.
///
/// `delegate` is the GPU bridge ([`ScreenAdjDelegate`], built by maph-gpu):
/// `None` — the default — is the inline CPU path, byte-identical. When
/// attached, the delegate takes the screen and the adjacency on the cuts whose
/// candidate-pair space crosses its [`ScreenAdjDelegate::min_pairs`] threshold;
/// the exact i128 ray synthesis stays here either way.
pub fn walk_classes(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    ray_cap: usize,
    holo: HoloPolicy,
    delegate: Option<&dyn ScreenAdjDelegate>,
) -> Result<WalkReport, String> {
    walk_classes_with_mode(
        settings_a,
        outcomes_a,
        settings_b,
        outcomes_b,
        ray_cap,
        holo,
        delegate,
        AdjacencyMode::Brute,
        None,
    )
}

/// [`walk_classes`] with an explicit [`AdjacencyMode`] and an optional
/// [`DdStats`] sink — the list-DD prototype's entry. In
/// [`AdjacencyMode::Maintained`] the cdd/Fukuda maintained adjacency lists
/// replace the per-cut brute screen (the first cut bootstraps the full
/// pairwise graph once, every later cut maintains the lists across the pool
/// churn and exact-verifies its pos-neg candidates); in
/// [`AdjacencyMode::Parity`] the per-cut full-brute oracle is asserted EQUAL
/// to the maintained graph on top. [`AdjacencyMode::Brute`] is exactly
/// [`walk_classes`].
#[allow(clippy::too_many_arguments)]
pub fn walk_classes_with_mode(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    ray_cap: usize,
    holo: HoloPolicy,
    delegate: Option<&dyn ScreenAdjDelegate>,
    mode: AdjacencyMode,
    stats: Option<&mut DdStats>,
) -> Result<WalkReport, String> {
    let t0 = std::time::Instant::now();
    let vertices =
        crate::search::facets::behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, affine_dim) = crate::search::facets::affine_coordinates(&vertices);
    let n = vertices.len();
    let dim1 = affine_dim + 1;

    // the gale rows: the integer nullspace of the homogenised vertex
    // matrix, transposed — one row per coordinate, one column per vertex
    let mut transposed: Vec<Vec<Frac>> = Vec::with_capacity(dim1);
    for d in 0..dim1 {
        let mut row: Vec<Frac> = Vec::with_capacity(n);
        for (_i, coord) in coordinates.iter().enumerate() {
            if d < affine_dim {
                row.push(coord[d].clone());
            } else {
                row.push(Frac::one());
            }
        }
        transposed.push(row);
    }
    // scale each coordinate row to integers, then reduce
    let mut nums: Vec<i128> = vec![0i128; dim1 * n];
    let mut dens: Vec<i128> = vec![1i128; dim1];
    for (d, row) in transposed.iter().enumerate() {
        dens[d] = crate::search::integer_rows::integer_row(row, &mut nums[d * n..][..n]);
    }
    let mut pivots: Vec<usize> = vec![0usize; n];
    let rank =
        crate::search::integer_rows::rref_integer(&mut nums, &mut dens, dim1, n, &mut pivots);
    let mut gale_nums: Vec<i128> = vec![0i128; n * n];
    let mut gale_dens: Vec<i128> = vec![1i128; n];
    let k = crate::search::integer_rows::integer_nulls(
        &nums,
        rank,
        n,
        &pivots[..rank],
        &mut gale_nums,
        &mut gale_dens,
    );
    if k == 0 {
        return Err("the vertex matrix has no nullspace: not a polytope".to_string());
    }
    let gale_rows: Vec<Vec<i128>> = (0..k).map(|q| gale_nums[q * n..][..n].to_vec()).collect();

    // the exact DD over the gale rows: every extreme ray's zero set is a
    // facet's tight-vertex mask
    // the exact DD over the gale rows, masks only: every extreme ray's
    // support mask carries its zero set (the facet's tight vertices) as the
    // complement, and the ray vectors themselves are never materialised
    let result = gale_dual_dd_with_holo_delegate_mode(
        n, &gale_rows, ray_cap, false, holo, delegate, mode, stats,
    )?;
    if result.capped {
        return Err(format!(
            "the walk hit the ray cap ({ray_cap}); raise --ray-cap"
        ));
    }

    // group the facet masks into classes under the scenario group
    let hom_rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    // group the facet masks into classes under the scenario group, from the
    // DD's support masks alone: the tight mask is the complement within the
    // vertex count, and the class reps' rays are reconstructed lazily from
    // their masks — the full ray set never needs materialising (it weighed
    // `vertices * 16` bytes per facet, which at the wider rungs is tens of
    // gigabytes and the OOM killer's territory)
    // the lazy orbit classification: pop an unseen tight mask, BFS its orbit
    // under the scenario group, and the whole orbit IS the class — the
    // per-mask canonicalisation (an orbit walk of up to twenty thousand group
    // elements, once per mask) collapses to one enumeration per class: the
    // hologram law's 11,736x, taken where it pays. The class IDs stay in the
    // DD's first-occurrence order, so the banked checkpoints keep their class
    // numbering, and no canonical form, hash table, or sort is needed at all.
    let generators =
        crate::search::facets::vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let mut seen: std::collections::HashSet<Vec<u64>> = std::collections::HashSet::new();
    let mut classes: Vec<WalkClass> = Vec::new();
    let mut rays: Vec<Vec<i128>> = Vec::new();
    let mut masks: Vec<Vec<u64>> = Vec::new();
    let words = n.div_ceil(64);
    let tail = n % 64;
    for support in &result.masks {
        let mut mk = vec![u64::MAX; words];
        for wi in 0..words {
            mk[wi] = !support[wi];
        }
        if tail != 0 {
            let last = words - 1;
            mk[last] &= (1u64 << tail) - 1;
        }
        if !seen.insert(mk.clone()) {
            continue;
        }
        // the orbit BFS under the scenario group's generators
        let mut orbit_mks = vec![mk.clone()];
        let mut head = 0usize;
        while head < orbit_mks.len() {
            let cur = orbit_mks[head].clone();
            head += 1;
            for g in &generators {
                let mut img = vec![0u64; words];
                for v in 0..n {
                    if (cur[v / 64] >> (v % 64)) & 1 == 1 {
                        let w = g[v];
                        img[w / 64] |= 1u64 << (w % 64);
                    }
                }
                if seen.insert(img.clone()) {
                    orbit_mks.push(img);
                }
            }
        }
        let id = classes.len() + 1;
        let m: usize = mk.iter().map(|w| w.count_ones() as usize).sum();
        let ray = ray_from_tight_mask(&mk, &hom_rows)?;
        classes.push(WalkClass {
            id,
            m,
            orbit: orbit_mks.len(),
        });
        masks.push(mk);
        rays.push(ray);
    }
    let facets: usize = classes.iter().map(|c| c.orbit).sum();
    let g_order = scenario_group_order(settings_a, outcomes_a, settings_b, outcomes_b);
    Ok(WalkReport {
        scenario: (settings_a, outcomes_a, settings_b, outcomes_b),
        group_order: g_order,
        vertices: n,
        affine_dim,
        gale_rows: k,
        facets,
        capped: result.capped,
        elapsed_s: t0.elapsed().as_secs_f64(),
        classes,
        rays,
        masks,
    })
}

/// Write a `maph class walk checkpoint v1` file from a walk report.
pub fn write_checkpoint(
    path: &std::path::Path,
    scenario: (usize, usize, usize, usize),
    rays: &[Vec<i128>],
    masks: &[Vec<u64>],
) -> Result<(), String> {
    use std::io::Write as _;
    let mut out = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    writeln!(out, "maph class walk checkpoint v1").map_err(|e| e.to_string())?;
    writeln!(
        out,
        "scenario {} {} {} {}",
        scenario.0, scenario.1, scenario.2, scenario.3
    )
    .map_err(|e| e.to_string())?;
    writeln!(out, "out {}", rays.len()).map_err(|e| e.to_string())?;
    for ray in rays {
        let line: Vec<String> = ray.iter().map(|x| x.to_string()).collect();
        writeln!(out, "{}", line.join(" ")).map_err(|e| e.to_string())?;
    }
    writeln!(out, "seen {}", masks.len()).map_err(|e| e.to_string())?;
    for mask in masks {
        let line: Vec<String> = mask.iter().map(|w| format!("{w:x}")).collect();
        writeln!(out, "{}", line.join(" ")).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Probe a scenario's local polytope without materialising facet rays: run
/// the DD with masks only and report the facet count, stopping honestly at
/// the ray cap. This is the feasibility instrument for the wide scenarios —
/// the full walk's ray vectors weigh `vertices * 16` bytes each, which at
/// ten million intermediates is a hundred gigabytes; the masks weigh a
/// hundredth of that.
#[derive(Debug, Clone, serde::Serialize)]
pub struct WalkProbe {
    pub scenario: (usize, usize, usize, usize),
    pub vertices: usize,
    pub affine_dim: usize,
    pub gale_rows: usize,
    pub facets: usize,
    pub capped: bool,
    pub elapsed_s: f64,
}

pub fn walk_probe(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    ray_cap: usize,
    holo: HoloPolicy,
    dump: Option<&std::path::Path>,
) -> Result<WalkProbe, String> {
    let t0 = std::time::Instant::now();
    let vertices =
        crate::search::facets::behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, affine_dim) = crate::search::facets::affine_coordinates(&vertices);
    let n = vertices.len();
    let dim1 = affine_dim + 1;
    let mut transposed: Vec<Vec<Frac>> = Vec::with_capacity(dim1);
    for d in 0..dim1 {
        let mut row: Vec<Frac> = Vec::with_capacity(n);
        for (_i, coord) in coordinates.iter().enumerate() {
            if d < affine_dim {
                row.push(coord[d].clone());
            } else {
                row.push(Frac::one());
            }
        }
        transposed.push(row);
    }
    let mut nums: Vec<i128> = vec![0i128; dim1 * n];
    let mut dens: Vec<i128> = vec![1i128; dim1];
    for (d, row) in transposed.iter().enumerate() {
        dens[d] = crate::search::integer_rows::integer_row(row, &mut nums[d * n..][..n]);
    }
    let mut pivots: Vec<usize> = vec![0usize; n];
    let rank =
        crate::search::integer_rows::rref_integer(&mut nums, &mut dens, dim1, n, &mut pivots);
    let mut gale_nums: Vec<i128> = vec![0i128; n * n];
    let mut gale_dens: Vec<i128> = vec![1i128; n];
    let k = crate::search::integer_rows::integer_nulls(
        &nums,
        rank,
        n,
        &pivots[..rank],
        &mut gale_nums,
        &mut gale_dens,
    );
    if k == 0 {
        return Err("the vertex matrix has no nullspace: not a polytope".to_string());
    }
    let gale_rows: Vec<Vec<i128>> = (0..k).map(|q| gale_nums[q * n..][..n].to_vec()).collect();
    let result = gale_dual_dd_with_holo(n, &gale_rows, ray_cap, false, holo)?;
    // the phase split: optionally dump the support masks before the DD's ray
    // pool (tens of GB at the wider rungs, retained by the allocator even
    // after the result drops) dies with this process — the grouping then
    // runs as its own process over the file, never sharing a heap with it
    if let Some(path) = dump {
        dump_support_masks(path, &result.masks)?;
    }
    Ok(WalkProbe {
        scenario: (settings_a, outcomes_a, settings_b, outcomes_b),
        vertices: n,
        affine_dim,
        gale_rows: k,
        facets: result.masks.len(),
        capped: result.capped,
        elapsed_s: t0.elapsed().as_secs_f64(),
    })
}

/// The Collins-Gisin affine dimension of a scenario, as a formula: the
/// joint block plus both parties' marginal blocks. The walked rank agrees
/// at every rung ever enumerated — this is the corank law's engine
/// (`m - k = this`), and the laws battery proves it live by walking.
pub const fn cg_affine_dim(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> usize {
    settings_a * settings_b * (outcomes_a - 1) * (outcomes_b - 1)
        + settings_a * (outcomes_a - 1)
        + settings_b * (outcomes_b - 1)
}

/// The nesting law as calculation: the class count of the binary family
/// L(2,2,2,q) — classes(q) = 2 + Σ_{p ≤ q−1, p odd prime} (p+1)/2.
/// The prime test and the sum run at compile time. CONFIRMED against the
/// walked ledger: q = 2..8 → 2, 2, 4, 4, 7, 7, 11 (the checkpoints).
pub const fn nesting_class_count(q: usize) -> usize {
    let mut acc = 2usize;
    let mut p = 3usize;
    while p + 1 <= q {
        let mut d = 3usize;
        let mut prime = true;
        while d * d <= p {
            if p % d == 0 {
                prime = false;
                break;
            }
            d += 2;
        }
        if prime {
            acc += (p + 1) / 2;
        }
        p += 2;
    }
    acc
}

/// The intermediate-size law, mid-solve leg — UNIFIED across the outcome
/// width x: the live-set decay per cut is **x(x−1)(xq − (x−1))**.
///
/// Ten measured points, one closed form (the species_curves court): the
/// binary family's 4q−2 is the x = 2 instance (q = 3..6 → 10, 14, 18,
/// 22); the trit's steps are x = 3 (q = 3, 4, 5 → 42, 60, 78); the
/// quat's are x = 4 (q = 3, 4 → 108, 156). The mechanism: the
/// 2-marginal hierarchy — x(x−1) ordered outcome pairs, (x−1) reserved
/// addresses in the width term.
pub const fn mid_decay_step(x: usize, q: usize) -> usize {
    x * (x - 1) * (x * q - (x - 1))
}

/// The intermediate-size law, third-order species: the 3-marginal's
/// decay, x(x−1)(x−2)(q−1)². Four measured points: (x,q) = (3,3) → 24,
/// (3,4) → 54, (3,5) → 96, (4,3) → 96. The quat (4,4) prediction 216 is
/// registered and untested (its curve capped before the third species).
pub const fn third_order_decay_step(x: usize, q: usize) -> usize {
    x * (x - 1) * (x - 2) * (q - 1) * (q - 1)
}

/// The intermediate-size law, mid-solve leg: the binary family's live set
/// decays by (4q − 2) per cut between switch-ons. CONFIRMED at q = 3, 4,
/// 5, 6 — the regen curves measured −10, −14, −18, −22. This is the
/// x = 2 instance of `mid_decay_step` — kept as the binary family's own
/// name.
pub const fn binary_mid_decay_step(q: usize) -> usize {
    mid_decay_step(2, q)
}

/// The intermediate-size law, early leg: the live set descends by exactly
/// 2 per cut from the cut-1 size, which is pos(row₀) + neg(row₀) — itself
/// computable from the first gale row alone.
pub const fn early_live_set(start: usize, cut_index: usize) -> usize {
    if cut_index == 0 {
        start
    } else {
        start.saturating_sub(2 * (cut_index - 1))
    }
}

/// Finish a walk from a dumped mask file: the complement-and-group half of
/// [`walk_classes`] as its own entry point, so the DD's ray pool — tens of
/// gigabytes at the wider rungs, retained by the allocator even after the
/// GaleResult drops — never shares a process with the grouping phase. The
/// dump side is `walk_probe` with `dump_masks`; this side reads the masks
/// back, complements them into tight masks, groups them under the scenario
/// group, and reconstructs the representative rays.
pub fn group_classes(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    supports: &[Vec<u64>],
) -> Result<WalkReport, String> {
    let t0 = std::time::Instant::now();
    let vertices =
        crate::search::facets::behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, affine_dim) = crate::search::facets::affine_coordinates(&vertices);
    let n = vertices.len();
    let hom_rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let mut class_of: std::collections::HashMap<Vec<u64>, usize> = std::collections::HashMap::new();
    let mut classes: Vec<WalkClass> = Vec::new();
    let mut rays: Vec<Vec<i128>> = Vec::new();
    let mut masks: Vec<Vec<u64>> = Vec::new();
    let words = n.div_ceil(64);
    let tail = n % 64;
    // the parallel canonicalisation over the dumped supports (the same map
    // as the walk's, kept in its own process)
    let tight_and_canonical: Vec<(Vec<u64>, Vec<u64>)> = supports
        .par_iter()
        .map(|support| {
            let mut mk = vec![u64::MAX; words];
            for wi in 0..words {
                mk[wi] = !support[wi];
            }
            if tail != 0 {
                let last = words - 1;
                mk[last] &= (1u64 << tail) - 1;
            }
            let canonical = crate::search::pivot::canonical_mask_hybrid(
                settings_a, outcomes_a, settings_b, outcomes_b, &mk,
            );
            (mk, canonical)
        })
        .collect();
    for (mk, canonical) in tight_and_canonical {
        if let Some(&id) = class_of.get(&canonical) {
            classes[id - 1].orbit += 1;
            continue;
        }
        let id = classes.len() + 1;
        class_of.insert(canonical, id);
        let m: usize = mk.iter().map(|w| w.count_ones() as usize).sum();
        let ray = ray_from_tight_mask(&mk, &hom_rows)?;
        classes.push(WalkClass { id, m, orbit: 1 });
        masks.push(mk);
        rays.push(ray);
    }
    let facets: usize = classes.iter().map(|c| c.orbit).sum();
    let g_order = scenario_group_order(settings_a, outcomes_a, settings_b, outcomes_b);
    Ok(WalkReport {
        scenario: (settings_a, outcomes_a, settings_b, outcomes_b),
        group_order: g_order,
        vertices: n,
        affine_dim,
        gale_rows: 0,
        facets,
        capped: false,
        elapsed_s: t0.elapsed().as_secs_f64(),
        classes,
        rays,
        masks,
    })
}

/// Dump a probe's support masks to a file, one hex-word line per ray — the
/// raw facet list, durable and re-groupable without re-running the DD.
pub fn dump_support_masks(path: &std::path::Path, supports: &[Vec<u64>]) -> Result<(), String> {
    use std::io::Write as _;
    let mut out = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    for support in supports {
        let line: Vec<String> = support.iter().map(|w| format!("{w:x}")).collect();
        writeln!(out, "{}", line.join(" ")).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Read a dumped support-mask file back.
pub fn read_support_masks(path: &std::path::Path) -> Result<Vec<Vec<u64>>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = Vec::new();
    for line in text.lines() {
        let ws: Vec<&str> = line.split_whitespace().collect();
        if ws.is_empty() {
            continue;
        }
        let words = ws
            .iter()
            .map(|h| u64::from_str_radix(h, 16).map_err(|e| format!("hex `{h}`: {e}")))
            .collect::<Result<Vec<_>, _>>()?;
        out.push(words);
    }
    Ok(out)
}

/// One class ray's lit modes, decoded: the transform's nonzero indices
/// as `[index, a0, a1, b0, b1, b_radius_squared]` tuples — the JSON the
/// gallery and the periodic table read. The dot, the transform, and the
/// decode are the witnesses' own machinery, generic over the rung.
pub fn lit_modes_public<const Q: usize>(
    ray: &[i128],
    hom_rows: &[Vec<maph::number::frac::Frac>],
    n: usize,
    q: usize,
) -> String {
    use maph::number::frac::Frac;
    use maph::search::cyclo::{Cyclo, transform4d};
    let zeta = Cyclo::<Q>::root();
    let mut f: Vec<Cyclo<Q>> = Vec::with_capacity(n);
    for row in hom_rows {
        let mut s = 0i128;
        for (r, x) in ray.iter().zip(row.iter()) {
            s += r * x.numerator();
        }
        f.push(Cyclo::<Q>::from_frac(Frac::new(s, 1)));
    }
    let fwd = transform4d(&f, zeta);
    let mut tuples: Vec<String> = Vec::new();
    for (mi, e) in fwd.iter().enumerate() {
        if e.coeffs.iter().all(|c| c.is_zero()) {
            continue;
        }
        let a0 = (mi / (q * q)) % 2;
        let a1 = mi / (q * q * 2);
        let b0 = mi % q;
        let b1 = (mi / q) % q;
        let nb = |k: usize| k.min(q - k);
        let br2 = nb(b0) * nb(b0) + nb(b1) * nb(b1);
        tuples.push(format!("[{}, {}, {}, {}, {}, {}]", mi, a0, a1, b0, b1, br2));
    }
    format!("[{}]", tuples.join(", "))
}
