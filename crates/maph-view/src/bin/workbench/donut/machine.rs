//! The certified machine and its render plumbing: the CPU's exact
//! state, the GPU kernels, the readback contract.
//!
//! This is the donut PC's runtime — everything the views draw from.
//! The shell (window, camera orbit, panel, keys, geometry, spawn) stays
//! in the crate root; this module owns state and computation: Host,
//! Frame, the step/evolve WGSL, the pipeline (init, bind, dispatch),
//! the readback contract (both the machine's and the NCA's), and the
//! painting. The register discipline again: the state buffers are
//! uploaded once at setup and only deltas move through the machine.

use std::borrow::Cow;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};

use bevy::asset::RenderAssetUsages;
use bevy::core_pipeline::schedule::camera_driver;
use bevy::prelude::*;
use bevy::render::Render;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::mesh::MeshVertexBufferLayoutRef;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    AsBindGroup, BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    Buffer, BufferDescriptor, BufferUsages, CachedComputePipelineId, ComputePassDescriptor,
    ComputePipelineDescriptor, PipelineCache, RenderPipelineDescriptor, ShaderStages, ShaderType,
    SpecializedMeshPipelineError, StorageTextureAccess, TextureFormat, UniformBuffer,
    binding_types::{storage_buffer, storage_buffer_read_only, texture_storage_2d, uniform_buffer},
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderGraph, RenderQueue};
use bevy::render::storage::ShaderBuffer;
use bevy::render::texture::GpuImage;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::render::{RenderApp, RenderSystems};
use bevy::shader::{Shader, ShaderRef};

use maph::pipeline::donut::{CELLS, Machine, Mask, SIDE, WORDS, bit, popcount, primitive};
use maph::pipeline::nca::{MultiField, MultiNca};

use super::party::Theme;

/// The dispatch cadence: one machine step per TICK_MS of wall-clock
/// time. The simulation clock is TIME, not frames — decoupled, so a
/// capped or reactive render loop, a dropped frame or a hitch never
/// changes the step rate (a hitch replays at most four steps).
pub const TICK_MS: u32 = 233; // ≈ 14 frames at 60 fps, the old cadence

/// The WGSL step: out[i] = (xor(bit, delta), delta, class/34, moved). The
/// XOR of two 0/1 values is |a - b| — exact in f32, no branch, no drift.
pub const STEP_WGSL: &str = r#"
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
pub const SURFACE_WGSL: &str = r#"struct FragmentIn {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

// The eye, pushed by the control system: view bindings are NOT in scope
// in a Material fragment shader (camera_position failed validation with
// "no definition in scope"), so the camera rides the material's uniform
// exactly like the gauge surfaces' GaugeParams.
struct SurfaceCam {
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
    pad: f32,
};

// The kernel's own plot: the nca compute shader textureStores the
// colorized field into the plot texture every dispatch; the surface
// samples it directly — zero copies, no readback, no shadow buffer.
@group(3) @binding(0) var plot: texture_2d<f32>;
@group(3) @binding(1) var<uniform> eye: SurfaceCam;

@fragment
fn fragment(mesh: FragmentIn) -> @location(0) vec4<f32> {
    // the plot is the 16x16 class grid (SIDE), one texel per cell — the
    // kernel textureStores id.x/id.y directly. Sampling it at 256 read
    // out of bounds everywhere except the first 1/16 of the UVs: ONE
    // TILE showed and the rest of the torus was black.
    let side = 16.0;
    var px = vec2<i32>(floor(fract(mesh.uv) * side));
    px = clamp(px, vec2<i32>(0, 0), vec2<i32>(15, 15));
    let base = textureLoad(plot, px, 0);
    // A fresnel rim: the grazing-angle silhouette lifts toward cyan
    // light, so the torus reads as a lit volume from any angle —
    // edge-on included — instead of a flat one-shade slab.
    let n = normalize(mesh.world_normal);
    let v = normalize(vec3<f32>(eye.cam_x, eye.cam_y, eye.cam_z) - mesh.world_position.xyz);
    let fres = pow(1.0 - abs(dot(n, v)), 3.0);
    let rim = vec3<f32>(0.30, 0.85, 0.95) * fres * 1.4;
    return vec4(base.rgb + rim, 1.0);
}
"#;

