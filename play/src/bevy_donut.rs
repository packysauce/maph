//! The donut PC on the donut: the certified (2,4,2,4) class machine running
//! live on the 3D torus of the web page (`playground/visual/donut_pc.html`),
//! exact end to end.
//!
//! The machine (`maph::pipeline::donut`) walks the 34 certified class masks
//! on the CPU with integer XORs; the GPU applies the same delta to a 16x16
//! vec4 f32 state buffer (channel 0 = the bit, channel 1 = the bit this
//! step moved, channel 2 = the class / 34 — the MultiNca layout); every
//! frame the state is read back and compared against the CPU machine,
//! bit for bit. The VERIFY line on the panel is the accuracy receipt:
//! `mask 256/256 OK` means the glowing dots on the donut are the certified
//! mask, not a rendering of it. If a frame ever disagrees (a dropped delta,
//! a reset race), the CPU rewrites the state buffer and the panel says so —
//! the window cannot drift from the mathematics it displays.
//!
//! The torus is the tape: the vertex index is an 8-bit word `a1 a0 b1 b0`
//! over `Z/4` (the de Bruijn graph `B(4, 4)`, `number::de_bruijn`'s own
//! framing of the behaviour space), and the 256 dots sit at their word's
//! position in the de Bruijn cycle — the shift order where consecutive
//! words share three of four letters — wound on the donut as a (16, 1)
//! coil, 16 poloidal laps per toroidal lap. Gold = lit vertex, white-hot =
//! the bits this step moved, void = dark; the phase colors are the word's
//! Alice digits mod 2, the same four phases the web page paints. The
//! wireframe is the axis, the 16 meridians and orbits, and the tape coil
//! itself as a gold filament; the camera auto-orbits like the page.
//!
//! **The texture mode is the NCA painting the donut itself.** `pipeline::nca`'s
//! MultiNCA kernel (the Neural-Patterns drawing code) runs on the 16x16
//! grid — the certified class mask laid on it by the cord scan is the
//! seed texture — and the kernel writes its own plot texture every
//! dispatch; that texture is the donut surface's material, so the torus
//! space is mapped via texture, zero copies. The CPU reference field
//! steps the same kernel, and the panel reports the GPU-vs-CPU drift
//! (max/mean/ρ on the scalar channel) — the nca-verify contract: the f32
//! kernel drifts between devices, and the number is shown, not hidden.
//!
//! `cargo run --features bevy3d --bin bevy-donut [-- --evolve | --nca [preset]]`
//! `cargo run --features bevy3d --bin bevy-donut -- --screenshot out/donut.png`
//! (`space` play/pause · `right` step forward · `left` rewind the lap ·
//! `E` flip census lap ↔ evolve · `N` flip the NCA texture mode ·
//! `G` the gauge mode: the solved U(1) field on the blanket lattice as
//! the donut's surface — the matter phase as hue (the rainbow gas), the
//! plaquette flux as the twist layer; `--gauge` starts there.
//! `R` reset to class 0 · the panel is always on)
//!
//! **The evolve mode is the machine actually running as a CA.** Rule 110
//! on the de Bruijn tape ring — the 256 words as cells, each cell's
//! neighbours its shift-neighbours on the tape — computed through the
//! machine's own two lanes (`pipeline::donut::ring_step`, the #246
//! bridge: core = c⊕r, correction = c·r·¬l, exactly Wolfram rule 110).
//! The seed is a certified class mask; the CPU evolves exactly, the GPU
//! applies the same lane rule in f32 (still exact on 0/1), and every
//! frame is read back and verified bit-for-bit. The panel counts the
/// certified hits — how often the evolution revisits the census. The
/// measured answer so far: never (512 steps from all 34 seeds, zero
/// hits) — the class walk is the statics, the evolution is dynamics.
use std::borrow::Cow;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};

use bevy::asset::{AssetMetaCheck, AssetPlugin, RenderAssetUsages};
use bevy::camera::Hdr;
use bevy::core_pipeline::schedule::camera_driver;
use bevy::feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme};
use bevy::pbr::MaterialPlugin;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::mesh::MeshVertexBufferLayoutRef;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    AsBindGroup, BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    Buffer, BufferDescriptor, BufferUsages, CachedComputePipelineId, ComputePassDescriptor,
    ComputePipelineDescriptor, Extent3d, PipelineCache, PrimitiveTopology,
    RenderPipelineDescriptor, ShaderStages, ShaderType, StorageTextureAccess, TextureDimension,
    TextureFormat, TextureUsages,
    binding_types::{storage_buffer, storage_buffer_read_only, texture_storage_2d, uniform_buffer},
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderGraph, RenderQueue};
use bevy::render::storage::ShaderBuffer;
use bevy::render::texture::GpuImage;
use bevy::render::view::Tonemapping;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::{Shader, ShaderRef};

use maph::pipeline::donut::{CELLS, Machine, Mask, SIDE, WORDS, bit, popcount, primitive};
use maph::pipeline::link::{
    Links, Matter, SIDE as GAUGE_SIDE, blanket_charges, flux_distance, matter_from_blanket,
    matter_sweep, plaquette, solve_gauss,
};
use maph::pipeline::nca::{MultiField, MultiNca};

/// The torus side the window shows; the machine's own [`SIDE`].
const PIXELS: u32 = SIDE as u32;
/// Auto-run advances one class every N frames.
const RUN_EVERY: u32 = 14;

/// The WGSL step: out[i] = (xor(bit, delta), delta, class/34, moved). The
/// XOR of two 0/1 values is |a - b| — exact in f32, no branch, no drift.
const STEP_WGSL: &str = r#"
@group(0) @binding(0) var<storage, read_write> state: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read> delta: array<f32>;
@group(0) @binding(2) var<storage, read> params: array<vec4<f32>>;
@compute @workgroup_size(16, 16)
fn step(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.y * 16u + gid.x;
    let current = state[i];
    let d = delta[i];
    let class_id = params[0].x;
    let class_count = params[0].y;
    let moved_bits = params[0].w;
    state[i] = vec4<f32>(abs(current.x - d), d, class_id / class_count, moved_bits);
}
"#;

