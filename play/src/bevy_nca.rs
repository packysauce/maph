//! Neural Patterns on the GPU: a full-precision f32 3x3 NCA via a Bevy compute pass.
//!
//! The WGSL module comes from [`maph::pipeline::nca::MultiNca::wgsl_module`]; the state lives in
//! two ping-pong `array<vec4<f32>>` storage buffers (no 8-bit quantization), and the plot is an
//! `Rgba16Float` storage texture. Channel 0 drives the grayscale plot; in RGB mode channels 0..2
//! are R,G,B and channel 3 is a hidden carrier (a "protein" / "virtual photon").
//!
//! `cargo run --features bevy --bin bevy-nca -- --preset worms`
//! `cargo run --features bevy --bin bevy-nca -- --preset fabric --screenshot out/nca.png`
//! `cargo run --features bevy --bin bevy-nca -- --preset worms --under-the-hood`
//! `cargo run --features bevy --bin bevy-nca -- --preset worms --bare [--channel N]`
//! `cargo run --features bevy --bin bevy-nca -- --seed blanket --palette 2`
//!
//! `--seed blanket` seeds channel 0 from [`maph::pipeline::universe::blanket_derived`]
//! (the 256x256 perfect map, every 4x4 window exactly once); `--seed gauge` seeds
//! channel 0 with the solved matter phase and channel 1 with the plaquette flux
//! (`S` cycles own -> blanket -> gauge); `--palette N` picks the
//! plot palette (0 gray, 1 ember, 2 ice, 3 orchid, 4 spectrum) and `P` cycles it live.
//! (`B` toggles the bare grid: nearest-neighbour, no abs, no bloom, no tonemap, no dither;
//!  `1`-`4` choose the channel in bare mode; `H` toggles the raw readback panel)

use std::borrow::Cow;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};

use bevy::asset::{AssetMetaCheck, AssetPlugin, RenderAssetUsages};
use bevy::camera::Hdr;
use bevy::core_pipeline::schedule::camera_driver;
use bevy::core_pipeline::tonemapping::DebandDither;
use bevy::feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme};
use bevy::image::ImageSampler;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, Buffer,
    BufferDescriptor, BufferUsages, CachedComputePipelineId, ComputePassDescriptor,
    ComputePipelineDescriptor, Extent3d, PipelineCache, ShaderStages, StorageTextureAccess,
    TextureDimension, TextureFormat, TextureUsages,
    binding_types::{storage_buffer, storage_buffer_read_only, texture_storage_2d, uniform_buffer},
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderGraph, RenderQueue};
use bevy::render::texture::GpuImage;
use bevy::render::view::Tonemapping;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::Shader;

use maph::pipeline::link::{
    Links, Matter, SIDE as GAUGE_SIDE, blanket_charges, coupled_action, flux_distance,
    matter_from_blanket, matter_sweep, plaquette, solve_gauss,
};
use maph::pipeline::nca::{CHANNELS, Initial, MultiNca, PALETTES};
use maph::pipeline::universe::blanket_derived;

/// The initial condition: the variant's own noise, the certified
/// blanket, or the solved gauge field (matter phase on channel 0,
/// plaquette flux on channel 1).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seed {
    Own,
    Blanket,
    Gauge,
}

impl Seed {
    fn word(self) -> &'static str {
        match self {
            Seed::Own => "own seed",
            Seed::Blanket => "blanket seed",
            Seed::Gauge => "gauge seed",
        }
    }
    fn next(self) -> Self {
        match self {
            Seed::Own => Seed::Blanket,
            Seed::Blanket => Seed::Gauge,
            Seed::Gauge => Seed::Own,
        }
    }
}

/// Solve Gauss's law on the blanket's charges and relax the matter a
/// few sweeps, so the seed is a live gauge configuration, not a
/// formula. Deterministic, run once.
fn gauge_seed() -> (Links, Matter) {
    let charges = blanket_charges();
    let links = solve_gauss(&charges);
    let mut matter = matter_from_blanket();
    for _ in 0..4 {
        matter_sweep(&links, &mut matter);
    }
    (links, matter)
}

/// The field's side in pixels, and the workgroup's side.
const PIXELS: u32 = 256;
const WORKGROUP: u32 = 8;

/// The configuration chosen on the command line.
struct Chosen {
    name: String,
    nca: MultiNca,
    initial: Initial,
}

/// A switchable configuration: one of the presets plus the random
/// kernel, each with its own seed mode. Left/right cycles these live.
struct Variant {
    name: String,
    nca: MultiNca,
    initial: Initial,
}

#[derive(Resource)]
struct Variants(Vec<Variant>);

