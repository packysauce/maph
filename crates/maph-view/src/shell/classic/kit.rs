//! The Back to Classic widget kit: the Figma community kit *Back to Classic
//! Figma* rebuilt as general-purpose Bevy UI components.
//!
//! Design tokens (colours, sizes) come straight from the kit. Shapes that
//! stretch — a tab, a list row, the bevel button — come from the SDF skin
//! sheet (`assets/skin/shell.svg`) as `SkinNode`s, so their outline and
//! hover/press heat are the SVG's; frames, title bars, fields and boxes are
//! plain Bevy `Node`s built from the tokens. Every label is real Bevy text
//! and every control is a live entity a scene can observe, restyle and
//! reflow — nothing here is a screenshot.
//!
//! ```ignore
//! kit::window(ui, kit, "Figma", (276.0, 169.0), |body| {
//!     kit::tabs(body, kit, &["Layers", "Assets", "Pages"], 0);
//!     kit::row(body, kit, "# 1 donut");
//! });
//! ```

use bevy::ecs::relationship::RelatedSpawnerCommands;
use bevy::feathers::constants::fonts;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_render::prelude::MaterialNode;

use crate::palette;
use crate::skin::SkinMaterial;
use crate::skin::material::SkinNode;
use crate::skin::node_rect;

// -- tokens: the kit's palette and metrics ----------------------------------

/// Body ink `#1A1A1A`.
pub const INK: Color = Color::srgb(0.102, 0.102, 0.102);
/// Window face `#CCCCCC`.
pub const FACE: Color = Color::srgb(0.800, 0.800, 0.800);
/// List body `#DDDDDD`.
pub const PAPER: Color = Color::srgb(0.867, 0.867, 0.867);
/// Highlight `#EEEEEE` (the kit's selected-tab fill is WHITE; kept as a token
/// for scenes that want the lighter grey).
pub const LIGHT: Color = Color::srgb(0.933, 0.933, 0.933);
pub const WHITE: Color = Color::srgb(1.0, 1.0, 1.0);
/// Shadow grey `#808080`.
pub const SHADE: Color = Color::srgb(0.502, 0.502, 0.502);
/// The kit's desktop lavender `#CCCCFF`.
pub const DESKTOP: Color = Color::srgb(0.8, 0.8, 1.0);
/// The wordmark's navy.
pub const NAVY: Color = Color::srgb(0.102, 0.141, 0.365);

/// The classic title bar's height and its small control box.
pub const TITLE_H: f32 = 19.0;
pub const BOX: f32 = 13.0;
/// The kit's body type size.
pub const TEXT: f32 = 11.0;

/// The shapes in `assets/skin/shell.svg`: square boxes so the atlas cell's
/// padding is the same fraction on both axes; the node stretches them.
pub const TAB_SHEET: (f32, f32) = (100.0, 100.0);
pub const ROW_SHEET: (f32, f32) = (100.0, 100.0);
pub const BUTTON_SHEET: (f32, f32) = (100.0, 100.0);

/// The kit's assets: the body and title faces.
#[derive(Resource)]
pub struct Kit {
    pub mono: Handle<Font>,
    pub bold: Handle<Font>,
}

impl FromWorld for Kit {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        Self {
            mono: server.load(fonts::MONO),
            bold: server.load(fonts::BOLD),
        }
    }
}

/// One of the three window control boxes.
#[derive(Clone, Copy)]
pub enum BoxKind {
    Close,
    Collapse,
    Zoom,
}

/// A list row's selected state; [`paint_rows`] colours the row's SDF
/// silhouette and its ink from it.
#[derive(Component, Clone, Copy, Default)]
pub struct Row {
    pub selected: bool,
}

/// The text child of a [`Row`].
#[derive(Component)]
pub struct RowText;

/// The text child of a [`field`]; read or rewrite its `Text` to change the
/// value.
#[derive(Component)]
pub struct FieldText;

/// The kit's systems: paints every [`Row`] from its `selected` flag.
pub struct KitPlugin;

impl Plugin for KitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Kit>().add_systems(Update, paint_rows);
    }
}

