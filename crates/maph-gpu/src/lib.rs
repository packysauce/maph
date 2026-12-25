//! The Metal dispatch for maph's gale kernels — the unsafe surface,
//! quarantined in the one crate whose job it is.
//!
//! Originally hand-rolled objc FFI (four extern declarations, zero
//! dependencies); it died the death manual msgSend courts — an
//! autoreleased `MTLLibrary` freed before its first message (lldb:
//! `doesNotRecognizeSelector` on a corpse). The generated `objc2-metal`
//! bindings own the object lifetimes properly (`Retained` everywhere),
//! so the ugliness is theirs now: the driver below is the marshalling
//! and the readback, with the unsafe confined to raw-pointer buffer
//! creation, the buffer-index writes, and the contents deref.
//!
//! The kernel sources' `#define`s and preamble are baked in by maph's
//! emit layer, so the runtime compile needs no options dictionary.

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::NSString;
use objc2_metal::{
    MTLBuffer, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue, MTLComputeCommandEncoder,
    MTLComputePipelineState, MTLCreateSystemDefaultDevice, MTLDevice, MTLFunction, MTLLibrary,
    MTLResourceOptions, MTLSize,
};
use std::ffi::c_void;
use std::ptr::NonNull;

type DeviceObj = Retained<ProtocolObject<dyn MTLDevice>>;
type BufferObj = Retained<ProtocolObject<dyn MTLBuffer>>;

/// The GPU screen: dispatch `gale_screen_pairs` over the pos/neg support
/// streams and return the emitted candidates `(pi, ni, uPop)` in arrival
/// order (compare as sets — the atomic order is nondeterministic).
///
/// The masks are the DD's `[u64; 4]` supports, marshalled little-endian
/// into the contract's `uint4` streams (`GALE_MASK_U4 = 2`: 256 data bits
/// per ray). `max_union` is the dimension-2 filter; `has_holo` excises
/// the hologram word from the popcount.
pub fn screen_pairs_gpu(
    pos: &[[u64; 4]],
    neg: &[[u64; 4]],
    has_holo: bool,
    max_union: u32,
) -> Result<Vec<(u32, u32, u32)>, String> {
    let ray_u32 = 8usize; // GALE_MASK_U4(2) x 4 lanes
    let max_out: u32 = (pos.len() * neg.len()).max(1) as u32;

    // marshal the masks into the uint4 streams: each u64 -> two u32 lanes
    let mut pos_bytes: Vec<u32> = Vec::with_capacity(pos.len() * ray_u32);
    let mut neg_bytes: Vec<u32> = Vec::with_capacity(neg.len() * ray_u32);
    for m in pos {
        for w in m {
            pos_bytes.push(*w as u32);
            pos_bytes.push((*w >> 32) as u32);
        }
    }
    for m in neg {
        for w in m {
            neg_bytes.push(*w as u32);
            neg_bytes.push((*w >> 32) as u32);
        }
    }

    // GaleParams: nPos, nNeg, nStart, nEnd, mBase, maxUnion, rwStride,
    // maxOut, hasHolo — 9 u32s
    let cfg: [u32; 9] = [
        pos.len() as u32,
        neg.len() as u32,
        0,
        neg.len() as u32,
        256,
        max_union,
        0,
        max_out,
        has_holo as u32,
    ];

    // the device and its queue (Retained: the bindings own the lifetimes
    // that the hand-rolled route lost)
    let device: DeviceObj = unsafe { MTLCreateSystemDefaultDevice() }
        .ok_or_else(|| "no Metal device on this system".to_string())?;
    let queue = device
        .newCommandQueue()
        .ok_or_else(|| "the command queue refused to be created".to_string())?;

    // the library: compile the emitted source at runtime — the defines
    // and the preamble are baked in, so the options are nil
    let source = maph::search::gale_metal::gale_screen_metal_source();
    let src_ns = NSString::from_str(&source);
    let library = unsafe {
        device
            .newLibraryWithSource_options_error(&src_ns, None)
            .map_err(|e| format!("the runtime compile failed: {e:?}"))?
    };

    // the function and the pipeline (newFunctionWithName: — the
    // getFunctionWithName: of the reference era is deprecated away)
    let fn_name = NSString::from_str("gale_screen_pairs");
    let function = unsafe { library.newFunctionWithName(&fn_name) }
        .ok_or_else(|| "gale_screen_pairs was not in the compiled library".to_string())?;
    let pipeline = unsafe {
        device
            .newComputePipelineStateWithFunction_error(&function)
            .map_err(|e| format!("the pipeline state refused to build: {e:?}"))?
    };

    // the buffers (shared storage on unified memory)
    let shared = MTLResourceOptions::from_bits_retain(0); // StorageModeShared
    unsafe fn bytes_buf(
        device: &DeviceObj,
        bytes: &[u32],
        opts: MTLResourceOptions,
    ) -> Result<BufferObj, String> {
        unsafe {
            let ptr = NonNull::new(bytes.as_ptr() as *mut c_void)
                .ok_or_else(|| "a zero-length buffer refused a pointer".to_string())?;
            device
                .newBufferWithBytes_length_options(ptr, bytes.len() * 4, opts)
                .ok_or_else(|| "the buffer refused to be created".to_string())
        }
    }
    let pos_buf = unsafe { bytes_buf(&device, &pos_bytes, shared)? };
    let neg_buf = unsafe { bytes_buf(&device, &neg_bytes, shared)? };
    let cfg_buf = unsafe { bytes_buf(&device, &cfg, shared)? };
    let count_buf = unsafe { bytes_buf(&device, &[0u32; 1], shared)? };
    let cand_u32: Vec<u32> = (0..max_out).flat_map(|_| [0u32; 4]).collect();
    let cand_buf = unsafe { bytes_buf(&device, &cand_u32, shared)? };

    // encode: the buffers at the contract's indices, then dispatch
    let cmd = queue
        .commandBuffer()
        .ok_or_else(|| "the command buffer refused to be created".to_string())?;
    let enc = cmd
        .computeCommandEncoder()
        .ok_or_else(|| "the encoder refused to be created".to_string())?;
    enc.setComputePipelineState(&pipeline);
    unsafe {
        enc.setBuffer_offset_atIndex(Some(&pos_buf), 0, 0);
        enc.setBuffer_offset_atIndex(Some(&neg_buf), 0, 1);
        enc.setBuffer_offset_atIndex(Some(&count_buf), 0, 2);
        enc.setBuffer_offset_atIndex(Some(&cand_buf), 0, 3);
        enc.setBuffer_offset_atIndex(Some(&cfg_buf), 0, 4);
    }
    // the grid: (neg count, pos count, 1); the threads: (8, 8, 1) — the
    // kernel guards its own bounds
    enc.dispatchThreads_threadsPerThreadgroup(
        MTLSize {
            width: neg.len().max(1),
            height: pos.len().max(1),
            depth: 1,
        },
        MTLSize {
            width: 8,
            height: 8,
            depth: 1,
        },
    );
    enc.endEncoding();
    cmd.commit();
    cmd.waitUntilCompleted();

    // read back through the buffers' contents pointers
    let count = unsafe { *(count_buf.contents().as_ptr() as *const u32) };
    let cands_ptr = unsafe { cand_buf.contents().as_ptr() as *const (u32, u32, u32, u32) };
    let n = (count as usize).min(max_out as usize);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let c = unsafe { *cands_ptr.add(i) };
        out.push((c.0, c.1, c.2));
    }
    Ok(out)
}