fn variants() -> Variants {
    let mut out = Vec::new();
    for (name, nca, initial) in maph::pipeline::nca::presets() {
        out.push(Variant {
            name: name.to_string(),
            nca: MultiNca::from_scalar(nca),
            initial,
        });
    }
    out.push(Variant {
        name: "random (radius 2)".to_string(),
        nca: MultiNca::random(2, 0x5eed, true),
        initial: Initial::Random,
    });
    Variants(out)
}

impl Variants {
    fn index_of(&self, name: &str) -> Option<usize> {
        self.0.iter().position(|v| v.name == name)
    }
}

fn choose(arguments: &[String]) -> Chosen {
    let requested = arguments
        .iter()
        .position(|a| a == "--preset")
        .and_then(|i| arguments.get(i + 1))
        .cloned()
        .unwrap_or_else(|| "worms".to_string());
    let mut chosen = if requested == "random" {
        let nca = MultiNca::random(2, 0x5eed, true);
        Chosen {
            name: "random (radius 2)".to_string(),
            nca,
            initial: Initial::Random,
        }
    } else if let Some((nca, initial)) = MultiNca::from_preset(&requested) {
        Chosen {
            name: requested.clone(),
            nca,
            initial,
        }
    } else {
        eprintln!("unknown preset `{requested}`; using worms");
        let (nca, initial) = MultiNca::from_preset("worms").unwrap();
        Chosen {
            name: "worms".to_string(),
            nca,
            initial,
        }
    };
    // full f32 on the GPU: no 8-bit texture shackles.
    chosen.nca.quantize = false;
    chosen
}

/// On the web the query string is the command line: `?preset=worms`
/// becomes `--preset worms`, so the pane's URL IS the launch flags.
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
                    "preset" => out.extend(["--preset".into(), value.into()]),
                    "seed" => out.extend(["--seed".into(), value.into()]),
                    "palette" => out.extend(["--palette".into(), value.into()]),
                    "channel" => out.extend(["--channel".into(), value.into()]),
                    "bare" => out.push("--bare".into()),
                    "hood" => out.push("--under-the-hood".into()),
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
    let mut chosen = choose(&arguments);
    let mut all = variants();
    let active = match all.index_of(&chosen.name) {
        Some(index) => index,
        None => {
            // composites like virtual_photons are not in the preset list
            all.0.push(Variant {
                name: chosen.name.clone(),
                nca: chosen.nca.clone(),
                initial: chosen.initial,
            });
            all.0.len() - 1
        }
    };
    let under_the_hood = arguments.iter().any(|a| a == "--under-the-hood");
    let bare = arguments.iter().any(|a| a == "--bare");
    let bare_channel = arguments
        .windows(2)
        .find(|w| w[0] == "--channel")
        .and_then(|w| w[1].parse::<usize>().ok())
        .filter(|channel| *channel < CHANNELS)
        .unwrap_or(0);
    let palette = arguments
        .windows(2)
        .find(|w| w[0] == "--palette")
        .and_then(|w| w[1].parse::<usize>().ok())
        .filter(|p| *p < PALETTES.len())
        .unwrap_or(1);
    let mut initial_cells = chosen
        .nca
        .init(chosen.initial, PIXELS as usize, PIXELS as usize, 0x5eed)
        .cells
        .clone();
    let seed = if arguments.iter().any(|a| a == "--seed")
        && arguments.iter().any(|a| a == "blanket")
    {
        Seed::Blanket
    } else if arguments.iter().any(|a| a == "--seed") && arguments.iter().any(|a| a == "gauge") {
        Seed::Gauge
    } else {
        Seed::Own
    };
    if seed == Seed::Blanket {
        // seed channel 0 from the derived blanket: the CA eats the
        // perfect map. The map is 256x256, exactly the field.
        let map = blanket_derived();
        let side = PIXELS as usize;
        for y in 0..side {
            for x in 0..side {
                initial_cells[(y * side + x) * CHANNELS] = if map.get(y, x) { 1.0 } else { 0.0 };
            }
        }
        chosen.name.push_str(" · seeded from the blanket");
        if seed == Seed::Gauge {
            // seed channel 0 with the matter phase and channel 1 with the
            // plaquette flux: the charged scalar and its magnetic field,
            // both exact, over the certified map
            let (links, matter) = gauge_seed();
            let side = PIXELS as usize;
            for y in 0..side {
                for x in 0..side {
                    let gy = y % GAUGE_SIDE;
                    let gx = x % GAUGE_SIDE;
                    let idx = (y * side + x) * CHANNELS;
                    initial_cells[idx] = matter.at(gx, gy) as f32 / 65536.0;
                    initial_cells[idx + 1] =
                        flux_distance(plaquette(&links, gx, gy)) as f32 / 32768.0;
                }
            }
        }
    }
    let shot = arguments
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| arguments.get(i + 1))
        .cloned();

    let mut app = App::new();
    // The Bevy Remote Protocol: the MCP bridge (bevy_mcp) drives this
    // window live — entities, components, resources, no restarts.
    // Native only: a browser tab cannot host the HTTP transport, and
    // bevy_remote 0.20 has no web transport.
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins((
        bevy::remote::RemotePlugin::default(),
        bevy::remote::http::RemoteHttpPlugin::default(),
    ));
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    #[cfg(target_arch = "wasm32")]
                    canvas: Some("#bevy".into()),
                    title: format!(
                        "maph · NCA · {} · {} · f32 compute",
                        chosen.name, PALETTES[palette]
                    ),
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
        NcaComputePlugin,
    ))
    .insert_resource(UiTheme(create_dark_theme()))
    .insert_resource(ClearColor(Color::srgb(0.018, 0.020, 0.026)))
    .init_resource::<Paused>()
    .insert_resource(Config {
        running: true,
        step: 0,
        restart: 0,
        name: chosen.name.clone(),
        kernel: chosen.nca.clone(),
        under_the_hood,
        bare,
        bare_channel,
        palette,
        active,
        seed,
    })
    .insert_resource(all)
    .insert_resource(InitialCells(initial_cells))
    .init_resource::<UnderHoodSeen>()
    .init_resource::<BareSeen>()
    .add_systems(Startup, setup)
    .add_systems(
        Update,
        (
            keys,
            reconfigure,
            title_update,
            tick,
            under_hood_view,
            bare_view,
            bare_camera,
        ),
    );
    if let Some(path) = shot {
        app.insert_resource(Shot { path, frames: 0 })
            .add_systems(Update, take_shot);
    }
    app.run();
}

