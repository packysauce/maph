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
//! mask, not a rendering of it. If a frame ever disagrees (a dropped delta,
//! a reset race), the CPU rewrites the state buffer and the panel says so —
//! the window cannot drift from the mathematics it displays.
//!
//! The torus is the tape: the vertex index is an 8-bit word `a1 a0 b1 b0`
//! over `Z/4` (the de Bruijn graph `B(4, 4)`, `number::de_bruijn`'s own
//! position in the de Bruijn cycle — the shift order where consecutive
//! words share three of four letters — wound on the donut as a (16, 1)
//! coil, 16 poloidal laps per toroidal lap. Gold = lit vertex, white-hot =
//! the bits this step moved, void = dark; the phase colors are the word's
//! Alice digits mod 2, the same four phases the web page paints. The
//! wireframe is the axis, the 16 meridians and orbits, and the tape coil
//! itself as a gold filament; the camera auto-orbits like the page.
//!
//! **The texture mode is the NCA painting the donut itself.** `pipeline::nca`'s
//! MultiNCA kernel (the Neural-Patterns drawing code) runs on the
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
//! certified hits — how often the evolution revisits the census. The
//! measured answer so far: never (512 steps from all 34 seeds, zero
//! hits) — the class walk is the statics, the evolution is dynamics.
//!
//! # The workbench at a glance
//!
//! One torus, one certified machine, five views, one register file:
//!
//! | view   | key | what the surface is | clock |
//! |--------|-----|---------------------|-------|
//! | lap    | E   | the 34 certified class masks, one per census step (gold = lit, cyan = moved this step) | step (`←` `→`) |
//! | evolve | E   | rule 110 on the de Bruijn tape ring, seeded from a class | step |
//! | nca    | N   | `pipeline::nca`'s own plot texture, seeded from a class | step (`←` `→` cycles presets) |
//! | gauge  | G   | the solved U(1) field on the blanket lattice: matter phase = hue, plaquette flux = twist | descent (`D`) |
//! | slice  | S   | the bulk: the same field ray-marched through the tube, six ladder shells | descent (`D`) |
//! | atlas  | A   | every torus at once: machine, ring, blanket, gauge, ladder, hex, SU(2) | static |
//!
//! The state is one `Host` in `machine.rs` (mode, tick cadence, seed,
//! step, generation, readback). The keyboard (`keys`) and the feathers
//! workstation (mode radios, tick slider, descend toggle) write the same
//! registers; the panel only reads. Every GPU frame of a readback-gated
//! view is compared with the exact CPU reference, and the VERIFY line is
//! that receipt: a disagreeing frame heals the buffer and says so.
//!
//! Chrome: the readout card (top left: title, mode chip, divider, body),
//! the keymap strip (bottom left), the workstation card (right). All of
//! it is inked from the live `Theme` by `paint_ui`: `T` swaps the whole
//! palette (party/lab) and the mode chip wears the current view's accent.
use std::borrow::Cow;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};

use bevy::asset::{AssetMetaCheck, AssetPlugin, RenderAssetUsages};
use bevy::camera::Hdr;
use bevy::core_pipeline::schedule::camera_driver;
use bevy::feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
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

mod atlas;
mod feathers;
mod gauge;
mod party;
use atlas::AtlasRoot;
use feathers::{ChromeCard, FeathersChromePlugin};
use gauge::{
    GAUGE_SLICE_SHADER, GAUGE_SURFACE_SHADER, GaugeSlice, GaugeSliceMaterial, GaugeState,
    GaugeSurface, GaugeSurfaceMaterial, gauge_descend, gauge_drift, spawn_gauge,
};
use party::{
    Party, PartyOnly, Theme, ThemeMaterials, apply as apply_party, make_theme, spawn_grid,
    terrain_update,
};
mod machine;
use machine::*;

/// The torus side the window shows; the machine's own [`SIDE`].
const PIXELS: u32 = SIDE as u32;
/// Auto-run advances one class every N frames.
/// emitter reads; `DONUT_CHECKPOINT` overrides).

#[derive(Resource)]
struct Shot {
    path: String,
    frames: u32,
}

