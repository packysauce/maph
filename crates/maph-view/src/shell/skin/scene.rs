//! The `skin` scene: the SVG sheet skinned two ways on one screen.
//!
//! Left: the source itself, drawn by vello — the shape sheet and the
//! ornament as `UiVelloSvg` nodes, plus a hand-built `UiVelloScene`
//! rewritten every frame (a rotating tick ring, an orbit, a pulsing arc).
//! Right: the same shapes as live UI components — a card, a button, icon
//! chips — each a plain `Node` wearing [`SkinNode`], painted by the SDF
//! material from the distance atlas. Hover and press the button: the rim
//! wave goes flat and the halo climbs.

use bevy::feathers::constants::fonts;
use bevy::prelude::*;
use bevy_vello::prelude::{UiVelloScene, UiVelloSvg, VelloView, kurbo, peniko, vello};

use crate::palette::{DIM, INK, TITLE};
use crate::scene::Scene;
use crate::skin::SHEET;
use crate::skin::material::SkinNode;

const CYAN: Color = Color::srgb(0.28, 0.9, 1.0);
const VIOLET: Color = Color::srgb(0.72, 0.55, 1.0);
const GOLD: Color = Color::srgb(1.0, 0.84, 0.48);

/// The skin showcase scene.
pub struct SkinScene;

