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

#[cfg(test)]
mod tests {
    use maph::search::gale_metal::pair_union_popcount_w4;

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
