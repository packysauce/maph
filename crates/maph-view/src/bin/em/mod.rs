//! The em pump: one compute pump for the whole em family.
//!
//! `maph::pipeline::em` (the TMz lattice) and `maph::pipeline::em3` (the Yee
//! cube) differ only in what they pump — how many field buffers, which entry
//! points, what the uniform's third slot carries, and how a restart seeds the
//! lattice. Everything else is the same machine, so this module is that
//! machine, driven entirely by a [`Spec`]. There is no shader source here and
//! no dimension know-how: the kernels and the CPU oracles live in maph.
//!
//! Each view bin is a thin main that builds its family's [`Spec`] and calls
//! [`run`]:
//!
//! ```text
//! #[path = "../em/mod.rs"] mod pump;
//! ```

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
    BindGroup, BindGroupEntry, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResource,
    Buffer, BufferDescriptor, BufferUsages, CachedComputePipelineId, ComputePassDescriptor,
    ComputePipelineDescriptor, PipelineCache, ShaderStages, ShaderType, StorageTextureAccess,
    TextureFormat, TextureUsages, UniformBuffer,
    binding_types::{storage_buffer, texture_storage_2d, uniform_buffer},
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderGraph, RenderQueue};
use bevy::render::texture::GpuImage;
use bevy::render::view::Tonemapping;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::Shader;

/// Everything the family varies, decided once in the bin's `main`.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct Spec {
    /// The window's title.
    pub window: &'static str,
    /// The panel's small title ("maph / electromagnetic field · compute").
    pub panel_title: &'static str,
    /// The panel's headline ("TMz on 128² cells").
    pub headline: String,
    /// The panel's paragraph.
    pub blurb: &'static str,
    /// The whole WGSL module, emitted by the family's maph kernel.
    pub kernel_text: String,
    /// The plot texture's format (Rgba16Float for the plane, Rgba8Unorm for the volume).
    pub plot_format: TextureFormat,
    /// The plot texture's side in pixels.
    pub plot_pixels: u32,
    /// The sprite's on-screen size.
    pub sprite: f32,
    /// The field buffers in bind order; the labels are also the GPU buffer labels.
    pub buffers: &'static [&'static str],
    /// The compute entry points, queued in this order.
    pub entries: &'static [&'static str],
    /// The lattice's side: the extent the Lattice dispatches cover.
    pub lattice_side: u32,
    /// The workgroup shape the lattice dispatches use.
    pub step_workgroup: [u32; 3],
    /// What runs, in pass order: (entry index, shape).
    pub dispatches: &'static [(usize, Dispatch)],
    /// What the uniform's third slot carries each frame.
    pub uniform_x: UniformX,
    /// The Courant number (uniform and panel).
    pub courant: f32,
    /// The lattice side as the uniform reads it.
    pub size: u32,
    /// One field buffer's byte size.
    pub field_bytes: u64,
    /// A restart is zeros everywhere — except this buffer, which is written from these bytes
    /// (the em3 cube seeds its Ez from the CPU oracle's own `Field`; the plane restarts blank).
    pub restart_seed: Option<(usize, Vec<u8>)>,
    /// The readout's tail ("gpu" / "gpu 3d").
    pub readout_tail: &'static str,
    /// The frame a `--screenshot` run waits for when `--frames` is not given.
    pub default_at: u32,
    /// The family's per-frame slot value for `UniformX::Source` — the plane's Ricker wavelet,
    /// `maph::pipeline::em::source`. Unused by the volume family.
    pub uniform_x_source: fn(u32) -> f32,
}

/// One dispatch's shape: over the lattice's cells, or over the plot's pixels.
#[derive(Clone, Copy)]
pub enum Dispatch {
    /// The whole lattice at `step_workgroup`.
    Lattice,
    /// The plot at the workgroup the raymarch wants.
    Plot,
}

/// What the uniform's third slot carries: the Ricker source, or the camera's turn.
#[derive(Clone, Copy)]
pub enum UniformX {
    /// `maph::pipeline::em::source(step)`.
    Source,
    /// The camera yaw the volume's raymarch turns with.
    Yaw,
}