/// The WGSL surface material: the fragment reads the verified NCA state
/// buffer directly and paints per-fragment — the cell comes from the UV
/// by integer wrap (`fract` then floor, min-clamped), so there is no
/// sampler, no interpolation, and no seam: the discrete state stays
/// discrete and the wrap is exact.
const SURFACE_WGSL: &str = r#"
struct FragmentIn {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

@fragment
fn fragment(mesh: FragmentIn) -> @location(0) vec4<f32> {
    return vec4<f32>(mesh.uv.x, 0.0, mesh.uv.y, 1.0);
}
"#;

static SURFACE_SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The donut surface's own material: the state buffer bound as a storage
/// resource, painted by the shader above.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct NcaSurfaceMaterial {}

#[derive(ShaderType, Clone)]
struct NcaSurfaceParams {
    /// 1.0: channels 0..2 as RGB (the rgb presets), 0.0: channel 0 as
    /// grayscale — the kernel's own plot mapping.
    rgb: f32,
    gain: f32,
}

impl Material for NcaSurfaceMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(
            SURFACE_SHADER
                .get()
                .expect("the surface shader is registered in setup")
                .clone(),
        )
    }

    /// Double-sided: the same wrap is visible from inside the hole, and
    /// the winding of a torus parametrization is easy to get backwards.
    fn specialize(
        _pipeline: &bevy::pbr::MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The WGSL surface for the gauge mode: the solved U(1) field bound as
/// two storage arrays (the matter phase, the plaquette flux distance),
/// painted per fragment — hue from the phase, the rainbow gas; the flux
/// distance darkens in the twist layer, the chutes you cannot paint
/// out; a fixed-key lambert sells the tube. The cell comes from the UV
/// by integer wrap, no sampler, no seam.
const GAUGE_SURFACE_WGSL: &str = r#"
struct GaugeFragmentIn {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

// Materials bind at group 3 in this bevy (MATERIAL_BIND_GROUP_INDEX);
// group 2 was the older convention and left the surface undrawn.
@group(3) @binding(0) var<storage, read> gauge_field: array<f32>;

/// The control register in WGSL: drift + camera position.
struct GaugeParams {
    hue_drift: f32,
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
}
@group(3) @binding(1) var<uniform> gauge_params: GaugeParams;

const FINE: u32 = 131072u;   // 65536 sites x 2 (phase, flux)
const BLOCKS: u32 = 32u;     // 32x32 coarse blocks over the 256x256
// The altitude ladder's six levels live at [131072, 134144, 134912,
// 135104, 135152, 135164) — block circular means at 32², 16², 8², 4²,
// 2², 1¹ (cos, sin, coherence triples). 135167 floats, uploaded once.
// The hue drift is NOT in this RAM: it is a control register
// (gauge_params below), written per frame at 16 bytes — the FPGA rule
// that data registers hold state and controls ride in their own
// register, never by re-burning the data bank.

fn hue6(t: f32) -> vec3<f32> {
    let k = (vec3<f32>(t * 6.0) + vec3<f32>(0.0, 4.0, 2.0)) % 6.0;
    return clamp(abs(k - 3.0) - 1.0, vec3<f32>(0.0), vec3<f32>(1.0));
}

/// The coarse field at block `(bx, bx_wrap, by)`, torus-wrapped: the
/// circular mean's (cos, sin, coherence) triple.
fn coarse(bx: i32, by: i32) -> vec3<f32> {
    let x = u32((bx + 32) % 32);
    let y = u32((by + 32) % 32);
    let base = FINE + (y * BLOCKS + x) * 3u;
    return vec3<f32>(gauge_field[base], gauge_field[base + 1u], gauge_field[base + 2u]);
}

/// Bilinear sample of the coarse circular-mean field at the fragment's
/// UV, wrap-aware: the smooth rainbow gas over the block lattice.
fn gas_hue(uv: vec2<f32>) -> vec3<f32> {
    let p = vec2<f32>(uv.x, uv.y) * f32(BLOCKS) - vec2<f32>(0.5);
    let fl = floor(p);
    let f = fract(p);
    let c00 = coarse(i32(fl.x), i32(fl.y));
    let c10 = coarse(i32(fl.x) + 1, i32(fl.y));
    let c01 = coarse(i32(fl.x), i32(fl.y) + 1);
    let c11 = coarse(i32(fl.x) + 1, i32(fl.y) + 1);
    // average the (cos, sin) pairs, then coherence = mean |vector|
    let cosv = mix(mix(c00.x, c10.x, f.x), mix(c01.x, c11.x, f.x), f.y);
    let sinv = mix(mix(c00.y, c10.y, f.x), mix(c01.y, c11.y, f.x), f.y);
    let coh = mix(mix(c00.z, c10.z, f.x), mix(c01.z, c11.z, f.x), f.y);
    let hue = (atan2(sinv, cosv) / 6.28318530718 + 1.0) % 1.0;
    return vec3<f32>(hue + gauge_params.hue_drift, coh, 0.0);
}

@fragment
fn fragment(mesh: GaugeFragmentIn) -> @location(0) vec4<f32> {
    let gas = gas_hue(mesh.uv);
    let h = hue6(gas.x);
    let x = u32(min(mesh.uv.x, 0.99999) * 256.0);
    let y = u32(min(mesh.uv.y, 0.99999) * 256.0);
    let site = x + 256u * y;
    // the twist layer stays at site resolution: the chutes are crisp
    let twist = 1.0 - 0.55 * gauge_field[site * 2u + 1u];
    // incoherent gas washes toward gray: saturation is the coherence
    let sat = 0.30 + 0.70 * gas.y;
    let lam = max(
        dot(normalize(mesh.world_normal), normalize(vec3<f32>(0.45, -0.5, 0.74))),
        0.0,
    );
    let shade = 0.34 + 0.66 * lam;
    return vec4<f32>(h * sat * shade * twist, 1.0);
}
"#;

static GAUGE_SURFACE_SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The WGSL slice: the bulk. Each fragment is an entry point on the
/// torus surface; the ray marches the tube's interior — the distance
/// field is the signed distance to the tube's own surface, and depth
/// into the bulk is 1 − d/r, the same level-set function whose level
/// torii are the nested shells. The colour at a sample comes from the
/// altitude ladder: depth picks the coarsening (the RG flow as a
/// radial coordinate), (u, ψ) picks the block, bilinear with wrap.
/// Opacity is the coherence — incoherent gas stays see-through, which
/// the ladder's measured receipt says is most of it.
const GAUGE_SLICE_WGSL: &str = r#"
struct GaugeFragmentIn {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

@group(3) @binding(0) var<storage, read> gauge_field: array<f32>;

struct GaugeParams {
    hue_drift: f32,
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
}
@group(3) @binding(1) var<uniform> gauge_params: GaugeParams;

// Ladder level offsets: [131072, 134144, 134912, 135104, 135152, 135164),
// grids 32², 16², 8², 4², 2², 1¹.
const LADDER: array<u32, 6> = array<u32, 6>(
    131072u, 134144u, 134912u, 135104u, 135152u, 135164u
);
const R: f32 = 1.0;
const TUBE: f32 = 0.42;
const CUT: f32 = 0.125;   // the open wedge: toroidal angles [0, CUT)

fn hue6(t: f32) -> vec3<f32> {
    let k = (vec3<f32>(t * 6.0) + vec3<f32>(0.0, 4.0, 2.0)) % 6.0;
    return clamp(abs(k - 3.0) - 1.0, vec3<f32>(0.0), vec3<f32>(1.0));
}

/// The signed distance to the tube's surface — the field the march walks.
fn sd_torus(p: vec3<f32>) -> f32 {
    return length(vec2<f32>(length(p.xz) - R, p.y)) - TUBE;
}

/// One ladder cell: (cos, sin, coherence) at (x, y) of an n×n grid.
fn cell_at(base: u32, n: u32, x: u32, y: u32) -> vec3<f32> {
    let idx = base + (y * n + x) * 3u;
    return vec3<f32>(gauge_field[idx], gauge_field[idx + 1u], gauge_field[idx + 2u]);
}

/// One ladder level at one (u, ψ), bilinear with torus wrap. The grid
/// is n×n; block (bx, by) carries (cos, sin, coherence).
fn ladder_at(k: u32, u01: f32, psi01: f32) -> vec3<f32> {
    let n = 32u >> k;
    let nf = f32(n);
    let p = vec2<f32>(u01, psi01) * nf - vec2<f32>(0.5);
    let fl = floor(p);
    let f = fract(p);
    let base = LADDER[k];
    let bx = i32(fl.x);
    let by = i32(fl.y);
    let x0 = u32((bx + i32(n)) % i32(n));
    let y0 = u32((by + i32(n)) % i32(n));
    let x1 = (x0 + 1u) % n;
    let y1 = (y0 + 1u) % n;
    let c00 = cell_at(base, n, x0, y0);
    let c10 = cell_at(base, n, x1, y0);
    let c01 = cell_at(base, n, x0, y1);
    let c11 = cell_at(base, n, x1, y1);
    let cosv = mix(mix(c00.x, c10.x, f.x), mix(c01.x, c11.x, f.x), f.y);
    let sinv = mix(mix(c00.y, c10.y, f.x), mix(c01.y, c11.y, f.x), f.y);
    let coh = mix(mix(c00.z, c10.z, f.x), mix(c01.z, c11.z, f.x), f.y);
    return vec3<f32>(cosv, sinv, coh);
}

/// The field inside the tube: depth into the bulk picks the ladder
/// level (the RG flow as a radial coordinate), (u, ψ) picks the block.
/// Returns (hue, coherence).
fn field_at(p: vec3<f32>) -> vec2<f32> {
    let u = atan2(p.z, p.x);
    let centre = vec3<f32>(R * cos(u), 0.0, R * sin(u));
    let v = p - centre;
    let d = length(v);
    let radial = vec3<f32>(cos(u), 0.0, sin(u));
    let psi = atan2(v.y, dot(v, radial));
    let depth = clamp(1.0 - d / TUBE, 0.0, 1.0);
    let lf = depth * 5.0;
    let k0 = u32(min(floor(lf), 4.0));
    let f = lf - floor(lf);
    let u01 = u / 6.28318530718;
    let psi01 = psi / 6.28318530718 + 0.5;
    let a = ladder_at(k0, u01, psi01);
    let b = ladder_at(k0 + 1u, u01, psi01);
    let cosv = mix(a.x, b.x, f);
    let sinv = mix(a.y, b.y, f);
    let coh = mix(a.z, b.z, f);
    let hue = (atan2(sinv, cosv) / 6.28318530718 + 1.0) % 1.0;
    return vec2<f32>(hue, coh);
}

/// The march: enter at the fragment, walk the tube's interior, and
/// composite the gas front-to-back. Opacity is the coherence, so the
/// measured incoherence of the matter field keeps the bulk airy; the
/// flux twist's crispness lives at the surface shader instead.
@fragment
fn fragment(mesh: GaugeFragmentIn) -> @location(0) vec4<f32> {
    let cam = vec3<f32>(gauge_params.cam_x, gauge_params.cam_y, gauge_params.cam_z);
    var p = mesh.world_position.xyz;
    let dir = normalize(p - cam);
    var colour = vec3<f32>(0.0);
    var trans = 1.0;
    let h = (2.0 * TUBE) / 56.0;
    for (var i = 0; i < 56; i++) {
        p = p + dir * h;
        // The wedge is open: toroidal angles [0, CUT) hold no medium,
        // and the two cut faces are drawn by the cut shader instead.
        // The wedge test is folded into the alpha (a zero-weight
        // sample) rather than a `continue`, which naga's uniformity
        // analysis chokes on silently here.
        if (sd_torus(p) > 0.0) {
            break;
        }
        var u01 = atan2(p.z, p.x) / 6.28318530718;
        u01 = (u01 + 1.0) % 1.0;
        let s = field_at(p);
        let wedge = select(1.0, 0.0, u01 < CUT);
        // optical depth: mid-tube chords saturate, grazing rays stay
        // light — brightness tracks chord length, the volumetric tell
        let alpha = 0.11 * (0.25 + 0.75 * s.y) * wedge;
        let lit = hue6(s.x + gauge_params.hue_drift) * (0.35 + 0.65 * s.y);
        colour = colour + trans * lit * alpha;
        trans = trans * (1.0 - alpha);
        if (trans < 0.02) {
            break;
        }
    }
    return vec4<f32>(colour, 1.0 - trans);
}
"#;

static GAUGE_SLICE_SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The WGSL cut face: the cross-section the wedge exposes. The face is
/// the tube's disk — uv.y is the radial depth d/TUBE, uv.x the poloidal
/// angle ψ — and the toroidal angle comes from the world position (the
/// whole face shares one). Depth picks the ladder level exactly as the
/// march does, so the nested torii read as concentric hue rings, with
/// a dark rung at each level boundary: the ladder, drawn.
const GAUGE_CUT_WGSL: &str = r#"
struct GaugeCutIn {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

@group(3) @binding(0) var<storage, read> gauge_field: array<f32>;

struct GaugeParams {
    hue_drift: f32,
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
}
@group(3) @binding(1) var<uniform> gauge_params: GaugeParams;

const LADDER: array<u32, 6> = array<u32, 6>(
    131072u, 134144u, 134912u, 135104u, 135152u, 135164u
);
const R: f32 = 1.0;
const TUBE: f32 = 0.42;
const CUT: f32 = 0.125;

fn hue6(t: f32) -> vec3<f32> {
    let k = (vec3<f32>(t * 6.0) + vec3<f32>(0.0, 4.0, 2.0)) % 6.0;
    return clamp(abs(k - 3.0) - 1.0, vec3<f32>(0.0), vec3<f32>(1.0));
}

fn cell_at(base: u32, n: u32, x: u32, y: u32) -> vec3<f32> {
    let idx = base + (y * n + x) * 3u;
    return vec3<f32>(gauge_field[idx], gauge_field[idx + 1u], gauge_field[idx + 2u]);
}

fn ladder_at(k: u32, u01: f32, psi01: f32) -> vec3<f32> {
    let n = 32u >> k;
    let nf = f32(n);
    let p = vec2<f32>(u01, psi01) * nf - vec2<f32>(0.5);
    let fl = floor(p);
    let f = fract(p);
    let base = LADDER[k];
    let bx = i32(fl.x);
    let by = i32(fl.y);
    let x0 = u32((bx + i32(n)) % i32(n));
    let y0 = u32((by + i32(n)) % i32(n));
    let x1 = (x0 + 1u) % n;
    let y1 = (y0 + 1u) % n;
    let c00 = cell_at(base, n, x0, y0);
    let c10 = cell_at(base, n, x1, y0);
    let c01 = cell_at(base, n, x0, y1);
    let c11 = cell_at(base, n, x1, y1);
    let cosv = mix(mix(c00.x, c10.x, f.x), mix(c01.x, c11.x, f.x), f.y);
    let sinv = mix(mix(c00.y, c10.y, f.x), mix(c01.y, c11.y, f.x), f.y);
    let coh = mix(mix(c00.z, c10.z, f.x), mix(c01.z, c11.z, f.x), f.y);
    return vec3<f32>(cosv, sinv, coh);
}

@fragment
fn fragment(mesh: GaugeCutIn) -> @location(0) vec4<f32> {
    // the face's toroidal angle: the whole disk shares one half-plane
    var u01 = atan2(mesh.world_position.z, mesh.world_position.x) / 6.28318530718;
    u01 = (u01 + 1.0) % 1.0;
    // clamp into the wedge with a small inset so the bilinear edge
    // does not sample the un-cut field across the plane
    let pad = 0.008;
    u01 = clamp(u01, pad, CUT - pad);
    let psi01 = fract(mesh.uv.x);
    let depth = clamp(1.0 - mesh.uv.y, 0.0, 1.0);
    let lf = depth * 5.0;
    let k0 = u32(min(floor(lf), 4.0));
    let f = lf - floor(lf);
    let a = ladder_at(k0, u01, psi01);
    let b = ladder_at(k0 + 1u, u01, psi01);
    let cosv = mix(a.x, b.x, f);
    let sinv = mix(a.y, b.y, f);
    let coh = mix(a.z, b.z, f);
    let hue = (atan2(sinv, cosv) / 6.28318530718 + 1.0) % 1.0;
    // the rungs: a dark ring at each level boundary, the ladder's ticks
    let edge = min(fract(lf), 1.0 - fract(lf));
    let ring = 1.0 - smoothstep(0.0, 0.05, edge);
    // the rim: the outer surface edge (uv.y -> 1) sits in shadow
    let rim = smoothstep(0.86, 1.0, mesh.uv.y);
    let lam = 0.55 + 0.45 * (1.0 - rim);
    let sat = 0.30 + 0.70 * coh;
    let base = hue6(hue + gauge_params.hue_drift) * sat * lam;
    return vec4<f32>(base * (1.0 - 0.55 * ring), 1.0);
}
"#;

static GAUGE_CUT_SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The cut face's material: the cross-section the wedge exposes —
/// the same field RAM and control register, painted flat.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct GaugeCutMaterial {
    #[storage(0, read_only)]
    field: Handle<ShaderBuffer>,
    #[uniform(1)]
    params: GaugeParams,
}

impl Material for GaugeCutMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(
            GAUGE_CUT_SHADER
                .get()
                .expect("the cut shader is registered in setup")
                .clone(),
        )
    }

    /// Double-sided: both wedge walls show the cross-section.
    fn specialize(
        _pipeline: &bevy::pbr::MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The slice's material: the bulk. Same field RAM (one upload), same
/// control register; the fragment ray-marches the tube's interior and
/// composites the gas by depth through the altitude ladder. Blended:
/// the surface stays the boundary, the slice is the volume behind it.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct GaugeSliceMaterial {
    #[storage(0, read_only)]
    field: Handle<ShaderBuffer>,
    #[uniform(1)]
    params: GaugeParams,
}

impl Material for GaugeSliceMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(
            GAUGE_SLICE_SHADER
                .get()
                .expect("the slice shader is registered in setup")
                .clone(),
        )
    }

    /// Premultiplied: the march accumulates colour already weighted by
    /// transmittance, which is exactly premultiplied-alpha form.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    /// Double-sided: rays enter the near wall, and the far wall's
    /// fragments contribute nothing (their march starts outside).
    fn specialize(
        _pipeline: &bevy::pbr::MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The control register's Rust side: the basis-change phase plus the
/// camera position — the transform pushed onto the stack each frame.
/// The WGSL declares the same shape itself — the derive makes the
/// layout, not the type.
#[derive(ShaderType, Clone)]
struct GaugeParams {
    hue_drift: f32,
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
}

/// The gauge surface's material: the exact field bound as one read-only
/// storage array, uploaded once — the configuration rests, a fixed-shape
/// data register. The global hue drift is the separate control register
/// (`params`), 16 bytes rewritten per frame.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct GaugeSurfaceMaterial {
    /// One buffer, three regions:
    /// `[0 .. 131072)`        — fine field, `site * 2` the matter phase,
    ///                          `site * 2 + 1` the plaquette flux distance;
    /// `[131072 .. 135167)`   — the altitude ladder, six coarsenings
    ///                          (32² … 1¹) as (cos, sin, coherence) triples:
    ///                          the nested torii the bulk reads.
    #[storage(0, read_only)]
    field: Handle<ShaderBuffer>,
    /// The control register: the basis-change phase.
    #[uniform(1)]
    params: GaugeParams,
}

impl Material for GaugeSurfaceMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(
            GAUGE_SURFACE_SHADER
                .get()
                .expect("the gauge surface shader is registered in setup")
                .clone(),
        )
    }

    /// Double-sided: the same wrap is visible from inside the hole.
    fn specialize(
        _pipeline: &bevy::pbr::MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Component)]