/// Host-side clock state, extracted into the render world.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct Config {
    running: bool,
    step: u32,
    restart: u64,
    name: String,
    kernel: MultiNca,
    under_the_hood: bool,
    bare: bool,
    bare_channel: usize,
    palette: usize,
    active: usize,
    seed: Seed,
}

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct InitialCells(Vec<f32>);

#[derive(Resource, Default)]
struct Paused(bool);

#[derive(Component)]
struct Readout;

#[derive(Component)]
struct TitleText;

#[derive(Component)]
struct PlotSprite;

#[derive(Component)]
struct BareSprite;

#[derive(Component)]
struct InfoPanel;

#[derive(Component)]
struct UnderHoodPanel;

#[derive(Component)]
struct UnderHoodText;

#[derive(Resource, Default)]
struct UnderHoodSeen(u64);

#[derive(Resource)]
struct BareImage(Handle<Image>);

#[derive(Resource, Default)]
struct BareSeen {
    version: u64,
    channel: usize,
}

/// The raw GPU state readback, shared from the render world to the UI.
#[derive(Clone)]
struct RawSnapshot {
    version: u64,
    step: u32,
    name: String,
    kernel: MultiNca,
    cells: Vec<f32>,
    source: &'static str,
    hash: u64,
}

static RAW_SNAPSHOT: OnceLock<Mutex<Option<RawSnapshot>>> = OnceLock::new();
static RAW_VERSION: AtomicU64 = AtomicU64::new(0);

fn raw_snapshot() -> &'static Mutex<Option<RawSnapshot>> {
    RAW_SNAPSHOT.get_or_init(|| Mutex::new(None))
}