pub static SURFACE_SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The donut surface's own material: the plot texture bound as a sampled
/// texture, the eye as a 16-byte uniform the control system pushes.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct NcaSurfaceMaterial {
    /// The kernel's plot texture: written by the nca compute dispatch
    /// every step, sampled by the surface fragment — the only display
    /// path, no readback in it.
    #[texture(0)]
    pub plot: Handle<Image>,
    /// The eye: the fresnel rim needs the camera, and a Material
    /// fragment shader has no view bindings in scope.
    #[uniform(1)]
    pub params: NcaSurfaceParams,
}

/// The eye uniform (16 bytes): field names are free — the derive makes
/// the layout, the WGSL declares its own `SurfaceCam` struct.
#[derive(ShaderType, Clone, Default)]
pub struct NcaSurfaceParams {
    pub cam_x: f32,
    pub cam_y: f32,
    pub cam_z: f32,
    pub pad: f32,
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
#[derive(Component)]
pub struct NcaSurface;

/// The WGSL state surface: the machine's own 16x16 cells painted on the
/// torus in the census lap and evolve modes — gold = a lit vertex, cyan
/// = a bit that moved this step, dark = void (the panel's legend is
/// this shader). Cell gutters keep the lattice readable; a fresnel rim
/// lifts the silhouette. The cells come from the CPU machine (the exact
/// state), uploaded into a same-length ShaderBuffer whenever the state,
/// the class or the paint moves.
pub const STATE_SURFACE_WGSL: &str = r#"
struct FragmentIn {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

struct StatePaint {
    lit: vec4<f32>,   // xyz = the lit cell colour; w = cells per side
    moved: vec4<f32>, // xyz = the moved-bit colour
    base: vec4<f32>,  // xyz = the void cell colour
    rim: vec4<f32>,   // xyz = the fresnel rim colour
    cam: vec4<f32>,   // xyz = the eye
};

@group(3) @binding(0) var<storage, read> cells: array<vec4<f32>>;
@group(3) @binding(1) var<uniform> paint: StatePaint;

@fragment
fn fragment(mesh: FragmentIn) -> @location(0) vec4<f32> {
    let side = paint.lit.w;
    let grid = fract(mesh.uv) * side;
    let cell = clamp(vec2<i32>(floor(grid)), vec2<i32>(0, 0), vec2<i32>(i32(side) - 1, i32(side) - 1));
    let s = cells[cell.y * i32(side) + cell.x];
    // the cell gutter: a dark seam between cells reads as the lattice
    let f = fract(grid);
    let edge = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
    let gutter = smoothstep(0.02, 0.10, edge);
    var col = paint.base.rgb;
    if (s.x > 0.5) { col = paint.lit.rgb; }
    if (s.y > 0.5) { col = paint.moved.rgb; }
    col = col * gutter;
    let n = normalize(mesh.world_normal);
    let v = normalize(paint.cam.xyz - mesh.world_position.xyz);
    let fres = pow(1.0 - abs(dot(n, v)), 3.0);
    return vec4<f32>(col + paint.rim.rgb * fres, 1.0);
}
"#;

pub static STATE_SURFACE_SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The state surface's paint uniform (5 × vec4): the theme's colours
/// (tape = lit gold, wire = moved cyan) and the eye for the rim.
#[derive(ShaderType, Clone)]
pub struct StatePaintParams {
    pub lit: Vec4,
    pub moved: Vec4,
    pub base: Vec4,
    pub rim: Vec4,
    pub cam: Vec4,
}

/// The state surface's material: the cell buffer read as storage, the
/// paint as a uniform.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct StateSurfaceMaterial {
    #[storage(0, read_only)]
    pub cells: Handle<ShaderBuffer>,
    #[uniform(1)]
    pub paint: StatePaintParams,
}

impl Material for StateSurfaceMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(
            STATE_SURFACE_SHADER
                .get()
                .expect("the state surface shader is registered in setup")
                .clone(),
        )
    }

    /// Double-sided, like the other surfaces: the wrap shows from inside
    /// the hole.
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
pub struct StateSurface;