/// BRP hook: spawn an entity carrying this component through the bevy-mcp
/// bridge (`world.spawn_entity`, value `{"path": "…png"}`) and the primary
/// window is captured to `path` a few frames later — no exit, unlike
/// `--screenshot`. Registered as a reflect component so BRP can see it.
#[derive(Component, Reflect, Clone, Debug)]
#[reflect(Component)]
pub struct Snap {
    pub path: String,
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

/// The donut scene: the certified class machine on the torus — the
/// workbench's home view.
pub struct DonutScene;

impl Plugin for DonutScene {
    fn build(&self, app: &mut App) {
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
        if arguments.iter().any(|a| a == "--atlas") {
            host.mode = Mode::Atlas;
            host.generation += 1;
        }
        let name = format!("donut pc · (2,4,2,4) · {} classes", host.machine.len());
        let frame = frame_of(&host);

        // Simulation time is decoupled from frame time (advance runs on Time,
        // not frame counts), so the render loop can be paced for heat without
        // touching the step rate: reactive 1/60 s while focused (a 60 Hz cap,
        // not ProMotion's 120), low-power 1 s while unfocused.
        app.insert_resource(bevy::winit::WinitSettings::mobile());
        app.add_plugins(FeathersChromePlugin);

        // The surface shader registers as a proper runtime asset after the
        // DefaultPlugins build (Assets<Shader> exists), and before the
        // MaterialPlugin build, which resolves fragment_shader().
        let surface_shader =
            app.world_mut()
                .resource_mut::<Assets<Shader>>()
                .add(Shader::from_wgsl(
                    Cow::from(SURFACE_WGSL),
                    "donut_surface.wgsl",
                ));
        let _ = SURFACE_SHADER.set(surface_shader);
        let state_shader = app
            .world_mut()
            .resource_mut::<Assets<Shader>>()
            .add(Shader::from_wgsl(
                Cow::from(STATE_SURFACE_WGSL),
                "donut_state_surface.wgsl",
            ));
        let _ = STATE_SURFACE_SHADER.set(state_shader);
        let gauge_shader = app
            .world_mut()
            .resource_mut::<Assets<Shader>>()
            .add(Shader::from_wgsl(
                Cow::from(gauge::GAUGE_SURFACE_WGSL),
                "donut_gauge_surface.wgsl",
            ));
        let _ = GAUGE_SURFACE_SHADER.set(gauge_shader);
        let slice_shader = app
            .world_mut()
            .resource_mut::<Assets<Shader>>()
            .add(Shader::from_wgsl(
                Cow::from(gauge::GAUGE_SLICE_WGSL),
                "donut_gauge_slice.wgsl",
            ));
        let _ = GAUGE_SLICE_SHADER.set(slice_shader);

        // The Bevy Remote Protocol and the base plugins are the app's; this
        // scene adds its materials, its render plugin, its resources and its
        // systems gated on its own state.
        app.add_plugins((
            MaterialPlugin::<NcaSurfaceMaterial>::default(),
            MaterialPlugin::<StateSurfaceMaterial>::default(),
            MaterialPlugin::<GaugeSurfaceMaterial>::default(),
            MaterialPlugin::<GaugeSliceMaterial>::default(),
            DonutPlugin,
        ))
        .register_type::<Theme>()
        .register_type::<Party>()
        .register_type::<Snap>()
        .register_type::<Orbit>()
        .insert_resource(Party(true))
        .insert_resource(Theme::party())
        .insert_resource(DonutName(name))
        .insert_resource(HostResource(host))
        .insert_resource(frame)
        .add_systems(
            OnEnter(crate::scene::Scene::Donut),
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
                apply_party,
                paint_ui,
                atlas_layout,
                terrain_update,
                orbit,
                panel,
                surface_visibility,
                gauge_drift,
                gauge_descend,
                nca_reconfigure,
                state_upload,
                surface_cam,
                take_snap,
            )
                .run_if(in_state(crate::scene::Scene::Donut)),
        );

        if let Some(path) = shot {
            app.insert_resource(Shot { path, frames: 0 }).add_systems(
                Update,
                take_shot.run_if(in_state(crate::scene::Scene::Donut)),
            );
        }
    }
}

