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

/// The width-generic CPU oracle of the screen core: the same union
/// popcount with the hologram's word excised, over any pow2 mask width
/// `W` — the reference the wider widths' parity tests run against. It
/// stands beside `w4` rather than under it: `#[metal]` renders the
/// literal body it tags, and a delegated body would render an MSL call
/// to a function the shader module never defines — `w4` keeps its own
/// popcount-bearing body so the lowering stays complete.
pub const fn pair_union_popcount<const W: usize>(
    p: &[u64; W],
    n: &[u64; W],
    has_holo: u64,
) -> u64 {
    let mut acc: u64 = 0;
    let mut i: usize = 0;
    while i < W {
        let mut word: u64 = p[i] | n[i];
        if i == W - 1 && has_holo != 0 {
            word = 0;
        }
        acc = acc + popcount(word) as u64;
        i += 1;
    }
    acc
}

/// The screen kernel's MSL source, in the reference shader's shape —
/// the W=4 default (the walked range).
///
/// The buffer layout is the contract (posMasks/negMasks as `GALE_MASK_U4`
/// `uint4` per ray, the candidate counter, the `(pi, ni, uPop, 0)`
/// output stream, and `GaleParams`); the Pebble shader can drive an A/B
/// against this source before maph's own dispatch (rung 4) exists.
pub fn gale_screen_metal_source() -> String {
    gale_screen_metal_source_w(4)
}