/// The state surface's handles: the 256-cell buffer and the material.
#[derive(Resource, Clone)]
pub struct StateGrid {
    pub cells: Handle<ShaderBuffer>,
    pub material: Handle<StateSurfaceMaterial>,
}

/// Upload the machine's exact cells into the state surface's buffer
/// whenever the state, the class or the paint moves. The moved mask is
/// the executed delta in the census lap and the changed bits (new XOR
/// old) in evolve, where the ring rule has no stored delta.
pub fn state_upload(
    host: Option<Res<HostResource>>,
    theme: Option<Res<Theme>>,
    grid: Option<Res<StateGrid>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut mats: ResMut<Assets<StateSurfaceMaterial>>,
    mut last: Local<Option<(Mask, Mask, usize, [f32; 16])>>,
    mut prev: Local<Option<Mask>>,
) {
    let (Some(host), Some(theme), Some(grid)) = (host, theme, grid) else {
        return;
    };
    let host = &host.0;
    let moved: Mask = if host.mode == Mode::Evolve {
        let old = prev.unwrap_or(host.expected);
        std::array::from_fn(|i| old[i] ^ host.expected[i])
    } else {
        host.delta
    };
    *prev = Some(host.expected);
    // the paint colours ride the theme (tape = lit gold, wire = moved cyan)
    let tape = theme.tape.to_linear();
    let wire = theme.wire.to_linear();
    let void = theme.void.to_linear();
    let paint = [
        tape.red,
        tape.green,
        tape.blue,
        SIDE as f32,
        wire.red,
        wire.green,
        wire.blue,
        0.0,
        void.red * 3.0,
        void.green * 3.0,
        void.blue * 3.0,
        0.0,
        wire.red * 0.8,
        wire.green * 0.8,
        wire.blue * 0.8,
        0.0,
    ];
    let key = (host.expected, moved, host.class, paint);
    if last.as_ref() == Some(&key) {
        return;
    }
    *last = Some(key);
    if let Some(mut mat) = mats.get_mut(&grid.material) {
        mat.paint.lit = Vec4::new(paint[0], paint[1], paint[2], paint[3]);
        mat.paint.moved = Vec4::new(paint[4], paint[5], paint[6], paint[7]);
        mat.paint.base = Vec4::new(paint[8], paint[9], paint[10], paint[11]);
        mat.paint.rim = Vec4::new(paint[12], paint[13], paint[14], paint[15]);
    }
    if let Some(mut buf) = buffers.get_mut(&grid.cells) {
        let mut data: Vec<f32> = Vec::with_capacity(CELLS * 4);
        let class_fraction = host.class as f32 / host.machine.len().max(1) as f32;
        for i in 0..CELLS {
            data.push(f32::from(bit(&host.expected, i)));
            data.push(f32::from(bit(&moved, i)));
            data.push(class_fraction);
            data.push(0.0);
        }
        buf.clear();
        buf.extend_from_slice(&data);
    }
}