/// The host wrapped for the schedule (Bevy systems want a Resource).
#[derive(Component)]
struct DonutPanelText;

/// A HUD card: the paint system inks its background and edge from the
/// live `Theme` (party or lab), so every surface of the HUD moves with
/// the `T` switch.
#[derive(Component)]
struct UiCard;

/// A HUD card that steps aside while the atlas view is up: the readout
/// card and the keymap strip (the workstation chrome stays — its `atlas`
/// radio is the way back).
#[derive(Component)]
struct HudCard;

/// The divider rule on a card: painted with the edge colour.
#[derive(Component)]
struct UiRule;

/// The mode chip's text: the paint system writes the mode label and
/// inks it with `mode_accent` on every mode change.
#[derive(Component)]
struct ModeChip;

/// A HUD text's role: which ink of the theme (and, for `Mode`, the
/// current view's accent) paints it.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Ink {
    Title,
    Body,
    Muted,
    Mode,
}

/// The GPU readback shared from the render world to the UI.
/// The web page's donut radii and its four (Z/2)² phase colors.
const R_MAJOR: f32 = 1.0;
const R_TUBE: f32 = 0.42;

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
            fly: false,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
        },
    ));

    // The torus surface: a parametrized grid mesh whose UVs are the
    // machine grid's (column -> u angle, row -> v angle), painted by the
    // surface shader — the NCA state buffer bound directly, no texture,
    // no sampler, no seams. The verified readback feeds the buffer.

    // The wireframe: the axis, 16 meridians, 16 orbits — the page's
    // scaffold — plus the tape itself: the de Bruijn coil through all 256
    // positions, the de Bruijn coil.
    let wire = wireframe_mesh(meshes.as_mut());
    let wire_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.42, 0.62),
        emissive: LinearRgba::rgb(0.30, 0.42, 0.62),
        unlit: true,
        ..default()
    });
    commands.spawn((Mesh3d(wire), MeshMaterial3d(wire_material.clone())));
    let tape = tape_mesh(meshes.as_mut());
    let tape_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.45, 0.20),
        emissive: LinearRgba::rgb(0.55, 0.45, 0.20),
        unlit: true,
        ..default()
    });
    commands.spawn((Mesh3d(tape), MeshMaterial3d(tape_material.clone())));
    // the party switch's painters: the theme owns the wire, tape and
    // horizon-grid materials; apply() recolors them on toggle
    let (theme, terrain) = make_theme(
        meshes.as_mut(),
        materials.as_mut(),
        wire_material,
        tape_material,
    );
    commands.insert_resource(terrain);
    spawn_grid(&mut commands, meshes.as_mut(), &theme);

    // the atlas overlay: every torus on one screen, shown only in Mode::Atlas
    atlas::spawn(&mut commands, &mut images, &assets, &host.0);

    // The HUD: one card system in three pieces — the readout card (top
    // left: title, mode chip, divider, the panel body), the keymap strip
    // (bottom left, every bound key on two lines), and the feathers
    // workstation (right: the mode radios, tick slider, descend toggle,
    // marked `ChromeCard`). Every colour is a role (`UiCard`, `UiRule`,
    // `Ink`), painted from the live `Theme` by `paint_ui`, so the HUD
    // follows the `T` switch into the lab and the view's accent colours
    // the chip.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(20),
                top: px(20),
                width: px(330),
                padding: UiRect::all(px(12)),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
            UiCard,
            HudCard,
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("maph · workbench"),
                        TextFont {
                            font: assets.load(bevy::feathers::constants::fonts::BOLD).into(),
                            font_size: FontSize::Px(15.0),
                            ..default()
                        },
                        TextColor(Color::NONE),
                        Ink::Title,
                    ));
                    row.spawn((
                        Text::new("LAP"),
                        TextFont {
                            font: assets.load(bevy::feathers::constants::fonts::MONO).into(),
                            font_size: FontSize::Px(11.0),
                            ..default()
                        },
                        TextColor(Color::NONE),
                        Ink::Mode,
                        ModeChip,
                    ));
                });
            panel.spawn((
                Node {
                    width: percent(100),
                    height: px(1),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                UiRule,
            ));
            panel.spawn((
                Text::new("waiting for GPU readback…"),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::MONO).into(),
                    font_size: FontSize::Px(11.0),
                    ..default()
                },
                TextColor(Color::NONE),
                Ink::Body,
                DonutPanelText,
            ));
        });

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(20),
            bottom: px(20),
            padding: UiRect::all(px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(Color::NONE),
        UiCard,
        HudCard,
        children![(
            Text::new(
                "space play/pause · ← → step · E lap/evolve · N nca · G gauge · S slice · A atlas · R reset\nD descend · T theme (party/lab) · F fly · drag look · wheel zoom"
            ),
            TextFont {
                font: assets.load(bevy::feathers::constants::fonts::MONO).into(),
                font_size: FontSize::Px(11.5),
                ..default()
            },
            TextColor(Color::NONE),
            Ink::Muted,
        )],
    ));
}

