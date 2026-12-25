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