/// The parameterized emit: the SAME source shape compiled at any pow2
/// mask width `words` — the u64 words per ray (4 = the walked range,
/// 16 = the q12 width). The width defines the kernels read are computed
/// from it and baked in, so the runtime compile still needs no options
/// dictionary; `#ifndef` keeps an outer driver's overrides winning.
/// Every other line is width-agnostic (the loops read the defines).
pub fn gale_screen_metal_source_w(words: usize) -> String {
    let mut s = String::new();
    s.push_str("// maph: the gale screen kernel, rung 1 of the Metal port.\n");
    s.push_str("// The reference: the playground's pebble_torus.metal, validated on\n");
    s.push_str("// Classes #6 and #8. The buffer layout is the contract.\n\n");
    // the width defines, baked in (the runtime compile then needs no
    // options dictionary), computed from `words`: `words/2` uint4s per
    // ray, `words*2` u32 lanes, `words*128` = twice the mask bits for
    // the `zBits` capacity (the historical bake: 4 words -> 512u; the
    // adj kernel's holo-word scan adds up to 128 zero-bit slots on top
    // of the mBase scan's `words*64`, and twice the bits carries that
    // headroom at every width >= 2). The preamble rides with the first
    // source so the runtime compiler (newLibraryWithSource) sees a
    // complete module — and so the adj kernel, which reads the same
    // defines, is covered by the concatenation order (screen first) —
    // the xcrun receipts used to supply it from the driver script
    s.push_str("#include <metal_stdlib>\nusing namespace metal;\n\n");
    s.push_str(&format!(
        "#ifndef GALE_MASK_U4\n#define GALE_MASK_U4 {}u\n#endif\n",
        words / 2
    ));
    s.push_str(&format!(
        "#ifndef GALE_MASK_U32\n#define GALE_MASK_U32 {}u\n#endif\n",
        words * 2
    ));
    s.push_str(&format!(
        "#ifndef GALE_MASK_BITS\n#define GALE_MASK_BITS {}u\n#endif\n\n",
        words * 128
    ));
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
///
/// Width scope: already width-agnostic — every width-dependent size reads
/// the `GALE_MASK_*` defines (the `uw`/`zBits` arrays, the ray loop), and
/// the hologram scan's `GALE_MASK_U32 - 2` start is exactly the hologram's
/// own u64 word (its two u32 lanes) at any width. The defines ride the
/// screen source's preamble: the per-width library concatenates the
/// screen first, so this source needs no parameterization of its own —
/// the per-width dispatch cache compiles it fresh per width.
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

/// The symmetry map's arithmetic core: one vertex under one group element,
/// in pure shifts — the move-group opcode of the facet machine, shared by
/// the CPU breeder, the tests, and the GPU.
///
/// A vertex is four base-4 digits — Alice's two settings' outcomes in the
/// high nibbles, Bob's in the low — and a group element is: the setting
/// swaps (flags bit 0, bit 1), the party swap (bit 2), and one packed
/// S₄ permutation per digit (`packed_*`: the 24-element table's byte, so
/// the core never indexes a table — the driver or the kernel wrapper
/// applies `p24[code % 24]` once and hands the byte here).
///
/// `#[metal]` and `#[cuda]` because the breeder's GPU threads apply
/// thousands of these per kernel, and the subset is pure arithmetic:
/// extracts, swaps, shifts, reassembles.
#[metal]
#[cuda]
pub const fn sym_map_core(
    v: u64,
    packed_a0: u64,
    packed_a1: u64,
    packed_b0: u64,
    packed_b1: u64,
    flags: u64,
) -> u64 {
    let mut a0: u64 = (v >> 6) & 3;
    let mut a1: u64 = (v >> 4) & 3;
    let mut b0: u64 = (v >> 2) & 3;
    let mut b1: u64 = v & 3;
    // the setting swaps: exchange the digit pairs
    if (flags & 1) != 0 {
        let t: u64 = a0;
        a0 = a1;
        a1 = t;
    }
    if (flags & 2) != 0 {
        let t: u64 = b0;
        b0 = b1;
        b1 = t;
    }
    // the party swap: the whole digit quadruple
    if (flags & 4) != 0 {
        let t0: u64 = a0;
        let t1: u64 = a1;
        a0 = b0;
        a1 = b1;
        b0 = t0;
        b1 = t1;
    }
    // the per-digit S4 permutations, as shifts into the packed byte
    a0 = (packed_a0 >> (a0 << 1)) & 3;
    a1 = (packed_a1 >> (a1 << 1)) & 3;
    b0 = (packed_b0 >> (b0 << 1)) & 3;
    b1 = (packed_b1 >> (b1 << 1)) & 3;
    (a0 << 6) | (a1 << 4) | (b0 << 2) | b1
}

/// The breeder's classifier: does a bred wave's (zero-floor hits,
/// sharpness) pair fall in the facet window? The 2244's corank is 48 —
/// a genuine facet's tight set starts there — and the sharpness cap keeps
/// real facets (low max slack after the gcd divide) and discards the
/// muddy combinations.
///
/// `#[metal]` and `#[cuda]` because every breeder thread ends with this
/// verdict.
#[metal]
#[cuda]
pub const fn breed_filter(hits: u64, max_s: u64) -> u64 {
    let ok_hits: u64 = (hits >= 48 && hits <= 135) as u64;
    let ok_sharp: u64 = (max_s < 16) as u64;
    ok_hits & ok_sharp
}

/// The breeder kernel's MSL source — the stochastic facet generator: each
/// thread picks two or three parents from the known set, applies random
/// group elements in registers (`sym_map`), forms the exact integer
/// combination weighted toward destructive interference (opposite signs —
/// a new zero-floor needs the wave to cancel where neither parent
/// touched), min-shifts, gcd-divides, classifies (`breed_filter`), and
/// dedups against the known histogram hashes.
///
/// This is the *predict* engine of the predict-verify pipeline: the
/// breeder proposes candidate waves; the exact verifier (`ray_from_tight_mask`,
/// seconds per candidate) disposes. It is not the DD's deterministic
/// synthesis — that rung the reference never built on GPU, and the plan
/// lists it separately.
///
/// Width scope: scenario-specific and width-irrelevant — the z4 breeder
/// works in 256-vertex i32 wave space, with no mask streams and no
/// `GALE_MASK_*` defines, so the same text compiles unchanged into every
/// per-width library; the dispatch cache keeps its pipeline on the W=4
/// entry and this source never varies with the mask width.
pub fn gale_breed_metal_source() -> String {
    let mut s = String::new();
    s.push_str("// maph: the gale breeder kernel, rung 3 of the Metal port.\n");
    s.push_str("// The reference: pebble_torus.metal's breed_facets_z4 — the stochastic\n");
    s.push_str("// facet generator, the predict side of predict-verify.\n\n");
    s.push_str("inline uint apply_perm4(uint perm_code, uint val) {\n");
    s.push_str("    const uchar p24[24] = {\n");
    s.push_str("        0xE4, 0xD8, 0xB4, 0x9C, 0x78, 0x6C,\n");
    s.push_str("        0xE1, 0xD2, 0xB1, 0x93, 0x72, 0x63,\n");
    s.push_str("        0xC6, 0xC9, 0x8E, 0x87, 0x4E, 0x4B,\n");
    s.push_str("        0x36, 0x39, 0x2E, 0x27, 0x1E, 0x1B\n");
    s.push_str("    };\n");
    s.push_str("    return (uint(p24[perm_code % 24u]) >> (val * 2u)) & 3u;\n");
    s.push_str("}\n\n");
    s.push_str(
        "inline uint sym_map(uint v, uint pa0, uint pa1, uint pb0, uint pb1, uint flags) {\n",
    );
    s.push_str("    uint a0 = (v >> 6u) & 3u;\n");
    s.push_str("    uint a1 = (v >> 4u) & 3u;\n");
    s.push_str("    uint b0 = (v >> 2u) & 3u;\n");
    s.push_str("    uint b1 = v & 3u;\n");
    s.push_str("    if (flags & 1u) { uint t = a0; a0 = a1; a1 = t; }\n");
    s.push_str("    if (flags & 2u) { uint t = b0; b0 = b1; b1 = t; }\n");
    s.push_str(
        "    if (flags & 4u) { uint t0 = a0; uint t1 = a1; a0 = b0; a1 = b1; b0 = t0; b1 = t1; }\n",
    );
    s.push_str("    a0 = apply_perm4(pa0, a0);\n");
    s.push_str("    a1 = apply_perm4(pa1, a1);\n");
    s.push_str("    b0 = apply_perm4(pb0, b0);\n");
    s.push_str("    b1 = apply_perm4(pb1, b1);\n");
    s.push_str("    return (a0 << 6u) | (a1 << 4u) | (b0 << 2u) | b1;\n");
    s.push_str("}\n\n");
    s.push_str("inline ulong splitmix(thread ulong &state) {\n");
    s.push_str("    state += 0x9e3779b97f4a7c15ul;\n");
    s.push_str("    ulong z = state;\n");
    s.push_str("    z = (z ^ (z >> 30u)) * 0xbf58476d1ce4e5b9ul;\n");
    s.push_str("    z = (z ^ (z >> 27u)) * 0x94d049bb133111ebul;\n");
    s.push_str("    return z ^ (z >> 31u);\n");
    s.push_str("}\n\n");
    s.push_str("kernel void breed_facets_z4(\n");
    s.push_str("    device const int*   parents       [[buffer(0)]],\n");
    s.push_str("    device const ulong* known_hashes  [[buffer(1)]],\n");
    s.push_str("    device uint*        out_count     [[buffer(2)]],\n");
    s.push_str("    device int*         out_waves     [[buffer(3)]],\n");
    s.push_str("    device uint4*       out_meta      [[buffer(4)]],\n");
    s.push_str("    constant uint4&     cfg           [[buffer(5)]],\n");
    s.push_str("    constant uint&      seed_hi       [[buffer(6)]],\n");
    s.push_str("    uint                gid           [[thread_position_in_grid]])\n");
    s.push_str("{\n");
    s.push_str("    uint num_parents = cfg.x;\n");
    s.push_str("    uint num_known   = cfg.y;\n");
    s.push_str("    uint max_out     = cfg.z;\n");
    s.push_str("    ulong rng = ((ulong(seed_hi) << 32u) | ulong(cfg.w)) ^ (ulong(gid) * 0x9e3779b97f4a7c15ul + 0x517cc1b727220a95ul);\n\n");
    s.push_str("    ulong r1 = splitmix(rng);\n");
    s.push_str("    ulong r2 = splitmix(rng);\n");
    s.push_str("    ulong r3 = splitmix(rng);\n\n");
    s.push_str("    uint nonPos = num_parents - 1u;\n");
    s.push_str("    uint pA = uint(r1 % ulong(nonPos)); if (pA >= 15u) pA += 1u;\n");
    s.push_str("    uint pB = uint((r1 >> 16u) % ulong(nonPos)); if (pB >= 15u) pB += 1u;\n");
    s.push_str("    uint pC = uint((r1 >> 32u) % ulong(nonPos)); if (pC >= 15u) pC += 1u;\n");
    s.push_str("    bool three_way = ((r1 >> 48u) & 1u) == 0u;\n\n");
    s.push_str("    const int posW[4] = { 1, 1, 2, 3 };\n");
    s.push_str("    const int negW[4] = { -1, -1, -2, -3 };\n");
    s.push_str("    int wA = posW[(r1 >> 50u) & 3u];\n");
    s.push_str("    int wB = (((r1 >> 52u) & 3u) == 0u) ? posW[(r1 >> 54u) & 3u] : negW[(r1 >> 54u) & 3u];\n");
    s.push_str("    int wC = three_way ? ((((r1 >> 56u) & 1u) == 0u) ? negW[(r1 >> 57u) & 3u] : posW[(r1 >> 57u) & 3u]) : 0;\n\n");
    s.push_str("    uint pa0 = uint(r2 & 31u), pa1 = uint((r2 >> 5u) & 31u);\n");
    s.push_str("    uint pb0 = uint((r2 >> 10u) & 31u), pb1 = uint((r2 >> 15u) & 31u);\n");
    s.push_str("    uint flB = uint((r2 >> 20u) & 7u);\n\n");
    s.push_str("    uint qa0 = uint(r3 & 31u), qa1 = uint((r3 >> 5u) & 31u);\n");
    s.push_str("    uint qb0 = uint((r3 >> 10u) & 31u), qb1 = uint((r3 >> 15u) & 31u);\n");
    s.push_str("    uint flC = uint((r3 >> 20u) & 7u);\n\n");
    s.push_str("    uint offA = pA * 256u;\n");
    s.push_str("    uint offB = pB * 256u;\n");
    s.push_str("    uint offC = pC * 256u;\n\n");
    s.push_str("    int wave[256];\n");
    s.push_str("    int mn = 1000000000;\n");
    s.push_str("    int mx = -1000000000;\n");
    s.push_str("    for (uint v = 0u; v < 256u; ++v) {\n");
    s.push_str("        int val = wA * parents[offA + v]\n");
    s.push_str("                + wB * parents[offB + sym_map(v, pa0, pa1, pb0, pb1, flB)];\n");
    s.push_str("        if (three_way) {\n");
    s.push_str("            val += wC * parents[offC + sym_map(v, qa0, qa1, qb0, qb1, flC)];\n");
    s.push_str("        }\n");
    s.push_str("        wave[v] = val;\n");
    s.push_str("        if (val < mn) mn = val;\n");
    s.push_str("        if (val > mx) mx = val;\n");
    s.push_str("    }\n");
    s.push_str("    int spread = mx - mn;\n");
    s.push_str("    if (spread <= 0) return;\n\n");
    s.push_str("    int g = 0;\n");
    s.push_str("    int hits = 0;\n");
    s.push_str("    for (uint v = 0u; v < 256u; ++v) {\n");
    s.push_str("        int s = wave[v] - mn;\n");
    s.push_str("        wave[v] = s;\n");
    s.push_str("        if (s == 0) hits += 1;\n");
    s.push_str("        else {\n");
    s.push_str("            int a = g, b = s;\n");
    s.push_str("            while (b != 0) { int t = a % b; a = b; b = t; }\n");
    s.push_str("            g = a;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    if (hits < 48 || hits > 135 || g <= 0) return;\n\n");
    s.push_str("    uint hist[16];\n");
    s.push_str("    for (uint k = 0u; k < 16u; ++k) hist[k] = 0u;\n");
    s.push_str("    int max_s = 0;\n");
    s.push_str("    for (uint v = 0u; v < 256u; ++v) {\n");
    s.push_str("        int s = wave[v] / g;\n");
    s.push_str("        wave[v] = s;\n");
    s.push_str("        if (s > max_s) max_s = s;\n");
    s.push_str("        if (s < 16) hist[s] += 1u;\n");
    s.push_str("    }\n");
    s.push_str("    if (max_s >= 16) return;\n\n");
    s.push_str("    ulong h = 14695981039346656037ul;\n");
    s.push_str("    for (uint k = 0u; k < 16u; ++k) {\n");
    s.push_str("        if (hist[k] > 0u) {\n");
    s.push_str("            h ^= ulong(k);\n");
    s.push_str("            h *= 1099511628211ul;\n");
    s.push_str("            h ^= ulong(hist[k]);\n");
    s.push_str("            h *= 1099511628211ul;\n");
    s.push_str("        }\n");
    s.push_str("    }\n\n");
    s.push_str("    for (uint i = 0u; i < num_known; ++i) {\n");
    s.push_str("        if (known_hashes[i] == h) return;\n");
    s.push_str("    }\n\n");
    s.push_str(
        "    device atomic_uint* counter = reinterpret_cast<device atomic_uint*>(out_count);\n",
    );
    s.push_str("    uint slot = atomic_fetch_add_explicit(counter, 1u, memory_order_relaxed);\n");
    s.push_str("    if (slot < max_out) {\n");
    s.push_str("        uint out_off = slot * 256u;\n");
    s.push_str("        for (uint v = 0u; v < 256u; ++v) out_waves[out_off + v] = wave[v];\n");
    s.push_str("        out_meta[slot] = uint4(uint(hits), uint(max_s), uint(h & 0xfffffffful), uint(h >> 32u));\n");
    s.push_str("    }\n");
    s.push_str("}\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sym_map_core_moves_digits_as_the_flags_demand() {
        // the identity packed perms: each digit maps to itself (0xE4 = the
        // identity nibble pack: 0->0, 1->1, 2->2, 3->3)
        let id = 0xE4;
        // identity: v comes back unchanged
        assert_eq!(
            sym_map_core(0b00_01_10_11, id, id, id, id, 0),
            0b00_01_10_11
        );
        // Alice's setting swap: the two high digits exchange
        assert_eq!(
            sym_map_core(0b00_01_10_11, id, id, id, id, 1),
            0b01_00_10_11
        );
        // Bob's setting swap: the two low digits exchange
        assert_eq!(
            sym_map_core(0b00_01_10_11, id, id, id, id, 2),
            0b00_01_11_10
        );
        // the party swap: the whole quadruple
        assert_eq!(
            sym_map_core(0b00_01_10_11, id, id, id, id, 4),
            0b10_11_00_01
        );
        // a packed perm that sends every digit to 0 (0x00 nibble pack)
        let zero = 0x00;
        assert_eq!(
            sym_map_core(0b00_01_10_11, zero, id, id, id, 0),
            0b00_01_10_11 & 0b00_11_1111 | 0
        );
        // 0xE4's nibbles: digit d -> d. 0xD8 = 0b11_01_10_00 read as
        // nibbles low-to-high: digit 0 -> 0, 1 -> 2, 2 -> 1, 3 -> 3
        let d8 = 0xD8;
        // v = 1<<6: a0=1 -> 2
        assert_eq!(sym_map_core(1 << 6, d8, id, id, id, 0) >> 6 & 3, 2);
        // v = 1<<4: a1=1 -> 2
        assert_eq!(sym_map_core(1 << 4, id, d8, id, id, 0) >> 4 & 3, 2);
    }

    #[test]
    fn the_breed_filter_window_and_sharpness() {
        // the m-window: the 2244's corank is the floor
        assert_eq!(breed_filter(47, 5), 0);
        assert_eq!(breed_filter(48, 5), 1);
        assert_eq!(breed_filter(135, 5), 1);
        assert_eq!(breed_filter(136, 5), 0);
        // the sharpness cap
        assert_eq!(breed_filter(100, 15), 1);
        assert_eq!(breed_filter(100, 16), 0);
    }

    #[test]
    fn the_breeder_kernel_source_is_registered_and_emits() {
        let src = gale_breed_metal_source();
        assert!(src.contains("kernel void breed_facets_z4"));
        assert!(src.contains("inline uint sym_map"));
        assert!(src.contains("inline ulong splitmix"));
        assert!(src.contains("if (hits < 48 || hits > 135 || g <= 0) return;"));
        assert!(src.contains("known_hashes[i] == h"));
        assert!(src.contains("atomic_fetch_add_explicit"));
    }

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

    #[test]
    fn the_screen_source_parameterizes_by_width_and_the_oracle_is_generic() {
        // the W=4 default emits exactly the defines the source used to
        // bake by hand; the q12 width (W=16) emits its own; the kernel
        // name is the same at both widths
        for (src, u4, u32, bits) in [
            (gale_screen_metal_source(), "2u", "8u", "512u"),
            (gale_screen_metal_source_w(16), "8u", "32u", "2048u"),
            (gale_screen_metal_source_w(8), "4u", "16u", "1024u"),
        ] {
            assert!(src.contains(&format!("#define GALE_MASK_U4 {u4}\n")));
            assert!(src.contains(&format!("#define GALE_MASK_U32 {u32}\n")));
            assert!(src.contains(&format!("#define GALE_MASK_BITS {bits}\n")));
            assert!(src.contains("kernel void gale_screen_pairs"));
        }

        // the generic oracle agrees with the w4 core, word for word
        let (p, n) = ([0b1011u64, 7, 0, !0u64], [0b0110u64, 3, 5, !0u64]);
        assert_eq!(
            pair_union_popcount::<4>(&p, &n, 0),
            pair_union_popcount_w4(p[0], p[1], p[2], p[3], n[0], n[1], n[2], n[3], 0)
        );
        // the hologram excision is width-generic: the last word never
        // counts when the hologram rides it, and counts when it doesn't
        let p = [0u64, 0, 0, !0u64];
        let n = [0u64, 0, 0, !0u64];
        assert_eq!(pair_union_popcount::<4>(&p, &n, 1), 0);
        assert_eq!(pair_union_popcount::<4>(&p, &n, 0), 64);
        // and at a wider width the excised word is the LAST word only:
        // word 14 still counts as data (1 bit), word 15 never does
        let p = [0u64; 16];
        let mut n = [0u64; 16];
        n[14] = 1;
        n[15] = !0u64;
        assert_eq!(pair_union_popcount::<16>(&p, &n, 1), 1);
        assert_eq!(pair_union_popcount::<16>(&p, &n, 0), 65);
    }
}