/// The NCA plot texture, extracted for the render world's bind groups.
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

fn setup_surface(
    mut commands: Commands,
    host: Res<HostResource>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut surface_materials: ResMut<Assets<NcaSurfaceMaterial>>,
    mut state_materials: ResMut<Assets<StateSurfaceMaterial>>,
    mut gauge_materials: ResMut<Assets<GaugeSurfaceMaterial>>,
    mut slice_materials: ResMut<Assets<GaugeSliceMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    eprintln!("[setup-surface] ran");
    // The nca plot texture: the kernel textureStores the colorized field
    // here every dispatch; the surface material samples it directly. The
    // whole display is this one texture — zero copies, no shadow buffer.
    let mut plot_image =
        Image::new_target_texture(PIXELS, PIXELS, TextureFormat::Rgba16Float, None);
    plot_image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    plot_image.texture_descriptor.usage =
        TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
    let plot = images.add(plot_image);
    commands.insert_resource(DonutPlot(plot.clone()));
    let surface_handle = surface_materials.add(NcaSurfaceMaterial {
        plot,
        params: NcaSurfaceParams::default(),
    });
    let surface = surface_mesh(meshes.as_mut());
    commands.spawn((
        Mesh3d(surface),
        MeshMaterial3d(surface_handle.clone()),
        NcaSurface,
    ));
    commands.insert_resource(SurfaceMaterial {
        material: surface_handle,
    });
    // The lap/evolve surface: the machine's own cells (gold lit, cyan
    // moved) in a 256-cell buffer the CPU uploads on change.
    let cells = buffers.add(ShaderBuffer::from(vec![0.0f32; CELLS * 4]));
    let state_handle = state_materials.add(StateSurfaceMaterial {
        cells: cells.clone(),
        paint: StatePaintParams {
            lit: Vec4::new(1.6, 1.0, 0.12, SIDE as f32),
            moved: Vec4::new(0.10, 0.55, 1.60, 0.0),
            base: Vec4::new(0.02, 0.02, 0.05, 0.0),
            rim: Vec4::new(0.08, 0.44, 1.28, 0.0),
            cam: Vec4::ZERO,
        },
    });
    commands.spawn((
        Mesh3d(surface_mesh(meshes.as_mut())),
        MeshMaterial3d(state_handle.clone()),
        StateSurface,
    ));
    commands.insert_resource(StateGrid {
        cells,
        material: state_handle,
    });
    let torus_mesh = surface_mesh(meshes.as_mut());
    spawn_gauge(
        &mut commands,
        &mut gauge_materials,
        &mut slice_materials,
        &mut buffers,
        torus_mesh,
    );
}