/// One step of the lattice. Extracted into the render world as it is.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct Config {
    /// Whether the dispatches run at all.
    pub running: bool,
    /// The driver step.
    pub step: u32,
    /// Bumped by `R`; the render world re-seeds the field when it changes.
    pub restart: u64,
    /// The camera's turn, in radians (only the volume's kernel reads it).
    pub yaw: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            running: true,
            step: 0,
            restart: 0,
            yaw: 0.5,
        }
    }
}

/// The uniform the kernel reads: the lattice side, the Courant number, the slot, and padding to 16 bytes.
#[derive(Clone, Copy, Default, ShaderType)]
struct Params {
    size: u32,
    courant: f32,
    x: f32,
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
    at: u32,
}

/// Parse the pump's two launch arguments: the screenshot path and the frame to take it at.
pub fn args_shot_at(default_at: u32) -> (Option<String>, u32) {
    // A browser has no argv: the web build takes no screenshots and always waits the default.
    if cfg!(target_arch = "wasm32") {
        return (None, default_at);
    }
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let shot = arguments
        .iter()
        .position(|argument| argument == "--screenshot")
        .and_then(|index| arguments.get(index + 1))
        .cloned();
    let at = arguments
        .iter()
        .position(|argument| argument == "--frames")
        .and_then(|index| arguments.get(index + 1))
        .and_then(|frames| frames.parse().ok())
        .unwrap_or(default_at);
    (shot, at)
}

/// Build the app with the family's spec and run it.
pub fn run(spec: Spec, shot: Option<String>, at: u32) {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: spec.window.into(),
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
        EmPlugin { spec },
    ))
    .insert_resource(UiTheme(create_dark_theme()))
    .insert_resource(ClearColor(Color::srgb(0.018, 0.020, 0.026)))
    .init_resource::<Paused>()
    .add_systems(Startup, setup)
    .add_systems(Update, (keys, tick));
    if let Some(path) = shot {
        app.insert_resource(Shot {
            path,
            frames: 0,
            at,
        })
        .add_systems(Update, take_shot);
    }
    app.run();
}

