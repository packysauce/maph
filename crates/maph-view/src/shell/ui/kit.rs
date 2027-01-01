//! The Back to Classic widget kit: the Figma community kit *Back to Classic
//! Figma* rebuilt as the shell's general-purpose Bevy UI components on top of
//! Bevy's own widget infrastructure (`bevy_ui_widgets`, `bevy_input_focus`,
//! picking). It is the toolkit the desktop and every app draw from; its rows
//! build the real Apps and Windows menus.
//!
//! Design tokens (colours, sizes) come straight from the kit. Shapes that
//! stretch — a tab, a list row, the bevel button — come from the SDF skin
//! sheet (`assets/skin/shell.svg`) as `SkinNode`s, so their outline and
//! hover/press heat are the SVG's; frames, title bars, fields and boxes are
//! plain Bevy `Node`s built from the tokens. Every label is real Bevy text,
//! and every control is wired the way Bevy expects:
//!
//! - buttons and rows carry [`WidgetButton`] (`bevy::ui_widgets::Button`):
//!   picking sets `Pressed` (press heat), pointer clicks and Enter/Space on a
//!   focused control fire [`bevy::ui_widgets::Activate`];
//! - tabs are a headless `TabList` of `Tab`s: click, arrow keys or
//!   Enter/Space select; the selected tab carries `bevy::ui::Selected`, which
//!   [`paint_tabs`] turns into the white tab, wired with `tablist_self_update`;
//! - [`text_input`] is a real editable field (`EditableText` + `TextInput`)
//!   with Bevy's cursor, selection, clipboard and IME handling;
//! - every control has a `TabIndex` (tab navigation comes from Feathers'
//!   `TabNavigationPlugin`; a view root that wants it carries a `TabGroup`),
//!   a pointer `EntityCursor`, and a [`FocusRing`] the kit outlines with
//!   `Outline` when keyboard focus is visible.
//!
//! Everything derives `Reflect`, so bevy-mcp/BRP can query entities and
//! re-drive state live (flip `Row { selected }`, read `Text`, ...).
//!
//! ```ignore
//! kit::window(ui, kit, "A window", (276.0, 169.0), |body| {
//!     kit::tabs(body, kit, &["One", "Two", "Three"], 0);
//!     kit::row(body, kit, "a row");
//! });
//! ```

// The kit is a toolkit, not a single screen: the current app suite calls the
// tokens, the rows (the Apps/Windows menus) and the skin shapes, while the
// rest of the widget set stays available for apps to draw from.
#![allow(dead_code)]

use bevy::ecs::relationship::RelatedSpawnerCommands;
use bevy::feathers::constants::fonts;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::picking::cursor::EntityCursor;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::{EditableText, LineBreak, TextCursorStyle, TextLayout};
use bevy::ui::{Outline, Selected};
use bevy::ui_render::prelude::MaterialNode;
use bevy::ui_widgets::{
    Button as WidgetButton, SelectedTab, Tab, TabList, TextInput, tablist_self_update,
};
use bevy::window::SystemCursorIcon;

use super::palette;
use super::skin::SkinMaterial;
use super::skin::material::SkinNode;
use super::skin::node_rect;

// -- tokens: the kit's palette and metrics ----------------------------------

/// Body ink `#1A1A1A`.
pub const INK: Color = Color::srgb(0.102, 0.102, 0.102);
/// Window face `#CCCCCC`.
pub const FACE: Color = Color::srgb(0.800, 0.800, 0.800);
/// List body `#DDDDDD`.
pub const PAPER: Color = Color::srgb(0.867, 0.867, 0.867);
/// Highlight `#EEEEEE` (the selected-tab fill is WHITE).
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
#[derive(Clone, Copy, Default, Reflect)]
pub enum BoxKind {
    #[default]
    Close,
    Collapse,
    Zoom,
}

/// A list row's selected state; [`paint_rows`] colours the row's SDF
/// silhouette and its ink from it. Live-writable over BRP.
#[derive(Component, Clone, Copy, Default, Reflect)]
#[reflect(Component)]
pub struct Row {
    pub selected: bool,
}

/// The text child of a [`Row`].
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct RowText;

/// The text child of a display-only [`field`].
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct FieldText;

/// Marks a control that shows the kit's keyboard-focus outline.
#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct FocusRing;

/// The kit's systems: row and tab painting, keyboard focus outline.
pub struct KitPlugin;

impl Plugin for KitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Kit>()
            .add_systems(Update, (paint_rows, paint_tabs, focus_ring));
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

