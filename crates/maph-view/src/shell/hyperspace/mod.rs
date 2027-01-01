//! Hyperspace: the synthwave grid world and its portals.
//!
//! A real app window in the classic desktop: the world is a fullscreen
//! `Material2d` shader (a striped sunset over a perspective neon grid that
//! scrolls toward the viewer), and the portals are real, pickable Bevy UI
//! nodes carrying [`Portal`] — click one to open or focus another app's real
//! window. The window itself is movable, resizable and visible to the MCP
//! through the window manager; nothing here is a screenshot.
//!
//! The world's clock is Bevy's `globals.time`, so the material is static and
//! the scene needs no per-frame system at all.

use bevy::asset::Asset;
use bevy::feathers::constants::fonts;
use bevy::picking::events::{PointerOut, PointerOver};
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::view::Tonemapping;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{Material2d, Material2dPlugin};

use crate::palette;
use crate::scene::Scene;
use crate::shot;
use crate::wm::{Portal, click_portal};

const NEON: Color = Color::srgb(0.32, 0.94, 1.0);
const HOT: Color = Color::srgb(1.0, 0.36, 0.78);
const GOLD: Color = Color::srgb(1.0, 0.80, 0.36);
const CARD_BG: Color = Color::srgba(0.035, 0.026, 0.10, 0.88);
const CARD_HOVER: Color = Color::srgba(0.10, 0.14, 0.32, 0.96);

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct HyperspaceMaterial {
    /// `(time scale, 0, 0, 0)`; the clock itself is `globals.time`.
    #[uniform(0)]
    params: Vec4,
}

impl Material2d for HyperspaceMaterial {
    fn fragment_shader() -> ShaderRef {
        "hyperspace.wesl".into()
    }
}

/// The Hyperspace app plugin; its scene is one of the desktop's windows.
pub struct HyperspaceScene;

impl Plugin for HyperspaceScene {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<HyperspaceMaterial>::default())
            .register_type::<HyperspaceRoot>()
            .register_type::<PortalCard>()
            .add_systems(OnEnter(Scene::Hyperspace), setup);
        shot::install(app, Scene::Hyperspace, 60);
    }
}

/// The app's UI root (Reflect, so the MCP can see the live app).
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct HyperspaceRoot;

/// A clickable portal card.
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct PortalCard;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<HyperspaceMaterial>>,
    assets: Res<AssetServer>,
) {
    let mono: Handle<Font> = assets.load(fonts::MONO);
    let bold: Handle<Font> = assets.load(fonts::BOLD);
    let regular: Handle<Font> = assets.load(fonts::REGULAR);

    commands.spawn((Camera2d, Tonemapping::Linear));
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(2048.0, 2048.0))),
        MeshMaterial2d(materials.add(HyperspaceMaterial {
            params: Vec4::new(1.0, 0.0, 0.0, 0.0),
        })),
        Transform::from_xyz(0.0, 0.0, 5.0),
    ));

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            HyperspaceRoot,
            Name::new("hyperspace app"),
        ))
        .with_children(|root| {
            // The world's title plate, top left.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(22),
                    top: px(18),
                    width: px(420),
                    padding: UiRect::all(px(16)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(10)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.025, 0.018, 0.08, 0.82)),
                BorderColor::all(HOT),
            ))
            .with_children(|plate| {
                plate.spawn((
                    palette::label(&mono, 9.0, NEON, "maph / grid world · sector 9"),
                    Pickable::IGNORE,
                ));
                plate.spawn((
                    palette::label(&bold, 34.0, HOT, "HYPERSPACE"),
                    Pickable::IGNORE,
                ));
                plate.spawn((
                    Node {
                        max_width: px(388),
                        ..default()
                    },
                    palette::label(
                        &regular,
                        12.5,
                        Color::srgb(0.90, 0.86, 1.0),
                        "The grid is a live world: a striped sunset over a neon \
                         perspective that rolls toward you. The cards below are \
                         real portals to real app windows — open one, then drag \
                         its title bar or one of its edges.",
                    ),
                    Pickable::IGNORE,
                ));
            });

            // A small legend, top right.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: px(22),
                    top: px(24),
                    padding: UiRect::axes(px(10), px(6)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.025, 0.018, 0.08, 0.74)),
                BorderColor::all(Color::srgb(0.32, 0.94, 1.0)),
            ))
            .with_children(|hint| {
                hint.spawn((
                    palette::label(&mono, 9.0, NEON, "PORTALS → REAL WINDOWS"),
                    Pickable::IGNORE,
                ));
            });

            // The portals: a row of real cards at the bottom of the world.
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(26),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexEnd,
                column_gap: px(12),
                ..default()
            })
            .with_children(|dock| {
                for (target, tag, title, blurb, accent) in [
                    (
                        Scene::Music,
                        "PORTAL 01",
                        "MUSIC BENCH",
                        "a sheet → rule 110 that plays itself",
                        GOLD,
                    ),
                    (
                        Scene::Donut,
                        "PORTAL 02",
                        "DONUT PC",
                        "the certified class machine on a torus",
                        NEON,
                    ),
                    (
                        Scene::Nca,
                        "PORTAL 03",
                        "NCA",
                        "the f32 neural cellular automaton",
                        HOT,
                    ),
                    (
                        Scene::Classic,
                        "PORTAL 04",
                        "CLASSIC",
                        "the Mac System 9 launcher",
                        Color::srgb(0.72, 0.66, 1.0),
                    ),
                ] {
                    dock.spawn((
                        Node {
                            width: px(190),
                            height: px(96),
                            padding: UiRect::all(px(11)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            row_gap: px(4),
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(9)),
                            ..default()
                        },
                        BackgroundColor(CARD_BG),
                        BorderColor::all(accent),
                        Portal { target },
                        PortalCard,
                        Pickable::default(),
                        Name::new(format!("portal → {}", target.name())),
                    ))
                    .observe(click_portal)
                    .observe(portal_over)
                    .observe(portal_out)
                    .with_children(|card| {
                        card.spawn((palette::label(&mono, 8.0, accent, tag), Pickable::IGNORE));
                        card.spawn((
                            palette::label(&bold, 15.0, Color::srgb(0.96, 0.95, 1.0), title),
                            Pickable::IGNORE,
                        ));
                        card.spawn((
                            palette::label(&regular, 9.5, Color::srgb(0.76, 0.78, 0.95), blurb),
                            Pickable::IGNORE,
                        ));
                    });
                }
            });
        });
}

fn portal_over(over: On<PointerOver>, mut cards: Query<&mut BackgroundColor, With<PortalCard>>) {
    if let Ok(mut background) = cards.get_mut(over.event_target()) {
        background.0 = CARD_HOVER;
    }
}

fn portal_out(out: On<PointerOut>, mut cards: Query<&mut BackgroundColor, With<PortalCard>>) {
    if let Ok(mut background) = cards.get_mut(out.event_target()) {
        background.0 = CARD_BG;
    }
}