/// The eye for the surfaces that carry a fresnel rim: pushed to the
/// material uniforms every frame (a Material fragment shader cannot see
/// the view bindings — `camera_position` is out of scope there).
pub fn surface_cam(
    cams: Query<&Transform, With<Camera3d>>,
    surface: Option<Res<SurfaceMaterial>>,
    grid: Option<Res<StateGrid>>,
    mut nca_mats: ResMut<Assets<NcaSurfaceMaterial>>,
    mut state_mats: ResMut<Assets<StateSurfaceMaterial>>,
) {
    let Ok(cam) = cams.single() else {
        return;
    };
    let c = cam.translation;
    if let Some(s) = surface {
        if let Some(mut mat) = nca_mats.get_mut(&s.material) {
            mat.params.cam_x = c.x;
            mat.params.cam_y = c.y;
            mat.params.cam_z = c.z;
        }
    }
    if let Some(g) = grid {
        if let Some(mut mat) = state_mats.get_mut(&g.material) {
            mat.paint.cam = Vec4::new(c.x, c.y, c.z, 0.0);
        }
    }
}
/// The WGSL evolve step: rule 110 on the tape ring through the machine's
/// two lanes, ping-pong (the rule reads neighbours another thread may
/// write, so src and dst are distinct buffers). The neighbour LUT is a
/// buffer of per-cell vec4s: x = the left cell's vertex index, y = the
/// right's — the shift-neighbours on the de Bruijn tape. All arithmetic
/// is on 0/1 f32, so the lanes are exact: core = |c - r|, the value-AND
/// correction = c·r·(1 - l), and the XOR of two 0/1 values is their
/// absolute difference.
pub const EVOLVE_WGSL: &str = r#"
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

pub fn checkpoint_path() -> String {
    std::env::var("DONUT_CHECKPOINT")
        .unwrap_or_else(|_| "/Users/packy/haskell-playground/cert/bell_2244_34classes.masks".into())
}

/// The host-side machine: the CPU's exact state, one frame ahead of the GPU's.
pub struct Host {
    pub machine: Machine,
    /// Each class's exact norms and primitive flag, for the panel.
    pub facts: Vec<(Vec<i128>, bool)>,
    pub class: usize,
    pub step: u64,
    pub running: bool,
    /// The dispatch cadence register: one machine step per `tick_ms`
    /// milliseconds of wall-clock time (the simulation clock; the
    /// render loop's pace never enters). The chrome's tick slider writes
    /// it; the keyboard never does.
    pub tick_ms: u32,
    pub delta: Mask,
    pub expected: Mask,
    /// Monotone execution counter: bumped on every execute and reset. The
    /// render world applies a delta exactly once per generation, so the
    /// XOR never lands twice on the same state.
    pub generation: u64,
    /// The dynamics: the census lap replays the certified class order;
    /// evolve runs rule 110 on the tape ring through the machine's two
    /// lanes (`pipeline::donut::ring_step`, the #246 bridge).
    pub mode: Mode,
    /// The evolve seed: the certified class mask the evolution started from.
    pub seed: Mask,
    /// How many evolved states landed on a certified class mask (the
    /// measured answer so far: zero — the census is statics, the
    /// evolution is dynamics that never returns to it).
    pub evolve_hits: u32,
    pub last_hit: Option<(u64, usize)>,
    /// The Neural-Patterns kernel and the CPU reference field for the
    /// texture mode: exact on the CPU, and the GPU drift against it is
    /// the number the panel reports (the nca-verify contract).
    pub nca: MultiNca,
    pub nca_preset: String,
    pub field: MultiField,
    /// The field one step back, so the panel can compare the GPU
    /// readback (which lags one frame) against the matching generation.
    /// Bumped whenever the NCA mode is (re-)entered, so the render world
    /// re-seeds its buffers exactly once.
    pub nca_epoch: u64,
}

/// The presets the arrows cycle through, in the site's own order.
pub const NCA_PRESETS: [&str; 9] = [
    "game_of_life",
    "rule30",
    "worms",
    "fabric",
    "stars",
    "slime_mold",
    "waves",
    "mitosis",
    "pathways",
];

impl Host {
    /// Swap the running preset live: the kernel, the field (seeded from the
    /// preset's own initial state), and a new epoch so the render world
    /// re-seeds the ping-pong buffers. Nothing restarts.
    pub fn set_nca_preset(&mut self, preset: &str) {
        let Some((nca, initial)) = MultiNca::from_preset(preset) else {
            return;
        };
        self.nca = nca;
        self.nca_preset = preset.to_string();
        self.field = self.nca.init(initial, SIDE, SIDE, 0x5eed);
        self.nca_epoch += 1;
        self.generation += 1;
    }

