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
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::sync::{Mutex, MutexGuard};

mod ab;
pub use ab::{
    adjacency_ab, regen_report, regen_sweep, screen_ab, screen_ab_sweep, AbReport,
};
pub use maph::search::gale_dd::ScreenAdjDelegate;

type DeviceObj = Retained<ProtocolObject<dyn MTLDevice>>;
type BufferObj = Retained<ProtocolObject<dyn MTLBuffer>>;

/// One mask width's compiled kernels: the screen (parameterized by the
/// width via `gale_screen_metal_source_w`), the adj (width-agnostic given
/// the screen preamble's defines), and the breed (width-irrelevant — it
/// rides in every per-width library so the z4 kernel stays reachable).
struct PerWidthPipelines {
    pipeline_screen: Retained<ProtocolObject<dyn MTLComputePipelineState>>,
    pipeline_adj: Retained<ProtocolObject<dyn MTLComputePipelineState>>,
    pipeline_breed: Retained<ProtocolObject<dyn MTLComputePipelineState>>,
}

/// The process-lifetime Metal context: the device, the queue, and the
/// per-width pipeline cache — one library + three pipelines compiled per
/// mask width, once, then reused by every dispatch at that width. The
/// per-call library compile (~4ms) and pipeline build (~0.4ms) were the
/// A/B's dominant dispatch cost; the cache removes them from the steady
/// state, and the per-width key lets the wider scenarios (W=8, W=16, ...)
/// compile their own library from the same source shape.
struct MetalCtx {
    device: DeviceObj,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    pipelines: Mutex<HashMap<usize, PerWidthPipelines>>,
}

// SAFETY: the objects are Apple-documented thread-safe — MTLDevice and
// MTLCommandQueue are thread-safe by contract, and the pipeline states
// are immutable after construction. The objc2 types don't carry the
// marker because they can't prove it; this crate is the quarantine. The
// Mutex serialises the cache's insertions; the values it guards are the
// same immutable pipeline states.
unsafe impl Send for MetalCtx {}
unsafe impl Sync for MetalCtx {}

static CTX: std::sync::OnceLock<MetalCtx> = std::sync::OnceLock::new();

fn metal_context() -> Result<&'static MetalCtx, String> {
    if let Some(c) = CTX.get() {
        return Ok(c);
    }
    let device: DeviceObj = unsafe { MTLCreateSystemDefaultDevice() }
        .ok_or_else(|| "no Metal device on this system".to_string())?;
    let queue = device
        .newCommandQueue()
        .ok_or_else(|| "the command queue refused to be created".to_string())?;
    let ctx = MetalCtx {
        queue,
        pipelines: Mutex::new(HashMap::new()),
        device,
    };
    // a racing thread may have won the init; either ctx is correct
    let _ = CTX.set(ctx);
    Ok(CTX.get().expect("the context was just initialised"))
}

/// The per-width pipeline cache: compiled once per mask width, then
/// reused. The lock is held across the ~5ms compile, which serialises
/// racing first-touches of the same width (correct either way — both
/// compiles produce equivalent pipelines) and briefly queues other
/// widths behind it; dispatches are per-cut one-shots, so the queueing
/// is bounded by the number of widths in play.
fn pipelines_for(
    words: usize,
) -> Result<MutexGuard<'static, HashMap<usize, PerWidthPipelines>>, String> {
    let ctx = metal_context()?;
    let mut map = ctx
        .pipelines
        .lock()
        .map_err(|_| "the per-width pipeline cache was poisoned".to_string())?;
    if !map.contains_key(&words) {
        let device = &ctx.device;
        let source = format!(
            "{}{}{}",
            maph::search::gale_metal::gale_screen_metal_source_w(words),
            maph::search::gale_metal::gale_test_adj_metal_source(),
            maph::search::gale_metal::gale_breed_metal_source(),
        );
        let src_ns = NSString::from_str(&source);
        let library = unsafe {
            device
                .newLibraryWithSource_options_error(&src_ns, None)
                .map_err(|e| format!("the runtime compile failed: {e:?}"))?
        };
        let pipeline = |name: &str| -> Result<Retained<ProtocolObject<dyn MTLComputePipelineState>>, String> {
            let ns = NSString::from_str(name);
            let f = unsafe { library.newFunctionWithName(&ns) }
                .ok_or_else(|| format!("{name} was not in the compiled library"))?;
            Ok(unsafe {
                device
                    .newComputePipelineStateWithFunction_error(&f)
                    .map_err(|e| format!("the {name} pipeline refused to build: {e:?}"))?
            })
        };
        map.insert(
            words,
            PerWidthPipelines {
                pipeline_screen: pipeline("gale_screen_pairs")?,
                pipeline_adj: pipeline("gale_test_adj")?,
                pipeline_breed: pipeline("breed_facets_z4")?,
            },
        );
    }
    Ok(map)
}

