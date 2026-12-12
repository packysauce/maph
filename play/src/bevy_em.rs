//! The field plot in real time: maph steps the lattice, Bevy draws the pixels.
//!
//! There is no arithmetic in this file. The update is `maph::pipeline::em` — four node kinds evaluated four times a
//! cell per step — and the pixels are `em::Field::plot`, the same sampler the headless renderer would use.
//!
//! `cargo run --features bevy --bin bevy-em`
//! `cargo run --features bevy --bin bevy-em -- --screenshot out/em.png` writes one frame and exits.

use bevy::asset::{AssetMetaCheck, AssetPlugin, RenderAssetUsages};
use bevy::feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::Tonemapping;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};

use maph::pipeline::em::{COURANT, Field, SIZE};

/// How many pixels the plot is drawn at. The lattice is `SIZE²`; the plot is nearest-neighbour and larger.
const PIXELS: u32 = 640;

/// How many lattice steps one frame takes. Two keeps the wave at a readable speed at sixty frames a second.
const STEPS_PER_FRAME: usize = 2;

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
                    title: "maph · electromagnetic field".into(),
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
    ))
    .insert_resource(UiTheme(create_dark_theme()))
    .insert_resource(ClearColor(Color::srgb(0.018, 0.020, 0.026)))
    .init_resource::<Paused>()
    .add_systems(Startup, setup)
    .add_systems(Update, (keys, animate));
    if let Some(path) = shot {
        app.insert_resource(Shot { path, frames: 0 })
            .add_systems(Update, take_shot);
    }
    app.run();
}

/// The lattice, stepped by [`animate`]. The field owns the graph.
#[derive(Resource)]
struct Simulation(Field);

/// The texture the plot draws into.
#[derive(Resource)]
struct Plot(Handle<Image>);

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

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, assets: Res<AssetServer>) {
    let field = Field::new(SIZE);
    let image = Image::new(
        Extent3d {
            width: PIXELS,
            height: PIXELS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        field.plot(PIXELS, PIXELS),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    let handle = images.add(image);
    commands.insert_resource(Plot(handle.clone()));
    commands.insert_resource(Simulation(field));

    commands.spawn((Camera2d, Tonemapping::Linear));
    commands.spawn((
        Sprite {
            image: handle,
            custom_size: Some(Vec2::splat(880.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));

    // The title card: what the picture is, and the one number that matters.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(22),
                top: px(22),
                width: px(420),
                padding: UiRect::all(px(16)),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.025, 0.03, 0.86)),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("maph / electromagnetic field"),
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
                    "Maxwell's equations in two dimensions, stepped through the maph node graph: \
                     every cell is four nodes, evaluated four times a step. Conducting walls, a \
                     Ricker wavelet at the centre.",
                ),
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

    // The readout is one entity: `Readout` has to sit on the `Text` it rewrites, not on a parent.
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

fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut paused: ResMut<Paused>,
    mut simulation: ResMut<Simulation>,
) {
    if keys.just_pressed(KeyCode::Space) {
        paused.0 = !paused.0;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        simulation.0 = Field::new(SIZE);
    }
}

/// Step the lattice and hand the plot its pixels. No arithmetic: `Field` does both.
fn animate(
    mut simulation: ResMut<Simulation>,
    plot: Res<Plot>,
    paused: Res<Paused>,
    mut images: ResMut<Assets<Image>>,
    mut readout: Query<&mut Text, With<Readout>>,
) {
    if !paused.0 {
        for _ in 0..STEPS_PER_FRAME {
            simulation.0.step();
        }
    }
    if let Some(mut image) = images.get_mut(&plot.0) {
        image.data = Some(simulation.0.plot(PIXELS, PIXELS));
    }
    if let Ok(mut text) = readout.single_mut() {
        let state = if paused.0 { "paused" } else { "running" };
        text.0 = format!("step {} · {state}", simulation.0.steps());
    }
}

fn take_shot(mut shot: ResMut<Shot>, mut commands: Commands) {
    shot.frames += 1;
    // The lattice is stepped once per frame, so this is also about 120 steps of the simulation.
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