#[derive(Resource)]
struct Shot {
    path: String,
    frames: u32,
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut shaders: ResMut<Assets<Shader>>,
    assets: Res<AssetServer>,
    config: Res<Config>,
) {
    let mut image = Image::new_target_texture(PIXELS, PIXELS, TextureFormat::Rgba16Float, None);
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.texture_descriptor.usage =
        TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
    let plot = images.add(image);

    let mut bare_image = Image::new(
        Extent3d {
            width: PIXELS,
            height: PIXELS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        vec![0u8; (PIXELS * PIXELS * 4) as usize],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    bare_image.sampler = ImageSampler::nearest();
    let bare = images.add(bare_image);
    commands.insert_resource(BareImage(bare.clone()));

    let text = config.kernel.wgsl_module(PIXELS as usize);
    let shader = shaders.add(Shader::from_wgsl(text, "nca_kernel.wgsl"));
    commands.insert_resource(NcaShader(shader));
    commands.insert_resource(NcaPlot(plot.clone()));

    commands.spawn((
        Camera2d,
        Hdr,
        Tonemapping::AgX,
        Bloom {
            intensity: 0.22,
            ..default()
        },
        DebandDither::Enabled,
    ));
    commands.spawn((
        Sprite {
            image: plot,
            custom_size: Some(Vec2::splat(880.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
        PlotSprite,
    ));
    commands.spawn((
        Sprite {
            image: bare,
            custom_size: Some(Vec2::splat(768.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.5),
        Visibility::Hidden,
        BareSprite,
    ));

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(22),
                top: px(22),
                width: px(430),
                padding: UiRect::all(px(16)),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.025, 0.03, 0.86)),
            InfoPanel,
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("maph / neural patterns · f32 compute"),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::REGULAR).into(),
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.48, 0.58, 0.62)),
            ));
            panel.spawn((
                Text::new(format!("{} on {PIXELS}² torus", config.name)),
                TitleText,
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::BOLD).into(),
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::srgb(0.62, 0.90, 0.92)),
            ));
            
            panel.spawn((
                Text::new("←/→      preset\nS        blanket seed\nP        palette\nspace    pause\nR        re-seed\nB        bare grid\n1-4      bare channel\nH        under the hood"),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::MONO).into(),
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.55, 0.62, 0.66)),
            ));
        });

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(22),
            bottom: px(22),
            ..default()
        },
        Text::new("step 0"),
        TextFont {
            font: assets.load(bevy::feathers::constants::fonts::MONO).into(),
            font_size: FontSize::Px(14.0),
            ..default()
        },
        TextColor(Color::srgb(0.62, 0.90, 0.92)),
        Readout,
    ));

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(480),
                top: px(22),
                width: px(522),
                padding: UiRect::all(px(14)),
                flex_direction: FlexDirection::Column,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.008, 0.012, 0.94)),
            UnderHoodPanel,
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("waiting for GPU readback…"),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::MONO).into(),
                    font_size: FontSize::Px(11.0),
                    ..default()
                },
                TextColor(Color::srgb(0.78, 0.91, 0.86)),
                UnderHoodText,
            ));
        });
}

fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut paused: ResMut<Paused>,
    mut config: ResMut<Config>,
    variants: Option<Res<Variants>>,
) {
    let Some(variants) = variants else {
        return;
    };
    if keys.just_pressed(KeyCode::Space) {
        paused.0 = !paused.0;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        config.step = 0;
        config.restart += 1;
    }
    if keys.just_pressed(KeyCode::KeyH) {
        config.under_the_hood = !config.under_the_hood;
    }
    if keys.just_pressed(KeyCode::KeyB) {
        config.bare = !config.bare;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        config.palette = (config.palette + 1) % PALETTES.len();
    }
    if keys.just_pressed(KeyCode::ArrowRight) {
        config.active = (config.active + 1) % variants.0.len();
        config.restart += 1;
    }
    if keys.just_pressed(KeyCode::ArrowLeft) {
        config.active = (config.active + variants.0.len() - 1) % variants.0.len();
        config.restart += 1;
    }
    if keys.just_pressed(KeyCode::KeyS) {
        config.seed = config.seed.next();
        config.restart += 1;
    }
    for (key, channel) in [
        (KeyCode::Digit1, 0),
        (KeyCode::Digit2, 1),
        (KeyCode::Digit3, 2),
        (KeyCode::Digit4, 3),
    ] {
        if keys.just_pressed(key) {
            config.bare_channel = channel;
        }
    }
}