/// A classic Mac window: a one-pixel ink frame, a pinstriped title bar with
/// the three control boxes, and a body column the closure fills.
pub fn window(
    parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
    kit: &Kit,
    title: &str,
    (width, height): (f32, f32),
    body: impl FnOnce(&mut RelatedSpawnerCommands<'_, ChildOf>),
) -> Entity {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                width: px(width),
                height: px(height),
                border: UiRect::all(px(1)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(FACE),
            BorderColor::all(INK),
            Name::new(title.to_string()),
        ))
        .with_children(|window| {
            title_bar(window, kit, title);
            window
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    width: percent(100),
                    flex_grow: 1.0,
                    overflow: Overflow::clip(),
                    ..default()
                })
                .with_children(body);
        })
        .id()
}

/// A pinstriped title bar: FACE with the classic one-pixel LIGHT rules every
/// second row (the export's explicit stripe rects, as nodes), close box at
/// the left, collapse and zoom boxes at the right, the title centred in bold
/// ink.
pub fn title_bar(parent: &mut RelatedSpawnerCommands<'_, ChildOf>, kit: &Kit, title: &str) {
    parent
        .spawn((
            Node {
                width: percent(100),
                height: px(TITLE_H),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(FACE),
        ))
        .with_children(|bar| {
            for row in (1..TITLE_H as i32).step_by(2) {
                bar.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(row as f32),
                        width: percent(100),
                        height: px(1),
                        ..default()
                    },
                    BackgroundColor(LIGHT),
                ));
            }
            control_box(bar, BoxKind::Close);
            control_box(bar, BoxKind::Collapse);
            control_box(bar, BoxKind::Zoom);
            bar.spawn(palette::label(&kit.bold, 12.0, INK, title));
        });
}

/// One 13×13 control box, parked on the title bar's edge: PAPER fill, one-ink
/// frame.
fn control_box(parent: &mut RelatedSpawnerCommands<'_, ChildOf>, kind: BoxKind) {
    let (left, right) = match kind {
        BoxKind::Close => (Some(3.0), None),
        BoxKind::Collapse => (None, Some(19.0)),
        BoxKind::Zoom => (None, Some(3.0)),
    };
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: left.map(px).unwrap_or(Val::Auto),
            right: right.map(px).unwrap_or(Val::Auto),
            top: px(2.0),
            width: px(BOX),
            height: px(BOX),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(PAPER),
        BorderColor::all(INK),
    ));
}