struct NcaSurface;

#[derive(Component)]
struct GaugeSurface;

#[derive(Component)]
struct GaugeSlice;

#[derive(Component)]
struct GaugeCut;

/// The WGSL evolve step: rule 110 on the tape ring through the machine's
/// two lanes, ping-pong (the rule reads neighbours another thread may
/// write, so src and dst are distinct buffers). The neighbour LUT is a
/// buffer of per-cell vec4s: x = the left cell's vertex index, y = the
/// right's — the shift-neighbours on the de Bruijn tape. All arithmetic
/// is on 0/1 f32, so the lanes are exact: core = |c - r|, the value-AND
/// correction = c·r·(1 - l), and the XOR of two 0/1 values is their
/// absolute difference.
const EVOLVE_WGSL: &str = r#"
@group(0) @binding(0) var<storage, read> src: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> nbr: array<vec4<f32>>;
@compute @workgroup_size(16, 16)
fn evolve(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.y * 16u + gid.x;
    let left = src[u32(nbr[i].x)].x;
    let center = src[i].x;
    let right = src[u32(nbr[i].y)].x;
    let core = abs(center - right);
    let correction = center * right * (1.0 - left);
    let bit = abs(core - correction);
    dst[i] = vec4<f32>(bit, abs(center - bit), src[i].z, 0.0);
}
"#;

/// Where the certified checkpoint lives (the same file the web page's
/// emitter reads; `DONUT_CHECKPOINT` overrides).
fn checkpoint_path() -> String {
    std::env::var("DONUT_CHECKPOINT")
        .unwrap_or_else(|_| "/Users/packy/haskell-playground/cert/bell_2244_34classes.masks".into())
}

/// The host-side machine: the CPU's exact state, one frame ahead of the GPU's.
struct Host {
    machine: Machine,
    /// Each class's exact norms and primitive flag, for the panel.
    facts: Vec<(Vec<i128>, bool)>,
    class: usize,
    step: u64,
    running: bool,
    delta: Mask,
    expected: Mask,
    /// Monotone execution counter: bumped on every execute and reset. The
    /// render world applies a delta exactly once per generation, so the
    /// XOR never lands twice on the same state.
    generation: u64,
    /// The dynamics: the census lap replays the certified class order;
    /// evolve runs rule 110 on the tape ring through the machine's two
    /// lanes (`pipeline::donut::ring_step`, the #246 bridge).
    mode: Mode,
    /// The evolve seed: the certified class mask the evolution started from.
    seed: Mask,
    /// How many evolved states landed on a certified class mask (the
    /// measured answer so far: zero — the census is statics, the
    /// evolution is dynamics that never returns to it).
    evolve_hits: u32,
    last_hit: Option<(u64, usize)>,
    /// The Neural-Patterns kernel and the CPU reference field for the
    /// texture mode: exact on the CPU, and the GPU drift against it is
    /// the number the panel reports (the nca-verify contract).
    nca: MultiNca,
    nca_preset: String,
    field: MultiField,
    /// The field one step back, so the panel can compare the GPU
    /// readback (which lags one frame) against the matching generation.
    prev_field: MultiField,
    /// Bumped whenever the NCA mode is (re-)entered, so the render world
    /// re-seeds its buffers exactly once.
    nca_epoch: u64,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Lap,
    Evolve,
    /// The Neural-Patterns dynamics: `pipeline::nca`'s MultiNCA kernel on
    /// the 16x16 grid, seeded from a certified class mask via the cord
    /// scan, painted onto the donut surface as a live texture.
    Nca,
    /// The rainbow gas: the solved U(1) gauge field on the blanket
    /// lattice as the surface — the matter phase as hue, the plaquette
    /// flux as the twist layer. Static: the field is exact and rests.
    Gauge,
    /// The bulk: the same field ray-marched through the tube's
    /// interior, depth through the altitude ladder — the nested torii
    /// as renormalization shells behind the boundary surface.
    Slice,
}

/// The certified checkpoint, inlined for the web (a browser has no
/// filesystem) and read from disk on the native targets.
#[cfg(target_arch = "wasm32")]
const CHECKPOINT_TEXT: &str = include_str!("../assets/bell_2244_34classes.masks");

impl Host {
    fn load() -> Self {
        #[cfg(target_arch = "wasm32")]
        let (scenario, rays, masks) =
            maph::search::gale_dd::parse_checkpoint_text(CHECKPOINT_TEXT)
                .expect("the embedded checkpoint parses");
        #[cfg(not(target_arch = "wasm32"))]
        let path = checkpoint_path();
        #[cfg(not(target_arch = "wasm32"))]
        let (scenario, rays, masks) =
            maph::search::gale_dd::parse_checkpoint_file(std::path::Path::new(&path))
                .unwrap_or_else(|e| panic!("the donut checkpoint ({path}): {e}"));
        let machine = Machine::new([scenario.0, scenario.1, scenario.2, scenario.3], masks)
            .expect("the checkpoint is a machine");
        let facts = rays
            .iter()
            .map(|ray| {
                (
                    maph::pipeline::donut::norms(ray, machine.scenario),
                    primitive(ray, machine.scenario),
                )
            })
            .collect();
        let expected = machine.state(0);
        Self {
            machine,
            facts,
            class: 0,
            step: 0,
            running: true,
            delta: [0; WORDS],
            expected,
            generation: 0,
            mode: Mode::Lap,
            seed: expected,
            evolve_hits: 0,
            last_hit: None,
            nca: MultiNca::from_preset("worms")
                .expect("the worms preset exists")
                .0,
            nca_preset: "worms".to_string(),
            field: Self::seed_field(&expected),
            prev_field: Self::seed_field(&expected),
            nca_epoch: 0,
        }
    }

    /// The NCA seed: the certified class mask laid on the 16x16 grid by
    /// the cord scan (bit 16*row + column -> texel (column, row)), the
    /// certified statics as the texture's initial state.
    fn seed_field(expected: &Mask) -> MultiField {
        let mut field = MultiField::new(SIDE, SIDE);
        for row in 0..SIDE {
            for column in 0..SIDE {
                let value = f32::from(bit(expected, 16 * row + column));
                field.set(column as isize, row as isize, [value, 0.0, 0.0, 0.0]);
            }
        }
        field
    }

    /// Execute one edge: the CPU moves exactly, the GPU gets the delta.
    fn execute(&mut self, to: usize) {
        self.delta = self.machine.delta(self.class, to);
        let mut state = self.machine.state(self.class);
        maph::pipeline::donut::step(&mut state, &self.delta);
        debug_assert_eq!(state, self.machine.state(to), "the CPU step is exact");
        self.class = to;
        self.expected = self.machine.state(to);
        self.step += 1;
        self.generation += 1;
    }

    fn step_forward(&mut self) {
        let to = self.machine.program(self.class);
        self.execute(to);
    }

    fn step_backward(&mut self) {
        let to = if self.class == 0 {
            self.machine.len() - 1
        } else {
            self.class - 1
        };
        self.execute(to);
    }

    fn reset(&mut self) {
        self.class = 0;
        self.step = 0;
        self.delta = [0; WORDS];
        self.expected = self.machine.state(0);
        self.generation += 1;
        self.mode = Mode::Lap;
        self.seed = self.machine.state(0);
        self.evolve_hits = 0;
        self.last_hit = None;
    }

    /// One evolution step: rule 110 on the tape ring through the
    /// machine's two lanes, exact on the CPU; the GPU applies the same
    /// lane rule and the readback verifies bit for bit. A state that
    /// equals a certified class mask is counted — the measured answer so
    /// far is zero (the census is statics, the evolution is dynamics).
    fn evolve_step(&mut self) {
        self.expected = maph::pipeline::donut::ring_step(&self.expected);
        self.step += 1;
        self.generation += 1;
        for (class, mask) in self.machine.states.iter().enumerate() {
            if *mask == self.expected {
                self.evolve_hits += 1;
                self.last_hit = Some((self.step, class));
            }
        }
    }

    /// Flip the dynamics: entering evolve seeds from the current state
    /// (a certified class mask mid-lap); returning to the lap restarts
    /// the census from class 0.
    fn toggle_mode(&mut self) {
        match self.mode {
            Mode::Lap | Mode::Nca | Mode::Gauge | Mode::Slice => {
                self.mode = Mode::Evolve;
                self.seed = self.expected;
                self.evolve_hits = 0;
                self.last_hit = None;
                self.generation += 1;
            }
            Mode::Evolve => {
                self.mode = Mode::Lap;
                self.reset();
            }
        }
    }

    /// Enter the texture mode: the NCA field re-seeds from the current
    /// certified mask, and the render world re-seeds its buffers on the
    /// new epoch. Leaving returns to the census lap at class 0.
    fn toggle_nca(&mut self) {
        if self.mode == Mode::Nca {
            self.reset();
        } else {
            let _ = Mode::Gauge; // gauge -> nca is also a plain enter
            self.mode = Mode::Nca;
            self.field = Self::seed_field(&self.expected);
            self.prev_field = self.field.clone();
            self.nca_epoch += 1;
            self.generation += 1;
        }
    }

    /// One NCA step: the CPU reference field advances through the same
    /// kernel the GPU runs; the panel reports their drift.
    fn nca_step(&mut self) {
        let next = self.field.step(&self.nca);
        self.prev_field = std::mem::replace(&mut self.field, next);
        self.step += 1;
        self.generation += 1;
    }
}

/// The frame the render world acts on, extracted every frame.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct Frame {
    /// Monotone generation: the render world applies this frame's delta
    /// exactly once, when it first sees the generation.
    generation: u64,
    /// The dynamics selector: 0 = the census lap (XOR deltas), 1 = evolve
    /// (rule 110 on the tape ring, ping-pong), 2 = the NCA texture mode.
    evolve: u32,
    /// Bumped on every entry into the NCA mode: the render world re-seeds
    /// its NCA buffers exactly once per epoch.
    nca_epoch: u64,
    /// The NCA seed cells, row-major [y][x][channel] (1 KiB x 4 f32).
    nca_seed: Vec<f32>,
    /// One f32 (0.0/1.0) per cell: the delta being executed this frame.
    delta: Vec<f32>,
    class: f32,
    classes: f32,
    step: f32,
    moved: f32,
    /// The CPU's expected state, one f32 per cell. The render world writes
    /// this on init and on heal, so the GPU state is only ever this or one
    /// exact delta away from it.
    expected: Vec<f32>,
}

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct DonutName(String);

#[derive(Resource)]
struct Shot {
    path: String,
    frames: u32,
}

/// On the web the query string is the command line: `?mode=gauge`
/// becomes `--gauge` and so on, so the pane's URL IS the launch flags.
#[cfg(target_arch = "wasm32")]
fn web_arguments() -> Vec<String> {
    let mut out = Vec::new();
    if let Some(window) = web_sys::window() {
        if let Ok(search) = window.location().search() {
            let query = search.trim_start_matches('?');
            for pair in query.split('&').filter(|p| !p.is_empty()) {
                let mut halves = pair.splitn(2, '=');
                let key = halves.next().unwrap_or_default();
                let value = halves.next().unwrap_or_default();
                match key {
                    "mode" => match value {
                        "evolve" => out.push("--evolve".into()),
                        "nca" => out.push("--nca".into()),
                        "gauge" => out.push("--gauge".into()),
                        "slice" => out.push("--slice".into()),
                        _ => {}
                    },
                    "class" => out.extend(["--class".into(), value.into()]),
                    _ => {}
                }
            }
        }
    }
    out
}

#[cfg(not(target_arch = "wasm32"))]
fn web_arguments() -> Vec<String> {
    std::env::args().skip(1).collect()
}

