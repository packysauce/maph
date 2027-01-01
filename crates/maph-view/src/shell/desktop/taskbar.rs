//! The taskbar: one classic-Mac tab per app, bottom right, and the keyboard
//! switcher.
//!
//! The dock is generated from the app registry (`apps::APPS`), so every app
//! has exactly one tab, in registry order, labelled with its key and short
//! name. Clicking a tab — or pressing `1..8` — opens or focuses that app's
//! window; `Tab` cycles through the suite. The active app's tab turns white.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::ui_render::prelude::MaterialNode;

use crate::apps::{AppId, Chrome};
use crate::desktop::wm::{WmAct, WmActs};
use crate::ui::skin::{SkinMaterial, SkinNode, node_rect};

/// The taskbar and the keyboard app switcher.
pub struct TaskbarPlugin;

impl Plugin for TaskbarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_bar, paint_bar).chain())
            .add_systems(Update, (shortcuts, paint_bar));
    }
}

/// The bar's root: a `Chrome` row of tabs at the window's bottom right.
#[derive(Component)]
struct Taskbar;

/// A tab in the taskbar, wearing the skin sheet's `tab` shape.
#[derive(Component)]
struct TaskbarTab(AppId);

const BAR_INK: Color = Color::srgb(0.102, 0.102, 0.102);
const BAR_PAPER: Color = Color::srgb(0.867, 0.867, 0.867);
const BAR_WHITE: Color = Color::srgb(1.0, 1.0, 1.0);

/// The skin sheet's `tab` shape in SVG units (assets/skin/shell.svg).
const TAB_SHAPE: (f32, f32) = (44.0, 18.0);

fn spawn_bar(mut commands: Commands, assets: Res<AssetServer>, current: Res<State<AppId>>) {
    let mono: Handle<Font> = assets.load(bevy::feathers::constants::fonts::MONO);
    // 68×18 visible tabs, 2 px apart: eight of them sit as the taskbar.
    let (_, _, width, height) = node_rect(TAB_SHAPE, (0.0, 0.0, 68.0, 18.0));
    let active = *current.get();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(6),
                bottom: px(4),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                column_gap: px(2),
                ..default()
            },
            GlobalZIndex(100),
            Taskbar,
            Chrome,
        ))
        .with_children(|bar| {
            for app in AppId::ALL {
                let label = format!("{} {}", app.key(), app.name());
                let selected = app == active;
                bar.spawn((
                    Node {
                        width: px(width),
                        height: px(height),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    SkinNode::new("tab")
                        .fill(if selected { BAR_WHITE } else { BAR_PAPER })
                        .rim(BAR_INK)
                        .glow(Color::srgb(0.8, 0.8, 1.0).with_alpha(0.0), 1.0)
                        .rim_width(1.0)
                        .rim_inset(1.0),
                    TaskbarTab(app),
                ))
                .observe(click_tab)
                .with_children(|tab| {
                    tab.spawn((
                        Text::new(label),
                        TextFont {
                            font: mono.clone().into(),
                            font_size: FontSize::Px(8.5),
                            ..default()
                        },
                        TextColor(BAR_INK),
                        Pickable::IGNORE,
                    ));
                });
            }
        });
}

/// Clicking a tab opens (or focuses) its app's window.
fn click_tab(mut click: On<PointerClick>, tabs: Query<&TaskbarTab>, mut wm: ResMut<WmActs>) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Ok(tab) = tabs.get(click.event_target()) {
        wm.queue.push(WmAct::Open(tab.0));
    }
    click.propagate(false);
}

/// Digit keys `1..8` open an app's window, `Tab` cycles to the next app.
fn shortcuts(keys: Res<ButtonInput<KeyCode>>, current: Res<State<AppId>>, mut wm: ResMut<WmActs>) {
    const DIGITS: [KeyCode; 8] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
    ];
    for (i, key) in DIGITS.iter().enumerate() {
        if keys.just_pressed(*key) && *current.get() != AppId::ALL[i] {
            wm.queue.push(WmAct::Open(AppId::ALL[i]));
        }
    }
    if keys.just_pressed(KeyCode::Tab) {
        let i = AppId::ALL
            .iter()
            .position(|app| app == current.get())
            .unwrap_or(0);
        wm.queue
            .push(WmAct::Open(AppId::ALL[(i + 1) % AppId::ALL.len()]));
    }
}

/// Paint the bar: the active tab's material turns white (the selected tab of
/// the classic tab strip), the rest stay paper grey. The bar is the desktop's
/// app dock and is always visible.
fn paint_bar(
    current: Res<State<AppId>>,
    tabs: Query<(&TaskbarTab, &MaterialNode<SkinMaterial>)>,
    mut materials: ResMut<Assets<SkinMaterial>>,
) {
    let app = *current.get();
    for (tab, handle) in &tabs {
        let want = if tab.0 == app { BAR_WHITE } else { BAR_PAPER }.to_linear();
        let want = Vec4::new(want.red, want.green, want.blue, want.alpha);
        let Some(material) = materials.get(&handle.0) else {
            continue;
        };
        if material.params.fill != want
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.params.fill = want;
        }
    }
}
