//! Neural Patterns on the GPU: a full-precision f32 3x3 NCA via a Bevy compute pass.
//!
//! The WGSL module comes from [`maph::pipeline::nca::MultiNca::wgsl_module`]; the state lives in
//! two ping-pong `array<vec4<f32>>` storage buffers (no 8-bit quantization), and the plot is an
//! `Rgba16Float` storage texture. Channel 0 drives the grayscale plot; in RGB mode channels 0..2
//! are R,G,B and channel 3 is a hidden carrier (a "protein" / "virtual photon").
//!
//! `cargo run --features bevy --bin bevy-nca -- --preset worms`
//! `cargo run --features bevy --bin bevy-nca -- --preset fabric --screenshot out/nca.png`

use std::borrow::Cow;

use bevy::asset::{AssetMetaCheck, AssetPlugin, RenderAssetUsages};
use bevy::camera::Hdr;
use bevy::core_pipeline::schedule::camera_driver;
use bevy::core_pipeline::tonemapping::DebandDither;
use bevy::feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, Buffer,
    BufferDescriptor, BufferUsages, CachedComputePipelineId, ComputePassDescriptor,
    ComputePipelineDescriptor, PipelineCache, ShaderStages, StorageTextureAccess, TextureFormat,
    TextureUsages,
    binding_types::{storage_buffer, storage_buffer_read_only, texture_storage_2d},
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderGraph, RenderQueue};
use bevy::render::texture::GpuImage;
use bevy::render::view::Tonemapping;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::Shader;

use maph::pipeline::nca::{CHANNELS, Initial, MultiNca};

/// The field's side in pixels, and the workgroup's side.
const PIXELS: u32 = 256;
const WORKGROUP: u32 = 8;

/// The configuration chosen on the command line.
struct Chosen {
    name: String,
    nca: MultiNca,
    initial: Initial,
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

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let chosen = choose(&arguments);
    let shot = arguments
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| arguments.get(i + 1))
        .cloned();

    let initial_cells = chosen
        .nca
        .init(chosen.initial, PIXELS as usize, PIXELS as usize, 0x5eed)
        .cells
        .clone();

    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: format!("maph · NCA · {} · f32 compute", chosen.name),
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
    })
    .insert_resource(InitialCells(initial_cells))
    .add_systems(Startup, setup)
    .add_systems(Update, (keys, tick));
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
}

#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct InitialCells(Vec<f32>);

#[derive(Resource, Default)]
struct Paused(bool);

#[derive(Component)]
struct Readout;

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
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::BOLD).into(),
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::srgb(0.62, 0.90, 0.92)),
            ));
            panel.spawn((
                Text::new(
                    "One stencil convolution + activation per cell per channel, ping-pong f32 storage \
                     buffers, no 8-bit quantization. Channels 0..2 are the RGB plot; channel 3 is \
                     a hidden carrier that acts but never appears. The WGSL module is emitted by \
                     maph::pipeline::nca; this window owns buffers, bind groups and the dispatch.",
                ),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::REGULAR).into(),
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.80, 0.85, 0.88)),
            ));
            panel.spawn((
                Text::new("space    pause\nR        re-seed"),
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
}

fn keys(keys: Res<ButtonInput<KeyCode>>, mut paused: ResMut<Paused>, mut config: ResMut<Config>) {
    if keys.just_pressed(KeyCode::Space) {
        paused.0 = !paused.0;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        config.step = 0;
        config.restart += 1;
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
        text.0 = format!("step {} · {state} · gpu f32", config.step);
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
            .add_systems(
                Render,
                init_pipeline.run_if(not(resource_exists::<NcaPipeline>)),
            )
            .add_systems(Render, reset_buffers.in_set(RenderSystems::Prepare))
            .add_systems(
                Render,
                prepare_bind_groups.in_set(RenderSystems::PrepareBindGroups),
            )
            .add_systems(RenderGraph, dispatch.before(camera_driver));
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

    let bytes =
        (PIXELS as usize * PIXELS as usize * CHANNELS * core::mem::size_of::<f32>()) as u64;
    let buffer = |label: &'static str| {
        device.create_buffer(&BufferDescriptor {
            label: Some(label),
            size: bytes,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    };
    commands.insert_resource(NcaBuffers {
        a: buffer("nca.a"),
        b: buffer("nca.b"),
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
    let bytes: Vec<u8> = initial
        .0
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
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
        let group = if flip.0 { &groups.b_to_a } else { &groups.a_to_b };
        let mut pass = context
            .command_encoder()
            .begin_compute_pass(&ComputePassDescriptor::default());
        pass.set_bind_group(0, group, &[]);
        pass.set_pipeline(step);
        pass.dispatch_workgroups(side, side, 1);
        flip.0 = !flip.0;
    }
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
