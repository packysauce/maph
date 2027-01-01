//! The menu bar: the desktop's real menus.
//!
//! The bar is the System 9 strip — the `maph` wordmark, an **Apps** menu, a
//! **Windows** menu, and the pink `Hyperspace` portal chip — and every entry
//! behind it does something. `Apps` lists the whole suite from the app
//! registry; `Windows` lists the open windows (the front one marked) and a
//! `Close Front Window` command. The dropdowns are built from the widget
//! kit's `row`s: real `bevy::ui_widgets::Button`s with focus rings, pointer
//! cursors, hover/press heat and `Activate` on click or Enter/Space.
//!
//! Opening a menu spawns a full-desktop backdrop between the windows and the
//! bar and the dropdown above both, so a click anywhere else closes it (the
//! menu bar itself stays clickable, so switching from `Apps` to `Windows` is
//! one click). `Escape` closes the open menu too. Nothing here is decorative:
//! every label either opens an app, focuses/closes a window, or opens the
//! grid world.

use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::ecs::relationship::RelatedSpawnerCommands;
use bevy::picking::cursor::EntityCursor;
use bevy::picking::events::{PointerClick, PointerOut, PointerOver};
use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::ui_widgets::Activate;
use bevy::window::SystemCursorIcon;

use crate::apps::{AppId, Chrome};
use crate::desktop::wm::{MENU_H, Portal, Windows, WmAct, WmActs, click_portal};
use crate::ui::kit::{self, Kit};
use crate::ui::palette;

/// Which menu is open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuKind {
    Apps,
    Windows,
}

/// The open menu, if any. The bar's observers write it; [`sync_menu`] builds
/// or tears down the dropdown to match.
#[derive(Resource, Default)]
pub struct MenuState {
    pub open: Option<MenuKind>,
}

/// A clickable label in the menu bar that toggles a menu.
#[derive(Component, Clone, Copy)]
struct MenuButton(MenuKind);

/// The dropdown and its backdrop, respectively.
#[derive(Component)]
struct MenuPopup;

#[derive(Component)]
struct MenuBackdrop;

/// What activating a menu row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuAction {
    Open(AppId),
    Focus(AppId),
    CloseFront,
}

/// A kit row in a dropdown and the action it performs.
#[derive(Component, Clone, Copy)]
struct MenuItem(MenuAction);

/// Registers the menus and their observers.
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        // `--open-menu apps|windows`: a dev/screenshot helper that opens a
        // menu at boot (the same state the bar's observers write).
        let initial = crate::shot::flag("--open-menu").and_then(|name| match name.as_str() {
            "apps" => Some(MenuKind::Apps),
            "windows" => Some(MenuKind::Windows),
            _ => None,
        });
        app.insert_resource(MenuState { open: initial })
            .add_systems(
                Update,
                (close_on_escape, close_on_action, sync_menu).chain(),
            );
    }
}

/// `--menu-probe` (with `--headless`): opens the Apps menu, activates the
/// Fields row through the kit's real `Button`, checks its window opened, then
/// opens the Windows menu and activates `Close Front Window`, checking it
/// closed. Prints `MENU_OK` / `MENU_FAIL` and exits.
pub struct MenuProbePlugin;

impl Plugin for MenuProbePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, menu_probe_run);
    }
}

fn menu_probe_emit(
    writer: &mut MessageWriter<PointerInput>,
    target: &bevy::camera::NormalizedRenderTarget,
    position: Vec2,
    action: PointerAction,
) {
    writer.write(PointerInput::new(
        PointerId::Mouse,
        Location {
            target: target.clone(),
            position,
        },
        action,
    ));
}