/// The GPU screen: dispatch `gale_screen_pairs` over the pos/neg support
/// streams and return the emitted candidates `(pi, ni, uPop)` in arrival
/// order (compare as sets — the atomic order is nondeterministic) plus
/// the TOTAL passing-pair count — exact even when the emitted set is
/// capped at the 300M-slot buffer.
///
/// The masks are the DD's `[u64; W]` supports at any pow2 width `W` (4 =
/// the walked range, 16 = the q12 width), marshalled little-endian into
/// the contract's `uint4` streams (`GALE_MASK_U4 = W/2` uint4s per ray,
/// `2W` u32 lanes). `max_union` is the dimension-2 filter; `has_holo`
/// excises the hologram word from the popcount. The first call at a
/// width compiles that width's library and pipelines (the per-width
/// cache); the W=4 path is unchanged from the pre-generic dispatch.
pub fn screen_pairs_gpu<const W: usize>(
    pos: &[[u64; W]],
    neg: &[[u64; W]],
    has_holo: bool,
    max_union: u32,
) -> Result<(Vec<(u32, u32, u32)>, u32), String> {
    // the kernel shape needs a pow2 width wide enough to fill one uint4
    if W < 2 || !W.is_power_of_two() {
        return Err(format!("the mask width {W} must be a pow2 >= 2"));
    }
    let ray_u32 = W * 2; // GALE_MASK_U4(W/2) x 4 lanes
    // the emit cap: pos x neg can exceed u32 (the giant cuts), so clamp —
    // the kernel's atomic COUNT stays exact regardless; only the emitted
    // tail is cut at the cap
    let max_out: u32 = (pos.len() * neg.len())
        .min(300_000_000usize)
        .max(1) as u32;

    // the empty-pool guard: no pairs to screen, and Metal refuses
    // zero-length newBufferWithBytes anyway
    if pos.is_empty() || neg.is_empty() {
        return Ok((Vec::new(), 0));
    }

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
    // maxOut, hasHolo — 9 u32s (mBase = the mask's data-bit capacity,
    // W x 64; the screen kernel doesn't read it, the adj does)
    let cfg: [u32; 9] = [
        pos.len() as u32,
        neg.len() as u32,
        0,
        neg.len() as u32,
        (W * 64) as u32,
        max_union,
        0,
        max_out,
        has_holo as u32,
    ];

    // the cached context: device, queue, and this width's pipelines
    // (compiled once per width; the buffers stay per-call)
    let ctx = metal_context()?;
    let map = pipelines_for(W)?;
    let pipes = map.get(&W).expect("the width was just inserted");
    let queue = &ctx.queue;
    let pipeline = &pipes.pipeline_screen;
    let device = &ctx.device;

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
    let total = count;
    let n = (count as usize).min(max_out as usize);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let c = unsafe { *cands_ptr.add(i) };
        out.push((c.0, c.1, c.2));
    }
    Ok((out, total))
}