/// Push the palette index into the uniform whenever the main world
/// cycles it. The uniform is the shader's only runtime knob.
/// Apply the selected variant: rename, swap the kernel, rebuild the
/// seed (blanket or the variant's own), and mint the variant's WGSL.
/// Runs only when the selection fingerprint changes, so plain re-seeds
/// (R) don't re-mint the shader.
fn reconfigure(
    mut commands: Commands,
    mut shaders: ResMut<Assets<Shader>>,
    mut config: ResMut<Config>,
    variants: Option<Res<Variants>>,
    mut seen: Local<u64>,
) {
    let Some(variants) = variants else {
        return;
    };
    let fingerprint =
        (config.active as u64) | ((config.seed as u64) << 32) | ((config.seed as u64) << 33);
    if *seen == fingerprint {
        return;
    }
    *seen = fingerprint;
    let v = &variants.0[config.active];
    let seed_word = config.seed.word();
    config.name = format!("{} · {seed_word}", v.name);
    config.kernel = v.nca.clone();
    let cells = match config.seed {
        Seed::Gauge => {
            let (links, matter) = gauge_seed();
            let side = PIXELS as usize;
            let mut cells = v.nca.init(v.initial, side, side, 0x5eed).cells.clone();
            for y in 0..side {
                for x in 0..side {
                    let idx = (y * side + x) * CHANNELS;
                    cells[idx] = matter.at(x, y) as f32 / 65536.0;
                    cells[idx + 1] = flux_distance(plaquette(&links, x, y)) as f32 / 32768.0;
                }
            }
            cells
        }
        Seed::Own => v
            .nca
            .init(v.initial, PIXELS as usize, PIXELS as usize, 0x5eed)
            .cells
            .clone(),
        Seed::Blanket => {
            let map = blanket_derived();
            let side = PIXELS as usize;
            let mut cells = v.nca.init(v.initial, side, side, 0x5eed).cells.clone();
            for y in 0..side {
                for x in 0..side {
                    cells[(y * side + x) * CHANNELS] = if map.get(y, x) { 1.0 } else { 0.0 };
                }
            }
            cells
        }
    };
    commands.insert_resource(InitialCells(cells));
    let text = v.nca.wgsl_module(PIXELS as usize);
    let shader = shaders.add(Shader::from_wgsl(text, "nca_kernel.wgsl"));
    commands.insert_resource(NcaShader(shader));
}

fn paint_uniform(
    config: Option<Res<Config>>,
    buffers: Option<Res<NcaBuffers>>,
    queue: Res<RenderQueue>,
    mut seen: Local<u32>,
) {
    let (Some(config), Some(buffers)) = (config, buffers) else {
        return;
    };
    let pal = config.palette as u32;
    if *seen == pal {
        return;
    }
    *seen = pal;
    queue.write_buffer(
        &buffers.paint,
        0,
        &[pal, 0, 0, 0].map(|v| v.to_le_bytes()).concat().as_slice(),
    );
}

fn title_update(config: Res<Config>, mut titles: Query<&mut Text, With<TitleText>>) {
    for mut text in &mut titles {
        text.0 = format!(
            "{} on {PIXELS}² torus · {}",
            config.name, PALETTES[config.palette]
        );
    }
}

fn tick(
    paused: Res<Paused>,
    mut config: ResMut<Config>,
    mut readout: Query<&mut Text, With<Readout>>,
) {
    config.running = !paused.0;
    if config.running {
        config.step = config.step.wrapping_add(1);
    }
    if let Ok(mut text) = readout.single_mut() {
        let state = if paused.0 { "paused" } else { "running" };
        text.0 = if config.bare {
            format!(
                "step {} · {state} · bare ch{} · no bloom/tonemap",
                config.step, config.bare_channel
            )
        } else {
            format!(
                "step {} · {state} · {} · gpu f32",
                config.step, PALETTES[config.palette]
            )
        };
    }
}

