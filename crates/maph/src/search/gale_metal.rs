//! The gale cut loop's GPU kernels — the Metal port, rung 1.
//!
//! The reference is the playground's Pebble-emitted `pebble_torus.metal`
//! (validated head-to-head on Classes #6 and #8); the production line is
//! maph's `#[metal]` lowering plus the hand-written kernel-source route of
//! `grid_canonical_metal_source` (kernel.rs). The plan is
//! `docs/metal-port.md` on this branch.
//!
//! Rung 1 is the screen: `gale_screen_pairs`, the candidate pair filter
//! that opens every cut. The semantic core — one pair's union popcount
//! with the hologram's excision — is a `#[metal]`-tagged const fn, so the
//! CPU path, the tests, and the GPU lowering all share one body; the
//! kernel source around it (the buffers, the thread logic, the atomic
//! emit) follows the reference shader's shape exactly, with the buffer
//! layout as the contract.

use maph_macros::{cuda, metal};

use crate::gl;
use crate::number::limbs::popcount;

/// The per-pair work of the screen kernel: the union mask's popcount,
/// with the hologram's contribution excised.
///
/// The DD's support masks are the pow2-aligned width with the
/// coprime-stride hologram riding the spare top word; the union of a
/// pos-ray's and a neg-ray's support is the candidate facet's vertex set
/// only on the data words — the hologram word carries ray identity, not
/// geometry, and never counts toward the union (the reference kernel
/// zeroes the last word's upper half under `hasHolo`).
///
/// `#[metal]` and `#[cuda]` because a GPU thread is one (pos, neg) pair:
/// the screen enumerates the product and this body is the filter's core.
/// Four words is the walked range (m ≤ 256); wider scenarios widen the
/// parameter list the way `candidate_word` takes its four rows.
#[metal]
#[cuda]
pub const fn pair_union_popcount_w4(
    p0: u64,
    p1: u64,
    p2: u64,
    p3: u64,
    n0: u64,
    n1: u64,
    n2: u64,
    n3: u64,
    has_holo: u64,
) -> u64 {
    // the GPU tables map the helper to the intrinsic: popcount in MSL,
    // __popcll in CUDA — free-function calls render, method syntax does not
    let mut acc: u64 = 0;
    acc = acc + popcount(p0 | n0) as u64;
    acc = acc + popcount(p1 | n1) as u64;
    acc = acc + popcount(p2 | n2) as u64;
    // the last word: the hologram rides here when present, and the
    // reference excises it before the count — the data mask never extends
    // into the hologram word
    let mut last: u64 = p3 | n3;
    if has_holo != 0 {
        last = 0;
    }
    acc = acc + popcount(last) as u64;
    acc
}

/// The screen kernel's MSL source, in the reference shader's shape.
///
/// The buffer layout is the contract (posMasks/negMasks as `GALE_MASK_U4`
/// `uint4` per ray, the candidate counter, the `(pi, ni, uPop, 0)`
/// output stream, and `GaleParams`); the Pebble shader can drive an A/B
/// against this source before maph's own dispatch (rung 4) exists.
pub fn gale_screen_metal_source() -> String {
    let mut s = String::new();
    s.push_str("// maph: the gale screen kernel, rung 1 of the Metal port.\n");
    s.push_str("// The reference: the playground's pebble_torus.metal, validated on\n");
    s.push_str("// Classes #6 and #8. The buffer layout is the contract.\n\n");
    s.push_str("struct GaleParams {\n");
    s.push_str("    uint nPos;\n");
    s.push_str("    uint nNeg;\n");
    s.push_str("    uint nStart;\n");
    s.push_str("    uint nEnd;\n");
    s.push_str("    uint mBase;\n");
    s.push_str("    uint maxUnion;\n");
    s.push_str("    uint rwStride;\n");
    s.push_str("    uint maxOut;\n");
    s.push_str("    uint hasHolo;\n");
    s.push_str("};\n\n");
    s.push_str("kernel void gale_screen_pairs(\n");
    s.push_str("    device const uint4* posMasks   [[buffer(0)]],\n");
    s.push_str("    device const uint4* negMasks   [[buffer(1)]],\n");
    s.push_str("    device uint*        candCount  [[buffer(2)]],\n");
    s.push_str("    device uint4*       candOut    [[buffer(3)]],\n");
    s.push_str("    constant GaleParams& cfg       [[buffer(4)]],\n");
    s.push_str("    uint2               gid        [[thread_position_in_grid]])\n");
    s.push_str("{\n");
    s.push_str("    uint pi = gid.y;\n");
    s.push_str("    uint ni = cfg.nStart + gid.x;\n");
    s.push_str("    if (pi >= cfg.nPos || ni >= cfg.nEnd) return;\n");
    s.push_str("    uint pBase = pi * GALE_MASK_U4;\n");
    s.push_str("    uint nBase = ni * GALE_MASK_U4;\n");
    s.push_str("    uint4 acc = uint4(0u);\n");
    s.push_str("    for (uint q = 0u; q < GALE_MASK_U4; ++q) {\n");
    s.push_str("        uint4 u = posMasks[pBase + q] | negMasks[nBase + q];\n");
    s.push_str("        if (q == GALE_MASK_U4 - 1u && cfg.hasHolo != 0u) {\n");
    s.push_str("            u = uint4(0u);\n");
    s.push_str("        }\n");
    s.push_str("        acc += popcount(u);\n");
    s.push_str("    }\n");
    s.push_str("    uint uPop = (acc.x + acc.y) + (acc.z + acc.w);\n");
    s.push_str("    if (uPop <= cfg.maxUnion) {\n");
    s.push_str(
        "        device atomic_uint* ctr = reinterpret_cast<device atomic_uint*>(candCount);\n",
    );
    s.push_str("        uint slot = atomic_fetch_add_explicit(ctr, 1u, memory_order_relaxed);\n");
    s.push_str("        if (slot < cfg.maxOut) {\n");
    s.push_str("            candOut[slot] = uint4(pi, ni, uPop, 0u);\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("}\n");
    s
}