/// A row of classic folder tabs; returns each tab's entity so the scene can
/// observe clicks and mark the selected one.
pub fn tabs(
    parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
    kit: &Kit,
    labels: &[&str],
    selected: usize,
) -> Vec<Entity> {
    let mut ids = Vec::new();
    parent
        .spawn((
            Node {
                width: percent(100),
                height: px(23.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                column_gap: px(1),
                padding: UiRect::left(px(4)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(FACE),
        ))
        .with_children(|row| {
            for (index, label) in labels.iter().enumerate() {
                let (_, _, width, height) = node_rect(TAB_SHEET, (0.0, 0.0, 58.0, 18.0));
                let tab = row
                    .spawn((
                        Node {
                            width: px(width),
                            height: px(height),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        SkinNode::new("tab")
                            .fill(if index == selected { WHITE } else { FACE })
                            .rim(INK)
                            .glow(DESKTOP.with_alpha(0.0), 1.0)
                            .rim_width(1.0)
                            .rim_inset(1.0),
                        Hovered::default(),
                        Pickable::default(),
                    ))
                    .with_children(|tab| {
                        tab.spawn((
                            palette::label(&kit.mono, TEXT, INK, label),
                            Pickable::IGNORE,
                        ));
                    })
                    .id();
                ids.push(tab);
            }
        });
    ids
}

/// A white inset panel: the kit's content box, a one-shade frame.
pub fn panel(
    parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
    body: impl FnOnce(&mut RelatedSpawnerCommands<'_, ChildOf>),
) -> Entity {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                width: percent(100),
                border: UiRect::all(px(1)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(WHITE),
            BorderColor::all(SHADE),
        ))
        .with_children(body)
        .id()
}

/// One bevel button: the skin sheet's `button` silhouette, PAPER fill, ink
/// rim and the kit's lavender hover halo. `bevy::ui_widgets::Button` drives
/// the press heat; the scene puts its own observer on the returned entity.
pub fn button(
    parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
    kit: &Kit,
    label: &str,
    visible: (f32, f32),
) -> Entity {
    let (_, _, width, height) = node_rect(BUTTON_SHEET, (0.0, 0.0, visible.0, visible.1));
    parent
        .spawn((
            Node {
                width: px(width),
                height: px(height),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            SkinNode::new("button")
                .fill(PAPER)
                .rim(INK)
                .glow(DESKTOP.with_alpha(0.35), 1.2)
                .rim_width(1.4)
                .rim_inset(0.9),
            bevy::ui_widgets::Button,
        ))
        .with_children(|button| {
            button.spawn((palette::label(&kit.mono, 10.5, INK, label), Pickable::IGNORE));
        })
        .id()
}

/// A sunken text field: white fill, one-ink frame, the value in body ink.
/// Returns `(field, text)` — the text entity carries [`FieldText`].
pub fn field(
    parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
    kit: &Kit,
    value: &str,
    (width, height): (f32, f32),
) -> (Entity, Entity) {
    let mut text = Entity::PLACEHOLDER;
    let field = parent
        .spawn((
            Node {
                width: px(width),
                height: px(height),
                border: UiRect::all(px(1)),
                align_items: AlignItems::Center,
                padding: UiRect::left(px(4)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(WHITE),
            BorderColor::all(INK),
        ))
        .with_children(|field| {
            text = field
                .spawn((palette::label(&kit.mono, TEXT, INK, value), FieldText))
                .id();
        })
        .id();
    (field, text)
}

/// One selectable list row: the skin sheet's `row` silhouette (PAPER while
/// unselected, ink while [`Row`] is selected) and its label. The node's
/// hidden SDF margin keeps rows on the kit's 19-pixel pitch.
pub fn row(parent: &mut RelatedSpawnerCommands<'_, ChildOf>, kit: &Kit, label: &str) -> Entity {
    let (_, _, width, height) = node_rect(ROW_SHEET, (0.0, 0.0, 246.0, 17.0));
    parent
        .spawn((
            Node {
                width: px(width),
                height: px(height),
                align_items: AlignItems::Center,
                padding: UiRect::left(px(12.0)),
                flex_shrink: 0.0,
                ..default()
            },
            SkinNode::new("row")
                .fill(PAPER)
                .rim(PAPER)
                .glow(INK.with_alpha(0.0), 1.0)
                .rim_width(0.5)
                .rim_inset(0.5),
            Hovered::default(),
            Row::default(),
        ))
        .with_children(|row| {
            row.spawn((
                palette::label(&kit.mono, TEXT + 0.5, INK, label),
                RowText,
                Pickable::IGNORE,
            ));
        })
        .id()
}

/// A plain text line: the kit's body type in ink (for lists that don't
/// select, captions, notes).
pub fn text(
    parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
    kit: &Kit,
    value: &str,
) -> Entity {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(px(6), px(2)),
                ..default()
            },
            palette::label(&kit.mono, TEXT, INK, value),
        ))
        .id()
}

/// A big text line: the kit's bold title face, for headings and the brand
/// wordmark.
pub fn title_text(
    parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
    kit: &Kit,
    value: &str,
    size: f32,
    color: Color,
) -> Entity {
    parent
        .spawn(palette::label(&kit.bold, size, color, value))
        .id()
}

/// Paint every [`Row`]: the selected row turns the skin material ink and its
/// label white; the rest sit as visible PAPER silhouettes with ink text.
fn paint_rows(
    rows: Query<(&Row, &Children, &MaterialNode<SkinMaterial>)>,
    mut materials: ResMut<Assets<SkinMaterial>>,
    mut texts: Query<&mut TextColor, With<RowText>>,
) {
    for (row, children, node) in &rows {
        for child in children.iter() {
            if let Ok(mut color) = texts.get_mut(child) {
                let want = if row.selected { WHITE } else { INK };
                if color.0 != want {
                    color.0 = want;
                }
            }
        }
        let flat = if row.selected { INK } else { PAPER }.to_linear();
        let want = Vec4::new(flat.red, flat.green, flat.blue, flat.alpha);
        let Some(material) = materials.get(&node.0) else {
            continue;
        };
        if material.params.fill != want
            && let Some(mut material) = materials.get_mut(&node.0)
        {
            material.params.fill = want;
            material.params.rim = want;
        }
    }
}