/// Show the surface the mode names: the machine's own cells in the
/// census lap and evolve, the NCA texture in texture mode, the gauge
/// field in gauge mode, the bulk in slice mode.
fn surface_visibility(
    host: Option<Res<HostResource>>,
    mut state: Query<
        &mut Visibility,
        (
            With<StateSurface>,
            Without<NcaSurface>,
            Without<GaugeSurface>,
            Without<GaugeSlice>,
        ),
    >,
    mut nca: Query<
        &mut Visibility,
        (
            With<NcaSurface>,
            Without<StateSurface>,
            Without<GaugeSurface>,
            Without<GaugeSlice>,
        ),
    >,
    mut gauge: Query<
        &mut Visibility,
        (
            With<GaugeSurface>,
            Without<StateSurface>,
            Without<NcaSurface>,
            Without<GaugeSlice>,
        ),
    >,
    mut slice: Query<
        &mut Visibility,
        (
            With<GaugeSlice>,
            Without<StateSurface>,
            Without<NcaSurface>,
            Without<GaugeSurface>,
        ),
    >,
) {
    let Some(host) = host else {
        return;
    };
    let vis = |on: bool| {
        if on {
            Visibility::Visible
        } else {
            Visibility::Hidden
        }
    };
    if let Ok(mut v) = state.single_mut() {
        *v = vis(matches!(host.0.mode, Mode::Lap | Mode::Evolve));
    }
    if let Ok(mut v) = nca.single_mut() {
        *v = vis(host.0.mode == Mode::Nca);
    }
    if let Ok(mut v) = gauge.single_mut() {
        *v = vis(host.0.mode == Mode::Gauge);
    }
    if let Ok(mut v) = slice.single_mut() {
        *v = vis(host.0.mode == Mode::Slice);
    }
}

/// The camera rig. No auto-orbit: the camera sits where you leave it.
/// Drag orbits, two-finger scroll (or a wheel) zooms. Reflect so the
/// bevy-mcp bridge can read and set the pose live (`world.get_components`
/// / `world.insert_components` on the camera entity, type
/// `bevy_donut::Orbit`): yaw, pitch, dist belong to the orbit rail.
#[derive(Component, Reflect)]
#[reflect(Component)]
struct Orbit {
    yaw: f32,
    pitch: f32,
    dist: f32,
    /// F toggles flight: the camera leaves the orbit rail and flies.
    fly: bool,
    /// The flying eye and its momentum (exponentially damped velocity).
    pos: Vec3,
    vel: Vec3,
}

