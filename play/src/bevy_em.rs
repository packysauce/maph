//! The field on the GPU: maph writes the compute kernel, Bevy dispatches it.
//!
//! There is no shader source in this file. [`maph::pipeline::em::kernel`] emits the whole module — the generated step
//! function, the two dispatches, the wall, the source and the plot — and this file is the pump: three storage buffers,
//! one uniform, a bind group, and two `dispatch_workgroups` per step.
//!
//! `cargo run --features bevy --bin bevy-em`
//! `cargo run --features bevy --bin bevy-em -- --screenshot out/em.png` writes one frame and exits.

use std::borrow::Cow;

use bevy::asset::{AssetMetaCheck, AssetPlugin, RenderAssetUsages};
use bevy::core_pipeline::schedule::camera_driver;
use bevy::core_pipeline::tonemapping::DebandDither;
use bevy::feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme};
use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, Buffer,
    BufferDescriptor, BufferUsages, CachedComputePipelineId, ComputePassDescriptor,
    ComputePipelineDescriptor, PipelineCache, ShaderStages, ShaderType, StorageTextureAccess,
    TextureFormat, TextureUsages, UniformBuffer,
    binding_types::{storage_buffer, texture_storage_2d, uniform_buffer},
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderGraph, RenderQueue};
use bevy::render::texture::GpuImage;
use bevy::camera::Hdr;
use bevy::post_process::bloom::Bloom;
use bevy::render::view::Tonemapping;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::Shader;

use maph::pipeline::em::{COURANT, SIZE, kernel, source};

/// The plot's side in pixels, and the workgroup's side.
const PIXELS: u32 = SIZE as u32;
const WORKGROUP: u32 = 8;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let shot = arguments
        .iter()
        .position(|argument| argument == "--screenshot")
        .and_then(|index| arguments.get(index + 1))
        .cloned();

    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "maph · electromagnetic field (compute)".into(),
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
        EmComputePlugin,
    ))
    .insert_resource(UiTheme(create_dark_theme()))
    .insert_resource(ClearColor(Color::srgb(0.018, 0.020, 0.026)))
    .init_resource::<Paused>()
    .add_systems(Startup, setup)
    .add_systems(Update, (keys, tick));
    if let Some(path) = shot {
        app.insert_resource(Shot { path, frames: 0 })
            .add_systems(Update, take_shot);
    }
    app.run();
}

/// One step of the lattice, and where the source is. Extracted into the render world as it is.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct EmConfig {
    /// Whether the dispatches run at all.
    running: bool,
    /// The driver step, and therefore the Ricker wavelet's value.
    step: u32,
    /// Bumped by `R`; the render world zeroes the buffers when it changes.
    restart: u64,
}

impl Default for EmConfig {
    fn default() -> Self {
        Self {
            running: true,
            step: 0,
            restart: 0,
        }
    }
}

/// The uniform the kernel reads: the lattice side, the Courant number, the source, and padding to 16 bytes.
#[derive(Clone, Copy, Default, ShaderType)]
struct Params {
    size: u32,
    courant: f32,
    source: f32,
    pad: f32,
}

/// Space stops the clock; `R` starts the lattice over.
#[derive(Resource, Default)]
struct Paused(bool);

/// The step counter and the clock state.
#[derive(Component)]
struct Readout;