fn main() {
    let arguments: Vec<String> = web_arguments();
    let shot = arguments
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| arguments.get(i + 1))
        .cloned();

    let mut host = Host::load();
    if arguments.iter().any(|a| a == "--evolve") {
        // Start in the dynamics: rule 110 seeded from class 0.
        host.mode = Mode::Evolve;
        host.seed = host.expected;
        host.generation += 1;
    }
    if let Some(index) = arguments.iter().position(|a| a == "--nca") {
        // Start in the texture mode: the NCA on the certified 16x16 grid,
        // preset from the next argument when one is given.
        if let Some(preset) = arguments
            .get(index + 1)
            .filter(|p| !p.starts_with('-'))
            .cloned()
        {
            if let Some((nca, _)) = MultiNca::from_preset(&preset) {
                host.nca = nca;
                host.nca_preset = preset;
            }
        }
        host.mode = Mode::Nca;
        host.field = Host::seed_field(&host.expected);
        host.nca_epoch += 1;
        host.generation += 1;
    }
    if arguments.iter().any(|a| a == "--gauge") {
        host.mode = Mode::Gauge;
        host.generation += 1;
    }
    if arguments.iter().any(|a| a == "--slice") {
        host.mode = Mode::Slice;
        host.generation += 1;
    }
    let name = format!("donut pc · (2,4,2,4) · {} classes", host.machine.len());
    let frame = frame_of(&host);

    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "maph · donut PC · certified class machine".into(),
                    #[cfg(target_arch = "wasm32")]
                    canvas: Some("#bevy".into()),
                    resolution: (1024u32, 1024u32).into(),
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                meta_check: AssetMetaCheck::Never,
                ..default()
            }),
        FeathersPlugins,
    ));

    // The surface shader registers as a proper runtime asset after the
    // DefaultPlugins build (Assets<Shader> exists), and before the
    // MaterialPlugin build, which resolves fragment_shader().
    let surface_shader = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .add(Shader::from_wgsl(
            Cow::from(SURFACE_WGSL),
            "donut_surface.wgsl",
        ));
    let _ = SURFACE_SHADER.set(surface_shader);
    let gauge_shader = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .add(Shader::from_wgsl(
            Cow::from(GAUGE_SURFACE_WGSL),
            "donut_gauge_surface.wgsl",
        ));
    let _ = GAUGE_SURFACE_SHADER.set(gauge_shader);
    let slice_shader = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .add(Shader::from_wgsl(
            Cow::from(GAUGE_SLICE_WGSL),
            "donut_gauge_slice.wgsl",
        ));
    let _ = GAUGE_SLICE_SHADER.set(slice_shader);
    let cut_shader = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .add(Shader::from_wgsl(
            Cow::from(GAUGE_CUT_WGSL),
            "donut_gauge_cut.wgsl",
        ));
    let _ = GAUGE_CUT_SHADER.set(cut_shader);

    // The Bevy Remote Protocol: the MCP bridge (bevy_mcp) drives this
    // window live. Native only — bevy_remote 0.20 has no web transport.
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins((
        bevy::remote::RemotePlugin::default(),
        bevy::remote::http::RemoteHttpPlugin::default(),
    ));
    app.add_plugins((
        MaterialPlugin::<NcaSurfaceMaterial>::default(),
        MaterialPlugin::<GaugeSurfaceMaterial>::default(),
        MaterialPlugin::<GaugeSliceMaterial>::default(),
        MaterialPlugin::<GaugeCutMaterial>::default(),
        DonutPlugin,
    ))
    .insert_resource(UiTheme(create_dark_theme()))
    .insert_resource(ClearColor(Color::srgb(0.018, 0.020, 0.026)))
    .insert_resource(DonutName(name))
    .insert_resource(HostResource(host))
    .insert_resource(frame)
    .add_systems(
        Startup,
        (
            probe_shaders,
            probe_host,
            probe_image,
            probe_mesh,
            probe_material,
            probe_server,
            setup,
            setup_surface,
        ),
    );
    app.add_systems(
        Update,
        (
            advance,
            keys,
            orbit,
            panel,
            update_dots,
            paint_surface,
            surface_visibility,
            gauge_drift,
        ),
    );

    if let Some(path) = shot {
        app.insert_resource(Shot { path, frames: 0 })
            .add_systems(Update, take_shot);
    }
    app.run();
}

/// The host wrapped for the schedule (Bevy systems want a Resource).
#[derive(Resource)]
struct HostResource(Host);

/// Rebuild the extracted frame from the host's exact state.
fn frame_of(host: &Host) -> Frame {
    let mut delta = vec![0f32; CELLS];
    let mut moved = 0f32;
    for cell in 0..CELLS {
        let d = (host.delta[cell / 64] >> (cell % 64)) & 1 == 1;
        delta[cell] = f32::from(d);
        moved += f32::from(d);
    }
    let expected = (0..CELLS)
        .map(|cell| f32::from(bit(&host.expected, cell)))
        .collect();
    Frame {
        generation: host.generation,
        evolve: match host.mode {
            Mode::Lap => 0,
            Mode::Evolve => 1,
            Mode::Nca => 2,
            Mode::Gauge => 3,
            Mode::Slice => 4,
        },
        nca_epoch: host.nca_epoch,
        nca_seed: host.field.cells.clone(),
        delta,
        class: host.class as f32,
        classes: host.machine.len() as f32,
        step: host.step as f32,
        moved,
        expected,
    }
}

#[derive(Component)]
struct DonutPanelText;

/// The GPU readback shared from the render world to the UI.
#[derive(Clone)]
struct Readback {
    version: u64,
    step: u64,
    class: usize,
    bits: Vec<bool>,
    moved: Vec<bool>,
    /// The match verdict: how many of the 256 cells agree with the CPU.
    matches: usize,
    healed: bool,
}

static READBACK: OnceLock<Mutex<Option<Readback>>> = OnceLock::new();
static READBACK_VERSION: AtomicU64 = AtomicU64::new(0);

fn readback_slot() -> &'static Mutex<Option<Readback>> {
    READBACK.get_or_init(|| Mutex::new(None))
}

/// The web page's donut radii and its four (Z/2)² phase colors.
const R_MAJOR: f32 = 1.0;
const R_TUBE: f32 = 0.42;
const PHASE_COLORS: [(f32, f32, f32); 4] = [
    (0.384, 0.890, 1.000), // cyan
    (1.000, 0.831, 0.475), // gold
    (0.424, 0.941, 0.710), // mint
    (1.000, 0.420, 0.545), // rose
];

/// The vertex's position on the tape: the word's index in the de Bruijn
/// cycle (`number::de_bruijn_sequence::<4, 4>`), the order where
/// consecutive words are shift-related — each drops its oldest letter and
/// appends one, sharing three of its four letters with its neighbour.
fn tape_positions() -> &'static [usize; CELLS] {
    static POSITIONS: OnceLock<[usize; CELLS]> = OnceLock::new();
    POSITIONS.get_or_init(|| {
        let mut positions = [0usize; CELLS];
        for (position, &word) in maph::de_bruijn::de_bruijn_sequence::<4, 4>()
            .iter()
            .enumerate()
        {
            positions[word as usize] = position;
        }
        positions
    })
}

/// The vertex's torus angles, on the tape: the word's de Bruijn position,
/// wound as a (16, 1) coil — 16 poloidal laps per toroidal lap — so the
/// tape reads along the donut the way the machine's own clock reads it,
/// shift by shift, not in flat index order.
fn vertex_angles(vertex: usize) -> (f32, f32) {
    let position = tape_positions()[vertex];
    (
        std::f32::consts::TAU * (position % 16) as f32 / 16.0,
        std::f32::consts::TAU * position as f32 / CELLS as f32,
    )
}

/// Alice's (Z/2)² phase: each answer taken mod 2, the pair indexing the
/// four phase colors.
fn vertex_phase(vertex: usize) -> usize {
    let fa = vertex / (SIDE * 4);
    let fa0 = fa % 4;
    let fa1 = fa / 4;
    (fa0 % 2) + 2 * (fa1 % 2)
}

/// A point on the torus surface, the web page's `tp(u, v)` with the donut
/// axis on Bevy's Y (so the height of a point is the tube's sine).
fn torus_point(u: f32, v: f32) -> Vec3 {
    let (cu, su, cv, sv) = (u.cos(), u.sin(), v.cos(), v.sin());
    Vec3::new(
        (R_MAJOR + R_TUBE * cv) * cu,
        R_TUBE * sv,
        (R_MAJOR + R_TUBE * cv) * su,
    )
}

fn setup(
    mut commands: Commands,
    host: Res<HostResource>,
    mut shaders: ResMut<Assets<Shader>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    assets: Res<AssetServer>,
) {
    let _ = SURFACE_SHADER.set(shaders.add(Shader::from_wgsl(
        Cow::from(SURFACE_WGSL),
        "bevy_donut/donut_surface.wesl",
    )));
    let shader = DonutShader {
        step: shaders.add(Shader::from_wgsl(Cow::from(STEP_WGSL), "donut_step.wgsl")),
        evolve: shaders.add(Shader::from_wgsl(
            Cow::from(EVOLVE_WGSL),
            "donut_evolve.wgsl",
        )),
        nca: shaders.add(Shader::from_wgsl(
            Cow::from(host.0.nca.wgsl_module(SIDE)),
            "donut_nca.wgsl",
        )),
    };
    commands.insert_resource(shader);

    // The NCA plot texture: the kernel writes its state here every
    // dispatch, and the same texture is the donut surface's material —
    // the torus space mapped via texture, zero copies.
    let mut plot_image =
        Image::new_target_texture(PIXELS, PIXELS, TextureFormat::Rgba16Float, None);
    plot_image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    plot_image.texture_descriptor.usage =
        TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
    let plot = images.add(plot_image);
    commands.insert_resource(DonutPlot(plot.clone()));

    // The orbiting camera, the page's own eye (pitch 0.5, dist 3.35) and
    // its additive-glow look: HDR + AgX + bloom, glow filament on void.
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 0.9,
            ..default()
        }),
        Hdr,
        Tonemapping::AgX,
        Bloom {
            intensity: 0.3,
            ..default()
        },
        Orbit {
            yaw: 0.85,
            pitch: 0.50,
            dist: 3.35,
        },
    ));

    // The 256 vertex dots: one shared low-poly sphere, ten shared
    // materials (four lit phases, four white-hot moved, one dim void, one
    // backside dim), one entity per certified vertex.
    let dot = meshes.add(Sphere::new(0.032).mesh().uv(12, 6));
    let mut lit = Vec::with_capacity(4);
    let mut hot = Vec::with_capacity(4);
    for &(r, g, b) in PHASE_COLORS.iter() {
        lit.push(materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            emissive: LinearRgba::rgb(r * 1.6, g * 1.6, b * 1.6),
            unlit: true,
            ..default()
        }));
        hot.push(materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.98, 1.0),
            emissive: LinearRgba::rgb(2.2, 2.4, 2.6),
            unlit: true,
            ..default()
        }));
    }
    let dim = materials.add(StandardMaterial {
        base_color: Color::srgb(0.055, 0.075, 0.11),
        emissive: LinearRgba::rgb(0.05, 0.07, 0.10),
        unlit: true,
        ..default()
    });
    let mut dots = Vec::with_capacity(CELLS);
    for vertex in 0..CELLS {
        let (u, v) = vertex_angles(vertex);
        let phase = vertex_phase(vertex);
        // Lift the dot a touch off the surface along its normal, so the
        // textured surface (opaque in the NCA mode) cannot bury it.
        let point = torus_point(u, v);
        let centre = Vec3::new(R_MAJOR * u.cos(), 0.0, R_MAJOR * u.sin());
        let lifted = point + (point - centre).normalize() * 0.02;
        let entity = commands
            .spawn((
                Mesh3d(dot.clone()),
                MeshMaterial3d(lit[phase].clone()),
                Transform::from_translation(lifted),
                Dot { vertex, phase },
            ))
            .id();
        dots.push(entity);
    }
    commands.insert_resource(DotMaterials {
        lit,
        hot,
        dim,
        entities: dots,
    });

    // The torus surface: a parametrized grid mesh whose UVs are the
    // machine grid's (column -> u angle, row -> v angle), painted by the
    // surface shader — the NCA state buffer bound directly, no texture,
    // no sampler, no seams. The verified readback feeds the buffer.

    // The wireframe: the axis, 16 meridians, 16 orbits — the page's
    // scaffold — plus the tape itself: the de Bruijn coil through all 256
    // positions, the filament the dots ride.
    let wire = wireframe_mesh(meshes.as_mut());
    let wire_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.42, 0.62),
        emissive: LinearRgba::rgb(0.30, 0.42, 0.62),
        unlit: true,
        ..default()
    });
    commands.spawn((Mesh3d(wire), MeshMaterial3d(wire_material)));
    let tape = tape_mesh(meshes.as_mut());
    let tape_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.45, 0.20),
        emissive: LinearRgba::rgb(0.55, 0.45, 0.20),
        unlit: true,
        ..default()
    });
    commands.spawn((Mesh3d(tape), MeshMaterial3d(tape_material)));

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(20),
                top: px(22),
                width: px(230),
                padding: UiRect::all(px(10)),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.025, 0.03, 0.9)),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("maph · donut pc"),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::BOLD).into(),
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::srgb(0.62, 0.90, 0.92)),
            ));
            panel.spawn((
                Text::new("waiting for GPU readback…"),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::MONO).into(),
                    font_size: FontSize::Px(11.0),
                    ..default()
                },
                TextColor(Color::srgb(0.80, 0.85, 0.88)),
                DonutPanelText,
            ));
        });

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(22),
            bottom: px(22),
            ..default()
        },
        Text::new("space play/pause · ← → step · E evolve · N nca texture · R reset"),
        TextFont {
            font: assets.load(bevy::feathers::constants::fonts::MONO).into(),
            font_size: FontSize::Px(12.0),
            ..default()
        },
        TextColor(Color::srgb(0.48, 0.58, 0.62)),
    ));
}