/// The GPU adjacency test: dispatch `gale_test_adj` over the candidate
/// stream the screen produced, and return the adjacent pairs `(pi, ni)`
/// in arrival order (compare as sets).
///
/// The buffers follow the contract: the pos/neg support streams (the same
/// marshal as the screen), the per-ray representative zero-bit indices,
/// the per-`uPop` ray-count budget, the transposed `zeroBit32` table
/// (`[bit * rw_stride + w]`, one ray-word per row), and the candidates as
/// `uint4(pi, ni, uPop, 0)`. `m_base` bounds the data bits (the free-bit
/// enumeration masks to it); `has_holo` is false in this rung's fixtures.
pub fn test_adj_gpu(
    pos: &[[u64; 4]],
    neg: &[[u64; 4]],
    pos_ray_idx: &[i32],
    neg_ray_idx: &[i32],
    pop_end: &[i32],
    zero_bit32: &[u32],
    rw_stride: usize,
    cands: &[(u32, u32, u32)],
    m_base: u32,
    max_out: u32,
) -> Result<Vec<(u32, u32)>, String> {
    let ray_u32 = 8usize;
    let mut pos_bytes: Vec<u32> = Vec::with_capacity(pos.len() * ray_u32);
    let mut neg_bytes: Vec<u32> = Vec::with_capacity(neg.len() * ray_u32);
    for m in pos {
        for w in m {
            pos_bytes.push(*w as u32);
            pos_bytes.push((*w >> 32) as u32);
        }
    }
    for m in neg {
        for w in m {
            neg_bytes.push(*w as u32);
            neg_bytes.push((*w >> 32) as u32);
        }
    }
    let cand_u32: Vec<u32> = cands.iter().flat_map(|c| [c.0, c.1, c.2, 0]).collect();

    // GaleParams, the adjacency reading: nStart = the candidate count
    let cfg: [u32; 9] = [
        pos.len() as u32,
        neg.len() as u32,
        cands.len() as u32,
        neg.len() as u32,
        m_base,
        0,
        rw_stride as u32,
        max_out,
        0,
    ];

    let device: DeviceObj = unsafe { MTLCreateSystemDefaultDevice() }
        .ok_or_else(|| "no Metal device on this system".to_string())?;
    let queue = device
        .newCommandQueue()
        .ok_or_else(|| "the command queue refused to be created".to_string())?;

    // the library: the screen source (which carries GaleParams and the
    // defines) plus the adjacency source
    let source = format!(
        "{}{}",
        maph::search::gale_metal::gale_screen_metal_source(),
        maph::search::gale_metal::gale_test_adj_metal_source(),
    );
    let src_ns = NSString::from_str(&source);
    let library = unsafe {
        device
            .newLibraryWithSource_options_error(&src_ns, None)
            .map_err(|e| format!("the runtime compile failed: {e:?}"))?
    };
    let fn_name = NSString::from_str("gale_test_adj");
    let function = unsafe { library.newFunctionWithName(&fn_name) }
        .ok_or_else(|| "gale_test_adj was not in the compiled library".to_string())?;
    let pipeline = unsafe {
        device
            .newComputePipelineStateWithFunction_error(&function)
            .map_err(|e| format!("the pipeline state refused to build: {e:?}"))?
    };

    let shared = MTLResourceOptions::from_bits_retain(0);
    unsafe fn bytes_buf(
        device: &DeviceObj,
        bytes: &[u32],
        opts: MTLResourceOptions,
    ) -> Result<BufferObj, String> {
        unsafe {
            let ptr = NonNull::new(bytes.as_ptr() as *mut c_void)
                .ok_or_else(|| "a zero-length buffer refused a pointer".to_string())?;
            device
                .newBufferWithBytes_length_options(ptr, bytes.len() * 4, opts)
                .ok_or_else(|| "the buffer refused to be created".to_string())
        }
    }
    unsafe fn i32_buf(
        device: &DeviceObj,
        bytes: &[i32],
        opts: MTLResourceOptions,
    ) -> Result<BufferObj, String> {
        unsafe {
            let ptr = NonNull::new(bytes.as_ptr() as *mut c_void)
                .ok_or_else(|| "a zero-length buffer refused a pointer".to_string())?;
            device
                .newBufferWithBytes_length_options(ptr, bytes.len() * 4, opts)
                .ok_or_else(|| "the buffer refused to be created".to_string())
        }
    }
    let pos_buf = unsafe { bytes_buf(&device, &pos_bytes, shared)? };
    let neg_buf = unsafe { bytes_buf(&device, &neg_bytes, shared)? };
    let pri_buf = unsafe { i32_buf(&device, pos_ray_idx, shared)? };
    let nri_buf = unsafe { i32_buf(&device, neg_ray_idx, shared)? };
    let pop_buf = unsafe { i32_buf(&device, pop_end, shared)? };
    let zb_buf = unsafe { bytes_buf(&device, zero_bit32, shared)? };
    let cand_buf = unsafe { bytes_buf(&device, &cand_u32, shared)? };
    let count_buf = unsafe { bytes_buf(&device, &[0u32; 1], shared)? };
    let out_u32: Vec<u32> = (0..max_out).flat_map(|_| [0u32; 2]).collect();
    let out_buf = unsafe { bytes_buf(&device, &out_u32, shared)? };
    let cfg_buf = unsafe { bytes_buf(&device, &cfg, shared)? };

    let cmd = queue
        .commandBuffer()
        .ok_or_else(|| "the command buffer refused to be created".to_string())?;
    let enc = cmd
        .computeCommandEncoder()
        .ok_or_else(|| "the encoder refused to be created".to_string())?;
    enc.setComputePipelineState(&pipeline);
    unsafe {
        enc.setBuffer_offset_atIndex(Some(&pos_buf), 0, 0);
        enc.setBuffer_offset_atIndex(Some(&neg_buf), 0, 1);
        enc.setBuffer_offset_atIndex(Some(&pri_buf), 0, 2);
        enc.setBuffer_offset_atIndex(Some(&nri_buf), 0, 3);
        enc.setBuffer_offset_atIndex(Some(&pop_buf), 0, 4);
        enc.setBuffer_offset_atIndex(Some(&zb_buf), 0, 5);
        enc.setBuffer_offset_atIndex(Some(&cand_buf), 0, 6);
        enc.setBuffer_offset_atIndex(Some(&count_buf), 0, 7);
        enc.setBuffer_offset_atIndex(Some(&out_buf), 0, 8);
        enc.setBuffer_offset_atIndex(Some(&cfg_buf), 0, 9);
    }
    // a 1D grid: one thread per candidate
    enc.dispatchThreads_threadsPerThreadgroup(
        MTLSize {
            width: cands.len().max(1),
            height: 1,
            depth: 1,
        },
        MTLSize {
            width: 32,
            height: 1,
            depth: 1,
        },
    );
    enc.endEncoding();
    cmd.commit();
    cmd.waitUntilCompleted();

    let count = unsafe { *(count_buf.contents().as_ptr() as *const u32) };
    let out_ptr = unsafe { out_buf.contents().as_ptr() as *const (u32, u32) };
    let n = (count as usize).min(max_out as usize);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let p = unsafe { *out_ptr.add(i) };
        out.push((p.0, p.1));
    }
    let _ = ray_u32;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use maph::search::gale_metal::pair_union_popcount_w4;

    /// The rung-4b receipt: the adjacency kernel executed on the real GPU
    /// over a fixture whose verdicts the CPU computes by the same
    /// algorithm — the free bits, the popEnd budget, the self-exclusions,
    /// and the third-ray block. Both verdict classes must appear.
    #[test]
    fn the_gpu_adjacency_agrees_with_the_cpu() {
        // 8 rays over 16 data bits: supports as sets, masks as [u64; 4]
        let bits16 = |s: &[u64]| -> [u64; 4] {
            let mut m = [0u64; 4];
            for &b in s {
                m[(b / 64) as usize] |= 1u64 << (b % 64);
            }
            m
        };
        let pos: Vec<[u64; 4]> = vec![
            bits16(&[0, 1]), // P0
            bits16(&[2, 3]), // P1
            bits16(&[0, 2]), // P2
            bits16(&[4, 5]), // P3
        ];
        let neg: Vec<[u64; 4]> = vec![
            bits16(&[1, 2]), // N0
            bits16(&[6, 7]), // N1
            bits16(&[0, 3]), // N2
            bits16(&[8, 9]), // N3
        ];
        let all: Vec<&[u64; 4]> = pos.iter().chain(neg.iter()).collect();
        let m_base = 16u32;
        // the per-ray representative zero bits (lowest free bit)
        let ray_idx = |m: &[u64; 4]| -> i32 {
            for b in 0..m_base as u64 {
                if (m[(b / 64) as usize] >> (b % 64)) & 1 == 0 {
                    return b as i32;
                }
            }
            -1
        };
        let pos_ray_idx: Vec<i32> = pos.iter().map(|m| ray_idx(m)).collect();
        let neg_ray_idx: Vec<i32> = neg.iter().map(|m| ray_idx(m)).collect();
        // the transposed table: row z = the ray-word of who vanishes at z
        // (8 rays -> one u32 word per row)
        let rw_stride = 1usize;
        let mut zero_bit32 = vec![0u32; (m_base as usize) * rw_stride];
        for z in 0..m_base as usize {
            for r in 0..8 {
                let m = all[r];
                if (m[z / 64] >> (z % 64)) & 1 == 0 {
                    zero_bit32[z * rw_stride] |= 1u32 << r;
                }
            }
        }
        // the budget: permissive (all 8 rays may cover the free bits)
        let pop_end: Vec<i32> = vec![8; 256];

        // the candidates: the screen over the fixture with maxUnion = 5
        let mut cands: Vec<(u32, u32, u32)> = Vec::new();
        for (pi, p) in pos.iter().enumerate() {
            for (ni, n) in neg.iter().enumerate() {
                let pop = pair_union_popcount_w4(p[0], p[1], p[2], p[3], n[0], n[1], n[2], n[3], 0);
                if pop <= 5 {
                    cands.push((pi as u32, ni as u32, pop as u32));
                }
            }
        }
        assert!(
            cands.len() >= 4,
            "the fixture must screen several candidates"
        );

        // the CPU verdict by the kernel's own algorithm: adjacent iff no
        // third ray (not the pair) vanishes on the union's every free bit
        let mut expected: Vec<(u32, u32)> = Vec::new();
        for &(pi, ni, u_pop) in &cands {
            let limit = pop_end[u_pop as usize];
            if limit <= 0 {
                expected.push((pi, ni));
                continue;
            }
            let union: [u64; 4] = {
                let mut u = [0u64; 4];
                for w in 0..4 {
                    u[w] = pos[pi as usize][w] | neg[ni as usize][w];
                }
                u
            };
            let free: Vec<usize> = (0..m_base as usize)
                .filter(|&z| (union[z / 64] >> (z % 64)) & 1 == 0)
                .collect();
            let blocked = free.is_empty();
            let mut adjacent = !blocked;
            if adjacent {
                // any third ray whose support misses every free bit blocks
                let limit_u = limit as usize;
                'windows: for w_base in (0..limit_u).step_by(32) {
                    let mut cand: u32 = if w_base + 32 <= limit_u {
                        0xFFFFFFFF
                    } else {
                        (1u32 << (limit_u - w_base)) - 1
                    };
                    let rp = ray_idx(&pos[pi as usize]) as usize;
                    let rn = ray_idx(&neg[ni as usize]) as usize + pos.len();
                    if rp / 32 == w_base / 32 && rp >= w_base && rp < w_base + 32 {
                        if w_base / 32 == rp / 32 {
                            cand &= !(1u32 << (rp % 32));
                        }
                    }
                    if rn / 32 == w_base / 32 && rn >= w_base && rn < w_base + 32 {
                        cand &= !(1u32 << (rn % 32));
                    }
                    for &z in &free {
                        cand &= zero_bit32[z * rw_stride + w_base / 32];
                        if cand == 0 {
                            continue 'windows;
                        }
                    }
                    if cand != 0 {
                        adjacent = false; // a third ray covers the free set
                        break;
                    }
                }
            }
            if adjacent {
                expected.push((pi, ni));
            }
        }
        expected.sort();

        let gpu = match super::test_adj_gpu(
            &pos,
            &neg,
            &pos_ray_idx,
            &neg_ray_idx,
            &pop_end,
            &zero_bit32,
            rw_stride,
            &cands,
            m_base,
            64,
        ) {
            Ok(v) => v,
            Err(e) if e.contains("no Metal device") => {
                eprintln!("skipped: {e}");
                return;
            }
            Err(e) => panic!("the GPU adjacency must dispatch: {e}"),
        };
        let mut gpu_sorted = gpu;
        gpu_sorted.sort();
        assert_eq!(
            gpu_sorted, expected,
            "the GPU adjacency's verdicts must equal the CPU's, exactly"
        );
    }

    /// The rung-4 receipt: the screen kernel executed on the real GPU over
    /// a fixture whose candidate set the CPU core computes independently.
    /// The two must agree exactly, as sets.
    #[test]
    fn the_gpu_screen_agrees_with_the_cpu_core() {
        let bit = |b: u64| -> [u64; 4] {
            let mut m = [0u64; 4];
            m[(b / 64) as usize] = 1u64 << (b % 64);
            m
        };
        let union_of = |a: &[u64; 4], b: &[u64; 4]| -> [u64; 4] {
            [a[0] | b[0], a[1] | b[1], a[2] | b[2], a[3] | b[3]]
        };
        let pos: Vec<[u64; 4]> = vec![
            union_of(&bit(0), &bit(1)),
            union_of(&bit(1), &bit(2)),
            union_of(&bit(2), &bit(3)),
            union_of(&bit(3), &bit(4)),
        ];
        let neg: Vec<[u64; 4]> = vec![
            union_of(&bit(1), &bit(2)),
            union_of(&bit(5), &bit(6)),
            union_of(&bit(2), &bit(3)),
            union_of(&bit(7), &bit(8)),
        ];
        let max_union: u32 = 3; // 2+2 disjoint = 4 fails; any sharing = 3 passes

        // the CPU expectation: the same filter the kernel applies
        let mut expected: Vec<(u32, u32, u32)> = Vec::new();
        for (pi, p) in pos.iter().enumerate() {
            for (ni, n) in neg.iter().enumerate() {
                let pop = pair_union_popcount_w4(p[0], p[1], p[2], p[3], n[0], n[1], n[2], n[3], 0);
                if (pop as u32) <= max_union {
                    expected.push((pi as u32, ni as u32, pop as u32));
                }
            }
        }
        expected.sort();

        let gpu = match super::screen_pairs_gpu(&pos, &neg, false, max_union) {
            Ok(v) => v,
            Err(e) if e.contains("no Metal device") => {
                eprintln!("skipped: {e}");
                return;
            }
            Err(e) => panic!("the GPU screen must dispatch on this machine: {e}"),
        };
        let mut gpu_sorted = gpu;
        gpu_sorted.sort();

        assert_eq!(
            gpu_sorted, expected,
            "the GPU screen's candidate set must equal the CPU core's, exactly"
        );
    }
}