fn under_hood_view(
    config: Res<Config>,
    mut seen: ResMut<UnderHoodSeen>,
    mut panels: Query<&mut Node, With<UnderHoodPanel>>,
    mut texts: Query<&mut Text, With<UnderHoodText>>,
) {
    let display = if config.under_the_hood {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panels {
        node.display = display;
    }
    if !config.under_the_hood {
        return;
    }
    let guard = raw_snapshot().lock().expect("snapshot lock");
    let Some(snapshot) = guard.as_ref() else {
        for mut text in &mut texts {
            if text.0 != "waiting for GPU readback…" {
                text.0 = "waiting for GPU readback…".to_string();
            }
        }
        return;
    };
    if seen.0 == snapshot.version {
        return;
    }
    seen.0 = snapshot.version;
    let rendered = format_snapshot(snapshot);
    for mut text in &mut texts {
        text.0 = rendered.clone();
    }
}

fn format_snapshot(snapshot: &RawSnapshot) -> String {
    let w = PIXELS as usize;
    let cells = w * w;
    let mut out = String::new();
    let _ = writeln!(out, "UNDER THE HOOD · raw GPU state readback (f32 LE)");
    let _ = writeln!(
        out,
        "{} · step {} · {}² torus · {} ch × {} cells = {} f32 ({:.2} MiB)",
        snapshot.name,
        snapshot.step,
        w,
        CHANNELS,
        cells,
        snapshot.cells.len(),
        snapshot.cells.len() as f64 * 4.0 / 1_048_576.0
    );
    let k = &snapshot.kernel;
    let _ = writeln!(
        out,
        "buffer {} · FNV-1a 0x{:016x} · radius {} (side {})",
        snapshot.source,
        snapshot.hash,
        k.radius,
        k.side()
    );
    let acts: Vec<&str> = k.activations.iter().map(|a| a.name()).collect();
    let _ = writeln!(
        out,
        "persistent {} · rgb {} · skip_frames {} · quantize {} · act [{}]",
        k.persistent,
        k.rgb,
        k.skip_frames,
        k.quantize,
        acts.join(", ")
    );
    let _ = writeln!(out, "─ raw channel statistics over all {} cells ─", cells);
    for ch in 0..CHANNELS {
        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        let mut sum = 0.0f64;
        let mut nonzero = 0usize;
        let mut nonfinite = 0usize;
        for i in 0..cells {
            let v = snapshot.cells[i * CHANNELS + ch];
            if !v.is_finite() {
                nonfinite += 1;
            }
            min = min.min(v);
            max = max.max(v);
            sum += v as f64;
            if v != 0.0 {
                nonzero += 1;
            }
        }
        let _ = writeln!(
            out,
            "ch{ch}  min {:+.7}  max {:+.7}  mean {:+.7}  nz {}/{}  nonfinite {}",
            min,
            max,
            sum / cells as f64,
            nonzero,
            cells,
            nonfinite
        );
    }
    let cx = w / 2;
    let cy = w / 2;
    let cell = cy * w + cx;
    let base = cell * CHANNELS;
    let _ = writeln!(
        out,
        "─ center cell ({cx},{cy}) · index {cell} · byte offset {} ─",
        base * 4
    );
    let mut raw_bytes = String::new();
    for ch in 0..CHANNELS {
        let v = snapshot.cells[base + ch];
        let _ = writeln!(out, "  ch{ch}  {:+.9}  bits 0x{:08x}", v, v.to_bits());
        for b in v.to_le_bytes() {
            let _ = write!(raw_bytes, "{b:02x}");
        }
    }
    let _ = writeln!(out, "  raw bytes [ch0..3 LE] {raw_bytes}");
    let _ = writeln!(out, "─ raw row y={cy}, x={}..={} ─", cx - 2, cx + 1);
    for ch in 0..CHANNELS {
        let _ = write!(out, "  ch{ch}");
        for dx in -2isize..=1 {
            let x = (cx as isize + dx).rem_euclid(w as isize) as usize;
            let v = snapshot.cells[(cy * w + x) * CHANNELS + ch];
            let _ = write!(out, "  {v:+.6e}");
        }
        let _ = writeln!(out);
    }
    let _ = writeln!(
        out,
        "note: on-screen colours are clamp/abs → Rgba16Float → tonemap+bloom;\nthis panel is the state buffer read back, not the display."
    );
    out
}

fn bare_view(
    config: Res<Config>,
    bare_image: Res<BareImage>,
    mut images: ResMut<Assets<Image>>,
    mut seen: ResMut<BareSeen>,
    mut plot_vis: Query<&mut Visibility, (With<PlotSprite>, Without<BareSprite>)>,
    mut bare_vis: Query<&mut Visibility, (With<BareSprite>, Without<PlotSprite>)>,
    mut info: Query<&mut Node, With<InfoPanel>>,
) {
    for mut node in &mut info {
        node.display = if config.bare {
            Display::None
        } else {
            Display::Flex
        };
    }
    for mut visibility in &mut plot_vis {
        *visibility = if config.bare {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for mut visibility in &mut bare_vis {
        *visibility = if config.bare {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !config.bare {
        return;
    }
    let guard = raw_snapshot().lock().expect("snapshot lock");
    let Some(snapshot) = guard.as_ref() else {
        return;
    };
    if seen.version == snapshot.version && seen.channel == config.bare_channel {
        return;
    }
    seen.version = snapshot.version;
    seen.channel = config.bare_channel;
    if let Some(mut image) = images.get_mut(&bare_image.0) {
        let cells = (PIXELS * PIXELS) as usize;
        let mut data = vec![0u8; cells * 4];
        for i in 0..cells {
            let value = snapshot.cells[i * CHANNELS + config.bare_channel];
            let gray = (value.clamp(0.0, 1.0) * 255.0).round() as u8;
            let base = i * 4;
            data[base] = gray;
            data[base + 1] = gray;
            data[base + 2] = gray;
            data[base + 3] = 255;
        }
        image.data = Some(data);
    }
}

fn bare_camera(
    config: Res<Config>,
    mut bloom: Query<&mut Bloom>,
    mut tonemap: Query<&mut Tonemapping>,
    mut dither: Query<&mut DebandDither>,
) {
    for mut bloom in &mut bloom {
        bloom.intensity = if config.bare { 0.0 } else { 0.22 };
    }
    for mut tonemapping in &mut tonemap {
        *tonemapping = if config.bare {
            Tonemapping::None
        } else {
            Tonemapping::AgX
        };
    }
    for mut dither in &mut dither {
        *dither = if config.bare {
            DebandDither::Disabled
        } else {
            DebandDither::Enabled
        };
    }
}

// ---------------------------------------------------------------------------
// Render world: ping-pong buffers, one pipeline, one dispatch per frame
// ---------------------------------------------------------------------------

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct NcaShader(Handle<Shader>);

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct NcaPlot(Handle<Image>);

struct NcaComputePlugin;

impl Plugin for NcaComputePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractResourcePlugin::<Config>::default(),
            ExtractResourcePlugin::<InitialCells>::default(),
            ExtractResourcePlugin::<NcaShader>::default(),
            ExtractResourcePlugin::<NcaPlot>::default(),
        ));
        let render_app = app.sub_app_mut(RenderApp);
        render_app
            .init_resource::<NcaFlip>()
            .init_resource::<NcaSeen>()
            .init_resource::<UnderHoodRead>()
            .add_systems(
                Render,
                init_pipeline.run_if(not(resource_exists::<NcaPipeline>)),
            )
            .add_systems(Render, reset_buffers.in_set(RenderSystems::Prepare))
            .add_systems(Render, paint_uniform.in_set(RenderSystems::Prepare))
            .add_systems(
                Render,
                prepare_bind_groups.in_set(RenderSystems::PrepareBindGroups),
            )
            .add_systems(RenderGraph, dispatch.before(camera_driver))
            .add_systems(Render, readback_state.in_set(RenderSystems::Cleanup));
    }
}

#[derive(Resource)]
struct NcaPipeline {
    layout: BindGroupLayoutDescriptor,
    step: CachedComputePipelineId,
}

#[derive(Resource)]
struct NcaBuffers {
    a: Buffer,
    b: Buffer,
    staging: Buffer,
    paint: Buffer,
}

#[derive(Resource, Default)]
struct UnderHoodRead {
    tick: u32,
    was_on: bool,
}

#[derive(Resource)]
struct NcaBindGroups {
    a_to_b: BindGroup,
    b_to_a: BindGroup,
}

/// Which side the next dispatch reads from.
#[derive(Resource, Default)]
struct NcaFlip(bool);

/// Restart counter the render world has already acted on.
#[derive(Resource)]
struct NcaSeen(u64);

impl Default for NcaSeen {
    fn default() -> Self {
        Self(u64::MAX)
    }
}

fn init_pipeline(
    mut commands: Commands,
    pipeline_cache: Res<PipelineCache>,
    shader: Option<Res<NcaShader>>,
    device: Res<RenderDevice>,
) {
    let Some(shader) = shader else {
        return;
    };
    let layout = BindGroupLayoutDescriptor::new(
        "nca",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                storage_buffer_read_only::<[f32; 4]>(false),
                storage_buffer::<[f32; 4]>(false),
                texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
                uniform_buffer::<[u32; 4]>(false),
            ),
        ),
    );
    let step = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some(Cow::from("nca_step")),
        layout: vec![layout.clone()],
        shader: shader.0.clone(),
        entry_point: Some(Cow::from("step")),
        ..default()
    });
    commands.insert_resource(NcaPipeline { layout, step });

    let bytes = (PIXELS as usize * PIXELS as usize * CHANNELS * core::mem::size_of::<f32>()) as u64;
    let buffer = |label: &'static str| {
        device.create_buffer(&BufferDescriptor {
            label: Some(label),
            size: bytes,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        })
    };
    commands.insert_resource(NcaBuffers {
        a: buffer("nca.a"),
        b: buffer("nca.b"),
        staging: device.create_buffer(&BufferDescriptor {
            label: Some("nca.readback"),
            size: bytes,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }),
        paint: device.create_buffer(&BufferDescriptor {
            label: Some("nca.paint"),
            size: 16,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }),
    });
}