fn orbit(
    time: Res<Time>,
    mut cameras: Query<(&mut Orbit, &mut Transform), With<Camera3d>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut cursor: MessageReader<CursorMoved>,
    mut wheel: MessageReader<MouseWheel>,
    mut last: Local<Option<Vec2>>,
    // widgets that track hover insert `Hovered(bool)` on themselves — the
    // VALUE is the state (it is not a marker: the query matches false
    // too, and once any widget exists the query is never empty)
    ui: Query<&bevy::picking::hover::Hovered>,
) {
    let Ok((mut orbit, mut transform)) = cameras.single_mut() else {
        return;
    };
    // Two fingers (or a wheel): dolly the eye, clamped inside the scene.
    // Trackpads send Pixel events at touch frequency with big deltas (a
    // trackpad flick at the line gain flew the eye across the whole
    // clamp), wheels send a few Line events: gain each by its unit and
    // clamp one event's exponent so nothing jumps.
    for spin in wheel.read() {
        let gain = match spin.unit {
            MouseScrollUnit::Line => 0.09,
            MouseScrollUnit::Pixel => 0.0035,
        };
        let d = (spin.y * gain).clamp(-0.35, 0.35);
        orbit.dist = (orbit.dist * (-d).exp()).clamp(1.15, 12.0);
    }
    // F: toggle flight. Entering flight seeds the eye from the orbit eye
    // and zeroes the momentum; leaving snaps back to the orbit rail.
    if keys.just_pressed(KeyCode::KeyF) {
        orbit.fly = !orbit.fly;
        if orbit.fly {
            let (cy, sy, cp) = (orbit.yaw.cos(), orbit.yaw.sin(), orbit.pitch.cos());
            let sp = orbit.pitch.sin();
            orbit.pos = Vec3::new(orbit.dist * cp * sy, orbit.dist * sp, orbit.dist * cp * cy);
            orbit.vel = Vec3::ZERO;
        }
        *last = None;
    }
    // Drag: look. A fresh press re-seeds the anchor so no jump. When the
    // pointer is over a widget the drag belongs to the widget (the tick
    // slider was also rotating the camera — pressing it counted as a scene
    // drag), so the anchor resets and the camera holds still.
    let over_ui = ui.iter().any(|h| h.0);
    let dragging =
        mouse.any_pressed([MouseButton::Left, MouseButton::Right, MouseButton::Middle]) && !over_ui;
    if mouse.any_just_pressed([MouseButton::Left, MouseButton::Right, MouseButton::Middle])
        || over_ui
    {
        *last = None;
    }
    for event in cursor.read() {
        let pos = Vec2::new(event.position.x, event.position.y);
        if dragging {
            if let Some(prev) = *last {
                let d = pos - prev;
                orbit.yaw -= d.x * 0.006;
                orbit.pitch = (orbit.pitch + d.y * 0.006).clamp(-1.45, 1.45);
            }
        }
        *last = Some(pos);
    }
    if orbit.fly {
        // Flight: WASD thrust, Q down / E up, exponential momentum decay.
        // The camera's forward swath carves the terrain below it.
        let dt = time.delta_secs().min(0.1);
        let (sy, cy) = (orbit.yaw.sin(), orbit.yaw.cos());
        let (sp, cp) = (orbit.pitch.sin(), orbit.pitch.cos());
        let fwd = Vec3::new(-cp * sy, -sp, -cp * cy);
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let mut thrust = Vec3::ZERO;
        if keys.pressed(KeyCode::KeyW) {
            thrust += fwd;
        }
        if keys.pressed(KeyCode::KeyS) {
            thrust -= fwd;
        }
        if keys.pressed(KeyCode::KeyD) {
            thrust += right;
        }
        if keys.pressed(KeyCode::KeyA) {
            thrust -= right;
        }
        if keys.pressed(KeyCode::KeyE) {
            thrust += Vec3::Y;
        }
        if keys.pressed(KeyCode::KeyQ) {
            thrust -= Vec3::Y;
        }
        let accel = 30.0;
        orbit.vel += thrust.normalize_or_zero() * accel * dt;
        orbit.vel *= (-2.6 * dt).exp(); // exponential momentum decay
        let v = orbit.vel;
        orbit.pos += v * dt;
        let eye = orbit.pos;
        *transform = Transform::from_translation(eye).looking_at(eye + fwd, Vec3::Y);
        return;
    }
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
/// de Bruijn positions.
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

/// A preset swap re-mints the NCA shader as a NEW asset — the pipeline cache
/// keys pipelines by the shader handle, so same-handle in-place edits would
/// keep the old kernel running — and tears the pipeline resource down so
/// `init_pipeline` re-queues it (the step/evolve pipelines hit the cache).
fn nca_reconfigure(
    host: Res<HostResource>,
    mut shader: ResMut<DonutShader>,
    mut shaders: ResMut<Assets<Shader>>,
    mut commands: Commands,
    mut seen: Local<String>,
) {
    if *seen == host.0.nca_preset {
        return;
    }
    *seen = host.0.nca_preset.clone();
    shader.nca = shaders.add(Shader::from_wgsl(
        Cow::from(host.0.nca.wgsl_module(SIDE)),
        "donut_nca.wgsl",
    ));
    commands.remove_resource::<DonutPipeline>();
}

fn keys(
    mut host: ResMut<HostResource>,
    mut state: ResMut<GaugeState>,
    mut party: ResMut<Party>,
    keys: Res<ButtonInput<KeyCode>>,
    cam: Query<&Orbit, With<Camera3d>>,
) {
    let host = &mut host.0;
    // while flying, E/S/D are thrust keys, not mode switches
    let flying = cam.single().map(|o| o.fly).unwrap_or(false);
    if keys.just_pressed(KeyCode::KeyT) {
        party.0 = !party.0;
    }
    if keys.just_pressed(KeyCode::KeyD) && !flying {
        state.descending = !state.descending;
    }
    if keys.just_pressed(KeyCode::Space) {
        host.running = !host.running;
    }
    if keys.just_pressed(KeyCode::KeyE) && !flying {
        host.toggle_mode();
    }
    if keys.just_pressed(KeyCode::KeyN) {
        host.toggle_nca();
    }
    if host.mode == Mode::Nca {
        if keys.just_pressed(KeyCode::ArrowRight) {
            host.cycle_nca(1);
        }
        if keys.just_pressed(KeyCode::ArrowLeft) {
            host.cycle_nca(-1);
        }
    }
    if keys.just_pressed(KeyCode::KeyG) {
        if host.mode == Mode::Gauge {
            host.reset();
        } else {
            host.mode = Mode::Gauge;
            host.generation += 1;
        }
    }
    if keys.just_pressed(KeyCode::KeyS) && !flying {
        if host.mode == Mode::Slice {
            host.reset();
        } else {
            host.mode = Mode::Slice;
            host.generation += 1;
        }
    }
    if keys.just_pressed(KeyCode::KeyA) && !flying {
        if host.mode == Mode::Atlas {
            host.reset();
        } else {
            host.mode = Mode::Atlas;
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
            Mode::Gauge | Mode::Slice | Mode::Atlas => {}
        }
    }
}

/// The host's Update: run the program, then rebuild the extracted frame.

/// One resting-mode panel: the name, the given lines, first text slot.
/// The readback-gated modes reach for this too — it is the whole panel
/// body for every mode whose machinery sleeps.
fn write_resting_panel(
    texts: &mut Query<&mut Text, With<DonutPanelText>>,
    name: &DonutName,
    lines: &[&str],
) {
    let mut out = String::new();
    let _ = writeln!(out, "{}", name.0);
    for line in lines {
        let _ = writeln!(out, "{line}");
    }
    for (idx, mut t) in texts.iter_mut().enumerate() {
        if idx == 0 && **t != out {
            **t = out.clone();
        }
    }
}

/// The atlas overlay: shown in `Mode::Atlas`, and the readout card and
/// keymap step aside while it is up (the workstation chrome stays — its
/// `atlas` radio is the way back).
fn atlas_layout(
    host: Res<HostResource>,
    mut atlas: Query<&mut Node, With<AtlasRoot>>,
    mut hud: Query<&mut Node, (With<HudCard>, Without<AtlasRoot>)>,
) {
    if !host.is_changed() {
        return;
    }
    let on = host.0.mode == Mode::Atlas;
    for mut n in atlas.iter_mut() {
        n.display = if on { Display::Flex } else { Display::None };
    }
    for mut n in hud.iter_mut() {
        n.display = if on { Display::None } else { Display::Flex };
    }
}

/// The HUD painter: reads the live `Theme` (party or lab) and the host's
/// mode, and inks every role — card backgrounds and edges, the divider
/// rules, the text inks, and the mode chip (label + the view's accent).
/// It runs only when the theme or the mode changed.
fn paint_ui(
    theme: Res<Theme>,
    host: Res<HostResource>,
    mut cards: Query<(&mut BackgroundColor, &mut BorderColor), With<UiCard>>,
    mut rules: Query<&mut BackgroundColor, (With<UiRule>, Without<UiCard>, Without<ChromeCard>)>,
    mut chrome: Query<
        (Entity, &mut BackgroundColor, &mut Node),
        (With<ChromeCard>, Without<UiCard>),
    >,
    mut inks: Query<(&mut TextColor, &Ink)>,
    mut chip: Query<&mut Text, With<ModeChip>>,
    mut commands: Commands,
) {
    if !theme.is_changed() && !host.is_changed() {
        return;
    }
    let t = &*theme;
    for (mut bg, mut edge) in cards.iter_mut() {
        bg.0 = t.ui_card;
        *edge = BorderColor::all(t.ui_edge);
    }
    for mut bg in rules.iter_mut() {
        bg.0 = t.ui_edge;
    }
    for (entity, mut bg, mut node) in chrome.iter_mut() {
        bg.0 = t.ui_card;
        node.border = UiRect::all(px(1));
        node.border_radius = BorderRadius::all(px(10));
        commands.entity(entity).insert(BorderColor::all(t.ui_edge));
    }
    let accent = mode_accent(host.0.mode);
    for (mut color, ink) in inks.iter_mut() {
        color.0 = match ink {
            Ink::Title => t.ui_title,
            Ink::Body => t.ui_ink,
            Ink::Muted => t.ui_muted,
            Ink::Mode => accent,
        };
    }
    if let Ok(mut chip) = chip.single_mut() {
        let label = host.0.mode.label();
        if chip.0 != label {
            chip.0 = label.to_string();
        }
    }
}

fn panel(
    mut texts: Query<&mut Text, With<DonutPanelText>>,
    host: Option<Res<HostResource>>,
    state: Option<Res<GaugeState>>,
    name: Res<DonutName>,
) {
    let Some(host) = host else {
        return;
    };
    let ledger = state
        .as_ref()
        .map(|s| (s.generation, s.action, s.action - s.action0, s.descending));
    // The gauge mode: the descent's own line — the action is the receipt.
    if host.0.mode == Mode::Gauge {
        let tail = match ledger {
            Some((era, a, d, on)) => format!(
                "gen {era} · action {a} (Δ{d}) · {}",
                if on {
                    "descending · D pauses"
                } else {
                    "paused · D resumes"
                }
            ),
            None => "the field rests".to_string(),
        };
        write_resting_panel(
            &mut texts,
            &name,
            &[
                "gauge · u(1) on the blanket lattice · matter phase as hue · flux as the twist",
                "solved in a definite gauge · gauss exact",
                &tail,
            ],
        );
        return;
    }
    // The slice mode: the bulk's own line. The readback sleeps here
    // (no compute runs), so the panel cannot wait for it.
    if host.0.mode == Mode::Slice {
        let tail = match ledger {
            Some((era, a, d, on)) => format!(
                "gen {era} · action {a} (Δ{d}) · {}",
                if on {
                    "descending · D pauses"
                } else {
                    "paused · D resumes"
                }
            ),
            None => "the march rests".to_string(),
        };
        write_resting_panel(
            &mut texts,
            &name,
            &[
                "slice · the bulk · depth is the renormalization ladder",
                "six nested torii · opacity is the coherence",
                &tail,
            ],
        );
        return;
    }
    // The atlas: a static overlay of exact fields; the readback sleeps.
    if host.0.mode == Mode::Atlas {
        write_resting_panel(
            &mut texts,
            &name,
            &[
                "atlas · every torus on one screen",
                "16² machine (34 classes) · rule 110 ring 256 · blanket 256²",
                "gauge flux · matter after 4 sweeps · ladder 32²→1 · hex · SU(2)",
                "library (not wired): colour 27-group · chamber 256²",
            ],
        );
        return;
    }
    // The NCA mode: GPU-only. The emitted maph kernel runs the field on
    // the device and paints the plot texture directly; the CPU keeps the
    // seed and the clock. The panel reports the registers, not a shadow
    // it no longer holds.
    if host.0.mode == Mode::Nca {
        write_resting_panel(
            &mut texts,
            &name,
            &[
                &format!(
                    "nca · {} · {}x{} field · step {}",
                    host.0.nca_preset, SIDE, SIDE, host.0.step
                ),
                "canvas = the kernel's own plot write",
                &format!("seed = class {}", seed_class(&host.0)),
            ],
        );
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
            // GPU-only: the emitted maph kernel runs the field on the
            // device and paints the plot texture directly; the CPU keeps
            // the seed and the clock. The panel reports the registers,
            // not a shadow it no longer holds.
            let _ = writeln!(
                out,
                "nca · {} · {}x{} field · step {}",
                host.0.nca_preset, SIDE, SIDE, host.0.step
            );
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
        Mode::Slice | Mode::Atlas => {}
    }
    let _ = writeln!(out, "m = {} bits lit", popcount(&host.0.expected));
    let _ = writeln!(out, "gold = lit vertex · cyan = moved this step");
    // only write when the text actually changes — assigning Text every
    // frame re-runs text layout every frame
    if let Ok(mut text) = texts.single_mut() {
        if text.0 != out {
            text.0 = out;
        }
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

/// Each `Snap` entity spawned over BRP fires one capture to its path and is
/// despawned right away; the image lands a few frames later asynchronously.
fn take_snap(requests: Query<(Entity, &Snap)>, mut commands: Commands) {
    for (e, snap) in &requests {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(snap.path.clone()));
        commands.entity(e).despawn();
    }
}