#[allow(clippy::too_many_arguments)]
fn menu_probe_run(
    mut writer: MessageWriter<PointerInput>,
    windows: Res<Windows>,
    buttons: Query<(&MenuButton, &ComputedNode, &UiGlobalTransform)>,
    items: Query<(&MenuItem, &ComputedNode, &UiGlobalTransform)>,
    headless: Option<Res<crate::headless::Headless>>,
    mut phase: Local<u8>,
    mut wait: Local<u32>,
    mut frames: Local<u32>,
    mut opened_ok: Local<bool>,
    mut exit: MessageWriter<AppExit>,
) {
    if *phase == 0 {
        *frames += 1;
        if *frames < 45 {
            return;
        }
        *phase = 1;
    }
    let Some(headless) = headless else {
        println!("menu-probe: needs --headless");
        exit.write(AppExit::error());
        *phase = 99;
        return;
    };
    let Some(target) = RenderTarget::Image(ImageRenderTarget {
        handle: headless.image.clone(),
        scale_factor: 1.0,
    })
    .normalize(None) else {
        return;
    };
    let button_center = |kind: MenuKind| -> Option<Vec2> {
        buttons
            .iter()
            .find(|(button, _, _)| button.0 == kind)
            .map(|(_, _, transform)| transform.to_scale_angle_translation().2)
    };
    let item_center = |wanted: MenuAction| -> Option<Vec2> {
        items
            .iter()
            .find(|(item, _, _)| item.0 == wanted)
            .map(|(_, _, transform)| transform.to_scale_angle_translation().2)
    };
    let fail = |exit: &mut MessageWriter<AppExit>, phase: &mut Local<u8>, why: &str| {
        println!("menu-probe {why}: FAIL");
        println!("MENU_FAIL");
        exit.write(AppExit::error());
        **phase = 99;
    };
    if *wait > 0 {
        *wait -= 1;
        return;
    }
    match *phase {
        1 => {
            let Some(at) = button_center(MenuKind::Apps) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Move {
                    delta: Vec2::new(0.001, 0.0),
                },
            );
            *phase = 2;
            *wait = 1;
        }
        2 => {
            let Some(at) = button_center(MenuKind::Apps) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Press(PointerButton::Primary),
            );
            *phase = 3;
            *wait = 1;
        }
        3 => {
            let Some(at) = button_center(MenuKind::Apps) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Release(PointerButton::Primary),
            );
            *phase = 4;
            *wait = 6;
        }
        4 => {
            let Some(at) = item_center(MenuAction::Open(AppId::Fields)) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Move {
                    delta: Vec2::new(0.001, 0.0),
                },
            );
            *phase = 5;
            *wait = 1;
        }
        5 => {
            let Some(at) = item_center(MenuAction::Open(AppId::Fields)) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Press(PointerButton::Primary),
            );
            *phase = 6;
            *wait = 1;
        }
        6 => {
            let Some(at) = item_center(MenuAction::Open(AppId::Fields)) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Release(PointerButton::Primary),
            );
            *phase = 7;
            *wait = 12;
        }
        7 => {
            let opened =
                windows.get(AppId::Fields).is_some() && windows.active == Some(AppId::Fields);
            *opened_ok = opened;
            println!(
                "menu-probe Apps → Fields: {}",
                if opened { "OK" } else { "FAIL" }
            );
            if !opened {
                fail(&mut exit, &mut phase, "Apps menu");
                return;
            }
            *phase = 8;
        }
        8 => {
            let Some(at) = button_center(MenuKind::Windows) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Move {
                    delta: Vec2::new(0.001, 0.0),
                },
            );
            *phase = 9;
            *wait = 1;
        }
        9 => {
            let Some(at) = button_center(MenuKind::Windows) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Press(PointerButton::Primary),
            );
            *phase = 10;
            *wait = 1;
        }
        10 => {
            let Some(at) = button_center(MenuKind::Windows) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Release(PointerButton::Primary),
            );
            *phase = 11;
            *wait = 6;
        }
        11 => {
            let Some(at) = item_center(MenuAction::CloseFront) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Move {
                    delta: Vec2::new(0.001, 0.0),
                },
            );
            *phase = 12;
            *wait = 1;
        }
        12 => {
            let Some(at) = item_center(MenuAction::CloseFront) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Press(PointerButton::Primary),
            );
            *phase = 13;
            *wait = 1;
        }
        13 => {
            let Some(at) = item_center(MenuAction::CloseFront) else {
                return;
            };
            menu_probe_emit(
                &mut writer,
                &target,
                at,
                PointerAction::Release(PointerButton::Primary),
            );
            *phase = 14;
            *wait = 12;
        }
        14 => {
            let closed = windows.get(AppId::Fields).is_none();
            println!(
                "menu-probe Windows → Close Front Window: {}",
                if closed { "OK" } else { "FAIL" }
            );
            if closed && *opened_ok {
                println!("MENU_OK");
                exit.write(AppExit::Success);
            } else {
                println!("MENU_FAIL");
                exit.write(AppExit::error());
            }
            *phase = 99;
        }
        _ => {}
    }
}