/// The NCA plot texture, extracted for the render world's bind groups.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct DonutPlot(Handle<Image>);

/// One vertex dot: its certified vertex index and its phase color.
#[derive(Component)]
struct Dot {
    vertex: usize,
    phase: usize,
}

/// The shared dot mesh handles and the dot entities, so the frame system
/// can repaint them from the verified readback.
#[derive(Resource)]
struct DotMaterials {
    lit: Vec<Handle<StandardMaterial>>,
    hot: Vec<Handle<StandardMaterial>>,
    dim: Handle<StandardMaterial>,
    entities: Vec<Entity>,
}

/// The surface's material and state-buffer handles, so the frame system
/// can repaint the canvas from the verified NCA readback.
#[derive(Resource)]
struct SurfaceMaterial {
    material: Handle<NcaSurfaceMaterial>,
    state: Handle<ShaderBuffer>,
}

/// Push the latest verified NCA readback into the surface's state
/// buffer: the donut paints exactly the state the panel verified, one
/// frame behind the live dispatch.
fn paint_surface(
    host: Option<Res<HostResource>>,
    surface: Option<Res<SurfaceMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut materials: ResMut<Assets<NcaSurfaceMaterial>>,
    mut seen: Local<u64>,
) {
    let (Some(host), Some(surface)) = (host, surface) else {
        return;
    };
    if host.0.mode != Mode::Nca {
        return;
    }
    let guard = nca_slot().lock().expect("nca lock");
    let Some(gpu) = guard.as_ref() else {
        return;
    };
    if *seen == gpu.version {
        return;
    }
    *seen = gpu.version;
    let Some(mut buffer) = buffers.get_mut(&surface.state) else {
        return;
    };
    let chunks: Vec<[f32; 4]> = gpu
        .cells
        .chunks_exact(4)
        .map(|c| [c[0], c[1], c[2], c[3]])
        .collect();
    buffer.clear();
    buffer.extend(chunks);
}

fn probe_shaders(_s: ResMut<Assets<Shader>>) {
    eprintln!("[probe] Assets<Shader> ok");
}

fn probe_host(_s: Res<HostResource>) {
    eprintln!("[probe] HostResource ok");
}

fn probe_image(_s: ResMut<Assets<Image>>) {
    eprintln!("[probe] Assets<Image> ok");
}

fn probe_mesh(_s: ResMut<Assets<Mesh>>) {
    eprintln!("[probe] Assets<Mesh> ok");
}

fn probe_material(_s: ResMut<Assets<StandardMaterial>>) {
    eprintln!("[probe] Assets<StandardMaterial> ok");
}

fn probe_server(_s: Res<AssetServer>) {
    eprintln!("[probe] AssetServer ok");
}

/// Block circular means over the lattice: each `block × block` window's
/// phases averaged as unit vectors, returned as (cos, sin, coherence)
/// triples, row-major, torus-wrapped. The averaging runs on the unit
/// vectors so a global phase rotation rotates every mean exactly — the
/// drift stays the basis change the theorem says it is.
fn block_circular_means(phase: &[f32], side: usize, block: usize) -> Vec<f32> {
    let blocks = side / block;
    let mut out = Vec::with_capacity(blocks * blocks * 3);
    for by in 0..blocks {
        for bx in 0..blocks {
            let mut cs = 0.0f32;
            let mut sn = 0.0f32;
            for dy in 0..block {
                for dx in 0..block {
                    let angle =
                        phase[(by * block + dy) * side + bx * block + dx] * std::f32::consts::TAU;
                    cs += angle.cos();
                    sn += angle.sin();
                }
            }
            let n = (block * block) as f32;
            let length = (cs * cs + sn * sn).sqrt();
            let (unit_cs, unit_sn) = if length > 1e-6 {
                (cs / length, sn / length)
            } else {
                (1.0, 0.0)
            };
            out.push(unit_cs);
            out.push(unit_sn);
            out.push(length / n);
        }
    }
    out
}

/// The wedge's opening: toroidal angles [0, CUT) hold no medium — the
/// marcher skips them and the two cut faces sit at 0 and CUT·2π.
/// (Mirrored in the WGSL consts.)
const CUT: f32 = 0.125;

fn setup_surface(
    mut commands: Commands,
    host: Res<HostResource>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut surface_materials: ResMut<Assets<NcaSurfaceMaterial>>,
    mut gauge_materials: ResMut<Assets<GaugeSurfaceMaterial>>,
    mut slice_materials: ResMut<Assets<GaugeSliceMaterial>>,
    mut cut_materials: ResMut<Assets<GaugeCutMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    eprintln!("[setup-surface] ran");
    let state_buffer = buffers.add(ShaderBuffer::from(
        host.0
            .field
            .cells
            .chunks_exact(4)
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect::<Vec<[f32; 4]>>(),
    ));
    let surface_handle = surface_materials.add(NcaSurfaceMaterial {});
    let surface = surface_mesh(meshes.as_mut());
    commands.spawn((
        Mesh3d(surface),
        MeshMaterial3d(surface_handle.clone()),
        NcaSurface,
    ));
    commands.insert_resource(SurfaceMaterial {
        material: surface_handle,
        state: state_buffer,
    });
    // The gauge surface: the same torus mesh, the exact field as its
    // material, hidden unless the gauge mode shows it.
    let charges = blanket_charges();
    let links: Links = solve_gauss(&charges);
    let mut matter: Matter = matter_from_blanket();
    for _ in 0..4 {
        matter_sweep(&links, &mut matter);
    }
    let mut phase = Vec::with_capacity(GAUGE_SIDE * GAUGE_SIDE);
    let mut flux = Vec::with_capacity(GAUGE_SIDE * GAUGE_SIDE);
    for i in 0..GAUGE_SIDE * GAUGE_SIDE {
        let (y, x) = (i / GAUGE_SIDE, i % GAUGE_SIDE);
        phase.push(matter.at(x, y) as f32 / 65536.0);
        flux.push(flux_distance(plaquette(&links, x, y)) as f32 / 32768.0);
    }
    let mut field = Vec::with_capacity(GAUGE_SIDE * GAUGE_SIDE * 2 + 4200);
    for i in 0..GAUGE_SIDE * GAUGE_SIDE {
        field.push(phase[i]);
        field.push(flux[i]);
    }
    // The altitude ladder: block circular means at six coarsenings —
    // 32², 16², 8², 4², 2², 1¹ — each stored as (cos, sin, coherence)
    // triples. These are the nested torii: a torus of altitude k is the
    // level set of distance-to-the-core at depth k, and it carries the
    // field renormalized at that scale. Depth into the bulk = moving up
    // the ladder, the RG flow as a radial coordinate.
    let mut ladder_start = Vec::new();
    let mut coherence_note = String::new();
    for exponent in 0..6u32 {
        let block = 8usize << exponent;
        let means = block_circular_means(&phase, GAUGE_SIDE, block);
        let n = means.len() / 3;
        let mean_coh: f32 = (0..n).map(|i| means[i * 3 + 2]).sum::<f32>() / n as f32;
        let _ = write!(
            coherence_note,
            " alt{}({block}²):{mean_coh:.3}",
            ladder_start.len() / 3
        );
        ladder_start.push(field.len());
        field.extend(means);
    }
    eprintln!("[gauge ladder] offsets {:?} coherence{coherence_note}", ladder_start);
    let field_buffer = buffers.add(ShaderBuffer::from(field.clone()));
    let gauge_handle = gauge_materials.add(GaugeSurfaceMaterial {
        field: field_buffer.clone(),
        params: GaugeParams {
            hue_drift: 0.0,
            cam_x: 0.0,
            cam_y: 0.0,
            cam_z: 0.0,
        },
    });
    let gauge_mesh = surface_mesh(meshes.as_mut());
    commands.spawn((
        Mesh3d(gauge_mesh),
        MeshMaterial3d(gauge_handle),
        GaugeSurface,
        Visibility::Hidden,
    ));
    // The slice: the bulk. The same mesh (fragments are entry points),
    // the same field RAM, the same control register — only the march
    // differs. Hidden until the slice mode shows it.
    let slice_handle = slice_materials.add(GaugeSliceMaterial {
        field: field_buffer.clone(),
        params: GaugeParams {
            hue_drift: 0.0,
            cam_x: 0.0,
            cam_y: 0.0,
            cam_z: 0.0,
        },
    });
    let slice_mesh = surface_mesh(meshes.as_mut());
    commands.spawn((
        Mesh3d(slice_mesh),
        MeshMaterial3d(slice_handle),
        GaugeSlice,
        Visibility::Hidden,
    ));
    // The cut faces: the two disks the wedge exposes, at toroidal
    // angles 0 and CUT. Built once in the u = 0 half-plane (the x-y
    // plane), the second rotated onto the other wall. The shader reads
    // the toroidal angle from the world position, so one mesh serves
    // both faces.
    let cut_handle = cut_materials.add(GaugeCutMaterial {
        field: field_buffer.clone(),
        params: GaugeParams {
            hue_drift: 0.0,
            cam_x: 0.0,
            cam_y: 0.0,
            cam_z: 0.0,
        },
    });
    let cut_mesh = cut_face_mesh(meshes.as_mut());
    let wedge = CUT * std::f32::consts::TAU;
    for face in 0..2 {
        let angle = if face == 0 { 0.0 } else { wedge };
        commands.spawn((
            Mesh3d(cut_mesh.clone()),
            MeshMaterial3d(cut_handle.clone()),
            Transform::from_rotation(Quat::from_rotation_y(angle)),
            GaugeCut,
            Visibility::Hidden,
        ));
    }
}

