//! The Bevy glyph host: sample a vector field and draw it as 3D arrows.
//!
//! The arrows are `Glyph`s from the same `#[wgsl]` field row the volume uses, sampled on the CPU. A glyph renderer
//! chooses geometry instead of a fragment colour; the field is untouched.

use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::feathers::{
    FeathersPlugins,
    constants::fonts,
    dark_theme::create_dark_theme,
    theme::{ThemeBackgroundColor, ThemeBorderColor, UiTheme},
    tokens,
};
use bevy::prelude::*;
use bevy::render::view::Tonemapping;

use maph::pipeline::glyph::{Grid, VectorField};

mod orbit;

use orbit::Orbit;

const ABC: VectorField = VectorField {
    name: "abc.flow",
    field: "abc_flow",
    grid: Grid {
        min: [-core::f32::consts::PI; 3],
        max: [core::f32::consts::PI; 3],
        divisions: [6, 6, 6],
    },
    scale: 0.22,
};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "maph · abc.flow".into(),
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
        .insert_resource(ClearColor(Color::srgb(0.004, 0.006, 0.012)))
        .insert_resource(Orbit::default())
        .add_systems(Startup, setup)
        .add_systems(Update, animate)
        .run();
}

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 0.9,
            ..default()
        }),
        Tonemapping::Linear,
        Transform::from_xyz(0.0, 0.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    overlay(&mut commands, &assets);

    let glyphs = match ABC.glyphs() {
        Ok(glyphs) => glyphs,
        Err(why) => {
            error!("abc.flow: {why}");
            return;
        }
    };
    info!("abc.flow: {} glyph(s)", glyphs.len());

    let shaft = meshes.add(Cylinder::new(0.012, 1.0));
    let head = meshes.add(Cone::new(0.045, 0.11));
    let palette: Vec<Handle<StandardMaterial>> = (0..=5)
        .map(|step| {
            let t = step as f32 / 5.0;
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.16 + 0.76 * t, 0.78 - 0.36 * t, 0.95 - 0.52 * t),
                unlit: true,
                ..default()
            })
        })
        .collect();

    for glyph in glyphs {
        let speed = (glyph.magnitude / 2.8).clamp(0.0, 1.0);
        let direction = Vec3::from_array(glyph.vector);
        let Some(unit) = direction.try_normalize() else {
            continue;
        };
        let length = 0.10 + 0.40 * speed;
        let start = Vec3::from_array(glyph.at);
        let material = palette[(speed * 5.0).round() as usize].clone();
        let rotation = Quat::from_rotation_arc(Vec3::Y, unit);
        let shaft_length = (length - 0.07).max(0.02);
        commands.spawn((
            Mesh3d(shaft.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(start + unit * shaft_length * 0.5)
                .with_rotation(rotation)
                .with_scale(Vec3::new(1.0, shaft_length, 1.0)),
        ));
        let head_at = start + unit * (shaft_length + 0.055);
        commands.spawn((
            Mesh3d(head.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(head_at).with_rotation(rotation),
        ));
    }
}

fn overlay(commands: &mut Commands, assets: &AssetServer) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(22),
                top: px(22),
                width: px(440),
                padding: UiRect::all(px(18)),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            ThemeBackgroundColor(tokens::PANE_BODY_BG),
            ThemeBorderColor(tokens::PANE_HEADER_BORDER),
        ))
        .with_children(|panel| {
            panel.spawn((
                Node {
                    width: percent(100),
                    height: px(2),
                    margin: UiRect::bottom(px(4)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.24, 0.78, 0.80, 0.65)),
            ));
            panel.spawn((
                Text::new("maph / glyphs"),
                TextFont {
                    font: assets.load(fonts::REGULAR).into(),
                    font_size: FontSize::Px(11.0),
                    ..default()
                },
                TextColor(Color::srgb(0.48, 0.58, 0.62)),
            ));
            panel.spawn((
                Text::new("abc.flow"),
                TextFont {
                    font: assets.load(fonts::BOLD).into(),
                    font_size: FontSize::Px(26.0),
                    ..default()
                },
                TextColor(Color::srgb(0.62, 0.90, 0.92)),
            ));
            panel.spawn((
                Text::new(
                    "The ABC flow, sampled on a 6³ grid: v = (sin z + cos y, sin x + cos z, \
                     sin y + cos x). Arrow direction is v; length and colour are speed. A \
                     steady Euler flow with chaotic streamlines, not a physical gluon field.",
                ),
                Node {
                    max_width: px(404),
                    ..default()
                },
                TextFont {
                    font: assets.load(fonts::REGULAR).into(),
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextColor(Color::srgb(0.80, 0.85, 0.88)),
            ));
        });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(22),
                bottom: px(22),
                width: px(330),
                padding: UiRect::all(px(16)),
                flex_direction: FlexDirection::Column,
                row_gap: px(7),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            ThemeBackgroundColor(tokens::PANE_BODY_BG),
            ThemeBorderColor(tokens::PANE_HEADER_BORDER),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("controls"),
                TextFont {
                    font: assets.load(fonts::REGULAR).into(),
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.48, 0.58, 0.62)),
            ));
            panel.spawn((
                Text::new(
                    "W / S   pitch\n\
                     A / D   yaw\n\
                     Q / E   zoom out / in\n\
                     Shift   faster\n\
                     R       reset orbit",
                ),
                TextFont {
                    font: assets.load(fonts::MONO).into(),
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextColor(Color::srgb(0.86, 0.90, 0.92)),
            ));
        });
}

/// Orbit the camera with the same controller as the volume.
fn animate(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut orbit: ResMut<Orbit>,
    camera: Single<&mut Transform, With<Camera3d>>,
) {
    orbit.step(time.delta_secs(), &keys);

    let distance = 10.0 * orbit.zoom;
    let yaw = 0.65 + orbit.yaw;
    let pitch = (0.42 + orbit.pitch).clamp(-1.45, 1.45);
    let position = Vec3::new(
        distance * pitch.cos() * yaw.sin(),
        distance * pitch.sin(),
        distance * pitch.cos() * yaw.cos(),
    );

    let mut camera = camera.into_inner();
    camera.translation = position;
    camera.look_at(Vec3::ZERO, Vec3::Y);
}