fn setup(
    spec: Res<Spec>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut shaders: ResMut<Assets<Shader>>,
    assets: Res<AssetServer>,
) {
    let mut image =
        Image::new_target_texture(spec.plot_pixels, spec.plot_pixels, spec.plot_format, None);
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.texture_descriptor.usage =
        TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
    let plot = images.add(image);

    // The whole module comes from maph: the step function is generated, the schedule is the lattice's.
    let shader = shaders.add(Shader::from_wgsl(
        spec.kernel_text.clone(),
        "em_kernel.wgsl",
    ));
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
            custom_size: Some(Vec2::splat(spec.sprite)),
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
                Text::new(spec.panel_title.to_string()),
                TextFont {
                    font: assets
                        .load(bevy::feathers::constants::fonts::REGULAR)
                        .into(),
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.48, 0.58, 0.62)),
            ));
            panel.spawn((
                Text::new(spec.headline.clone()),
                TextFont {
                    font: assets.load(bevy::feathers::constants::fonts::BOLD).into(),
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::srgb(0.62, 0.90, 0.92)),
            ));
            panel.spawn((
                Text::new(spec.blurb.to_string()),
                TextFont {
                    font: assets
                        .load(bevy::feathers::constants::fonts::REGULAR)
                        .into(),
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.80, 0.85, 0.88)),
            ));
            panel.spawn((
                Text::new(format!(
                    "Courant  {:.4}\nspace    pause\nR        restart",
                    spec.courant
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

fn keys(keys: Res<ButtonInput<KeyCode>>, mut paused: ResMut<Paused>, mut config: ResMut<Config>) {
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
    time: Res<Time>,
    spec: Res<Spec>,
    paused: Res<Paused>,
    mut config: ResMut<Config>,
    mut readout: Query<&mut Text, With<Readout>>,
) {
    config.running = !paused.0;
    if config.running {
        config.step = config.step.wrapping_add(1);
        // Only the volume's kernel reads the yaw; advancing it everywhere is free.
        config.yaw += 0.22 * time.delta_secs();
    }
    if let Ok(mut text) = readout.single_mut() {
        let state = if paused.0 { "paused" } else { "running" };
        text.0 = format!("step {} · {state} · {}", config.step, spec.readout_tail);
    }
}

// ---------------------------------------------------------------------------
// The render world: buffers, a bind group, and the family's dispatches
// ---------------------------------------------------------------------------

/// The shader asset, extracted so the render world can queue pipelines against it.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct EmShader(Handle<Shader>);

/// The plot's texture, extracted so the kernel can write into it. The render world has no sprite to look it up from.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
struct EmPlot(Handle<Image>);

pub struct EmPlugin {
    pub spec: Spec,
}

impl Plugin for EmPlugin {
    fn build(&self, app: &mut App) {
        let seeded = self.spec.restart_seed.is_some();
        app.init_resource::<Config>()
            .insert_resource(self.spec.clone())
            .add_plugins((
                ExtractResourcePlugin::<Config>::default(),
                ExtractResourcePlugin::<Spec>::default(),
                ExtractResourcePlugin::<EmShader>::default(),
                ExtractResourcePlugin::<EmPlot>::default(),
            ));
        let render_app = app.sub_app_mut(RenderApp);
        render_app
            // A seeded family must act on the FIRST frame (the seen counter starts maxed), or the
            // seed is never written and the window draws a black cube that reads as a broken shader.
            .insert_resource(EmSeen(if seeded { u64::MAX } else { 0 }))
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
    pipelines: Vec<CachedComputePipelineId>,
}

#[derive(Resource)]
struct EmBuffers {
    fields: Vec<Buffer>,
    zeros: Vec<u8>,
}

#[derive(Resource, Default)]
struct EmUniforms(UniformBuffer<Params>);

#[derive(Resource)]
struct EmBindGroup(BindGroup);

/// The restart counter the render world has already acted on.
#[derive(Resource)]
struct EmSeen(u64);

fn init_pipeline(
    mut commands: Commands,
    spec: Option<Res<Spec>>,
    pipeline_cache: Res<PipelineCache>,
    shader: Option<Res<EmShader>>,
    device: Res<RenderDevice>,
) {
    let (Some(spec), Some(shader)) = (spec, shader) else {
        // No extracted handle yet: the condition is still true next frame, so this runs again.
        return;
    };
    let mut entries: Vec<BindGroupLayoutEntry> = spec
        .buffers
        .iter()
        .enumerate()
        .map(|(binding, _)| {
            storage_buffer::<f32>(false).build(binding as u32, ShaderStages::COMPUTE)
        })
        .collect();
    entries.push(
        texture_storage_2d(spec.plot_format, StorageTextureAccess::WriteOnly)
            .build(entries.len() as u32, ShaderStages::COMPUTE),
    );
    entries
        .push(uniform_buffer::<Params>(false).build(entries.len() as u32, ShaderStages::COMPUTE));
    let layout = BindGroupLayoutDescriptor::new("em", &entries);
    let pipelines: Vec<_> = spec
        .entries
        .iter()
        .map(|entry| {
            pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
                label: Some(Cow::from(*entry)),
                layout: vec![layout.clone()],
                shader: shader.0.clone(),
                entry_point: Some(Cow::from(*entry)),
                ..default()
            })
        })
        .collect();
    commands.insert_resource(EmPipeline { layout, pipelines });

    let buffer = |label: &'static str| {
        device.create_buffer(&BufferDescriptor {
            label: Some(label),
            size: spec.field_bytes,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    };
    commands.insert_resource(EmBuffers {
        fields: spec.buffers.iter().map(|label| buffer(label)).collect(),
        zeros: vec![0; spec.field_bytes as usize],
    });
    commands.insert_resource(EmUniforms(UniformBuffer::from(Params::default())));
}

fn write_params(
    spec: Option<Res<Spec>>,
    config: Option<Res<Config>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    uniforms: Option<ResMut<EmUniforms>>,
) {
    let (Some(spec), Some(config), Some(mut uniforms)) = (spec, config, uniforms) else {
        return;
    };
    let x = match spec.uniform_x {
        UniformX::Source => (spec.uniform_x_source)(config.step),
        UniformX::Yaw => config.yaw,
    };
    uniforms.0.set(Params {
        size: spec.size,
        courant: spec.courant,
        x,
        pad: 0.0,
    });
    uniforms.0.write_buffer(&device, &queue);
}

/// Zero the fields when `R` bumps the counter, so a restart is a blank lattice rather than a warm one.
fn zero_after_restart(
    spec: Option<Res<Spec>>,
    config: Option<Res<Config>>,
    buffers: Option<Res<EmBuffers>>,
    mut seen: ResMut<EmSeen>,
    queue: Res<RenderQueue>,
) {
    let (Some(spec), Some(config), Some(buffers)) = (spec, config, buffers) else {
        return;
    };
    if seen.0 == config.restart {
        return;
    }
    seen.0 = config.restart;
    for (index, buffer) in buffers.fields.iter().enumerate() {
        let bytes = match spec.restart_seed {
            Some((seed_index, ref seed)) if seed_index == index => seed,
            _ => &buffers.zeros,
        };
        queue.write_buffer(buffer, 0, bytes);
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
    let mut entries: Vec<BindGroupEntry> = buffers
        .fields
        .iter()
        .enumerate()
        .map(|(binding, buffer)| BindGroupEntry {
            binding: binding as u32,
            resource: buffer.as_entire_binding(),
        })
        .collect();
    entries.push(BindGroupEntry {
        binding: entries.len() as u32,
        resource: BindingResource::TextureView(&colour.texture_view),
    });
    entries.push(BindGroupEntry {
        binding: entries.len() as u32,
        resource: uniforms
            .0
            .binding()
            .expect("the uniform writes before the bind group"),
    });
    let bind_group = render_device.create_bind_group(
        None,
        &pipeline_cache.get_bind_group_layout(&pipeline.layout),
        &entries,
    );
    commands.insert_resource(EmBindGroup(bind_group));
}

/// The family's dispatches, in pass order: the H write is visible to the E read.
fn dispatch(
    mut context: RenderContext,
    spec: Option<Res<Spec>>,
    config: Option<Res<Config>>,
    pipeline: Option<Res<EmPipeline>>,
    bind_group: Option<Res<EmBindGroup>>,
    pipeline_cache: Res<PipelineCache>,
) {
    let (Some(spec), Some(config)) = (spec, config) else {
        return;
    };
    if !config.running {
        return;
    }
    let Some(pipeline) = pipeline else { return };
    let Some(bind_group) = bind_group else { return };
    let cached: Option<Vec<_>> = spec
        .dispatches
        .iter()
        .map(|&(entry, _)| pipeline_cache.get_compute_pipeline(pipeline.pipelines[entry]))
        .collect();
    let Some(cached) = cached else { return };
    let [sx, sy, sz] = spec.step_workgroup;
    let lattice = [
        spec.lattice_side.div_ceil(sx),
        spec.lattice_side.div_ceil(sy),
        spec.lattice_side.div_ceil(sz),
    ];
    let plot = [
        spec.plot_pixels.div_ceil(8),
        spec.plot_pixels.div_ceil(8),
        1,
    ];
    let mut pass = context
        .command_encoder()
        .begin_compute_pass(&ComputePassDescriptor::default());
    pass.set_bind_group(0, &bind_group.0, &[]);
    for (&(_entry, shape), pipeline) in spec.dispatches.iter().zip(&cached) {
        pass.set_pipeline(pipeline);
        let groups = match shape {
            Dispatch::Lattice => lattice,
            Dispatch::Plot => plot,
        };
        pass.dispatch_workgroups(groups[0], groups[1], groups[2]);
    }
}

fn take_shot(mut shot: ResMut<Shot>, mut commands: Commands) {
    shot.frames += 1;
    // The pipeline compiles and the first frames settle inside this window.
    if shot.frames == shot.at {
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