/// Where a `--screenshot` run writes its frame, and how long it has waited.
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
) {
    let mut image = Image::new_target_texture(PIXELS, PIXELS, TextureFormat::Rgba16Float, None);
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.texture_descriptor.usage =
        TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
    let plot = images.add(image);

    // The whole module comes from maph: the step function is generated, the schedule is the lattice's.
    let text = kernel().expect("the kernel emits");
    let shader = shaders.add(Shader::from_wgsl(text, "em_kernel.wgsl"));
    commands.insert_resource(EmShader(shader));
    commands.insert_resource(EmPlot(plot.clone()));

    // The field is emission, not paint: the kernel writes above one, AgX keeps the hues apart instead of clipping
    // them to white, and bloom supplies the glare the Blender scene gets from Cycles.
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
                Text::new("maph / electromagnetic field · compute"),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::REGULAR).into(),
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.48, 0.58, 0.62)),
            ));
            panel.spawn((
                Text::new(format!("TMz on {SIZE}² cells")),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::BOLD).into(),
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::srgb(0.62, 0.90, 0.92)),
            ));
            panel.spawn((
                Text::new(
                    "Two dispatches a step: H from the old E, then E from the new H. The kernel — the \
                     step, the wall, the source and the plot — is emitted by maph; this window only \
                     binds buffers and dispatches.",
                ),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::REGULAR).into(),
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.80, 0.85, 0.88)),
            ));
            panel.spawn((
                Text::new(format!(
                    "Courant  {:.4}\nspace    pause\nR        restart",
                    COURANT
                )),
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

fn keys(keys: Res<ButtonInput<KeyCode>>, mut paused: ResMut<Paused>, mut config: ResMut<EmConfig>) {
    if keys.just_pressed(KeyCode::Space) {
        paused.0 = !paused.0;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        config.step = 0;
        config.restart += 1;
    }
}

/// Advance the clock and the source. The lattice itself is the render world's.
fn tick(
    paused: Res<Paused>,
    mut config: ResMut<EmConfig>,
    mut readout: Query<&mut Text, With<Readout>>,
) {
    config.running = !paused.0;
    if config.running {
        config.step = config.step.wrapping_add(1);
    }
    if let Ok(mut text) = readout.single_mut() {
        let state = if paused.0 { "paused" } else { "running" };
        text.0 = format!("step {} · {state} · gpu", config.step);
    }
}

// ---------------------------------------------------------------------------
// The render world: buffers, a bind group, and the two dispatches
// ---------------------------------------------------------------------------

/// The shader asset, extracted so the render world can queue pipelines against it.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct EmShader(Handle<Shader>);

/// The plot's texture, extracted so the kernel can write into it. The render world has no sprite to look it up from.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct EmPlot(Handle<Image>);

struct EmComputePlugin;

impl Plugin for EmComputePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EmConfig>();
        app.add_plugins((
            ExtractResourcePlugin::<EmConfig>::default(),
            ExtractResourcePlugin::<EmShader>::default(),
            ExtractResourcePlugin::<EmPlot>::default(),
        ));
        let render_app = app.sub_app_mut(RenderApp);
        render_app
            .init_resource::<EmSeen>()
            // The shader handle arrives by extraction a frame after startup, so the pipeline is built on the first
            // frame that has it, and not again.
            .add_systems(
                Render,
                init_pipeline.run_if(not(resource_exists::<EmPipeline>)),
            )
            .add_systems(
                Render,
                (write_params, zero_after_restart).in_set(RenderSystems::Prepare),
            )
            .add_systems(
                Render,
                prepare_bind_group.in_set(RenderSystems::PrepareBindGroups),
            )
            .add_systems(RenderGraph, dispatch.before(camera_driver));
    }
}

#[derive(Resource)]
struct EmPipeline {
    layout: BindGroupLayoutDescriptor,
    step_h: CachedComputePipelineId,
    step_e: CachedComputePipelineId,
}

#[derive(Resource)]
struct EmBuffers {
    ez: Buffer,
    hx: Buffer,
    hy: Buffer,
    zeros: Vec<u8>,
}

#[derive(Resource, Default)]
struct EmUniforms(UniformBuffer<Params>);

#[derive(Resource)]
struct EmBindGroup(BindGroup);

/// The restart counter the render world has already acted on.
#[derive(Resource, Default)]
struct EmSeen(u64);

fn init_pipeline(
    mut commands: Commands,
    pipeline_cache: Res<PipelineCache>,
    shader: Option<Res<EmShader>>,
    device: Res<RenderDevice>,
) {
    let Some(shader) = shader else {
        // No extracted handle yet: the condition is still true next frame, so this runs again.
        return;
    };
    let layout = BindGroupLayoutDescriptor::new(
        "em",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                storage_buffer::<f32>(false),
                storage_buffer::<f32>(false),
                storage_buffer::<f32>(false),
                texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
                uniform_buffer::<Params>(false),
            ),
        ),
    );
    let step_h = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some(Cow::from("step_h")),
        layout: vec![layout.clone()],
        shader: shader.0.clone(),
        entry_point: Some(Cow::from("step_h")),
        ..default()
    });
    let step_e = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some(Cow::from("step_e")),
        layout: vec![layout.clone()],
        shader: shader.0.clone(),
        entry_point: Some(Cow::from("step_e")),
        ..default()
    });
    commands.insert_resource(EmPipeline {
        layout,
        step_h,
        step_e,
    });

    let bytes = (SIZE * SIZE * core::mem::size_of::<f32>()) as u64;
    let buffer = |label: &'static str| {
        device.create_buffer(&BufferDescriptor {
            label: Some(label),
            size: bytes,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    };
    commands.insert_resource(EmBuffers {
        ez: buffer("em.ez"),
        hx: buffer("em.hx"),
        hy: buffer("em.hy"),
        zeros: vec![0; bytes as usize],
    });
    commands.insert_resource(EmUniforms(UniformBuffer::from(Params::default())));
}