/// The adjacency kernel's per-window setup, as the shared const core: one
/// 32-bit window of candidate third-rays starts as all-ones, masked to the
/// ray-count boundary on the last window, with the pair's own two rays
/// excised.
///
/// The adjacency test itself — no third ray may vanish on the union's
/// entire zero set — is the same algorithm on both sides of the port:
/// this is the GPU window of `facets.rs`'s posting-list scan ("adjacent
/// iff no third ray vanishes on everything both vanish on"). The window
/// *setup* is where the edge cases live, so it is the shared body: the
/// last-window boundary (`n_rw - 1` gets `last_mask`, not all-ones), and
/// the self-exclusion bits (`w == w_p` clears `b_p`, `w == w_n` clears
/// `b_n` — a ray is never its own third ray).
///
/// `#[metal]` and `#[cuda]` because a GPU thread is one candidate pair,
/// and this is the setup its window loop begins from.
#[metal]
#[cuda]
pub const fn adj_window_init(
    w: u64,
    n_rw: u64,
    last_mask: u64,
    w_p: u64,
    b_p: u64,
    w_n: u64,
    b_n: u64,
) -> u64 {
    let mut cand: u64 = 0xFFFFFFFF;
    if w == n_rw - 1 {
        cand = last_mask;
    }
    if w == w_p {
        cand = cand & !b_p;
    }
    if w == w_n {
        cand = cand & !b_n;
    }
    cand
}