const HOVER: Color = Color::srgba(0.78, 0.78, 0.98, 0.7);

/// Spawn the menu bar into the desktop root. Called once by the window
/// manager's desktop setup.
pub fn spawn_menu_bar(desktop: &mut RelatedSpawnerCommands<'_, ChildOf>, kit: &Kit) {
    desktop
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: px(MENU_H),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(8),
                padding: UiRect::horizontal(px(10)),
                border: UiRect::bottom(px(1)),
                ..default()
            },
            BackgroundColor(kit::WHITE),
            BorderColor::all(kit::INK),
            GlobalZIndex(300),
            Pickable::IGNORE,
            Name::new("menu bar"),
        ))
        .with_children(|bar| {
            bar.spawn((
                palette::label(&kit.bold, 12.0, kit::INK, "maph"),
                Pickable::IGNORE,
            ));
            for (kind, label) in [(MenuKind::Apps, "Apps"), (MenuKind::Windows, "Windows")] {
                bar.spawn((
                    Node {
                        height: px(MENU_H - 5.0),
                        padding: UiRect::horizontal(px(6)),
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor::all(Color::NONE),
                    MenuButton(kind),
                    EntityCursor::System(SystemCursorIcon::Pointer),
                    Pickable::default(),
                    Name::new(label),
                ))
                .observe(click_menu_button)
                .observe(menu_over)
                .observe(menu_out)
                .with_children(|item| {
                    item.spawn((
                        palette::label(&kit.mono, 11.0, kit::INK, label),
                        Pickable::IGNORE,
                    ));
                });
            }
            // The desktop's portal into the synthwave grid world: a real
            // `Portal` component on the menu bar, always above the windows,
            // so Hyperspace is one click away.
            bar.spawn((
                Node {
                    height: px(MENU_H - 5.0),
                    padding: UiRect::horizontal(px(6)),
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(Color::srgb(1.0, 0.93, 0.99)),
                BorderColor::all(Color::srgb(0.58, 0.22, 0.70)),
                Portal {
                    target: AppId::Hyperspace,
                },
                EntityCursor::System(SystemCursorIcon::Pointer),
                Pickable::default(),
                Name::new("hyperspace portal"),
            ))
            .observe(click_portal)
            .with_children(|portal| {
                portal.spawn((
                    palette::label(&kit.bold, 10.0, Color::srgb(0.36, 0.10, 0.54), "Hyperspace"),
                    Pickable::IGNORE,
                ));
            });
        });
}

/// Clicking `Apps` or `Windows` toggles its menu (and switching between the
/// two is one click).
fn click_menu_button(
    mut click: On<PointerClick>,
    buttons: Query<&MenuButton>,
    mut state: ResMut<MenuState>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Ok(button) = buttons.get(click.event_target()) {
        state.open = if state.open == Some(button.0) {
            None
        } else {
            Some(button.0)
        };
    }
    click.propagate(false);
}

fn menu_over(over: On<PointerOver>, mut buttons: Query<&mut BackgroundColor, With<MenuButton>>) {
    if let Ok(mut background) = buttons.get_mut(over.event_target()) {
        background.0 = HOVER;
    }
}

fn menu_out(out: On<PointerOut>, mut buttons: Query<&mut BackgroundColor, With<MenuButton>>) {
    if let Ok(mut background) = buttons.get_mut(out.event_target()) {
        background.0 = Color::NONE;
    }
}

/// A click on the backdrop (anywhere outside the bar and the dropdown)
/// dismisses the open menu.
fn click_backdrop(mut click: On<PointerClick>, mut state: ResMut<MenuState>) {
    if click.button == PointerButton::Primary {
        state.open = None;
    }
    click.propagate(false);
}

/// `Escape` closes the open menu.
fn close_on_escape(keys: Res<ButtonInput<KeyCode>>, mut state: ResMut<MenuState>) {
    if state.open.is_some() && keys.just_pressed(KeyCode::Escape) {
        state.open = None;
    }
}

/// Any queued window-manager action (a digit shortcut while a menu is open,
/// say) dismisses the menu so its list cannot go stale.
fn close_on_action(acts: Res<WmActs>, mut state: ResMut<MenuState>) {
    if state.open.is_some() && !acts.queue.is_empty() {
        state.open = None;
    }
}

/// Activating a menu row (`Activate` from the kit's `Button`: click, or
/// Enter/Space while focused) performs its action and closes the menu.
fn activate_menu_item(
    activate: On<Activate>,
    items: Query<&MenuItem>,
    windows: Res<Windows>,
    mut acts: ResMut<WmActs>,
    mut state: ResMut<MenuState>,
) {
    if let Ok(item) = items.get(activate.entity) {
        match item.0 {
            MenuAction::Open(app) => acts.queue.push(WmAct::Open(app)),
            MenuAction::Focus(app) => acts.queue.push(WmAct::Focus(app)),
            MenuAction::CloseFront => {
                if let Some(front) = windows.active {
                    acts.queue.push(WmAct::Close(front));
                }
            }
        }
        state.open = None;
    }
}

/// Build the dropdown for the open menu, or tear it down. Runs only when
/// [`MenuState`] changed (the observers above are its only writers).
fn sync_menu(
    mut commands: Commands,
    state: Res<MenuState>,
    buttons: Query<(&MenuButton, &ComputedNode, &UiGlobalTransform)>,
    windows: Res<Windows>,
    kit: Res<Kit>,
    popups: Query<Entity, With<MenuPopup>>,
    backdrops: Query<Entity, With<MenuBackdrop>>,
) {
    // Rebuild when the menu changed, and while the Windows menu is open when
    // the window list changed (e.g. a shortcut opened or closed a window).
    let list_changed = state.open == Some(MenuKind::Windows) && windows.is_changed();
    if !state.is_changed() && !list_changed {
        return;
    }
    for entity in &popups {
        commands.entity(entity).despawn();
    }
    for entity in &backdrops {
        commands.entity(entity).despawn();
    }
    let Some(kind) = state.open else {
        return;
    };

    // The backdrop sits above the windows and the taskbar, below the bar:
    // any click on the desktop dismisses the menu without reaching an app.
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
            GlobalZIndex(290),
            Chrome,
            MenuBackdrop,
            Pickable::default(),
            Name::new("menu backdrop"),
        ))
        .observe(click_backdrop);

    let Some((_, node, transform)) = buttons.iter().find(|(button, _, _)| button.0 == kind) else {
        return;
    };
    let center = transform.to_scale_angle_translation().2;
    let left = (center.x - node.size.x * 0.5).max(2.0);

    let mut items: Vec<(Entity, MenuAction)> = Vec::new();
    let popup = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(MENU_H + 1.0),
                min_width: px(292.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                padding: UiRect::all(px(2)),
                row_gap: px(1),
                border: UiRect::all(px(1)),
                ..default()
            },
            BackgroundColor(kit::WHITE),
            BorderColor::all(kit::INK),
            GlobalZIndex(400),
            Chrome,
            MenuPopup,
            Pickable::default(),
            Name::new("menu popup"),
        ))
        .id();
    commands.entity(popup).with_children(|popup| match kind {
        MenuKind::Apps => {
            for app in AppId::ALL {
                let info = app.info();
                let label = format!("{:<24}{}", info.title, info.key);
                let row = kit::row(popup, &kit, &label);
                items.push((row, MenuAction::Open(app)));
            }
        }
        MenuKind::Windows => {
            let mut open: Vec<_> = windows.open.iter().collect();
            open.sort_by_key(|win| std::cmp::Reverse(win.z));
            if open.is_empty() {
                let _ = kit::text(popup, &kit, "no open windows");
            }
            for win in open {
                let front = if windows.active == Some(win.app) {
                    "front"
                } else {
                    ""
                };
                let label = format!("{:<24}{}", win.app.title(), front);
                let row = kit::row(popup, &kit, &label);
                items.push((row, MenuAction::Focus(win.app)));
            }
            if windows.active.is_some() {
                let _ = kit::text(popup, &kit, "");
                let row = kit::row(popup, &kit, "Close Front Window");
                items.push((row, MenuAction::CloseFront));
            }
        }
    });
    for (row, action) in items {
        commands
            .entity(row)
            .insert(MenuItem(action))
            .observe(activate_menu_item);
    }
}