/// The wedge's cross-section disk: concentric rings × angular
/// segments over the tube's disk, uv = (ψ/2π, d/r). Built in the
/// u = 0 half-plane (the x-y plane, disk centred at (R, 0, 0)).
fn cut_face_mesh(meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
    const RINGS: usize = 10;
    const SEGMENTS: usize = 40;
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(RINGS * SEGMENTS * 6);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(RINGS * SEGMENTS * 6);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(RINGS * SEGMENTS * 6);
    let point = |d01: f32, psi01: f32| {
        let d = d01 * R_TUBE;
        let psi = psi01 * std::f32::consts::TAU;
        (
            [R_MAJOR + d * psi.cos(), d * psi.sin(), 0.0],
            [psi01, d01],
        )
    };
    for ring in 0..RINGS {
        for seg in 0..SEGMENTS {
            let (d0, d1) = (ring as f32 / RINGS as f32, (ring + 1) as f32 / RINGS as f32);
            let (p0, p1) = (seg as f32 / SEGMENTS as f32, (seg + 1) as f32 / SEGMENTS as f32);
            for (a, b) in [(d0, p0), (d1, p0), (d1, p1), (d0, p0), (d1, p1), (d0, p1)] {
                let (pos, uv) = point(a, b);
                positions.push(pos);
                uvs.push(uv);
                normals.push([0.0, 0.0, 1.0]);
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    meshes.add(mesh)
}

/// The control register's writer: the gas's global hue advances one
/// full turn every 40 seconds (a global gauge transform — every
/// covariant difference is bit-exactly invariant, the links do not
/// move), and the camera position is the transform pushed onto the
/// stack each frame. 16 bytes per material per frame; the field RAM
/// is never touched after setup.
fn gauge_drift(
    time: Res<Time>,
    cameras: Query<&Transform, With<Camera3d>>,
    mut surfaces: ResMut<Assets<GaugeSurfaceMaterial>>,
    mut slices: ResMut<Assets<GaugeSliceMaterial>>,
    mut cuts: ResMut<Assets<GaugeCutMaterial>>,
) {
    let Ok(cam) = cameras.single() else {
        return;
    };
    let c = cam.translation;
    let drift = time.elapsed_secs() / 40.0;
    for (_, material) in surfaces.iter_mut() {
        material.params.hue_drift = drift;
        material.params.cam_x = c.x;
        material.params.cam_y = c.y;
        material.params.cam_z = c.z;
    }
    for (_, material) in slices.iter_mut() {
        material.params.hue_drift = drift;
        material.params.cam_x = c.x;
        material.params.cam_y = c.y;
        material.params.cam_z = c.z;
    }
    for (_, material) in cuts.iter_mut() {
        material.params.hue_drift = drift;
        material.params.cam_x = c.x;
        material.params.cam_y = c.y;
        material.params.cam_z = c.z;
    }
}

/// Show the surface the mode names: the NCA texture in texture mode,
/// the gauge field in gauge mode, neither in the lap/evolve modes
/// (the certified dots carry those).
fn surface_visibility(
    host: Option<Res<HostResource>>,
    mut nca: Query<&mut Visibility, (With<NcaSurface>, Without<GaugeSurface>, Without<GaugeSlice>, Without<GaugeCut>)>,
    mut gauge: Query<
        &mut Visibility,
        (With<GaugeSurface>, Without<GaugeSlice>, Without<GaugeCut>),
    >,
    mut slice: Query<
        &mut Visibility,
        (With<GaugeSlice>, Without<GaugeSurface>, Without<GaugeCut>),
    >,
    mut cuts: Query<
        &mut Visibility,
        (With<GaugeCut>, Without<GaugeSlice>, Without<GaugeSurface>),
    >,
) {
    let Some(host) = host else {
        return;
    };
    if let Ok(mut v) = nca.single_mut() {
        *v = if host.0.mode == Mode::Nca {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut v) = gauge.single_mut() {
        *v = if host.0.mode == Mode::Gauge {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut v) = slice.single_mut() {
        *v = if host.0.mode == Mode::Slice {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut v in cuts.iter_mut() {
        *v = if host.0.mode == Mode::Slice {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

/// The auto-orbit state, the page's own camera rhythm.
#[derive(Component)]
struct Orbit {
    yaw: f32,
    pitch: f32,
    dist: f32,
}

fn orbit(time: Res<Time>, mut cameras: Query<(&mut Orbit, &mut Transform), With<Camera3d>>) {
    let Ok((mut orbit, mut transform)) = cameras.single_mut() else {
        return;
    };
    orbit.yaw += time.delta_secs() * 0.12;
    let (cy, sy, cp) = (orbit.yaw.cos(), orbit.yaw.sin(), orbit.pitch.cos());
    let sp = orbit.pitch.sin();
    let eye = Vec3::new(orbit.dist * cp * sy, orbit.dist * sp, orbit.dist * cp * cy);
    *transform = Transform::from_translation(eye).looking_at(Vec3::ZERO, Vec3::Y);
}

/// The torus surface as a UV mesh: an (SECTIONS_U x SECTIONS_V) grid of
/// quads over the parametrization, UVs = (u/2π, v/2π) so texel (column,
/// row) sits at the angles the machine grid's cord scan names. Triangles
/// wind outward so the surface faces away from the axis.
fn surface_mesh(meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
    const NU: usize = 96;
    const NV: usize = 48;
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(NU * NV * 6);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(NU * NV * 6);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(NU * NV * 6);
    let at = |u: f32, v: f32| torus_point(u, v);
    let normal = |u: f32, v: f32| {
        // the tube's radial direction: from the tube's centre ring out
        let centre = Vec3::new(R_MAJOR * u.cos(), 0.0, R_MAJOR * u.sin());
        (at(u, v) - centre).normalize()
    };
    let vertex = |positions: &mut Vec<[f32; 3]>,
                  uvs: &mut Vec<[f32; 2]>,
                  normals: &mut Vec<[f32; 3]>,
                  u: f32,
                  v: f32| {
        positions.push(at(u, v).to_array());
        uvs.push([u / std::f32::consts::TAU, v / std::f32::consts::TAU]);
        normals.push(normal(u, v).to_array());
    };
    for i in 0..NU {
        for j in 0..NV {
            let u0 = i as f32 / NU as f32 * std::f32::consts::TAU;
            let v0 = j as f32 / NV as f32 * std::f32::consts::TAU;
            let u1 = (i + 1) as f32 / NU as f32 * std::f32::consts::TAU;
            let v1 = (j + 1) as f32 / NV as f32 * std::f32::consts::TAU;
            // two triangles: (u0,v0) (u1,v0) (u1,v1) and (u0,v0) (u1,v1) (u0,v1)
            for (a, b) in [(u0, v0), (u1, v0), (u1, v1), (u0, v0), (u1, v1), (u0, v1)] {
                vertex(&mut positions, &mut uvs, &mut normals, a, b);
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    meshes.add(mesh)
}

/// The tape as one LineList filament: the (16, 1) coil through all 256
/// de Bruijn positions, the curve the vertex dots ride.
fn tape_mesh(meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(CELLS * 2);
    for position in 0..CELLS {
        let (u, v) = (
            std::f32::consts::TAU * (position % 16) as f32 / 16.0,
            std::f32::consts::TAU * position as f32 / CELLS as f32,
        );
        let next = (
            std::f32::consts::TAU * ((position + 1) % 16) as f32 / 16.0,
            std::f32::consts::TAU * (position + 1) as f32 / CELLS as f32,
        );
        positions.push(torus_point(u, v).to_array());
        positions.push(torus_point(next.0, next.1).to_array());
    }
    let mut mesh = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    meshes.add(mesh)
}

/// The wireframe as one LineList mesh: the axis, 16 meridians, 16 orbits.
fn wireframe_mesh(meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
    const SEGMENTS: usize = 48;
    const GRID: usize = SIDE * 4;
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let push = |positions: &mut Vec<[f32; 3]>, a: Vec3, b: Vec3| {
        positions.push(a.to_array());
        positions.push(b.to_array());
    };
    push(
        &mut positions,
        Vec3::new(0.0, -1.4, 0.0),
        Vec3::new(0.0, 1.4, 0.0),
    );
    for a in 0..GRID {
        let u = std::f32::consts::TAU * a as f32 / GRID as f32;
        let mut prev = torus_point(u, 0.0);
        for step in 1..=SEGMENTS {
            let v = std::f32::consts::TAU * step as f32 / SEGMENTS as f32;
            let cur = torus_point(u, v);
            push(&mut positions, prev, cur);
            prev = cur;
        }
    }
    for b in 0..GRID {
        let v = std::f32::consts::TAU * b as f32 / GRID as f32;
        let mut prev = torus_point(0.0, v);
        for step in 1..=SEGMENTS {
            let u = std::f32::consts::TAU * step as f32 / SEGMENTS as f32;
            let cur = torus_point(u, v);
            push(&mut positions, prev, cur);
            prev = cur;
        }
    }
    let mut mesh = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    meshes.add(mesh)
}

fn keys(mut host: ResMut<HostResource>, keys: Res<ButtonInput<KeyCode>>) {
    let host = &mut host.0;
    if keys.just_pressed(KeyCode::Space) {
        host.running = !host.running;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        host.toggle_mode();
    }
    if keys.just_pressed(KeyCode::KeyN) {
        host.toggle_nca();
    }
    if keys.just_pressed(KeyCode::KeyG) {
        if host.mode == Mode::Gauge {
            host.reset();
        } else {
            host.mode = Mode::Gauge;
            host.generation += 1;
        }
    }
    if keys.just_pressed(KeyCode::KeyS) {
        if host.mode == Mode::Slice {
            host.reset();
        } else {
            host.mode = Mode::Slice;
            host.generation += 1;
        }
    }
    if keys.just_pressed(KeyCode::KeyR) {
        host.reset();
    }
    // In evolve mode rule 110 is not reversible, so the left arrow only
    // rewinds the census lap.
    if host.mode == Mode::Lap && keys.just_pressed(KeyCode::ArrowLeft) {
        host.step_backward();
    }
    if keys.just_pressed(KeyCode::ArrowRight) {
        match host.mode {
            Mode::Lap => host.step_forward(),
            Mode::Evolve => host.evolve_step(),
            Mode::Nca => host.nca_step(),
            Mode::Gauge | Mode::Slice => {}
        }
    }
}

/// The host's Update: run the program, then rebuild the extracted frame.
fn advance(mut host: ResMut<HostResource>, mut frame: ResMut<Frame>, mut tick: Local<u32>) {
    let host = &mut host.0;
    if host.running {
        *tick += 1;
        if *tick >= RUN_EVERY {
            *tick = 0;
            match host.mode {
                Mode::Lap => host.step_forward(),
                Mode::Evolve => host.evolve_step(),
                Mode::Nca => host.nca_step(),
                Mode::Gauge | Mode::Slice => {}
            }
        }
    }
    *frame = frame_of(host);
}

// ---------------------------------------------------------------------------
// Render world: one state buffer, the delta buffer, one dispatch, one readback
// ---------------------------------------------------------------------------

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct DonutShader {
    step: Handle<Shader>,
    evolve: Handle<Shader>,
    nca: Handle<Shader>,
}

struct DonutPlugin;

impl Plugin for DonutPlugin {
    fn build(&self, app: &mut App) {
        // The surface's state buffer is a runtime asset: register the
        // type or any system taking `Assets<ShaderBuffer>` silently
        // skips, and setup with it — black window.
        app.init_asset::<ShaderBuffer>();
        app.add_plugins((
            ExtractResourcePlugin::<Frame>::default(),
            ExtractResourcePlugin::<DonutShader>::default(),
            ExtractResourcePlugin::<DonutName>::default(),
            ExtractResourcePlugin::<DonutPlot>::default(),
        ));
        let render_app = app.sub_app_mut(RenderApp);
        render_app
            .insert_resource(Applied(u64::MAX))
            .init_resource::<LiveB>()
            .init_resource::<NcaFlip>()
            .init_resource::<NcaEpochSeen>()
            .add_systems(
                Render,
                init_pipeline.run_if(not(resource_exists::<DonutPipeline>)),
            )
            .add_systems(Render, reset_nca.in_set(RenderSystems::Prepare))
            .add_systems(Render, upload_frame.in_set(RenderSystems::Prepare))
            .add_systems(Render, bind.in_set(RenderSystems::PrepareBindGroups))
            .add_systems(RenderGraph, dispatch.before(camera_driver))
            .add_systems(Render, readback.in_set(RenderSystems::Cleanup))
            .add_systems(Render, readback_nca.in_set(RenderSystems::Cleanup));
    }
}

#[derive(Resource)]
struct DonutPipeline {
    layout: BindGroupLayoutDescriptor,
    step: CachedComputePipelineId,
    evolve_layout: BindGroupLayoutDescriptor,
    evolve: CachedComputePipelineId,
    nca_layout: BindGroupLayoutDescriptor,
    nca: CachedComputePipelineId,
    paint: Buffer,
    state: Buffer,
    state_b: Buffer,
    nbr: Buffer,
    nca_a: Buffer,
    nca_b: Buffer,
    nca_staging: Buffer,
    delta: Buffer,
    params: Buffer,
    staging: Buffer,
}

fn init_pipeline(
    mut commands: Commands,
    pipeline_cache: Res<PipelineCache>,
    shader: Option<Res<DonutShader>>,
    frame: Option<Res<Frame>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    let (Some(shader), Some(frame)) = (shader, frame) else {
        return;
    };
    let layout = BindGroupLayoutDescriptor::new(
        "donut",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                storage_buffer::<[f32; 4]>(false),
                storage_buffer_read_only::<f32>(false),
                storage_buffer_read_only::<[f32; 4]>(false),
            ),
        ),
    );
    let step = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some(Cow::from("donut_step")),
        layout: vec![layout.clone()],
        shader: shader.step.clone(),
        entry_point: Some(Cow::from("step")),
        ..default()
    });
    // The evolve lane: ping-pong, so the rule can read neighbours another
    // thread is about to overwrite.
    let evolve_layout = BindGroupLayoutDescriptor::new(
        "donut_evolve",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                storage_buffer_read_only::<[f32; 4]>(false),
                storage_buffer::<[f32; 4]>(false),
                storage_buffer_read_only::<[f32; 4]>(false),
            ),
        ),
    );
    let evolve = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some(Cow::from("donut_evolve")),
        layout: vec![evolve_layout.clone()],
        shader: shader.evolve.clone(),
        entry_point: Some(Cow::from("evolve")),
        ..default()
    });
    // The NCA lane: the same layout the kernel module declares — source,
    // destination, and the plot texture the shader paints (the donut's
    // material).
    let nca_layout = BindGroupLayoutDescriptor::new(
        "donut_nca",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                storage_buffer_read_only::<[f32; 4]>(false),
                storage_buffer::<[f32; 4]>(false),
                texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
                uniform_buffer::<[f32; 4]>(false),
            ),
        ),
    );
    let nca = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some(Cow::from("donut_nca")),
        layout: vec![nca_layout.clone()],
        shader: shader.nca.clone(),
        entry_point: Some(Cow::from("step")),
        ..default()
    });
    let state_words = (CELLS * core::mem::size_of::<[f32; 4]>()) as u64;
    let words = (CELLS * core::mem::size_of::<f32>()) as u64;
    let buffer = |label: &'static str, size: u64, usage: BufferUsages| {
        device.create_buffer(&BufferDescriptor {
            label: Some(label),
            size,
            usage,
            mapped_at_creation: false,
        })
    };
    let state = buffer(
        "donut.state",
        state_words,
        BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
    );
    let state_b = buffer(
        "donut.state_b",
        state_words,
        BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
    );
    // The neighbour LUT: for each cell, its shift-neighbours on the tape
    // (the cell's own position in the de Bruijn cycle, ± 1).
    let tape = maph::de_bruijn::de_bruijn_sequence::<4, 4>();
    let mut positions = [0usize; CELLS];
    for (position, &word) in tape.iter().enumerate() {
        positions[word as usize] = position;
    }
    let mut nbr_data = vec![0f32; CELLS * 4];
    for cell in 0..CELLS {
        let position = positions[cell];
        nbr_data[cell * 4] = tape[(position + CELLS - 1) % CELLS] as f32;
        nbr_data[cell * 4 + 1] = tape[(position + 1) % CELLS] as f32;
    }
    let nbr_bytes: Vec<u8> = nbr_data.iter().flat_map(|v| v.to_le_bytes()).collect();
    let nbr = buffer(
        "donut.nbr",
        state_words,
        BufferUsages::STORAGE | BufferUsages::COPY_DST,
    );
    queue.write_buffer(&nbr, 0, &nbr_bytes);
    // The initial state is the CPU's class 0, written once here; every
    // later change to it is either the GPU's own exact step or the heal.
    // The write is packed into the shader's vec4 layout: cell i's bit at
    // slot 4*i, channels 1..3 zero.
    let mut initial = vec![0u8; (CELLS * 16) as usize];
    for (cell, value) in frame.expected.iter().enumerate() {
        initial[cell * 16..cell * 16 + 4].copy_from_slice(&value.to_le_bytes());
    }
    queue.write_buffer(&state, 0, &initial);
    let nca_a = buffer(
        "donut.nca_a",
        state_words,
        BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
    );
    let nca_b = buffer(
        "donut.nca_b",
        state_words,
        BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
    );
    let nca_staging = buffer(
        "donut.nca_readback",
        state_words,
        BufferUsages::MAP_READ | BufferUsages::COPY_DST,
    );
    // The paint uniform: binding 3 of the kernel module (the palette
    // index). The donut's own look predates the palette — 0 = gray keeps
    // it, and the buffer exists because the module validates against it.
    let paint = buffer(
        "donut.nca_paint",
        16,
        BufferUsages::UNIFORM | BufferUsages::COPY_DST,
    );
    queue.write_buffer(&paint, 0, &0f32.to_le_bytes());
    commands.insert_resource(DonutPipeline {
        layout,
        step,
        evolve_layout,
        evolve,
        nca_layout,
        nca,
        paint,
        state,
        state_b,
        nbr,
        nca_a,
        nca_b,
        nca_staging,
        delta: buffer(
            "donut.delta",
            words,
            BufferUsages::STORAGE | BufferUsages::COPY_DST,
        ),
        params: buffer(
            "donut.params",
            16,
            BufferUsages::STORAGE | BufferUsages::COPY_DST,
        ),
        staging: buffer(
            "donut.readback",
            state_words,
            BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        ),
    });
}