/// A strip of classic folder tabs: a headless [`TabList`] of [`Tab`]s with
/// the SDF `tab` silhouette, self-updating through [`tablist_self_update`].
/// Click a tab, or focus it (arrow keys / Tab) and press Enter or Space; the
/// selected tab is marked `Selected` by the widget and [`paint_tabs`] turns
/// it white. Returns the strip entity.
pub fn tabs(
    parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
    kit: &Kit,
    labels: &[&str],
    selected: usize,
) -> Entity {
    let mut ids = Vec::new();
    let mut strip = parent.spawn((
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
        TabList::default(),
        SelectedTab(None),
    ));
    strip.with_children(|row| {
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
                    Tab,
                    FocusRing,
                    EntityCursor::System(SystemCursorIcon::Pointer),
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
    let chosen = ids.get(selected).copied();
    strip
        .insert(SelectedTab(chosen))
        .observe(tablist_self_update)
        .id()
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
/// rim and the kit's lavender hover halo. A real `bevy::ui_widgets` button:
/// press heat, pointer cursor, Tab focus, Enter/Space activation; the scene
/// reacts to `bevy::ui_widgets::Activate` on the returned entity.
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
            WidgetButton,
            TabIndex(0),
            FocusRing,
            EntityCursor::System(SystemCursorIcon::Pointer),
        ))
        .with_children(|button| {
            button.spawn((
                palette::label(&kit.mono, 10.5, INK, label),
                Pickable::IGNORE,
            ));
        })
        .id()
}

/// A display-only sunken field (a readout, not an input): white fill, one-ink
/// frame, the value in body ink. Returns `(field, text)` — the text entity
/// carries [`FieldText`]. For an editable field see [`text_input`].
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

/// A real editable text field: `EditableText` + `TextInput` in the kit's
/// sunken white frame, single line, mono body type, ink caret and desktop
/// selection colour. Click to focus and type; arrows / Home / End / clipboard
/// shortcuts, IME, Esc to blur and Enter (propagated, so a scene handler can
/// submit) all come from Bevy's `TextInputPlugin` and `InputDispatchPlugin`.
pub fn text_input(
    parent: &mut RelatedSpawnerCommands<'_, ChildOf>,
    kit: &Kit,
    value: &str,
    (width, height): (f32, f32),
) -> Entity {
    parent
        .spawn((
            Node {
                width: px(width),
                height: px(height),
                border: UiRect::all(px(1)),
                padding: UiRect::left(px(4)),
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(WHITE),
            BorderColor::all(INK),
            TextInput,
            EditableText::new(value),
            TextFont {
                font: bevy::text::FontSource::Handle(kit.mono.clone()),
                font_size: bevy::text::FontSize::Px(TEXT),
                ..default()
            },
            TextColor(INK),
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..default()
            },
            TextCursorStyle {
                color: INK,
                selection_color: DESKTOP,
                unfocused_selection_color: DESKTOP.with_alpha(0.5),
                ..default()
            },
            TabIndex(0),
            FocusRing,
            EntityCursor::System(SystemCursorIcon::Text),
        ))
        .id()
}

/// One selectable list row: the skin sheet's `row` silhouette (PAPER while
/// unselected, ink while [`Row`] is selected) and its label. A real
/// `bevy::ui_widgets` button too: hover/press heat, pointer cursor, click or
/// Enter/Space fires `Activate` (the scene selects on that; double-click is a
/// `PointerClick` with `count >= 2`). `TabIndex(-1)`: click-focusable, not a
/// Tab stop.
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
            WidgetButton,
            TabIndex(-1),
            FocusRing,
            EntityCursor::System(SystemCursorIcon::Pointer),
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
pub fn text(parent: &mut RelatedSpawnerCommands<'_, ChildOf>, kit: &Kit, value: &str) -> Entity {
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

/// Paint every tab from the `Tab` widget's derived `Selected` marker: the
/// chosen tab is WHITE, the rest FACE (their ink rim is set at spawn).
fn paint_tabs(
    tabs: Query<(Has<Selected>, &MaterialNode<SkinMaterial>), With<Tab>>,
    mut materials: ResMut<Assets<SkinMaterial>>,
) {
    for (selected, node) in &tabs {
        let flat = if selected { WHITE } else { FACE }.to_linear();
        let want = Vec4::new(flat.red, flat.green, flat.blue, flat.alpha);
        let Some(material) = materials.get(&node.0) else {
            continue;
        };
        if material.params.fill != want
            && let Some(mut material) = materials.get_mut(&node.0)
        {
            material.params.fill = want;
        }
    }
}

/// Outline the keyboard-focused control: when focus is visible (Tab / arrow
/// keys; pointer clicks hide it) and lands on a [`FocusRing`] entity, that
/// entity gets a 2px ink `Outline` offset 2px — the kit's focus ring.
fn focus_ring(
    focus: Res<InputFocus>,
    visible: Res<InputFocusVisible>,
    ringed: Query<(), With<FocusRing>>,
    mut outlined: Local<Option<Entity>>,
    mut commands: Commands,
) {
    let want = if visible.0 { focus.get() } else { None }.filter(|entity| ringed.contains(*entity));
    if *outlined == want {
        return;
    }
    if let Some(old) = outlined.take() {
        if ringed.contains(old)
            && let Ok(mut entity) = commands.get_entity(old)
        {
            entity.remove::<Outline>();
        }
    }
    if let Some(new) = want
        && let Ok(mut entity) = commands.get_entity(new)
    {
        entity.insert(Outline {
            color: INK,
            width: px(2),
            offset: px(2),
        });
    }
    *outlined = want;
}