/// The windowed GPU screen — the bridge's dispatch. Same proven kernel as
/// [`screen_pairs_gpu`], but the cut is screened in `nEnd - nStart` windows over
/// the neg dimension (the kernel's own `nStart`/`nEnd` window, the returned `ni`
/// already global): the candidate buffer is window-pairs worth of `uint4` slots
/// — every (pi, ni) thread emits at most one candidate, so no window can
/// overflow — allocated once per cut with no host zero-fill (the kernel writes
/// every slot it counts), and the pos/neg streams marshal once per cut, not
/// once per window. The per-window counts sum to the exact candidate total.
pub fn screen_pairs_gpu_windowed<const W: usize>(
    pos: &[[u64; W]],
    neg: &[[u64; W]],
    has_holo: bool,
    max_union: u32,
    window_neg: usize,
) -> Result<(Vec<(u32, u32, u32)>, u32), String> {
    if W < 2 || !W.is_power_of_two() {
        return Err(format!("the mask width {W} must be a pow2 >= 2"));
    }
    let ray_u32 = W * 2;
    let window_neg = window_neg.max(1).min(neg.len().max(1));
    // every pair in a window emits at most one candidate: a window's own pair
    // count is always a sufficient emit buffer
    let max_out: usize = pos.len() * window_neg;

    if pos.is_empty() || neg.is_empty() {
        return Ok((Vec::new(), 0));
    }

    // marshal once per cut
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

    let ctx = metal_context()?;
    let map = pipelines_for(W)?;
    let pipes = map.get(&W).expect("the width was just inserted");
    let queue = &ctx.queue;
    let pipeline = &pipes.pipeline_screen;
    let device = &ctx.device;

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
    // the unsynchronised buffers: cfg and count are written by the CPU between
    // windows, the candidate slots are all written by the kernel before any
    // read — no zero-fill is needed anywhere
    unsafe fn raw_buf(
        device: &DeviceObj,
        len_bytes: usize,
        opts: MTLResourceOptions,
    ) -> Result<BufferObj, String> {
        unsafe {
            device
                .newBufferWithLength_options(len_bytes, opts)
                .ok_or_else(|| format!("a {len_bytes}-byte buffer refused to be created"))
        }
    }
    let pos_buf = unsafe { bytes_buf(&device, &pos_bytes, shared)? };
    let neg_buf = unsafe { bytes_buf(&device, &neg_bytes, shared)? };
    let count_buf = unsafe { raw_buf(&device, 4, shared)? };
    let cand_buf = unsafe { raw_buf(&device, max_out * 16, shared)? };
    let cfg_buf = unsafe { raw_buf(&device, 36, shared)? };

    // the CPU-side window loop: rewrite cfg (and reset the count) through the
    // shared-storage contents pointers, then one dispatch per window
    let cfg_ptr = unsafe { cfg_buf.contents().as_ptr() as *mut u32 };
    let count_ptr = unsafe { count_buf.contents().as_ptr() as *mut u32 };
    let cand_ptr = unsafe { cand_buf.contents().as_ptr() as *const (u32, u32, u32, u32) };
    let mut cands: Vec<(u32, u32, u32)> = Vec::new();
    let mut total: u32 = 0;
    for (a, b) in (0..neg.len()).step_by(window_neg).map(|a| (a, (a + window_neg).min(neg.len()))) {
        unsafe {
            *cfg_ptr.add(0) = pos.len() as u32;
            *cfg_ptr.add(1) = neg.len() as u32;
            *cfg_ptr.add(2) = a as u32;
            *cfg_ptr.add(3) = b as u32;
            *cfg_ptr.add(4) = (W * 64) as u32;
            *cfg_ptr.add(5) = max_union;
            *cfg_ptr.add(6) = 0;
            *cfg_ptr.add(7) = max_out as u32;
            *cfg_ptr.add(8) = has_holo as u32;
            *count_ptr = 0;
        }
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
        enc.dispatchThreads_threadsPerThreadgroup(
            MTLSize {
                width: (b - a).max(1),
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
        let count = unsafe { *count_ptr };
        total = total.saturating_add(count);
        let n = (count as usize).min(max_out);
        for i in 0..n {
            let c = unsafe { *cand_ptr.add(i) };
            cands.push((c.0, c.1, c.2));
        }
    }
    Ok((cands, total))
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
/// The masks are `[u64; W]` at any pow2 width — the adj kernel source is
/// already width-agnostic (it reads the `GALE_MASK_*` defines the
/// per-width library's screen preamble emits), so only the marshalling
/// and the pipeline lookup vary with W here.
pub fn test_adj_gpu<const W: usize>(
    pos: &[[u64; W]],
    neg: &[[u64; W]],
    pos_ray_idx: &[i32],
    neg_ray_idx: &[i32],
    pop_end: &[i32],
    zero_bit32: &[u32],
    rw_stride: usize,
    cands: &[(u32, u32, u32)],
    m_base: u32,
    max_out: u32,
) -> Result<Vec<(u32, u32)>, String> {
    if W < 2 || !W.is_power_of_two() {
        return Err(format!("the mask width {W} must be a pow2 >= 2"));
    }
    let ray_u32 = W * 2;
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

    // the cached context and this width's pipelines
    let ctx = metal_context()?;
    let map = pipelines_for(W)?;
    let pipes = map.get(&W).expect("the width was just inserted");
    let queue = &ctx.queue;
    let pipeline = &pipes.pipeline_adj;
    let device = &ctx.device;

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

/// The GPU screen/adjacency delegate — the bridge maph-gpu contributes to
/// [`maph::search::gale_dd::walk_classes`]. Attach it (or `None` — the CPU
/// default, byte-identical) through
/// [`maph::search::gale_dd::gale_dual_dd_with_holo_delegate`].
///
/// Per cut, under the regime switch: marshal the pos/neg supports once, screen
/// in neg windows (the candidate buffer stays window-bounded and the per-window
/// counts sum exactly — no candidate is ever dropped), run the proven
/// adjacency over the candidates in chunks (each chunk's own length is always
/// a sufficient emit buffer), and return the adjacent pairs sorted by
/// `(pi, ni)` — the CPU rayon collect's order — so the walk's checkpoint is
/// bit-reproducible across the bridge. The exact i128 ray synthesis never
/// crosses: this delegate covers only the screen and the adjacency, both with
/// proven set semantics (the candidate/adjacent SETS are the contract).
///
/// The hologram convention, pinned: the kernels zero mask words `W-2` AND
/// `W-1` under `hasHolo` (the screen's popcount excision, the adj kernel's
/// zero-bit scan — two u64 words at every width) while the CPU oracle
/// ([`Pow2Mask::popcount_real`]) zeroes only the last word, where the
/// coprime-stride hologram rides. The two agree exactly when word `W-2`
/// carries no data bits, i.e. `m_base <= (W - 2) * 64`; the delegate asserts
/// that and refuses the cut honestly rather than mis-screen it. (The walked
/// regimes are clear: q8 runs `W=4`, `m_base=256`, no hologram; q12 runs
/// `W=16`, `m_base=576 <= 896` with the hologram on.)
#[derive(Debug, Clone)]
pub struct GpuScreenAdj {
    /// The regime switch: the GPU takes a cut when its pos x neg pair space
    /// reaches this many pairs (the trait's [`ScreenAdjDelegate::min_pairs`]).
    /// The measured crossover: the small pools ran CPU 0.01ms vs GPU 0.25ms+,
    /// so the default engages the GPU only on the giant pools.
    pub min_pairs: u128,
    /// The screen's window target: at most this many (pi, ni) pairs per
    /// dispatch, so the candidate emit buffer (window pairs x 16 bytes)
    /// stays bounded.
    pub screen_window_pairs: usize,
    /// The adjacency's chunk: at most this many candidates per dispatch, so
    /// the out buffer (chunk x 8 bytes) stays bounded.
    pub adj_chunk: usize,
}

impl Default for GpuScreenAdj {
    fn default() -> Self {
        Self {
            min_pairs: 100_000_000,
            screen_window_pairs: 32_000_000,
            adj_chunk: 16_000_000,
        }
    }
}

impl ScreenAdjDelegate for GpuScreenAdj {
    fn min_pairs(&self) -> u128 {
        self.min_pairs
    }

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
    ) -> Result<Vec<(u32, u32)>, String> {
        match words {
            2 => self.run::<2>(
                pos, neg, pos_ray_idx, neg_ray_idx, has_holo, max_union, pop_end, zero_bit32,
                rw_stride, m_base,
            ),
            4 => self.run::<4>(
                pos, neg, pos_ray_idx, neg_ray_idx, has_holo, max_union, pop_end, zero_bit32,
                rw_stride, m_base,
            ),
            8 => self.run::<8>(
                pos, neg, pos_ray_idx, neg_ray_idx, has_holo, max_union, pop_end, zero_bit32,
                rw_stride, m_base,
            ),
            16 => self.run::<16>(
                pos, neg, pos_ray_idx, neg_ray_idx, has_holo, max_union, pop_end, zero_bit32,
                rw_stride, m_base,
            ),
            32 => self.run::<32>(
                pos, neg, pos_ray_idx, neg_ray_idx, has_holo, max_union, pop_end, zero_bit32,
                rw_stride, m_base,
            ),
            64 => self.run::<64>(
                pos, neg, pos_ray_idx, neg_ray_idx, has_holo, max_union, pop_end, zero_bit32,
                rw_stride, m_base,
            ),
            w => Err(format!("no GPU pipeline for the mask width {w}")),
        }
    }
}

impl GpuScreenAdj {
    #[allow(clippy::too_many_arguments)]
    fn run<const W: usize>(
        &self,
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
    ) -> Result<Vec<(u32, u32)>, String> {
        // the hologram convention, asserted per cut: the kernels zero words
        // W-2 AND W-1 under hasHolo, the CPU oracle only word W-1 — sound iff
        // word W-2 carries no data bits
        if has_holo && m_base > (W - 2) * 64 {
            return Err(format!(
                "the GPU bridge's hologram convention zeroes mask words {} and {} under hasHolo, but m_base {m_base} puts data bits in word {} — refusing this cut rather than mis-screening it",
                W - 2,
                W - 1,
                (m_base - 1) / 64
            ));
        }
        if pos.is_empty() || neg.is_empty() {
            return Ok(Vec::new());
        }
        // the slices are exactly `W` u64s each (the DD's Pow2Mask rows,
        // widened): a flat copy into the const-width arrays the proven
        // dispatches take
        let mut pos_arr: Vec<[u64; W]> = Vec::with_capacity(pos.len());
        for r in pos {
            let mut a = [0u64; W];
            if r.len() != W {
                return Err(format!(
                    "the delegate's mask rows must be {W} u64s wide, got {}",
                    r.len()
                ));
            }
            a.copy_from_slice(r);
            pos_arr.push(a);
        }
        let mut neg_arr: Vec<[u64; W]> = Vec::with_capacity(neg.len());
        for r in neg {
            let mut a = [0u64; W];
            a.copy_from_slice(r);
            neg_arr.push(a);
        }
        let pos_i32: Vec<i32> = pos_ray_idx.iter().map(|&x| x as i32).collect();
        let neg_i32: Vec<i32> = neg_ray_idx.iter().map(|&x| x as i32).collect();
        let pop_i32: Vec<i32> = pop_end.iter().map(|&x| x as i32).collect();

        // 1. the screen, windowed over neg: each (pi, ni) thread emits at most
        //    one candidate, so a window's own pair count is always a
        //    sufficient emit buffer — the candidate set is exact, no slot cap
        //    ever truncates it
        let window_neg = (self.screen_window_pairs / pos.len().max(1))
            .clamp(1, neg.len().max(1));
        let (cands, _total) =
            screen_pairs_gpu_windowed(&pos_arr, &neg_arr, has_holo, max_union, window_neg)?;

        // 2. the adjacency, chunked: each candidate emits at most one output
        //    pair, so a chunk's own length is always a sufficient out buffer
        let mut pairs: Vec<(u32, u32)> = Vec::new();
        for chunk in cands.chunks(self.adj_chunk.max(1)) {
            let got = test_adj_gpu(
                &pos_arr,
                &neg_arr,
                &pos_i32,
                &neg_i32,
                &pop_i32,
                zero_bit32,
                rw_stride,
                chunk,
                m_base as u32,
                chunk.len() as u32,
            )?;
            pairs.extend(got);
        }

        // 3. the CPU collect's order: sorted by (pi, ni). The DD treats the
        //    pairs as a set, and the sort makes the pool's arrival order —
        //    and the whole walk's checkpoint — bit-reproducible across the
        //    bridge.
        pairs.sort_unstable();
        Ok(pairs)
    }
}

/// The GPU breeder: dispatch `breed_facets_z4` — the stochastic facet
/// generator, the predict side of predict-verify. Each thread breeds two
/// or three parent waves under random group elements with
/// destructive-interference weighting, and the survivors (the m-window,
/// the sharpness cap, the known-hash dedup) come back with their
/// metadata. Deterministic per thread: the RNG is seeded by `gid`, so a
/// CPU reimplementation with the same seed reproduces every output.
///
/// The buffers follow the reference contract: the parents as `i32` wave
/// streams (256 per parent), the known histogram hashes, the counter, the
/// wave output, the metadata, and the `uint4(num_parents, num_known,
/// max_out, seed_lo)` + `seed_hi` configuration.
pub fn breed_gpu(
    parents: &[i32], // num_parents * 256
    known_hashes: &[u64],
    seed: u64,
    attempts: u32,
    max_out: u32,
) -> Result<Vec<([i32; 256], u32, u32, u64)>, String> {
    if parents.len() % 256 != 0 {
        return Err("the parents must be 256-int waves".into());
    }
    let num_parents = (parents.len() / 256) as u32;
    let num_known = known_hashes.len() as u32;
    let cfg: [u32; 4] = [num_parents, num_known, max_out, seed as u32];
    let seed_hi = [(seed >> 32) as u32];

    // the cached context and the breeder's pipeline: the breed source is
    // the z4 scenario — no mask streams, no GALE defines, so it is
    // width-irrelevant and its pipeline rides the W=4 entry, compiled
    // once (it is byte-identical in every per-width library)
    let ctx = metal_context()?;
    let map = pipelines_for(4)?;
    let pipes = map.get(&4).expect("the width was just inserted");
    let queue = &ctx.queue;
    let pipeline = &pipes.pipeline_breed;
    let device = &ctx.device;

    let shared = MTLResourceOptions::from_bits_retain(0);
    unsafe fn u32_buf(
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
    unsafe fn u64_buf(
        device: &DeviceObj,
        bytes: &[u64],
        opts: MTLResourceOptions,
    ) -> Result<BufferObj, String> {
        unsafe {
            let ptr = NonNull::new(bytes.as_ptr() as *mut c_void)
                .ok_or_else(|| "a zero-length buffer refused a pointer".to_string())?;
            device
                .newBufferWithBytes_length_options(ptr, bytes.len() * 8, opts)
                .ok_or_else(|| "the buffer refused to be created".to_string())
        }
    }
    let par_buf = unsafe { i32_buf(&device, parents, shared)? };
    let kh_buf = unsafe { u64_buf(&device, known_hashes, shared)? };
    let count_buf = unsafe { u32_buf(&device, &[0u32; 1], shared)? };
    let out_waves = vec![0i32; max_out as usize * 256];
    let wave_buf = unsafe { i32_buf(&device, &out_waves, shared)? };
    let meta_u32 = vec![0u32; max_out as usize * 4];
    let meta_buf = unsafe { u32_buf(&device, &meta_u32, shared)? };
    let cfg_buf = unsafe { u32_buf(&device, &cfg, shared)? };
    let seed_buf = unsafe { u32_buf(&device, &seed_hi, shared)? };

    let cmd = queue
        .commandBuffer()
        .ok_or_else(|| "the command buffer refused to be created".to_string())?;
    let enc = cmd
        .computeCommandEncoder()
        .ok_or_else(|| "the encoder refused to be created".to_string())?;
    enc.setComputePipelineState(&pipeline);
    unsafe {
        enc.setBuffer_offset_atIndex(Some(&par_buf), 0, 0);
        enc.setBuffer_offset_atIndex(Some(&kh_buf), 0, 1);
        enc.setBuffer_offset_atIndex(Some(&count_buf), 0, 2);
        enc.setBuffer_offset_atIndex(Some(&wave_buf), 0, 3);
        enc.setBuffer_offset_atIndex(Some(&meta_buf), 0, 4);
        enc.setBuffer_offset_atIndex(Some(&cfg_buf), 0, 5);
        enc.setBuffer_offset_atIndex(Some(&seed_buf), 0, 6);
    }
    enc.dispatchThreads_threadsPerThreadgroup(
        MTLSize {
            width: (attempts as usize).max(1),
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
    let waves_ptr = unsafe { wave_buf.contents().as_ptr() as *const i32 };
    let meta_ptr = unsafe { meta_buf.contents().as_ptr() as *const (u32, u32, u32, u32) };
    let n = (count as usize).min(max_out as usize);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let m = unsafe { *meta_ptr.add(i) };
        let mut wave = [0i32; 256];
        for (v, slot) in wave.iter_mut().enumerate() {
            *slot = unsafe { *waves_ptr.add(i * 256 + v) };
        }
        let hash = (m.2 as u64) | ((m.3 as u64) << 32);
        out.push((wave, m.0, m.1, hash));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use maph::search::gale_metal::{pair_union_popcount, pair_union_popcount_w4};

    /// The rung-5 receipt: the A/B over the DD's REAL intermediate pools —
    /// the prefix-DD trick (the live set after j cuts = the prefix
    /// system's rays), the next real row as the cut, both engines, exact
    /// sets, and both timings.
    #[test]
    fn the_gpu_screen_matches_the_dd_on_real_intermediate_pools() {
        let reports = match super::screen_ab_sweep() {
            Ok(r) => r,
            Err(e) if e.contains("no Metal device") => {
                eprintln!("skipped: {e}");
                return;
            }
            Err(e) => panic!("the A/B sweep must run: {e}"),
        };
        assert!(reports.len() >= 5);
        for r in &reports {
            assert!(
                r.sets_equal,
                "({:?}) cut {}: the sets differ — {} candidates on the cpu",
                r.scenario, r.cut, r.candidates
            );
        }
    }

    /// The adjacency A/B over the same real state.
    #[test]
    fn the_gpu_adjacency_matches_the_dd_on_real_state() {
        let (adjacent, candidates) = match super::adjacency_ab(2, 2, 2, 2, 4) {
            Ok(v) => v,
            Err(e) if e.contains("no Metal device") => {
                eprintln!("skipped: {e}");
                return;
            }
            Err(e) => panic!("the adjacency A/B must run: {e}"),
        };
        println!(
            "adjacency A/B on (2,2,2,2) cut 4: {adjacent} adjacent of {candidates} candidates"
        );
    }

    /// The rung-4c receipt: the breeder executed on the real GPU, its
    /// outputs reproduced bit-for-bit by a CPU reimplementation of the
    /// kernel's own path — splitmix, the parent picks, the weights,
    /// sym_map, the wave, the gcd normalise, the filters, the hash.
    #[test]
    fn the_gpu_breeder_agrees_with_the_cpu() {
        // the kernel's helpers, spelled in Rust
        fn splitmix(state: &mut u64) -> u64 {
            *state = state.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = *state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^ (z >> 31)
        }
        const P24: [u8; 24] = [
            0xE4, 0xD8, 0xB4, 0x9C, 0x78, 0x6C, 0xE1, 0xD2, 0xB1, 0x93, 0x72, 0x63, 0xC6, 0xC9,
            0x8E, 0x87, 0x4E, 0x4B, 0x36, 0x39, 0x2E, 0x27, 0x1E, 0x1B,
        ];
        fn apply_perm4(perm_code: u32, val: u32) -> u32 {
            ((P24[(perm_code % 24) as usize] as u32) >> (val * 2)) & 3
        }
        fn sym_map(v: u32, pa0: u32, pa1: u32, pb0: u32, pb1: u32, flags: u32) -> u32 {
            let (mut a0, mut a1, mut b0, mut b1) =
                ((v >> 6) & 3, (v >> 4) & 3, (v >> 2) & 3, v & 3);
            if flags & 1 != 0 {
                core::mem::swap(&mut a0, &mut a1);
            }
            if flags & 2 != 0 {
                core::mem::swap(&mut b0, &mut b1);
            }
            if flags & 4 != 0 {
                let (t0, t1) = (a0, a1);
                a0 = b0;
                a1 = b1;
                b0 = t0;
                b1 = t1;
            }
            a0 = apply_perm4(pa0, a0);
            a1 = apply_perm4(pa1, a1);
            b0 = apply_perm4(pb0, b0);
            b1 = apply_perm4(pb1, b1);
            (a0 << 6) | (a1 << 4) | (b0 << 2) | b1
        }
        fn gcd_i32(mut a: i32, mut b: i32) -> i32 {
            while b != 0 {
                let t = a % b;
                a = b;
                b = t;
            }
            a
        }

        // the parents: four waves, each value 2 on its own disjoint
        // 64-vertex block and 1 elsewhere — the destructive combinations
        // cancel on the untouched vertices, landing the zero count in
        // the m-window
        let parents: Vec<i32> = (0..4u32)
            .flat_map(|p| (0..256u32).map(move |v| if (v / 64) == p { 2 } else { 1 }))
            .collect();
        let known_hashes: Vec<u64> = vec![0xDEAD_BEEF_DEAD_BEEF];
        let seed: u64 = 0x1234_5678_9ABC_DEF0;
        let attempts = 64u32;
        let num_parents = 4u64;

        // the CPU reimplementation, thread for thread
        let mut expected: Vec<([i32; 256], u32, u32, u64)> = Vec::new();
        for gid in 0..attempts as u64 {
            let mut rng = seed
                ^ gid
                    .wrapping_mul(0x9e3779b97f4a7c15)
                    .wrapping_add(0x517cc1b727220a95);
            let r1 = splitmix(&mut rng);
            let r2 = splitmix(&mut rng);
            let r3 = splitmix(&mut rng);
            let non_pos = num_parents - 1;
            let mut p_a = (r1 % non_pos) as u32;
            if p_a >= 15 {
                p_a += 1;
            }
            let mut p_b = ((r1 >> 16) % non_pos) as u32;
            if p_b >= 15 {
                p_b += 1;
            }
            let mut p_c = ((r1 >> 32) % non_pos) as u32;
            if p_c >= 15 {
                p_c += 1;
            }
            let three_way = ((r1 >> 48) & 1) == 0;
            const POS_W: [i32; 4] = [1, 1, 2, 3];
            const NEG_W: [i32; 4] = [-1, -1, -2, -3];
            let w_a = POS_W[((r1 >> 50) & 3) as usize];
            let w_b = if ((r1 >> 52) & 3) == 0 {
                POS_W[((r1 >> 54) & 3) as usize]
            } else {
                NEG_W[((r1 >> 54) & 3) as usize]
            };
            let w_c = if three_way {
                if ((r1 >> 56) & 1) == 0 {
                    NEG_W[((r1 >> 57) & 3) as usize]
                } else {
                    POS_W[((r1 >> 57) & 3) as usize]
                }
            } else {
                0
            };
            let (pa0, pa1) = ((r2 & 31) as u32, ((r2 >> 5) & 31) as u32);
            let (pb0, pb1) = (((r2 >> 10) & 31) as u32, ((r2 >> 15) & 31) as u32);
            let fl_b = ((r2 >> 20) & 7) as u32;
            let (qa0, qa1) = ((r3 & 31) as u32, ((r3 >> 5) & 31) as u32);
            let (qb0, qb1) = (((r3 >> 10) & 31) as u32, ((r3 >> 15) & 31) as u32);
            let fl_c = ((r3 >> 20) & 7) as u32;
            let (off_a, off_b, off_c) =
                (p_a as usize * 256, p_b as usize * 256, p_c as usize * 256);

            let mut wave = [0i32; 256];
            let (mut mn, mut mx) = (i32::MAX, i32::MIN);
            for v in 0..256usize {
                let mut val = w_a * parents[off_a + v]
                    + w_b * parents[off_b + sym_map(v as u32, pa0, pa1, pb0, pb1, fl_b) as usize];
                if three_way {
                    val +=
                        w_c * parents[off_c + sym_map(v as u32, qa0, qa1, qb0, qb1, fl_c) as usize];
                }
                wave[v] = val;
                mn = mn.min(val);
                mx = mx.max(val);
            }
            if mx - mn <= 0 {
                continue;
            }
            let mut g = 0i32;
            let mut hits = 0u32;
            for v in 0..256usize {
                let s = wave[v] - mn;
                wave[v] = s;
                if s == 0 {
                    hits += 1;
                } else {
                    g = gcd_i32(g, s);
                }
            }
            if !(48..=135).contains(&hits) || g <= 0 {
                continue;
            }
            let mut hist = [0u32; 16];
            let mut max_s = 0i32;
            for v in 0..256usize {
                let s = wave[v] / g;
                wave[v] = s;
                max_s = max_s.max(s);
                if (s as usize) < 16 {
                    hist[s as usize] += 1;
                }
            }
            if max_s >= 16 {
                continue;
            }
            let mut h: u64 = 14695981039346656037;
            for k in 0..16usize {
                if hist[k] > 0 {
                    h ^= k as u64;
                    h = h.wrapping_mul(1099511628211);
                    h ^= hist[k] as u64;
                    h = h.wrapping_mul(1099511628211);
                }
            }
            if known_hashes.contains(&h) {
                continue;
            }
            expected.push((wave, hits, max_s as u32, h));
        }
        assert!(
            !expected.is_empty(),
            "the fixture must breed survivors (got none — the patterns need adjusting)"
        );
        expected.sort_by(|a, b| (a.3, a.1, a.2, &a.0).cmp(&(b.3, b.1, b.2, &b.0)));

        let gpu = match super::breed_gpu(&parents, &known_hashes, seed, attempts, 64) {
            Ok(v) => v,
            Err(e) if e.contains("no Metal device") => {
                eprintln!("skipped: {e}");
                return;
            }
            Err(e) => panic!("the GPU breeder must dispatch: {e}"),
        };
        let mut gpu_sorted = gpu;
        gpu_sorted.sort_by(|a, b| (a.3, a.1, a.2, &a.0).cmp(&(b.3, b.1, b.2, &b.0)));
        assert_eq!(
            gpu_sorted.len(),
            expected.len(),
            "the survivor counts must match"
        );
        for (g, e) in gpu_sorted.iter().zip(expected.iter()) {
            assert_eq!(g.3, e.3, "the hash");
            assert_eq!(g.1, e.1, "the hits");
            assert_eq!(g.2, e.2, "the sharpness");
            assert_eq!(g.0, e.0, "the wave, value by value");
        }
    }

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
            Ok((v, _)) => v,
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

    /// The const-W pass receipt: the screen at the walked width (W=4, the
    /// regression) and the q12 width (W=16) against the const-generic CPU
    /// oracle (`pair_union_popcount::<W>`), over deterministic random
    /// sparse masks. The candidate sets compare as sets — the atomic
    /// order is nondeterministic per the dispatch contract — and the
    /// TOTAL passing-pair count must equal exactly. A hologram variant
    /// at W=16 exercises the excise path at the wide width: the DD's
    /// spare-word convention puts the data before word W-2 and the
    /// hologram rides the last word, so the kernel's zero of the last
    /// uint4 and the oracle's zero of the last word agree.
    #[test]
    fn the_gpu_screen_matches_the_generic_oracle_at_w4_and_w16() {
        fn run<const W: usize>(seed: u64, has_holo: bool) {
            // xorshift64*: std-only determinism
            let mut s = seed;
            let mut next = move || {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s
            };
            // sparse random masks: ~3 bits per word, so the pair unions
            // straddle the filter instead of uniformly failing it
            let bits_per_word = 3usize;
            let mut pool = |out: &mut Vec<[u64; W]>| {
                for _ in 0..64 {
                    let mut m = [0u64; W];
                    // with the hologram present the data stops before
                    // word W-2 (the spare-word convention: the kernel
                    // zeroes the whole last uint4 = words W-2 and W-1,
                    // so word W-2 must carry no data); the hologram
                    // word W-1 still gets random bits — both sides
                    // excise it
                    let data_words = if has_holo { W - 2 } else { W };
                    for w in m.iter_mut().take(data_words) {
                        for _ in 0..bits_per_word {
                            *w |= 1u64 << (next() % 64);
                        }
                    }
                    if has_holo {
                        for _ in 0..bits_per_word {
                            m[W - 1] |= 1u64 << (next() % 64);
                        }
                    }
                    out.push(m);
                }
            };
            let mut pos: Vec<[u64; W]> = Vec::new();
            let mut neg: Vec<[u64; W]> = Vec::new();
            pool(&mut pos);
            pool(&mut neg);

            let max_union = (6 * W) as u32;
            let holo_word = if has_holo { 1u64 } else { 0u64 };

            // the CPU oracle: the const-generic core
            let mut expected: Vec<(u32, u32, u32)> = Vec::new();
            for (pi, p) in pos.iter().enumerate() {
                for (ni, n) in neg.iter().enumerate() {
                    let pop = pair_union_popcount::<W>(p, n, holo_word);
                    if (pop as u32) <= max_union {
                        expected.push((pi as u32, ni as u32, pop as u32));
                    }
                }
            }
            expected.sort();
            assert!(
                !expected.is_empty(),
                "the W={W} fixture must screen candidates (got none — the density needs raising)"
            );

            let (gpu, total) = match super::screen_pairs_gpu(&pos, &neg, has_holo, max_union) {
                Ok(v) => v,
                Err(e) if e.contains("no Metal device") => {
                    eprintln!("skipped: {e}");
                    return;
                }
                Err(e) => panic!("the GPU screen must dispatch at W={W}: {e}"),
            };
            let mut gpu_sorted = gpu;
            gpu_sorted.sort();
            assert_eq!(
                gpu_sorted, expected,
                "the W={W} candidate sets must equal, as sets"
            );
            assert_eq!(
                total as usize,
                expected.len(),
                "the W={W} total passing-pair counts must equal, exactly"
            );
        }
        run::<4>(0x1234_5678_9ABC_DEF0, false);
        run::<16>(0x0FED_CBA9_8765_4321, false);
        run::<16>(0x5EED_F00D_1234_5678, true);
    }
}