impl Plugin for SkinScene {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Scene::Skin), setup)
            .add_systems(Update, animate_vello.run_if(in_state(Scene::Skin)));
        // The SVG assets load asynchronously and the first vello frames compile pipelines.
        crate::shot::install(app, Scene::Skin, 90);
    }
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let mono: Handle<Font> = assets.load(fonts::MONO);
    let bold: Handle<Font> = assets.load(fonts::BOLD);

    // Vello draws through the scene's camera, so this scene's camera wears
    // the `VelloView` marker (the other scenes' cameras do not).
    commands.spawn((Camera2d, VelloView));

    // A text label at an absolute spot.
    let text = |left: f32, top: f32, font: &Handle<Font>, size: f32, color: Color, s: &str| {
        (
            Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(top),
                ..default()
            },
            crate::palette::label(font, size, color, s),
        )
    };

    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100.0),
                height: percent(100.0),
                ..default()
            },
            Name::new("skin root"),
        ))
        .id();
    let mut ui = commands.entity(root);

    ui.with_children(|ui| {
        ui.spawn(text(40.0, 34.0, &bold, 22.0, INK, "the skin"));
        ui.spawn(text(
            40.0,
            66.0,
            &mono,
            11.0,
            DIM,
            "one SVG sheet is the source: vello draws it, the SDF atlas gives every node its outline",
        ));

        // ---- left column: the source, drawn by vello -------------------
        ui.spawn(text(40.0, 104.0, &mono, 10.5, TITLE, "SOURCE · shell.svg → vello · UiVelloSvg"));
        ui.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(40),
                top: px(124),
                width: px(340),
                height: px(128),
                ..default()
            },
            UiVelloSvg(assets.load(SHEET)),
        ));
        ui.spawn(text(
            40.0,
            262.0,
            &mono,
            10.0,
            DIM,
            "each path id is one SDF shape; vello draws the same file",
        ));
        ui.spawn(text(40.0, 306.0, &mono, 10.5, TITLE, "ORNAMENT · ornament.svg → vello · UiVelloSvg"));
        ui.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(40),
                top: px(326),
                width: px(300),
                height: px(300),
                ..default()
            },
            UiVelloSvg(assets.load("skin/ornament.svg")),
        ));
        ui.spawn(text(
            40.0,
            636.0,
            &mono,
            10.0,
            DIM,
            "vector rasterised per frame at the window's own pixel grid",
        ));

        // ---- right column: the same shapes as SDF-skinned nodes --------
        ui.spawn(text(
            400.0,
            104.0,
            &mono,
            10.5,
            TITLE,
            "SKINNED · the same shapes as SDF + UiMaterial",
        ));

        // A 360×340 card (the SDF cell pads ~7% around the silhouette); its
        // children are ordinary UI nodes on top of it.
        ui.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(400),
                top: px(124),
                width: px(360),
                height: px(340),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: UiRect::axes(px(56), px(44)),
                ..default()
            },
            SkinNode::new("card")
                .fill(Color::srgb(0.045, 0.032, 0.13))
                .rim(Color::srgb(1.0, 0.32, 0.86))
                .glow(Color::srgb(1.0, 0.22, 0.8), 5.0),
        ))
        .with_children(|card| {
            card.spawn(crate::palette::label(&bold, 17.0, TITLE, "card"));
            card.spawn(crate::palette::label(
                &mono,
                11.0,
                INK,
                "sdf · UiMaterial · one sample",
            ));
            card.spawn(crate::palette::label(
                &mono,
                10.0,
                DIM,
                "the atlas stores a distance per texel,\nnot a bitmap; the shader does fill,\nrim, halo and the anti-aliasing",
            ));
            card.spawn(Node {
                height: px(6),
                ..default()
            });
            // The icons: five shapes from the same sheet, in accent colours.
            card.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(9),
                ..default()
            })
            .with_children(|row| {
                let icons: [(&'static str, Color); 5] = [
                    ("ring", CYAN),
                    ("star4", Color::srgb(1.0, 0.45, 0.72)),
                    ("diamond", Color::srgb(0.38, 0.95, 0.78)),
                    ("chevron", Color::srgb(1.0, 0.62, 0.3)),
                    ("hex", VIOLET),
                ];
                for (shape, color) in icons {
                    row.spawn((
                        Node {
                            width: px(42),
                            height: px(42),
                            ..default()
                        },
                        SkinNode::new(shape)
                            .fill(color.with_alpha(0.22))
                            .rim(color)
                            .glow(color, 3.5)
                            .rim_width(2.4),
                    ));
                }
            });
            // The button: hover / press it.
            card.spawn((
                Node {
                    width: px(210),
                    height: px(79),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                SkinNode::new("button")
                    .fill(Color::srgb(0.07, 0.05, 0.2))
                    .rim(CYAN)
                    .glow(CYAN, 5.0)
                    .rim_width(2.2)
                    .rim_inset(2.2),
                // The widget state machine: PointerPress inserts `Pressed`,
                // release clears it (the skin's heat reads it).
                bevy::ui_widgets::Button,
            ))
            .with_children(|button| {
                button.spawn(crate::palette::label(&mono, 11.0, INK, "ENTER · hover / press"));
            });
        });

        // The chip column beside the card.
        let chips: [(Color, &'static str, &'static str); 4] = [
            (CYAN, "512 × N · R8Unorm atlas", "d = (r·2 − 1)·10 texels"),
            (GOLD, "SPREAD 10 texels", "the halo clamp, no bleed"),
            (VIOLET, "fwidth anti-aliasing", "one pixel wide, any zoom"),
            (Color::srgb(1.0, 0.45, 0.72), "Hovered · Pressed", "heat 0 → 1 → 1.7"),
        ];
        for (index, (color, title, note)) in chips.into_iter().enumerate() {
            let top = 124.0 + index as f32 * 64.0;
            ui.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(780),
                    top: px(top),
                    width: px(200),
                    height: px(50),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: px(2),
                    ..default()
                },
                SkinNode::new("chip")
                    .fill(Color::srgb(0.05, 0.04, 0.15))
                    .rim(color)
                    .glow(color, 4.0)
                    .rim_width(2.0)
                    .rim_inset(2.0),
            ))
            .with_children(|chip| {
                chip.spawn(crate::palette::label(&bold, 10.5, INK, title));
                chip.spawn(crate::palette::label(&mono, 9.5, DIM, note));
            });
        }

        // ---- the live vello scene --------------------------------------
        ui.spawn(text(
            400.0,
            488.0,
            &mono,
            10.5,
            TITLE,
            "LIVE · UiVelloScene rebuilt every frame (kurbo → vello)",
        ));
        ui.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(400),
                top: px(510),
                width: px(240),
                height: px(240),
                ..default()
            },
            UiVelloScene::from(draw_clock(0.0)),
        ));
        ui.spawn(text(
            664.0,
            522.0,
            &mono,
            10.0,
            DIM,
            "a hand-built vello::Scene,\nnot an SVG: 24 tick strokes,\nan orbit dot, a pulsing arc\nand a spinning diamond.\n\nrewritten every frame; the\nvello layer scales it to the\nnode's own UI rect.",
        ));
        ui.spawn(text(
            40.0,
            800.0,
            &mono,
            9.5,
            DIM,
            "skin pipeline · usvg parses shell.svg → every id flattened to an exact signed distance per texel → R8Unorm atlas",
        ));
        ui.spawn(text(
            40.0,
            816.0,
            &mono,
            9.5,
            DIM,
            "→ SkinMaterial (UiMaterial): fill + rim + halo, fwidth anti-aliasing · heat from picking's Hovered and the widget Pressed state",
        ));
    });
}

