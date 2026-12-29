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
//! `cargo run --features bevy3d --bin bevy-donut [-- --evolve]`
//! `cargo run --features bevy3d --bin bevy-donut -- --screenshot out/donut.png`
//! (`space` play/pause · `right` step forward · `left` rewind the lap ·
//! `E` flip the dynamics: census lap ↔ evolve · `R` reset to class 0 ·
//! the panel is always on)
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
use std::sync::{mpsc, Mutex, OnceLock};

use bevy::asset::{AssetMetaCheck, AssetPlugin, RenderAssetUsages};
use bevy::camera::Hdr;
use bevy::core_pipeline::schedule::camera_driver;
use bevy::feathers::{dark_theme::create_dark_theme, theme::UiTheme, FeathersPlugins};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::{
    binding_types::{storage_buffer, storage_buffer_read_only},
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, Buffer,
    BufferDescriptor, BufferUsages, CachedComputePipelineId, ComputePassDescriptor,
    ComputePipelineDescriptor, Extent3d, PipelineCache, PrimitiveTopology, ShaderStages,
    TextureDimension, TextureFormat,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderGraph, RenderQueue};
use bevy::render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured};
use bevy::render::view::Tonemapping;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::Shader;

use maph::pipeline::donut::{bit, popcount, primitive, Machine, Mask, CELLS, SIDE, WORDS};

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
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Lap,
    Evolve,
}

impl Host {
    fn load() -> Self {
        let path = checkpoint_path();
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
        }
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
            Mode::Lap => {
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
}

/// The frame the render world acts on, extracted every frame.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct Frame {
    /// Monotone generation: the render world applies this frame's delta
    /// exactly once, when it first sees the generation.
    generation: u64,
    /// The dynamics selector: 0 = the census lap (XOR deltas), 1 = evolve
    /// (rule 110 on the tape ring, ping-pong).
    evolve: u32,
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

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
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
    let name = format!("donut pc · (2,4,2,4) · {} classes", host.machine.len());
    let frame = frame_of(&host);

    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "maph · donut PC · certified class machine".into(),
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
        DonutPlugin,
    ))
    .insert_resource(UiTheme(create_dark_theme()))
    .insert_resource(ClearColor(Color::srgb(0.018, 0.020, 0.026)))
    .insert_resource(DonutName(name))
    .insert_resource(HostResource(host))
    .insert_resource(frame)
    .add_systems(Startup, setup)
    .add_systems(Update, (advance, keys, orbit, panel, update_dots));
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
        evolve: u32::from(host.mode == Mode::Evolve),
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
    mut shaders: ResMut<Assets<Shader>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
) {
    let shader = DonutShader {
        step: shaders.add(Shader::from_wgsl(Cow::from(STEP_WGSL), "donut_step.wgsl")),
        evolve: shaders.add(Shader::from_wgsl(
            Cow::from(EVOLVE_WGSL),
            "donut_evolve.wgsl",
        )),
    };
    commands.insert_resource(shader);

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
        let entity = commands
            .spawn((
                Mesh3d(dot.clone()),
                MeshMaterial3d(lit[phase].clone()),
                Transform::from_translation(torus_point(u, v)),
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
        Text::new("space play/pause · ← → step · E evolve/lap · R reset"),
        TextFont {
            font: assets.load(bevy::feathers::constants::fonts::MONO).into(),
            font_size: FontSize::Px(12.0),
            ..default()
        },
        TextColor(Color::srgb(0.48, 0.58, 0.62)),
    ));
}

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
}

struct DonutPlugin;

impl Plugin for DonutPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractResourcePlugin::<Frame>::default(),
            ExtractResourcePlugin::<DonutShader>::default(),
            ExtractResourcePlugin::<DonutName>::default(),
        ));
        let render_app = app.sub_app_mut(RenderApp);
        render_app
            .insert_resource(Applied(u64::MAX))
            .init_resource::<LiveB>()
            .add_systems(
                Render,
                init_pipeline.run_if(not(resource_exists::<DonutPipeline>)),
            )
            .add_systems(Render, upload_frame.in_set(RenderSystems::Prepare))
            .add_systems(Render, bind.in_set(RenderSystems::PrepareBindGroups))
            .add_systems(RenderGraph, dispatch.before(camera_driver))
            .add_systems(Render, readback.in_set(RenderSystems::Cleanup));
    }
}

#[derive(Resource)]
struct DonutPipeline {
    layout: BindGroupLayoutDescriptor,
    step: CachedComputePipelineId,
    evolve_layout: BindGroupLayoutDescriptor,
    evolve: CachedComputePipelineId,
    state: Buffer,
    state_b: Buffer,
    nbr: Buffer,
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
    commands.insert_resource(DonutPipeline {
        layout,
        step,
        evolve_layout,
        evolve,
        state,
        state_b,
        nbr,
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

/// Upload this frame's delta + params every frame (idempotent writes; the
/// state buffer only ever changes through the GPU's own step or the heal).
/// The dispatch applies each generation exactly once.
fn upload_frame(
    frame: Option<Res<Frame>>,
    pipeline: Option<Res<DonutPipeline>>,
    queue: Res<RenderQueue>,
) {
    let (Some(frame), Some(pipeline)) = (frame, pipeline) else {
        return;
    };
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

#[derive(Resource)]
struct DonutBind {
    lap: BindGroup,
    evolve_ab: BindGroup,
    evolve_ba: BindGroup,
    step: CachedComputePipelineId,
    evolve: CachedComputePipelineId,
}

fn bind(
    mut commands: Commands,
    pipeline: Option<Res<DonutPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
) {
    let Some(pipeline) = pipeline else {
        return;
    };
    let lap_layout = pipeline_cache.get_bind_group_layout(&pipeline.layout);
    let evolve_layout = pipeline_cache.get_bind_group_layout(&pipeline.evolve_layout);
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
    commands.insert_resource(DonutBind {
        lap,
        evolve_ab,
        evolve_ba,
        step: pipeline.step,
        evolve: pipeline.evolve,
    });
}

/// Which state buffer the last dispatch left live: false = A, true = B.
#[derive(Resource, Default)]
struct LiveB(bool);

fn dispatch(
    mut context: RenderContext,
    frame: Option<Res<Frame>>,
    bind: Option<Res<DonutBind>>,
    mut applied: ResMut<Applied>,
    mut live_b: ResMut<LiveB>,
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
    let (group, id, new_live) = match frame.evolve {
        0 => (&bind.lap, bind.step, false),
        _ if live_b.0 => (&bind.evolve_ba, bind.evolve, false),
        _ => (&bind.evolve_ab, bind.evolve, true),
    };
    let Some(pipeline) = pipeline_cache.get_compute_pipeline(id) else {
        return;
    };
    applied.0 = frame.generation;
    live_b.0 = new_live;
    let mut pass = context
        .command_encoder()
        .begin_compute_pass(&ComputePassDescriptor::default());
    pass.set_bind_group(0, group, &[]);
    pass.set_pipeline(pipeline);
    pass.dispatch_workgroups(1, 1, 1);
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
    let Some(host) = host.as_ref() else {
        if let Ok(mut text) = texts.single_mut() {
            text.0 = out;
        }
        return;
    };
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