fn write_params(
    config: Option<Res<EmConfig>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    uniforms: Option<ResMut<EmUniforms>>,
) {
    let (Some(config), Some(mut uniforms)) = (config, uniforms) else {
        return;
    };
    uniforms.0.set(Params {
        size: SIZE as u32,
        courant: COURANT,
        source: source(config.step as usize),
        pad: 0.0,
    });
    uniforms.0.write_buffer(&device, &queue);
}

/// Zero the fields when `R` bumps the counter, so a restart is a blank lattice rather than a warm one.
fn zero_after_restart(
    config: Option<Res<EmConfig>>,
    buffers: Option<Res<EmBuffers>>,
    mut seen: ResMut<EmSeen>,
    queue: Res<RenderQueue>,
) {
    let (Some(config), Some(buffers)) = (config, buffers) else {
        return;
    };
    if seen.0 == config.restart {
        return;
    }
    seen.0 = config.restart;
    for buffer in [&buffers.ez, &buffers.hx, &buffers.hy] {
        queue.write_buffer(buffer, 0, &buffers.zeros);
    }
}

fn prepare_bind_group(
    mut commands: Commands,
    pipeline: Option<Res<EmPipeline>>,
    buffers: Option<Res<EmBuffers>>,
    uniforms: Option<Res<EmUniforms>>,
    plot: Option<Res<EmPlot>>,
    images: Res<RenderAssets<GpuImage>>,
    render_device: Res<RenderDevice>,
    pipeline_cache: Res<PipelineCache>,
) {
    let (Some(pipeline), Some(buffers), Some(uniforms), Some(plot)) =
        (pipeline, buffers, uniforms, plot)
    else {
        return;
    };
    let Some(colour) = images.get(&plot.0) else {
        return;
    };
    let bind_group = render_device.create_bind_group(
        None,
        &pipeline_cache.get_bind_group_layout(&pipeline.layout),
        &BindGroupEntries::sequential((
            buffers.ez.as_entire_binding(),
            buffers.hx.as_entire_binding(),
            buffers.hy.as_entire_binding(),
            &colour.texture_view,
            uniforms
                .0
                .binding()
                .expect("the uniform writes before the bind group"),
        )),
    );
    commands.insert_resource(EmBindGroup(bind_group));
}

/// Two dispatches per step, ordered within one pass: the H write is visible to the E read.
fn dispatch(
    mut context: RenderContext,
    config: Option<Res<EmConfig>>,
    pipeline: Option<Res<EmPipeline>>,
    bind_group: Option<Res<EmBindGroup>>,
    pipeline_cache: Res<PipelineCache>,
) {
    let Some(config) = config else { return };
    if !config.running {
        return;
    }
    let Some(pipeline) = pipeline else { return };
    let Some(bind_group) = bind_group else { return };
    let (Some(step_h), Some(step_e)) = (
        pipeline_cache.get_compute_pipeline(pipeline.step_h),
        pipeline_cache.get_compute_pipeline(pipeline.step_e),
    ) else {
        return;
    };
    let groups = PIXELS.div_ceil(WORKGROUP);
    let mut pass = context
        .command_encoder()
        .begin_compute_pass(&ComputePassDescriptor::default());
    pass.set_bind_group(0, &bind_group.0, &[]);
    pass.set_pipeline(step_h);
    pass.dispatch_workgroups(groups, groups, 1);
    pass.set_pipeline(step_e);
    pass.dispatch_workgroups(groups, groups, 1);
}

fn take_shot(mut shot: ResMut<Shot>, mut commands: Commands) {
    shot.frames += 1;
    // The pipeline compiles and the first frames settle inside this window.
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