/// The adjacency kernel's MSL source: for each candidate pair the screen
/// emitted, the test that no third ray vanishes on the union's entire zero
/// set — via the transposed `zeroBit32` table (the same table the DD
/// builds), with the `popEnd` budget short-circuit and the hologram's zero
/// bits counted among the free ones.
pub fn gale_test_adj_metal_source() -> String {
    let mut s = String::new();
    s.push_str("// maph: the gale adjacency kernel, rung 2 of the Metal port.\n");
    s.push_str("// The reference: pebble_torus.metal's gale_test_adj. The test is the\n");
    s.push_str("// same algorithm as the CPU posting-list scan: adjacent iff no third\n");
    s.push_str("// ray vanishes on everything both vanish on.\n\n");
    s.push_str("kernel void gale_test_adj(\n");
    s.push_str("    device const uint4* posMasks   [[buffer(0)]],\n");
    s.push_str("    device const uint4* negMasks   [[buffer(1)]],\n");
    s.push_str("    device const int*   posRayIdx  [[buffer(2)]],\n");
    s.push_str("    device const int*   negRayIdx  [[buffer(3)]],\n");
    s.push_str("    device const int*   popEnd     [[buffer(4)]],\n");
    s.push_str("    device const uint*  zeroBit32  [[buffer(5)]],\n");
    s.push_str("    device const uint4* cands      [[buffer(6)]],\n");
    s.push_str("    device uint*        adjCount   [[buffer(7)]],\n");
    s.push_str("    device uint2*       adjOut     [[buffer(8)]],\n");
    s.push_str("    constant GaleParams& cfg       [[buffer(9)]],\n");
    s.push_str("    uint                gid        [[thread_position_in_grid]])\n");
    s.push_str("{\n");
    s.push_str("    if (gid >= cfg.nStart) return;\n");
    s.push_str("    uint4 c = cands[gid];\n");
    s.push_str("    uint pi = c.x;\n");
    s.push_str("    uint ni = c.y;\n");
    s.push_str("    uint uPop = c.z;\n");
    s.push_str("    int limitRays = popEnd[uPop];\n");
    s.push_str("    if (limitRays <= 0) {\n");
    s.push_str(
        "        device atomic_uint* ctr = reinterpret_cast<device atomic_uint*>(adjCount);\n",
    );
    s.push_str("        uint slot = atomic_fetch_add_explicit(ctr, 1u, memory_order_relaxed);\n");
    s.push_str("        if (slot < cfg.maxOut) adjOut[slot] = uint2(pi, ni);\n");
    s.push_str("        return;\n");
    s.push_str("    }\n\n");
    s.push_str("    uint pBase = pi * GALE_MASK_U4;\n");
    s.push_str("    uint nBase = ni * GALE_MASK_U4;\n");
    s.push_str("    uint uw[GALE_MASK_U32];\n");
    s.push_str("    for (uint q = 0u; q < GALE_MASK_U4; ++q) {\n");
    s.push_str("        uint4 u = posMasks[pBase + q] | negMasks[nBase + q];\n");
    s.push_str("        uw[q * 4u + 0u] = u.x;\n");
    s.push_str("        uw[q * 4u + 1u] = u.y;\n");
    s.push_str("        uw[q * 4u + 2u] = u.z;\n");
    s.push_str("        uw[q * 4u + 3u] = u.w;\n");
    s.push_str("    }\n\n");
    s.push_str("    ushort zBits[GALE_MASK_BITS];\n");
    s.push_str("    uint nZ = 0u;\n");
    s.push_str("    uint mB = cfg.mBase;\n");
    s.push_str("    if (cfg.hasHolo != 0u) {\n");
    s.push_str("        for (uint wi = GALE_MASK_U32 - 2u; wi < GALE_MASK_U32; ++wi) {\n");
    s.push_str("            uint inv = ~uw[wi];\n");
    s.push_str("            uint base = wi << 5u;\n");
    s.push_str("            while (inv != 0u) {\n");
    s.push_str("                uint b = ctz(inv);\n");
    s.push_str("                zBits[nZ++] = ushort(base + b);\n");
    s.push_str("                inv &= inv - 1u;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    uint nU32 = (mB + 31u) >> 5u;\n");
    s.push_str("    for (uint wi = 0u; wi < nU32; ++wi) {\n");
    s.push_str("        uint inv = ~uw[wi];\n");
    s.push_str("        uint base = wi << 5u;\n");
    s.push_str("        if (base + 32u > mB) {\n");
    s.push_str("            uint rem = mB - base;\n");
    s.push_str("            if (rem < 32u) inv &= ((1u << rem) - 1u);\n");
    s.push_str("        }\n");
    s.push_str("        while (inv != 0u) {\n");
    s.push_str("            uint b = ctz(inv);\n");
    s.push_str("            zBits[nZ++] = ushort(base + b);\n");
    s.push_str("            inv &= inv - 1u;\n");
    s.push_str("        }\n");
    s.push_str("    }\n\n");
    s.push_str("    uint rP = uint(posRayIdx[pi]);\n");
    s.push_str("    uint rN = uint(negRayIdx[ni]);\n");
    s.push_str("    uint wP = rP >> 5u; uint bP = 1u << (rP & 31u);\n");
    s.push_str("    uint wN = rN >> 5u; uint bN = 1u << (rN & 31u);\n");
    s.push_str("    uint nRW = (uint(limitRays) + 31u) >> 5u;\n");
    s.push_str("    uint lastBits = uint(limitRays) & 31u;\n");
    s.push_str("    uint lastMask = (lastBits != 0u) ? ((1u << lastBits) - 1u) : 0xFFFFFFFFu;\n");
    s.push_str("    uint stride = cfg.rwStride;\n\n");
    s.push_str("    for (uint w = 0u; w < nRW; ++w) {\n");
    s.push_str("        uint cand = (w == nRW - 1u) ? lastMask : 0xFFFFFFFFu;\n");
    s.push_str("        if (w == wP) cand &= ~bP;\n");
    s.push_str("        if (w == wN) cand &= ~bN;\n");
    s.push_str("        bool cleared = false;\n");
    s.push_str("        for (uint zi = 0u; zi < nZ; ++zi) {\n");
    s.push_str("            cand &= zeroBit32[uint(zBits[zi]) * stride + w];\n");
    s.push_str("            if (cand == 0u) { cleared = true; break; }\n");
    s.push_str("        }\n");
    s.push_str("        if (!cleared) return;\n");
    s.push_str("    }\n\n");
    s.push_str("    device atomic_uint* ctr = reinterpret_cast<device atomic_uint*>(adjCount);\n");
    s.push_str("    uint slot = atomic_fetch_add_explicit(ctr, 1u, memory_order_relaxed);\n");
    s.push_str("    if (slot < cfg.maxOut) adjOut[slot] = uint2(pi, ni);\n");
    s.push_str("}\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screen_core_excises_the_hologram_and_counts_the_union() {
        // two disjoint single-bit supports on the data words: union pop 2
        let pop = pair_union_popcount_w4(1, 0, 0, 0, 2, 0, 0, 0, 0);
        assert_eq!(pop, 2);
        // overlapping bits count once (the union, not the sum)
        let pop = pair_union_popcount_w4(0b11, 0, 0, 0, 0b10, 0, 0, 0, 0);
        assert_eq!(pop, 2);
        // the hologram word never counts: full top words, zero union
        let pop = pair_union_popcount_w4(0, 0, 0, !0u64, 0, 0, 0, !0u64, 1);
        assert_eq!(pop, 0);
        // and when there is no hologram, the fourth word is data
        let pop = pair_union_popcount_w4(0, 0, 0, !0u64, 0, 0, 0, !0u64, 0);
        assert_eq!(pop, 64);
    }

    #[test]
    fn the_adjacency_window_setup_carries_the_boundary_and_the_exclusions() {
        // a middle window: all ones, untouched by the boundary
        let c = adj_window_init(0, 4, 0x0000_00FF, 9, 1, 9, 1);
        assert_eq!(c, 0xFFFF_FFFF);
        // the last window: the boundary mask replaces all-ones
        let c = adj_window_init(3, 4, 0x0000_00FF, 9, 1, 9, 1);
        assert_eq!(c, 0x0000_00FF);
        // self-exclusion: the pos ray's own window clears its bit
        let c = adj_window_init(3, 4, 0x0000_00FF, 3, 0x10, 9, 1);
        assert_eq!(c, 0x0000_00EF);
        // both rays excised when they share the window
        let c = adj_window_init(3, 4, 0x0000_00FF, 3, 0x10, 3, 0x20);
        assert_eq!(c, 0x0000_00CF);
        // the boundary applies BEFORE the exclusions (a ray at the tail
        // can be masked away twice without resurrecting anything)
        let c = adj_window_init(3, 4, 0x0000_0001, 3, 0x01, 3, 0x02);
        assert_eq!(c, 0x0000_0000);
    }

    #[test]
    fn the_adjacency_kernel_source_is_registered_and_emits() {
        let src = gale_test_adj_metal_source();
        assert!(src.contains("kernel void gale_test_adj"));
        assert!(src.contains("zeroBit32"));
        assert!(src.contains("popEnd[uPop]"));
        assert!(src.contains("cand &= zeroBit32"));
        assert!(src.contains("atomic_fetch_add_explicit"));
        // the short-circuit: an exhausted budget is immediately adjacent
        assert!(src.contains("limitRays <= 0"));
    }

    #[test]
    fn the_kernel_source_is_registered_and_emits() {
        // the rung-1 receipt: the source exists, is non-empty, and carries
        // the contract's buffer layout
        let src = gale_screen_metal_source();
        assert!(src.contains("kernel void gale_screen_pairs"));
        assert!(src.contains("constant GaleParams& cfg"));
        assert!(src.contains("popcount(u)"));
        assert!(src.contains("atomic_fetch_add_explicit"));
    }
}