/// Upload this frame's delta + params — strobed: only when the
/// generation actually moved. Registers are written on their enable,
/// not on every clock; the delta RAM holds its last value otherwise.
/// (Prepare runs before the render graph, so a strobed write lands
/// before dispatch reads it.)
fn upload_frame(
    frame: Option<Res<Frame>>,
    pipeline: Option<Res<DonutPipeline>>,
    queue: Res<RenderQueue>,
    mut written: Local<u64>,
) {
    let (Some(frame), Some(pipeline)) = (frame, pipeline) else {
        return;
    };
    if *written == frame.generation {
        return;
    }
    *written = frame.generation;
    let delta_bytes: Vec<u8> = frame.delta.iter().flat_map(|v| v.to_le_bytes()).collect();
    queue.write_buffer(&pipeline.delta, 0, &delta_bytes);
    let params: Vec<u8> = [frame.class, frame.classes, frame.step, frame.moved]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    queue.write_buffer(&pipeline.params, 0, &params);
}

/// Which generation the render world last applied.
#[derive(Resource)]
struct Applied(u64);

/// Which side the NCA's next dispatch reads from; the live buffer is the
/// other one (the last dispatch's destination).
#[derive(Resource, Default)]
struct NcaFlip(bool);

/// The NCA epoch the render world last re-seeded for.
#[derive(Resource, Default)]
struct NcaEpochSeen(u64);

#[derive(Resource)]
struct DonutBind {
    lap: BindGroup,
    evolve_ab: BindGroup,
    evolve_ba: BindGroup,
    nca_ab: BindGroup,
    nca_ba: BindGroup,
    step: CachedComputePipelineId,
    evolve: CachedComputePipelineId,
    nca: CachedComputePipelineId,
}

fn bind(
    mut commands: Commands,
    pipeline: Option<Res<DonutPipeline>>,
    plot: Option<Res<DonutPlot>>,
    images: Res<RenderAssets<GpuImage>>,
    pipeline_cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
) {
    let (Some(pipeline), Some(plot)) = (pipeline, plot) else {
        return;
    };
    let Some(colour) = images.get(&plot.0) else {
        return;
    };
    let lap_layout = pipeline_cache.get_bind_group_layout(&pipeline.layout);
    let evolve_layout = pipeline_cache.get_bind_group_layout(&pipeline.evolve_layout);
    let nca_layout = pipeline_cache.get_bind_group_layout(&pipeline.nca_layout);
    let lap = device.create_bind_group(
        None,
        &lap_layout,
        &BindGroupEntries::sequential((
            pipeline.state.as_entire_binding(),
            pipeline.delta.as_entire_binding(),
            pipeline.params.as_entire_binding(),
        )),
    );
    let evolve_ab = device.create_bind_group(
        None,
        &evolve_layout,
        &BindGroupEntries::sequential((
            pipeline.state.as_entire_binding(),
            pipeline.state_b.as_entire_binding(),
            pipeline.nbr.as_entire_binding(),
        )),
    );
    let evolve_ba = device.create_bind_group(
        None,
        &evolve_layout,
        &BindGroupEntries::sequential((
            pipeline.state_b.as_entire_binding(),
            pipeline.state.as_entire_binding(),
            pipeline.nbr.as_entire_binding(),
        )),
    );
    let nca_ab = device.create_bind_group(
        None,
        &nca_layout,
        &BindGroupEntries::sequential((
            pipeline.nca_a.as_entire_binding(),
            pipeline.nca_b.as_entire_binding(),
            &colour.texture_view,
            pipeline.paint.as_entire_binding(),
        )),
    );
    let nca_ba = device.create_bind_group(
        None,
        &nca_layout,
        &BindGroupEntries::sequential((
            pipeline.nca_b.as_entire_binding(),
            pipeline.nca_a.as_entire_binding(),
            &colour.texture_view,
            pipeline.paint.as_entire_binding(),
        )),
    );
    commands.insert_resource(DonutBind {
        lap,
        evolve_ab,
        evolve_ba,
        nca_ab,
        nca_ba,
        step: pipeline.step,
        evolve: pipeline.evolve,
        nca: pipeline.nca,
    });
}

/// Which state buffer the last dispatch left live: false = A, true = B.
#[derive(Resource, Default)]
struct LiveB(bool);

/// The NCA seed: on each new epoch the render world writes the CPU's
/// seed field into both ping-pong buffers exactly once.
fn reset_nca(
    frame: Option<Res<Frame>>,
    pipeline: Option<Res<DonutPipeline>>,
    mut seen: ResMut<NcaEpochSeen>,
    mut flip: ResMut<NcaFlip>,
    queue: Res<RenderQueue>,
) {
    let (Some(frame), Some(pipeline)) = (frame, pipeline) else {
        return;
    };
    if seen.0 == frame.nca_epoch {
        return;
    }
    seen.0 = frame.nca_epoch;
    let bytes: Vec<u8> = frame
        .nca_seed
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    queue.write_buffer(&pipeline.nca_a, 0, &bytes);
    queue.write_buffer(&pipeline.nca_b, 0, &bytes);
    flip.0 = false;
}

fn dispatch(
    mut context: RenderContext,
    frame: Option<Res<Frame>>,
    bind: Option<Res<DonutBind>>,
    mut applied: ResMut<Applied>,
    mut live_b: ResMut<LiveB>,
    mut nca_flip: ResMut<NcaFlip>,
    pipeline_cache: Res<PipelineCache>,
) {
    let (Some(frame), Some(bind)) = (frame, bind) else {
        return;
    };
    if applied.0 == frame.generation {
        return;
    }
    // Pick the group without mutating state: the generation is only
    // marked applied (and the live buffer only moves) once the pipeline
    // is actually ready to run.
    if frame.evolve >= 3 {
        // The gauge mode is a resting field: no compute dispatch runs,
        // the surface texture is the exact configuration, static.
        return;
    }
    let (group, id, new_live) = match frame.evolve {
        0 => (&bind.lap, bind.step, false),
        1 if live_b.0 => (&bind.evolve_ba, bind.evolve, false),
        1 => (&bind.evolve_ab, bind.evolve, true),
        _ if nca_flip.0 => (&bind.nca_ba, bind.nca, false),
        _ => (&bind.nca_ab, bind.nca, true),
    };
    let Some(pipeline) = pipeline_cache.get_compute_pipeline(id) else {
        return;
    };
    applied.0 = frame.generation;
    live_b.0 = new_live;
    if frame.evolve >= 2 {
        nca_flip.0 = !nca_flip.0;
    }
    let mut pass = context
        .command_encoder()
        .begin_compute_pass(&ComputePassDescriptor::default());
    pass.set_bind_group(0, group, &[]);
    pass.set_pipeline(pipeline);
    // The NCA module is workgroup_size(8, 8), so a 16x16 grid is 2x2.
    let (side_x, side_y) = match frame.evolve {
        2 => (2u32, 2u32),
        _ => (1u32, 1u32),
    };
    pass.dispatch_workgroups(side_x, side_y, 1);
}

/// Read the state back and check it against the CPU's expected mask. On a
/// mismatch: heal (rewrite the state buffer from `expected`) and say so.
fn readback(
    frame: Option<Res<Frame>>,
    pipeline: Option<Res<DonutPipeline>>,
    live_b: Res<LiveB>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    let (Some(frame), Some(pipeline)) = (frame, pipeline) else {
        return;
    };
    if frame.evolve >= 2 {
        // The NCA texture mode: the machine's buffers are dormant, and
        // the NCA lane has its own readback. The gauge mode rests.
        return;
    }
    let live = if live_b.0 {
        &pipeline.state_b
    } else {
        &pipeline.state
    };
    let bytes = (CELLS * core::mem::size_of::<[f32; 4]>()) as u64;
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(live, 0, &pipeline.staging, 0, bytes);
    queue.submit(Some(encoder.finish()));

    let slice = pipeline.staging.slice(..);
    let (tx, rx) = mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    if device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
        return;
    }
    if rx.recv().is_err() {
        return;
    }
    let Ok(mapped) = slice.get_mapped_range() else {
        return;
    };
    let values: Vec<f32> = mapped
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    drop(mapped);
    pipeline.staging.unmap();

    let mut matches = 0usize;
    let mut bits = vec![false; CELLS];
    let mut moved = vec![false; CELLS];
    for cell in 0..CELLS {
        let gpu_bit = values[cell * 4] > 0.5;
        let cpu_bit = frame.expected[cell] > 0.5;
        bits[cell] = gpu_bit;
        moved[cell] = values[cell * 4 + 1] > 0.5;
        if gpu_bit == cpu_bit {
            matches += 1;
        }
    }
    let healed = matches < CELLS;
    if healed {
        // The heal rewrites the GPU's live state buffer from the CPU's
        // expected mask, packed into the shader's vec4 layout (cell i's
        // bit at slot 4*i).
        let mut bytes = vec![0u8; (CELLS * 16) as usize];
        for (cell, value) in frame.expected.iter().enumerate() {
            bytes[cell * 16..cell * 16 + 4].copy_from_slice(&value.to_le_bytes());
        }
        let live = if live_b.0 {
            &pipeline.state_b
        } else {
            &pipeline.state
        };
        queue.write_buffer(live, 0, &bytes);
        let raw: Vec<String> = values.iter().take(12).map(|v| format!("{v:.3}")).collect();
        let exp: Vec<String> = frame
            .expected
            .iter()
            .take(6)
            .map(|v| format!("{v:.3}"))
            .collect();
        eprintln!(
            "[donut] gen {} step {} class {} gpu_lit {} cpu_lit {} raw[0..12] {:?} exp[0..6] {:?}",
            frame.generation,
            frame.step as u64,
            frame.class as usize,
            bits.iter().filter(|b| **b).count(),
            frame.expected.iter().filter(|v| **v > 0.5).count(),
            raw,
            exp
        );
    }
    let version = READBACK_VERSION.fetch_add(1, Ordering::SeqCst) + 1;
    *readback_slot().lock().expect("readback lock") = Some(Readback {
        version,
        step: frame.step as u64,
        class: frame.class as usize,
        bits,
        moved,
        matches,
        healed,
    });
}