    /// Step through the preset table.
    pub fn cycle_nca(&mut self, direction: isize) {
        let index = NCA_PRESETS
            .iter()
            .position(|p| *p == self.nca_preset)
            .unwrap_or(0);
        let count = NCA_PRESETS.len() as isize;
        let next = (index as isize + direction).rem_euclid(count) as usize;
        self.set_nca_preset(NCA_PRESETS[next]);
    }
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Mode {
    #[default]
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
    /// The atlas: every torus of the workbench on one screen (static
    /// overlay of exact fields, see `atlas.rs`).
    Atlas,
}

impl Mode {
    /// The short label the HUD's mode chip shows.
    pub fn label(self) -> &'static str {
        match self {
            Mode::Lap => "LAP",
            Mode::Evolve => "EVOLVE",
            Mode::Nca => "NCA",
            Mode::Gauge => "GAUGE",
            Mode::Slice => "SLICE",
            Mode::Atlas => "ATLAS",
        }
    }
}

/// The accent colour each view's chip wears: one role per view, matching
/// the palette that view paints with.
pub fn mode_accent(mode: Mode) -> Color {
    match mode {
        Mode::Lap => Color::srgb(0.98, 0.80, 0.32), // gold: the census
        Mode::Evolve => Color::srgb(1.00, 0.45, 0.72), // rose: the run
        Mode::Nca => Color::srgb(0.55, 0.85, 1.00), // ice: the texture
        Mode::Gauge => Color::srgb(0.50, 0.95, 0.78), // mint: the field
        Mode::Slice => Color::srgb(0.72, 0.60, 1.00), // violet: the bulk
        Mode::Atlas => Color::srgb(0.88, 0.95, 1.00), // white-ice: the map
    }
}

/// The certified checkpoint, inlined for the web (a browser has no
/// filesystem) and read from disk on the native targets.
#[cfg(target_arch = "wasm32")]
const CHECKPOINT_TEXT: &str = include_str!("../../../assets/bell_2244_34classes.masks");