fn reset_buffers(
    config: Option<Res<Config>>,
    initial: Option<Res<InitialCells>>,
    buffers: Option<Res<NcaBuffers>>,
    mut seen: ResMut<NcaSeen>,
    mut flip: ResMut<NcaFlip>,
    queue: Res<RenderQueue>,
) {
    let (Some(config), Some(initial), Some(buffers)) = (config, initial, buffers) else {
        return;
    };
    if seen.0 == config.restart {
        return;
    }
    seen.0 = config.restart;
    let bytes: Vec<u8> = initial.0.iter().flat_map(|v| v.to_le_bytes()).collect();
    queue.write_buffer(&buffers.a, 0, &bytes);
    queue.write_buffer(&buffers.b, 0, &bytes);
    flip.0 = false;
}

fn prepare_bind_groups(
    mut commands: Commands,
    pipeline: Option<Res<NcaPipeline>>,
    buffers: Option<Res<NcaBuffers>>,
    plot: Option<Res<NcaPlot>>,
    images: Res<RenderAssets<GpuImage>>,
    render_device: Res<RenderDevice>,
    pipeline_cache: Res<PipelineCache>,
) {
    let (Some(pipeline), Some(buffers), Some(plot)) = (pipeline, buffers, plot) else {
        return;
    };
    let Some(colour) = images.get(&plot.0) else {
        return;
    };
    let layout = pipeline_cache.get_bind_group_layout(&pipeline.layout);
    let make = |src: &Buffer, dst: &Buffer| {
        render_device.create_bind_group(
            None,
            &layout,
            &BindGroupEntries::sequential((
                src.as_entire_binding(),
                dst.as_entire_binding(),
                &colour.texture_view,
                buffers.paint.as_entire_binding(),
            )),
        )
    };
    let a_to_b = make(&buffers.a, &buffers.b);
    let b_to_a = make(&buffers.b, &buffers.a);
    commands.insert_resource(NcaBindGroups { a_to_b, b_to_a });
}