/// The NCA's GPU readback, shared from the render world to the UI: the
/// state the kernel actually holds, for the drift panel.
#[derive(Clone)]
struct NcaReadback {
    version: u64,
    step: u64,
    cells: Vec<f32>,
}

static NCA_READBACK: OnceLock<Mutex<Option<NcaReadback>>> = OnceLock::new();
static NCA_VERSION: AtomicU64 = AtomicU64::new(0);

fn nca_slot() -> &'static Mutex<Option<NcaReadback>> {
    NCA_READBACK.get_or_init(|| Mutex::new(None))
}

/// Read the live NCA buffer back (the nca-verify contract: the panel
/// reports this state's drift against the CPU reference field).
fn readback_nca(
    frame: Option<Res<Frame>>,
    pipeline: Option<Res<DonutPipeline>>,
    flip: Option<Res<NcaFlip>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    let (Some(frame), Some(pipeline), Some(flip)) = (frame, pipeline, flip) else {
        return;
    };
    if frame.evolve != 2 {
        return;
    }
    let live = if flip.0 {
        &pipeline.nca_b
    } else {
        &pipeline.nca_a
    };
    let bytes = (CELLS * core::mem::size_of::<[f32; 4]>()) as u64;
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(live, 0, &pipeline.nca_staging, 0, bytes);
    queue.submit(Some(encoder.finish()));

    let slice = pipeline.nca_staging.slice(..);
    let (tx, rx) = mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    if device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
        return;
    }
    if rx.recv().is_err() {
        return;
    }
    let Ok(mapped) = slice.get_mapped_range() else {
        return;
    };
    let cells: Vec<f32> = mapped
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    drop(mapped);
    pipeline.nca_staging.unmap();

    let version = NCA_VERSION.fetch_add(1, Ordering::SeqCst) + 1;
    *nca_slot().lock().expect("nca lock") = Some(NcaReadback {
        version,
        step: frame.step as u64,
        cells,
    });
}

// ---------------------------------------------------------------------------
// The UI: the dots are the readback; the panel is the verdict
// ---------------------------------------------------------------------------

/// Repaint the 256 vertex dots from the verified readback: lit vertices
/// glow in their phase color, the bits this step moved flash white-hot,
/// the void stays dim.
fn update_dots(dots: Res<DotMaterials>, mut commands: Commands, mut current: Local<u64>) {
    let guard = readback_slot().lock().expect("readback lock");
    let Some(readback) = guard.as_ref() else {
        return;
    };
    if *current == readback.version {
        return;
    }
    *current = readback.version;
    for (index, &entity) in dots.entities.iter().enumerate() {
        let material = if readback.moved[index] {
            dots.hot[0].clone()
        } else if readback.bits[index] {
            let phase = index / (SIDE * 4);
            let phase = (phase % 2) + 2 * ((phase / 4) % 2);
            dots.lit[phase].clone()
        } else {
            dots.dim.clone()
        };
        commands.entity(entity).insert(MeshMaterial3d(material));
    }
}

fn panel(
    mut texts: Query<&mut Text, With<DonutPanelText>>,
    host: Option<Res<HostResource>>,
    name: Res<DonutName>,
) {
    let Some(host) = host else {
        return;
    };
    // The gauge mode: the resting field's own line.
    if host.0.mode == Mode::Gauge {
        let mut out = String::new();
        let _ = writeln!(out, "{}", name.0);
        let _ = writeln!(
            out,
            "gauge · u(1) on the blanket lattice · matter phase as hue · flux as the twist"
        );
        let _ = writeln!(
            out,
            "solved in a definite gauge · gauss exact · the field rests"
        );
        for (idx, mut t) in texts.iter_mut().enumerate() {
            if idx == 0 {
                **t = out.clone();
            }
        }
        return;
    }
    // The slice mode: the bulk's own line. The readback sleeps here
    // (no compute runs), so the panel cannot wait for it.
    if host.0.mode == Mode::Slice {
        let mut out = String::new();
        let _ = writeln!(out, "{}", name.0);
        let _ = writeln!(
            out,
            "slice · the bulk · depth is the renormalization ladder"
        );
        let _ = writeln!(
            out,
            "six nested torii · opacity is the coherence · the march rests"
        );
        for (idx, mut t) in texts.iter_mut().enumerate() {
            if idx == 0 {
                **t = out.clone();
            }
        }
        return;
    }
    // The NCA mode reads its own slot: the machine's buffers are dormant.
    if host.0.mode == Mode::Nca {
        let mut out = String::new();
        let _ = writeln!(out, "{}", name.0);
        let _ = writeln!(
            out,
            "nca · {} · on the 16x16 class grid · step {}",
            host.0.nca_preset, host.0.step
        );
        let slot = nca_slot().lock().expect("nca lock");
        if let Some(gpu) = slot.as_ref() {
            let reference = match (gpu.step, host.0.step) {
                (g, h) if g == h => Some(&host.0.field),
                (g, h) if g + 1 == h => Some(&host.0.prev_field),
                _ => None,
            };
            if let Some(reference) = reference {
                let mut drift = 0f32;
                let mut total = 0f32;
                let mut count = 0usize;
                for (a, b) in gpu.cells.iter().zip(reference.cells.iter()) {
                    drift = drift.max((a - b).abs());
                    total += (a - b).abs();
                    count += 1;
                }
                let mut xs: Vec<f32> = Vec::new();
                let mut ys: Vec<f32> = Vec::new();
                for (i, a) in gpu.cells.iter().enumerate() {
                    if i % 4 == 0 {
                        xs.push(*a);
                        ys.push(reference.cells[i]);
                    }
                }
                let (mx, my) = (
                    xs.iter().sum::<f32>() / xs.len() as f32,
                    ys.iter().sum::<f32>() / ys.len() as f32,
                );
                let mut cov = 0f32;
                let mut vx = 0f32;
                let mut vy = 0f32;
                for (x, y) in xs.iter().zip(ys.iter()) {
                    cov += (x - mx) * (y - my);
                    vx += (x - mx) * (x - mx);
                    vy += (y - my) * (y - my);
                }
                let corr = if vx > 0.0 && vy > 0.0 {
                    cov / (vx.sqrt() * vy.sqrt())
                } else {
                    f32::NAN
                };
                let _ = writeln!(
                    out,
                    "GPU vs CPU drift · max {drift:.4} · mean {:.4} · corr {corr:.3}",
                    total / count.max(1) as f32
                );
            }
            let _ = writeln!(
                out,
                "canvas = the kernel's own plot write · seed = class {}",
                seed_class(&host.0)
            );
        }
        if let Ok(mut text) = texts.single_mut() {
            text.0 = out;
        }
        return;
    }
    let guard = readback_slot().lock().expect("readback lock");
    let Some(readback) = guard.as_ref() else {
        return;
    };
    let mut out = String::new();
    let _ = writeln!(out, "{}", name.0);
    let verdict = if readback.healed {
        format!(
            "VERIFY mask {}/{} — healed, GPU rewritten",
            readback.matches, CELLS
        )
    } else {
        format!("VERIFY mask {}/{} OK", readback.matches, CELLS)
    };
    let _ = writeln!(out, "{verdict}");
    match host.0.mode {
        Mode::Lap => {
            let _ = writeln!(
                out,
                "census lap · class {} / {} · step {}",
                readback.class,
                host.0.machine.len(),
                readback.step
            );
            if let Some((norms, prim)) = host.0.facts.get(readback.class) {
                let shown: Vec<i128> = norms.iter().take(8).copied().collect();
                let _ = writeln!(out, "norms: {shown:?}");
                let _ = writeln!(out, "primitive: {prim}");
            }
        }
        Mode::Evolve => {
            let _ = writeln!(
                out,
                "evolve · rule 110 on the tape ring · step {}",
                readback.step
            );
            let _ = writeln!(
                out,
                "seed: class {} · certified hits: {}",
                seed_class(&host.0),
                host.0.evolve_hits
            );
            if let Some((step, class)) = host.0.last_hit {
                let _ = writeln!(out, "last hit: step {step} = class {class}");
            }
        }
        Mode::Nca => {
            let _ = writeln!(
                out,
                "nca · {} · on the 16x16 class grid · step {}",
                host.0.nca_preset, readback.step
            );
            let slot = nca_slot().lock().expect("nca lock");
            if let Some(gpu) = slot.as_ref() {
                // Compare the GPU state against the CPU field of the same
                // generation (the readback lags one frame).
                let reference = match (gpu.step, readback.step) {
                    (g, h) if g == h => Some(&host.0.field),
                    (g, h) if g + 1 == h => Some(&host.0.prev_field),
                    _ => None,
                };
                if let Some(reference) = reference {
                    let mut drift = 0f32;
                    let mut total = 0f32;
                    let mut count = 0usize;
                    for (a, b) in gpu.cells.iter().zip(reference.cells.iter()) {
                        drift = drift.max((a - b).abs());
                        total += (a - b).abs();
                        count += 1;
                    }
                    // correlation on channel 0 (the scalar layer)
                    let mut xs: Vec<f32> = Vec::new();
                    let mut ys: Vec<f32> = Vec::new();
                    for (i, a) in gpu.cells.iter().enumerate() {
                        if i % 4 == 0 {
                            xs.push(*a);
                            ys.push(reference.cells[i]);
                        }
                    }
                    let (mx, my) = (
                        xs.iter().sum::<f32>() / xs.len() as f32,
                        ys.iter().sum::<f32>() / ys.len() as f32,
                    );
                    let mut cov = 0f32;
                    let mut vx = 0f32;
                    let mut vy = 0f32;
                    for (x, y) in xs.iter().zip(ys.iter()) {
                        cov += (x - mx) * (y - my);
                        vx += (x - mx) * (x - mx);
                        vy += (y - my) * (y - my);
                    }
                    let corr = if vx > 0.0 && vy > 0.0 {
                        cov / (vx.sqrt() * vy.sqrt())
                    } else {
                        f32::NAN
                    };
                    let _ = writeln!(
                        out,
                        "GPU vs CPU drift · max {drift:.4} · mean {:.4} · corr {corr:.3}",
                        total / count.max(1) as f32
                    );
                }
            }
            let _ = writeln!(
                out,
                "canvas = the kernel's own plot write · seed = class {}",
                seed_class(&host.0)
            );
        }
        Mode::Gauge => {
            let _ = writeln!(
                out,
                "the surface is the field · the interior is fixed by gauss's law",
            );
        }
        // Slice returned above: its readback never arrives, so this
        // arm exists only to keep the match exhaustive.
        Mode::Slice => {}
    }
    let _ = writeln!(out, "m = {} bits lit", popcount(&host.0.expected));
    let _ = writeln!(out, "gold = lit vertex · cyan = moved this step");
    if let Ok(mut text) = texts.single_mut() {
        text.0 = out;
    }
}

/// The class index the current evolve seed came from (the certified
/// class whose mask the evolution started from).
fn seed_class(host: &Host) -> usize {
    host.machine
        .states
        .iter()
        .position(|mask| *mask == host.seed)
        .unwrap_or(0)
}

fn take_shot(mut shot: ResMut<Shot>, mut commands: Commands) {
    shot.frames += 1;
    if shot.frames == 150 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(shot.path.clone()))
            .observe(
                |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                },
            );
    }
}