/// Draw the live clock scene at time `t` (seconds). Local coordinates are
/// the node's logical pixels: the vello UI layer maps (0, 0) to the node's
/// top-left corner.
fn draw_clock(t: f32) -> vello::Scene {
    // kurbo works in f64; the clock arrives in seconds as f32.
    let t = t as f64;
    let mut scene = vello::Scene::new();
    let center = (120.0_f64, 120.0_f64);
    let cyan = peniko::Color::from_rgba8(72, 230, 255, 235);
    let magenta = peniko::Color::from_rgba8(255, 80, 218, 220);
    let gold = peniko::Color::from_rgba8(255, 214, 122, 255);
    let violet = peniko::Color::from_rgba8(184, 140, 255, 220);

    // Outer ring.
    scene.stroke(
        &kurbo::Stroke::new(1.2),
        kurbo::Affine::IDENTITY,
        magenta,
        None,
        &kurbo::Circle::new(center, 108.0),
    );

    // 24 ticks turning slowly.
    let turn = t * 0.35;
    for tick in 0..24 {
        let angle = turn + tick as f64 * std::f64::consts::TAU / 24.0;
        let (s, c) = angle.sin_cos();
        let inner = 96.0;
        let outer = if tick % 6 == 0 { 108.0 } else { 103.0 };
        let line = kurbo::Line::new(
            (center.0 + inner * c, center.1 + inner * s),
            (center.0 + outer * c, center.1 + outer * s),
        );
        scene.stroke(
            &kurbo::Stroke::new(1.6),
            kurbo::Affine::IDENTITY,
            cyan,
            None,
            &line,
        );
    }

    // The orbit: a gold dot on a circle, going the other way.
    let orbit = -t * 1.1;
    let orbit_point = (center.0 + 74.0 * orbit.cos(), center.1 + 74.0 * orbit.sin());
    scene.fill(
        peniko::Fill::NonZero,
        kurbo::Affine::IDENTITY,
        gold,
        None,
        &kurbo::Circle::new(orbit_point, 5.0),
    );

    // The pulsing arc: a stroked polyline of radius 52, swept over 110°.
    let sweep = 1.9;
    let pulse = 0.5 + 0.5 * (t * 1.7).sin();
    let mut arc = kurbo::BezPath::new();
    for step in 0..=24 {
        let angle = t * 0.9 + sweep * step as f64 / 24.0;
        let point = (center.0 + 52.0 * angle.cos(), center.1 + 52.0 * angle.sin());
        if step == 0 {
            arc.move_to(point);
        } else {
            arc.line_to(point);
        }
    }
    scene.stroke(
        &kurbo::Stroke::new(3.0 + 1.5 * pulse as f64),
        kurbo::Affine::IDENTITY,
        violet.with_alpha((0.6 + 0.4 * pulse) as f32),
        None,
        &arc,
    );

    // The centre diamond, spinning and breathing.
    let spin = -t * 0.6;
    let radius = 26.0 + 5.0 * (t * 2.1).sin() as f64;
    let mut diamond = kurbo::BezPath::new();
    for (index, angle) in [0.0f64, 1.0, 2.0, 3.0]
        .into_iter()
        .map(|k| spin + k * std::f64::consts::FRAC_PI_2)
        .enumerate()
    {
        let point = (
            center.0 + radius * angle.cos(),
            center.1 + radius * angle.sin(),
        );
        if index == 0 {
            diamond.move_to(point);
        } else {
            diamond.line_to(point);
        }
    }
    diamond.close_path();
    scene.stroke(
        &kurbo::Stroke::new(2.0),
        kurbo::Affine::IDENTITY,
        gold,
        None,
        &diamond,
    );
    scene
}

/// Rewrite the live scene every frame.
fn animate_vello(time: Res<Time>, mut scenes: Query<&mut UiVelloScene>) {
    let t = time.elapsed_secs();
    for mut scene in &mut scenes {
        let scene: &mut vello::Scene = &mut scene;
        *scene = draw_clock(t);
    }
}