impl Host {
    pub fn load() -> Self {
        #[cfg(target_arch = "wasm32")]
        let (scenario, rays, masks) = maph::search::gale_dd::parse_checkpoint_text(CHECKPOINT_TEXT)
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
            tick_ms: TICK_MS,
            delta: [0; WORDS],
            expected,
            generation: 0,
            mode: Mode::Lap,
            seed: expected,
            evolve_hits: 0,
            last_hit: None,
            nca: MultiNca::from_preset("game_of_life")
                .expect("the game_of_life preset exists")
                .0,
            nca_preset: "game_of_life".to_string(),
            field: Self::seed_field(&expected),
            nca_epoch: 0,
        }
    }

    /// The NCA seed: the certified class mask laid on the 16x16 grid by
    /// the cord scan (bit 16*row + column -> texel (column, row)), the
    /// certified statics as the texture's initial state.
    pub fn seed_field(expected: &Mask) -> MultiField {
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
    pub fn execute(&mut self, to: usize) {
        self.delta = self.machine.delta(self.class, to);
        let mut state = self.machine.state(self.class);
        maph::pipeline::donut::step(&mut state, &self.delta);
        debug_assert_eq!(state, self.machine.state(to), "the CPU step is exact");
        self.class = to;
        self.expected = self.machine.state(to);
        self.step += 1;
        self.generation += 1;
    }

    pub fn step_forward(&mut self) {
        let to = self.machine.program(self.class);
        self.execute(to);
    }

    pub fn step_backward(&mut self) {
        let to = if self.class == 0 {
            self.machine.len() - 1
        } else {
            self.class - 1
        };
        self.execute(to);
    }

    pub fn reset(&mut self) {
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
    pub fn evolve_step(&mut self) {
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
    pub fn toggle_mode(&mut self) {
        match self.mode {
            Mode::Lap | Mode::Nca | Mode::Gauge | Mode::Slice | Mode::Atlas => {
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
    pub fn toggle_nca(&mut self) {
        if self.mode == Mode::Nca {
            self.reset();
        } else {
            let _ = Mode::Gauge; // gauge -> nca is also a plain enter
            self.mode = Mode::Nca;
            self.field = Self::seed_field(&self.expected);
            self.nca_epoch += 1;
            self.generation += 1;
        }
    }

    /// One NCA step: the CPU reference field advances through the same
    /// kernel the GPU runs; the panel reports their drift.
    pub fn nca_step(&mut self) {
        let next = self.field.step(&self.nca);
        self.step += 1;
        self.generation += 1;
    }
}

/// The frame the render world acts on, extracted every frame.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct Frame {
    /// Monotone generation: the render world applies this frame's delta
    /// exactly once, when it first sees the generation.
    pub generation: u64,
    /// The dynamics selector: 0 = the census lap (XOR deltas), 1 = evolve
    /// (rule 110 on the tape ring, ping-pong), 2 = the NCA texture mode.
    pub evolve: u32,
    /// Bumped on every entry into the NCA mode: the render world re-seeds
    /// its NCA buffers exactly once per epoch.
    pub nca_epoch: u64,
    /// The NCA seed cells, row-major [y][x][channel] (1 KiB x 4 f32).
    pub nca_seed: Vec<f32>,
    /// One f32 (0.0/1.0) per cell: the delta being executed this frame.
    pub delta: Vec<f32>,
    pub class: f32,
    pub classes: f32,
    pub step: f32,
    pub moved: f32,
    /// The CPU's expected state, one f32 per cell. The render world writes
    /// this on init and on heal, so the GPU state is only ever this or one
    /// exact delta away from it.
    pub expected: Vec<f32>,
}

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct DonutName(pub String);

#[derive(Resource)]
pub struct HostResource(pub Host);

/// Rebuild the extracted frame from the host's exact state.
pub fn frame_of(host: &Host) -> Frame {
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
            Mode::Atlas => 5,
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

#[derive(Clone)]
pub struct Readback {
    pub version: u64,
    pub step: u64,
    pub class: usize,
    pub bits: Vec<bool>,
    pub moved: Vec<bool>,
    /// The match verdict: how many of the 256 cells agree with the CPU.
    pub matches: usize,
    pub healed: bool,
}

pub static READBACK: OnceLock<Mutex<Option<Readback>>> = OnceLock::new();
pub static READBACK_VERSION: AtomicU64 = AtomicU64::new(0);

pub fn readback_slot() -> &'static Mutex<Option<Readback>> {
    READBACK.get_or_init(|| Mutex::new(None))
}

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct DonutPlot(pub Handle<Image>);

/// The surface's material and state-buffer handles, so the frame system
/// can repaint the canvas from the verified NCA readback.
#[derive(Resource)]
pub struct SurfaceMaterial {
    pub material: Handle<NcaSurfaceMaterial>,
}

/// The simulation clock: accumulate wall-clock time and step once per
/// `tick_ms`, independent of how many frames rendered. A hitch replays
/// at most four steps (no spiral of death); pause resets the backlog.
pub fn advance(
    mut host: ResMut<HostResource>,
    mut frame: ResMut<Frame>,
    time: Res<Time>,
    mut backlog: Local<f64>,
) {
    let host = &mut host.0;
    if host.running {
        let period = host.tick_ms as f64 / 1000.0;
        *backlog = (*backlog + time.delta_secs_f64()).min(period * 4.0);
        while *backlog >= period {
            *backlog -= period;
            match host.mode {
                Mode::Lap => host.step_forward(),
                Mode::Evolve => host.evolve_step(),
                Mode::Nca => host.nca_step(),
                Mode::Gauge | Mode::Slice | Mode::Atlas => {}
            }
        }
    } else {
        *backlog = 0.0;
    }
    *frame = frame_of(host);
}

// ---------------------------------------------------------------------------
// Render world: one state buffer, the delta buffer, one dispatch, one readback
// ---------------------------------------------------------------------------

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct DonutShader {
    pub step: Handle<Shader>,
    pub evolve: Handle<Shader>,
    pub nca: Handle<Shader>,
}

pub struct DonutPlugin;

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
            .add_systems(Render, readback.in_set(RenderSystems::Cleanup));
    }
}

#[derive(Resource)]
pub struct DonutPipeline {
    pub layout: BindGroupLayoutDescriptor,
    pub step: CachedComputePipelineId,
    pub evolve_layout: BindGroupLayoutDescriptor,
    pub evolve: CachedComputePipelineId,
    pub nca_layout: BindGroupLayoutDescriptor,
    pub nca: CachedComputePipelineId,
    pub paint: Buffer,
    pub state: Buffer,
    pub state_b: Buffer,
    pub nbr: Buffer,
    pub nca_a: Buffer,
    pub nca_b: Buffer,
    pub nca_staging: Buffer,
    pub delta: Buffer,
    pub params: Buffer,
    pub staging: Buffer,
}

pub fn init_pipeline(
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
    // The NCA lane runs the SIDE x SIDE four-channel field (the texture
    // mode), NOT the tape ring — its buffers hold SIDE*SIDE vec4s, and
    // its dispatch grid covers the full square at workgroup_size(8,8).
    let nca_words = (SIDE * SIDE * core::mem::size_of::<[f32; 4]>()) as u64;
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
        nca_words,
        BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
    );
    let nca_b = buffer(
        "donut.nca_b",
        nca_words,
        BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
    );
    let nca_staging = buffer(
        "donut.nca_readback",
        nca_words,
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
pub fn upload_frame(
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
pub struct Applied(u64);

/// Which side the NCA's next dispatch reads from; the live buffer is the
/// other one (the last dispatch's destination).
#[derive(Resource, Default)]
pub struct NcaFlip(bool);

/// The NCA epoch the render world last re-seeded for.
#[derive(Resource, Default)]
pub struct NcaEpochSeen(u64);

#[derive(Resource)]
pub struct DonutBind {
    pub lap: BindGroup,
    pub evolve_ab: BindGroup,
    pub evolve_ba: BindGroup,
    pub nca_ab: BindGroup,
    pub nca_ba: BindGroup,
    pub step: CachedComputePipelineId,
    pub evolve: CachedComputePipelineId,
    pub nca: CachedComputePipelineId,
}

pub fn bind(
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
pub struct LiveB(bool);

/// The NCA seed: on each new epoch the render world writes the CPU's
/// seed field into both ping-pong buffers exactly once.
pub fn reset_nca(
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

pub fn dispatch(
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
    // The NCA module is workgroup_size(8, 8) over the SIDE x SIDE field:
    // the full square needs SIDE/8 workgroups per axis. (The old 2x2
    // dispatch covered a 16x16 corner of the 256x256 texture — the field
    // stepped 0.4% of itself, which read as "nothing evolves".)
    let (side_x, side_y) = match frame.evolve {
        2 => (SIDE as u32 / 8, SIDE as u32 / 8),
        _ => (1u32, 1u32),
    };
    pass.dispatch_workgroups(side_x, side_y, 1);
}

/// Read the state back and check it against the CPU's expected mask. On a
/// mismatch: heal (rewrite the state buffer from `expected`) and say so.
pub fn readback(
    frame: Option<Res<Frame>>,
    pipeline: Option<Res<DonutPipeline>>,
    live_b: Res<LiveB>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut seen: Local<Option<u64>>,
) {
    let (Some(frame), Some(pipeline)) = (frame, pipeline) else {
        return;
    };
    if frame.evolve >= 2 {
        // The NCA texture mode: the machine's buffers are dormant, and
        // the NCA lane has its own readback. The gauge mode rests.
        return;
    }
    // The state only changes once per generation (dispatch already gates
    // on it). Reading back — a blocking device.poll(wait) — EVERY frame
    // stalled the render thread against the GPU at display refresh rate;
    // verify once per generation instead.
    if *seen == Some(frame.generation) {
        return;
    }
    *seen = Some(frame.generation);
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