fn dispatch(
    mut context: RenderContext,
    config: Option<Res<Config>>,
    pipeline: Option<Res<NcaPipeline>>,
    groups: Option<Res<NcaBindGroups>>,
    mut flip: ResMut<NcaFlip>,
    pipeline_cache: Res<PipelineCache>,
) {
    let (Some(config), Some(pipeline), Some(groups)) = (config, pipeline, groups) else {
        return;
    };
    if !config.running {
        return;
    }
    let Some(step) = pipeline_cache.get_compute_pipeline(pipeline.step) else {
        return;
    };
    let side = PIXELS.div_ceil(WORKGROUP);
    let passes = if config.kernel.skip_frames { 4 } else { 1 };
    for _ in 0..passes {
        let group = if flip.0 {
            &groups.b_to_a
        } else {
            &groups.a_to_b
        };
        let mut pass = context
            .command_encoder()
            .begin_compute_pass(&ComputePassDescriptor::default());
        pass.set_bind_group(0, group, &[]);
        pass.set_pipeline(step);
        pass.dispatch_workgroups(side, side, 1);
        flip.0 = !flip.0;
    }
}

fn readback_state(
    config: Option<Res<Config>>,
    buffers: Option<Res<NcaBuffers>>,
    flip: Option<Res<NcaFlip>>,
    mut read: ResMut<UnderHoodRead>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    let (Some(config), Some(buffers), Some(flip)) = (config, buffers, flip) else {
        return;
    };
    let active = config.under_the_hood || config.bare;
    if !active {
        read.was_on = false;
        return;
    }
    let interval = if config.under_the_hood { 20 } else { 4 };
    if read.was_on && read.tick % interval != 0 {
        read.tick += 1;
        return;
    }
    read.was_on = true;
    read.tick = 1;

    let bytes = (PIXELS as usize * PIXELS as usize * CHANNELS * core::mem::size_of::<f32>()) as u64;
    let (latest, source) = if flip.0 {
        (&buffers.b, "B")
    } else {
        (&buffers.a, "A")
    };
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(latest, 0, &buffers.staging, 0, bytes);
    queue.submit(Some(encoder.finish()));

    let slice = buffers.staging.slice(..);
    let (tx, rx) = mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    if let Err(error) = device.poll(wgpu::PollType::wait_indefinitely()) {
        eprintln!("under-the-hood poll failed: {error:?}");
        return;
    }
    match rx.recv() {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            eprintln!("under-the-hood map failed: {error:?}");
            return;
        }
        Err(error) => {
            eprintln!("under-the-hood channel failed: {error}");
            return;
        }
    }
    let mapped = match slice.get_mapped_range() {
        Ok(mapped) => mapped,
        Err(error) => {
            eprintln!("under-the-hood range failed: {error:?}");
            return;
        }
    };
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in mapped.iter() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    let cells: Vec<f32> = mapped
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    drop(mapped);
    buffers.staging.unmap();

    let version = RAW_VERSION.fetch_add(1, Ordering::SeqCst) + 1;
    let snapshot = RawSnapshot {
        version,
        step: config.step,
        name: config.name.clone(),
        kernel: config.kernel.clone(),
        cells,
        source,
        hash,
    };
    *raw_snapshot().lock().expect("snapshot lock") = Some(snapshot);
}

fn take_shot(mut shot: ResMut<Shot>, mut commands: Commands) {
    shot.frames += 1;
    if shot.frames == 120 {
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
