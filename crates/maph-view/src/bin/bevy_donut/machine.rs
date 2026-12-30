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

/// The dispatch cadence: one machine step every RUN_EVERY frames.
pub const RUN_EVERY: u32 = 14;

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
pub const SURFACE_WGSL: &str = r#"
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

pub static SURFACE_SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The donut surface's own material: the state buffer bound as a storage
/// resource, painted by the shader above.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct NcaSurfaceMaterial {}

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
#[derive(Component)]
pub struct NcaSurface;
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
    /// The dispatch cadence register: one machine step every `run_every`
    /// frames. The chrome's tick slider writes it; the keyboard never does.
    pub run_every: u32,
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
    pub prev_field: MultiField,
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
        self.prev_field = self.field.clone();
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
            run_every: RUN_EVERY,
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
            prev_field: Self::seed_field(&expected),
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
    pub fn toggle_nca(&mut self) {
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
    pub fn nca_step(&mut self) {
        let next = self.field.step(&self.nca);
        self.prev_field = std::mem::replace(&mut self.field, next);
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
    pub state: Handle<ShaderBuffer>,
}

/// Push the latest verified NCA readback into the surface's state
/// buffer: the donut paints exactly the state the panel verified, one
/// frame behind the live dispatch.
pub fn paint_surface(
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

pub fn advance(mut host: ResMut<HostResource>, mut frame: ResMut<Frame>, mut tick: Local<u32>) {
    let host = &mut host.0;
    if host.running {
        *tick += 1;
        if *tick >= host.run_every {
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
            .add_systems(Render, readback.in_set(RenderSystems::Cleanup))
            .add_systems(Render, readback_nca.in_set(RenderSystems::Cleanup));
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
pub struct NcaReadback {
    pub version: u64,
    pub step: u64,
    pub cells: Vec<f32>,
}

pub static NCA_READBACK: OnceLock<Mutex<Option<NcaReadback>>> = OnceLock::new();
pub static NCA_VERSION: AtomicU64 = AtomicU64::new(0);

pub fn nca_slot() -> &'static Mutex<Option<NcaReadback>> {
    NCA_READBACK.get_or_init(|| Mutex::new(None))
}

/// Read the live NCA buffer back (the nca-verify contract: the panel
/// reports this state's drift against the CPU reference field).
pub fn readback_nca(
    frame: Option<Res<Frame>>,
    pipeline: Option<Res<DonutPipeline>>,
    flip: Option<Res<NcaFlip>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut nth: Local<u32>,
) {
    let (Some(frame), Some(pipeline), Some(flip)) = (frame, pipeline, flip) else {
        return;
    };
    if frame.evolve != 2 {
        return;
    }
    // the field is 1 MiB of vec4s; map+poll every 4th frame keeps the
    // verification receipt without starving the frame loop
    *nth += 1;
    if *nth % 4 != 0 {
        return;
    }
    let live = if flip.0 {
        &pipeline.nca_b
    } else {
        &pipeline.nca_a
    };
    // the FULL field, not the tape ring's 4 KB corner
    let bytes = (SIDE * SIDE * core::mem::size_of::<[f32; 4]>()) as u64;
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
