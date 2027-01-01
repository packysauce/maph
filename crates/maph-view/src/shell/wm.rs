//! The windowing system: a classic-Mac desktop whose windows host the
//! workbench's scenes as **sub-viewports**, plus the picking pointer that
//! drives the active scene's UI inside its window.
//!
//! How it fits together:
//!
//! - [`Windows`] is the window manager state (open windows with rects and a
//!   z-order, the focused scene, which scenes have rendered at least once)
//!   and is `Reflect`, so bevy-mcp sees and drives it.
//! - [`WmActs`] is the reflected action queue that moves it: the title-bar
//!   drag, the three boxes, the taskbar (scene bar) tabs, the digit keys,
//!   classic's LOGIN / layer-list double-click and BRP all push `WmAct`s:
//!   `Open(Scene)`, `Focus(Scene)`, `Close(Scene)`, `ToggleCollapse(Scene)`,
//!   `ToggleZoom(Scene)`, `Move(scene, x, y)`, `Resize(scene, width, height)`.
//!   Over BRP: `world_insert_resources resource=maph_shell::wm::WmActs
//!   value={"queue":[{"Open":"Nca"}]}`.
//! - The desktop chrome (menu bar, window frames, title bars, taskbar) is
//!   one UI tree on the **screen camera** — the only camera that renders to
//!   the window (or the headless offscreen image), cleared to the desktop
//!   lavender. Every window body shows a cropped view of its scene's
//!   *viewport image*: a `DESKTOP × DESKTOP` target that the active scene's
//!   camera renders into.
//! - **Sub-viewport**: the active scene's camera targets its scene's view
//!   image with `Camera.viewport = the window's content rect` (the scene's
//!   world and its UI render inside the window, at window-local layout:
//!   Bevy UI sizes its root to the viewport and offsets rendering/ picking
//!   by it). Its scene UI roots target that camera (`UiTargetCamera`); chrome
//!   roots target the screen camera. Inactive scenes stay open as frozen
//!   frames — their image is simply not rendered until they are focused
//!   again (instantly a thumbnail; the scene itself is the `State<Scene>`
//!   active scene, single-active as before).
//! - **Picking inside the window**: Bevy UI's picking backend only serves
//!   pointers whose render target equals the camera's target. The scene
//!   camera targets an image, so [`wm_pointer`] mirrors the mouse's
//!   `PointerInput` messages onto a custom pointer whose target is the
//!   active scene's view image (same positions/scale); the scene's buttons,
//!   rows, text field and graph cards get hover/click/drag exactly as when
//!   they owned the window. The real mouse pointer stays on the screen
//!   camera and drives the window chrome.
//!
//! The title bar drags (`PointerDragStart/Drag/End`), the close / collapse /
//! zoom boxes click (`PointerClick`), and clicking a window focuses it
//! (`PointerPress`).

use bevy::camera::{CameraOutputMode, ClearColorConfig, ImageRenderTarget, RenderTarget, Viewport};
use bevy::picking::PickingSystems;
use bevy::picking::cursor::EntityCursor;
use bevy::picking::events::{
    PointerClick, PointerDrag, PointerDragEnd, PointerDragStart, PointerPress,
};
use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::ui::UiTargetCamera;
use bevy::window::{PrimaryWindow, SystemCursorIcon};
use uuid::Uuid;

use crate::classic::kit::{self, Kit};
use crate::palette;
use crate::scene::{Chrome, Scene};

/// The desktop in logical pixels — the kit's frame.
pub const DESKTOP: (f32, f32) = (1292.0, 820.0);
/// The desktop menu bar's height.
pub const MENU_H: f32 = 19.0;

/// One action on the window manager.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
pub enum WmAct {
    /// Open the scene's window (or focus it if already open).
    Open(Scene),
    /// Bring the scene's window to the front and make its scene live.
    Focus(Scene),
    /// Close the scene's window (focus falls to the topmost remaining one).
    Close(Scene),
    /// Collapse the window to its title bar, or expand it again.
    ToggleCollapse(Scene),
    /// Zoom the window to the desktop's work area, or restore it.
    ToggleZoom(Scene),
    /// Move a window's top-left corner: `Move(scene, x, y)`.
    Move(Scene, f32, f32),
    /// Resize a window: `Resize(scene, width, height)`.
    Resize(Scene, f32, f32),
}

/// The reflected window-manager action queue; `WmPlugin` drains it every
/// frame. UI observers, keys, classic and BRP push here.
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct WmActs {
    pub queue: Vec<WmAct>,
}

/// A real portal: a pickable UI entity that opens/focuses `target` through
/// the same [`WmActs`] queue as the taskbar and the title-bar boxes. The
/// desktop menu bar and the Hyperspace app carry them; they are `Reflect`, so
/// the MCP can see and drive the same component.
#[derive(Component, Reflect, Clone, Copy, Debug)]
#[reflect(Component)]
pub struct Portal {
    pub target: Scene,
}

/// Clicking a [`Portal`] asks the window manager to open (or focus) its app.
pub fn click_portal(
    mut click: On<PointerClick>,
    portals: Query<&Portal>,
    mut acts: ResMut<WmActs>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Ok(portal) = portals.get(click.event_target()) {
        acts.queue.push(WmAct::Open(portal.target));
    }
    click.propagate(false);
}

/// One open window in the window manager.
#[derive(Clone, Debug, Reflect)]
pub struct Win {
    pub scene: Scene,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub collapsed: bool,
    pub zoomed: bool,
    /// The rect before zooming, restored by a second zoom.
    pub saved: (f32, f32, f32, f32),
    pub z: u32,
}

/// The window manager state: open windows, z-order, the focused scene, and
/// which scenes have rendered (so their windows can show a frozen frame
/// instead of the placeholder).
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct Windows {
    pub open: Vec<Win>,
    pub active: Option<Scene>,
    pub warm: Vec<Scene>,
}

impl Windows {
    fn get(&self, scene: Scene) -> Option<&Win> {
        self.open.iter().find(|w| w.scene == scene)
    }
    fn get_mut(&mut self, scene: Scene) -> Option<&mut Win> {
        self.open.iter_mut().find(|w| w.scene == scene)
    }
    fn top_z(&self) -> u32 {
        self.open.iter().map(|w| w.z).max().unwrap_or(0)
    }
}

/// The per-scene viewport images and their scale (1 in headless, the window
/// scale factor when windowed), in desktop coordinates: each scene camera
/// renders into `DESKTOP * scale` pixels and the window body crops the
/// content rect out of it.
#[derive(Resource)]
pub struct ViewImages {
    pub map: Vec<(Scene, Handle<Image>)>,
    pub scale: f32,
}

impl ViewImages {
    fn get(&self, scene: Scene) -> Option<&Handle<Image>> {
        self.map.iter().find(|(s, _)| *s == scene).map(|(_, h)| h)
    }
}

/// The screen camera (full desktop frame: menu bar, window frames, title
/// bars, the window viewport crops, taskbar).
#[derive(Component)]
pub(crate) struct ChromeCamera;

/// A window chrome root for one scene.
#[derive(Component)]
struct WinRoot(Scene);

/// The window body: a clipped box that shows the scene's viewport crop.
#[derive(Component)]
struct WinBody(Scene);

/// The title bar (focus + drag target, with the three boxes).
#[derive(Component)]
struct WinTitleBar;

/// The title bar's pinstripe lines (shown only on the active window).
#[derive(Component)]
struct WinStripe(Scene);

/// The window's title text.
#[derive(Component)]
struct WinTitleText(Scene);

/// The placeholder text shown in a window whose scene has never rendered.
#[derive(Component)]
struct WinPlaceholder(Scene);

/// The cropped scene view inside a window body (a desktop-sized ImageNode
/// shifted so the content rect lies inside the clipped body).
#[derive(Component)]
struct WinShot(Scene);

/// One of a window's three boxes.
#[derive(Clone, Copy)]
enum BoxKind {
    Close,
    Collapse,
    Zoom,
}

/// A clickable/focusable chrome part of a window.
#[derive(Component, Clone, Copy)]
struct Hit(Scene);

/// A clicked box.
#[derive(Component)]
struct WinBox(Scene, BoxKind);

/// The drag anchor: window position when the title-bar drag started.
#[derive(Component)]
struct DragAnchor(Vec2);

/// Which part of the window frame is dragged to resize it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum EdgeKind {
    N,
    S,
    E,
    W,
    Sw,
    Se,
}

/// A resize edge / corner handle of a window.
#[derive(Component)]
struct Edge(Scene, EdgeKind);

/// The window rect when an edge drag started.
#[derive(Component)]
struct EdgeDrag {
    scene: Scene,
    kind: EdgeKind,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// The smallest a resize drag lets a window get.
const MIN_W: f32 = 220.0;
const MIN_H: f32 = kit::TITLE_H + 32.0;

/// The rect after dragging `kind` by `d` from `base` — the one formula shared
/// by the live edge drag and the headless `--edge-probe`.
fn resized_rect(base: (f32, f32, f32, f32), kind: EdgeKind, d: Vec2) -> (f32, f32, f32, f32) {
    let (bx, by, bw, bh) = base;
    let (mut x, mut y, mut w, mut h) = (bx, by, bw, bh);
    match kind {
        EdgeKind::E => w = (bw + d.x).clamp(MIN_W, DESKTOP.0 - bx),
        EdgeKind::W => {
            let nx = (bx + d.x).clamp(0.0, bx + bw - MIN_W);
            x = nx;
            w = bx + bw - nx;
        }
        EdgeKind::S => h = (bh + d.y).clamp(MIN_H, DESKTOP.1 - by),
        EdgeKind::N => {
            let ny = (by + d.y).clamp(MENU_H, by + bh - MIN_H);
            y = ny;
            h = by + bh - ny;
        }
        EdgeKind::Se => {
            w = (bw + d.x).clamp(MIN_W, DESKTOP.0 - bx);
            h = (bh + d.y).clamp(MIN_H, DESKTOP.1 - by);
        }
        EdgeKind::Sw => {
            let nx = (bx + d.x).clamp(0.0, bx + bw - MIN_W);
            x = nx;
            w = bx + bw - nx;
            h = (bh + d.y).clamp(MIN_H, DESKTOP.1 - by);
        }
    }
    (x, y, w, h)
}

/// The rect after a title-bar drag by `d` from `base` (matches `wm_apply`'s
/// `Move` clamps).
fn moved_rect(base: (f32, f32, f32, f32), d: Vec2) -> (f32, f32, f32, f32) {
    let (bx, by, bw, bh) = base;
    (
        (bx + d.x).clamp(-(bw - 80.0), DESKTOP.0 - 80.0),
        (by + d.y).clamp(MENU_H, DESKTOP.1 - kit::TITLE_H - 2.0),
        bw,
        bh,
    )
}

pub struct WmPlugin;

impl Plugin for WmPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Scene>()
            .register_type::<Win>()
            .register_type::<WmAct>()
            .register_type::<Windows>()
            .register_type::<WmActs>()
            .register_type::<Portal>()
            .init_resource::<Windows>()
            .init_resource::<WmActs>()
            .init_resource::<PointerStage>()
            .add_systems(Startup, (spawn_desktop, spawn_scene_pointer))
            .add_systems(Update, (wm_apply, wm_spawn, wm_place, wm_attach).chain())
            .add_systems(
                PreUpdate,
                (wm_pointer_stage, wm_pointer_emit)
                    .chain()
                    .before(PickingSystems::ProcessInput),
            );
    }
}

fn scene_pointer_id() -> PointerId {
    PointerId::Custom(Uuid::from_u128(0x6d61_7068_5f77_6d))
}

fn spawn_scene_pointer(mut commands: Commands) {
    commands.spawn((scene_pointer_id(),));
}

/// The default rect for a window: classic gets a big launcher window, the
/// others cascade.
fn default_rect(scene: Scene) -> (f32, f32, f32, f32) {
    match scene {
        // The classic window ends above the floating taskbar (top ≈ y 798),
        // so its S/SE resize handles stay reachable.
        Scene::Classic => (38.0, 28.0, 1214.0, 752.0),
        // The music bench's two-column layout needs its full 1050×767
        // content: 312 left, 660 right, and the three right-hand canvases.
        // 770 tall keeps the window's bottom border above the taskbar:
        // content height 749, the canvases end at 725, 24 px spare.
        Scene::Music => (100.0, 26.0, 1052.0, 770.0),
        // Hyperspace opens as a generous world with a four-portal dock.
        Scene::Hyperspace => (200.0, 70.0, 892.0, 632.0),
        _ => {
            let index = Scene::ALL.iter().position(|s| *s == scene).unwrap_or(0) as f32;
            (150.0 + index * 24.0, 80.0 + index * 22.0, 760.0, 540.0)
        }
    }
}

/// The active window's content rect (inside the 1 px frame and the title bar).
fn content_rect(win: &Win) -> (f32, f32, f32, f32) {
    (
        win.x + 1.0,
        win.y + 1.0 + kit::TITLE_H,
        (win.width - 2.0).max(1.0),
        (win.height - 2.0 - kit::TITLE_H).max(1.0),
    )
}

/// The desktop itself: the screen camera, the viewport images, the menu bar,
/// and the initial window for the starting scene.
fn spawn_desktop(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    kit: Res<Kit>,
    state: Res<State<Scene>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    mut windows: ResMut<Windows>,
) {
    let scale = window_q.single().map(|w| w.scale_factor()).unwrap_or(1.0);
    let mut map = Vec::new();
    for scene in Scene::ALL {
        let image = images.add(Image::new_target_texture(
            (DESKTOP.0 * scale) as u32,
            (DESKTOP.1 * scale) as u32,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
        map.push((scene, image));
    }
    commands.insert_resource(ViewImages { map, scale });

    commands.spawn((
        Camera2d,
        Camera {
            order: 0,
            clear_color: ClearColorConfig::Custom(kit::DESKTOP),
            output_mode: CameraOutputMode::Write {
                blend_state: None,
                clear_color: ClearColorConfig::Custom(kit::DESKTOP),
            },
            ..default()
        },
        ChromeCamera,
        Chrome,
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
            BackgroundColor(kit::DESKTOP),
            Chrome,
            Pickable::IGNORE,
        ))
        .with_children(|desktop| {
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
                        column_gap: px(14),
                        padding: UiRect::horizontal(px(10)),
                        border: UiRect::bottom(px(1)),
                        ..default()
                    },
                    BackgroundColor(kit::WHITE),
                    BorderColor::all(kit::INK),
                    GlobalZIndex(300),
                    Pickable::IGNORE,
                ))
                .with_children(|bar| {
                    bar.spawn((
                        palette::label(&kit.bold, 12.0, kit::INK, "maph"),
                        Pickable::IGNORE,
                    ));
                    for item in ["File", "Edit", "View", "Scenes", "Window"] {
                        bar.spawn((
                            palette::label(&kit.mono, kit::TEXT, kit::INK, item),
                            Pickable::IGNORE,
                        ));
                    }
                    // The desktop's portal into the synthwave grid world: a
                    // real `Portal` component on the menu bar, always above
                    // the windows, so Hyperspace is one click away.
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
                            target: Scene::Hyperspace,
                        },
                        Pickable::default(),
                        Name::new("hyperspace portal"),
                    ))
                    .observe(click_portal)
                    .with_children(|portal| {
                        portal.spawn((
                            palette::label(
                                &kit.bold,
                                10.0,
                                Color::srgb(0.36, 0.10, 0.54),
                                "Hyperspace",
                            ),
                            Pickable::IGNORE,
                        ));
                    });
                });
        });

    let start = *state.get();
    let (x, y, width, height) = default_rect(start);
    windows.open.push(Win {
        scene: start,
        x,
        y,
        width,
        height,
        collapsed: false,
        zoomed: false,
        saved: (x, y, width, height),
        z: 1,
    });
    windows.active = Some(start);
    windows.warm = vec![start];
}

/// Drain [`WmActs`]: the only place window state and the active scene move
/// (focus forwards the scene to `NextState<Scene>`).
fn wm_apply(
    mut acts: ResMut<WmActs>,
    mut windows: ResMut<Windows>,
    mut next: ResMut<NextState<Scene>>,
) {
    if acts.queue.is_empty() {
        return;
    }
    for act in std::mem::take(&mut acts.queue) {
        match act {
            WmAct::Open(scene) => {
                if windows.get(scene).is_none() {
                    let (x, y, width, height) = default_rect(scene);
                    let z = windows.top_z() + 1;
                    windows.open.push(Win {
                        scene,
                        x,
                        y,
                        width,
                        height,
                        collapsed: false,
                        zoomed: false,
                        saved: (x, y, width, height),
                        z,
                    });
                }
                focus(&mut windows, scene, &mut next);
            }
            WmAct::Focus(scene) => focus(&mut windows, scene, &mut next),
            WmAct::Close(scene) => {
                windows.open.retain(|w| w.scene != scene);
                if windows.active == Some(scene) {
                    let next_active = windows.open.iter().max_by_key(|w| w.z).map(|w| w.scene);
                    windows.active = next_active;
                    if let Some(next_active) = next_active {
                        next.set(next_active);
                    }
                }
            }
            WmAct::ToggleCollapse(scene) => {
                if let Some(win) = windows.get_mut(scene) {
                    win.collapsed = !win.collapsed;
                }
            }
            WmAct::ToggleZoom(scene) => {
                if let Some(win) = windows.get_mut(scene) {
                    if win.zoomed {
                        let (x, y, width, height) = win.saved;
                        win.x = x;
                        win.y = y;
                        win.width = width;
                        win.height = height;
                        win.zoomed = false;
                    } else {
                        win.saved = (win.x, win.y, win.width, win.height);
                        win.x = 2.0;
                        win.y = MENU_H + 3.0;
                        win.width = DESKTOP.0 - 4.0;
                        win.height = DESKTOP.1 - MENU_H - 6.0;
                        win.zoomed = true;
                        win.collapsed = false;
                    }
                }
            }
            WmAct::Move(scene, x, y) => {
                if let Some(win) = windows.get_mut(scene) {
                    // Keep at least 80 px of the title bar on the desktop.
                    win.x = x.clamp(-(win.width - 80.0), DESKTOP.0 - 80.0);
                    win.y = y.clamp(MENU_H, DESKTOP.1 - kit::TITLE_H - 2.0);
                }
            }
            WmAct::Resize(scene, width, height) => {
                if let Some(win) = windows.get_mut(scene) {
                    win.width = width.clamp(220.0, DESKTOP.0);
                    win.height = height.clamp(kit::TITLE_H + 32.0, DESKTOP.1);
                }
            }
        }
    }
}

fn focus(windows: &mut Windows, scene: Scene, next: &mut NextState<Scene>) {
    if windows.get(scene).is_none() {
        return;
    }
    let z = windows.top_z() + 1;
    if let Some(win) = windows.get_mut(scene) {
        win.z = z;
        win.collapsed = false;
    }
    windows.active = Some(scene);
    if !windows.warm.contains(&scene) {
        windows.warm.push(scene);
    }
    // Focusing the window that is already active must not queue a same-state
    // transition: re-entering the scene respawns the whole app (including the
    // button that was just pressed), and the chrome's press-to-focus path runs
    // on every click in a window body, alongside the app's own picking.
    next.set_if_different(scene);
}

/// Spawn a window's chrome tree when a window opens; despawn it when the
/// window closes.
fn wm_spawn(
    mut commands: Commands,
    windows: Res<Windows>,
    kit: Res<Kit>,
    images: Res<ViewImages>,
    roots: Query<(Entity, &WinRoot)>,
) {
    for (entity, root) in &roots {
        if windows.get(root.0).is_none() {
            commands.entity(entity).despawn();
        }
    }
    for win in &windows.open {
        if roots.iter().any(|(_, root)| root.0 == win.scene) {
            continue;
        }
        let scene = win.scene;
        let index = Scene::ALL.iter().position(|s| *s == scene).unwrap_or(0) + 1;
        let shot = images.get(scene).cloned();
        commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(win.x),
                    top: px(win.y),
                    width: px(win.width),
                    height: px(win.height),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(kit::FACE),
                BorderColor::all(kit::INK),
                GlobalZIndex(10 + win.z as i32),
                WinRoot(scene),
                Chrome,
                Pickable::IGNORE,
            ))
            .with_children(|root| {
                // Title bar: stripes, three boxes, title; focus + drag.
                root.spawn((
                    Node {
                        width: percent(100),
                        height: px(kit::TITLE_H),
                        flex_shrink: 0.0,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(kit::FACE),
                    WinTitleBar,
                    Hit(scene),
                    Pickable::default(),
                ))
                .observe(press_window)
                .observe(begin_drag)
                .observe(drag_window)
                .observe(end_drag)
                .with_children(|bar| {
                    for row in (1..kit::TITLE_H as i32).step_by(2) {
                        bar.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0),
                                top: px(row as f32),
                                width: percent(100),
                                height: px(1),
                                ..default()
                            },
                            BackgroundColor(kit::LIGHT),
                            WinStripe(scene),
                            Pickable::IGNORE,
                        ));
                    }
                    for (kind, left, right) in [
                        (BoxKind::Close, Some(3.0), None),
                        (BoxKind::Collapse, None, Some(19.0)),
                        (BoxKind::Zoom, None, Some(3.0)),
                    ] {
                        bar.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: left.map(px).unwrap_or(Val::Auto),
                                right: right.map(px).unwrap_or(Val::Auto),
                                top: px(2.0),
                                width: px(kit::BOX),
                                height: px(kit::BOX),
                                border: UiRect::all(px(1)),
                                ..default()
                            },
                            BackgroundColor(kit::PAPER),
                            BorderColor::all(kit::INK),
                            WinBox(scene, kind),
                            Hit(scene),
                            Pickable::default(),
                        ))
                        .observe(press_window)
                        .observe(click_box);
                    }
                    bar.spawn((
                        palette::label(&kit.bold, 12.0, kit::INK, scene.title()),
                        WinTitleText(scene),
                        Pickable::IGNORE,
                    ));
                });

                // Body: a clipped viewport crop. The scene's view image is
                // desktop-sized and shifted so the window's content rect lies
                // inside this box; a placeholder shows until the scene has
                // rendered once.
                root.spawn((
                    Node {
                        width: percent(100),
                        flex_grow: 1.0,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(kit::PAPER),
                    WinBody(scene),
                    Hit(scene),
                    Pickable::default(),
                ))
                .observe(press_window)
                .with_children(|body| {
                    body.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            top: px(0),
                            width: percent(100),
                            height: percent(100),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            row_gap: px(6),
                            ..default()
                        },
                        Visibility::Hidden,
                        Pickable::IGNORE,
                    ))
                    .with_children(|placeholder| {
                        placeholder.spawn((
                            palette::label(&kit.bold, 22.0, kit::INK, scene.title()),
                            WinPlaceholder(scene),
                            Pickable::IGNORE,
                        ));
                        placeholder.spawn((
                            palette::label(
                                &kit.mono,
                                11.0,
                                kit::SHADE,
                                &format!("#{index} {}", scene.name()),
                            ),
                            WinPlaceholder(scene),
                            Pickable::IGNORE,
                        ));
                    });
                    if let Some(shot) = shot {
                        body.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(-(win.x + 1.0)),
                                top: px(-(win.y + 1.0 + kit::TITLE_H)),
                                width: px(DESKTOP.0),
                                height: px(DESKTOP.1),
                                ..default()
                            },
                            ImageNode::new(shot),
                            WinShot(scene),
                            Pickable::IGNORE,
                        ));
                    }
                });

                // Resize handles along the frame: N / S / E / W edges and the
                // two bottom corners (the top edge is the 2 px above the title
                // bar, clear of the box controls). Each carries a resize
                // cursor and the drag observers; the drag itself goes through
                // `WmActs` (Move + Resize) like every other window change.
                for (kind, left, right, top, bottom, width, height, cursor) in [
                    (
                        EdgeKind::N,
                        Some(0.0),
                        Some(0.0),
                        Some(0.0),
                        None,
                        None,
                        Some(2.0),
                        SystemCursorIcon::NsResize,
                    ),
                    (
                        EdgeKind::S,
                        Some(10.0),
                        Some(10.0),
                        None,
                        Some(0.0),
                        None,
                        Some(5.0),
                        SystemCursorIcon::NsResize,
                    ),
                    (
                        EdgeKind::E,
                        None,
                        Some(0.0),
                        Some(2.0),
                        Some(10.0),
                        Some(5.0),
                        None,
                        SystemCursorIcon::EwResize,
                    ),
                    (
                        EdgeKind::W,
                        Some(0.0),
                        None,
                        Some(2.0),
                        Some(10.0),
                        Some(5.0),
                        None,
                        SystemCursorIcon::EwResize,
                    ),
                    (
                        EdgeKind::Sw,
                        Some(0.0),
                        None,
                        None,
                        Some(0.0),
                        Some(10.0),
                        Some(10.0),
                        SystemCursorIcon::NeswResize,
                    ),
                    (
                        EdgeKind::Se,
                        None,
                        Some(0.0),
                        None,
                        Some(0.0),
                        Some(10.0),
                        Some(10.0),
                        SystemCursorIcon::NwseResize,
                    ),
                ] {
                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: left.map(px).unwrap_or(Val::Auto),
                            right: right.map(px).unwrap_or(Val::Auto),
                            top: top.map(px).unwrap_or(Val::Auto),
                            bottom: bottom.map(px).unwrap_or(Val::Auto),
                            width: width.map(px).unwrap_or(Val::Auto),
                            height: height.map(px).unwrap_or(Val::Auto),
                            ..default()
                        },
                        Edge(scene, kind),
                        Hit(scene),
                        EntityCursor::System(cursor),
                        Pickable::default(),
                    ))
                    .observe(press_window)
                    .observe(begin_edge_drag)
                    .observe(drag_edge)
                    .observe(end_edge_drag);
                }
            });
    }
}

/// Move the chrome to match [`Windows`]: rect, z-order, collapsed state, the
/// active-window styling, and which of the crop / placeholder shows.
#[allow(clippy::type_complexity)]
fn wm_place(
    windows: Res<Windows>,
    mut roots: Query<(&WinRoot, &mut Node, &mut GlobalZIndex), Without<WinShot>>,
    mut vis: Query<(
        &mut Visibility,
        Option<&WinBody>,
        Option<&WinStripe>,
        Option<&WinPlaceholder>,
        Option<&WinShot>,
        Option<&Edge>,
    )>,
    mut titles: Query<(&WinTitleText, &mut TextColor)>,
    mut shots: Query<(&WinShot, &mut Node), Without<WinRoot>>,
) {
    for (root, mut node, mut z) in &mut roots {
        let Some(win) = windows.get(root.0) else {
            continue;
        };
        node.left = px(win.x);
        node.top = px(win.y);
        node.width = px(win.width);
        node.height = px(if win.collapsed {
            kit::TITLE_H + 2.0
        } else {
            win.height
        });
        let want_z = GlobalZIndex(10 + win.z as i32);
        if *z != want_z {
            *z = want_z;
        }
    }
    let active = windows.active;
    for (mut visibility, body, stripe, placeholder, shot, edge) in &mut vis {
        let want = if let Some(body) = body {
            if windows.get(body.0).is_some_and(|w| w.collapsed) {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            }
        } else if let Some(stripe) = stripe {
            if Some(stripe.0) == active {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            }
        } else if let Some(placeholder) = placeholder {
            let warm = windows.warm.contains(&placeholder.0);
            if warm {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            }
        } else if let Some(shot) = shot {
            let warm = windows.warm.contains(&shot.0);
            if warm {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            }
        } else if let Some(edge) = edge {
            if windows.get(edge.0).is_some_and(|w| w.collapsed) {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            }
        } else {
            continue;
        };
        if *visibility != want {
            *visibility = want;
        }
    }
    for (shot, mut node) in &mut shots {
        if let Some(win) = windows.get(shot.0) {
            let left = -(win.x + 1.0);
            let top = -(win.y + 1.0 + kit::TITLE_H);
            if node.left != px(left) {
                node.left = px(left);
            }
            if node.top != px(top) {
                node.top = px(top);
            }
        }
    }
    for (title, mut color) in &mut titles {
        let want = if Some(title.0) == active {
            kit::INK
        } else {
            kit::SHADE
        };
        if color.0 != want {
            color.0 = want;
        }
    }
}

/// Aim the screen camera and the active scene's camera, and the UI trees:
/// the chrome camera renders the desktop; the active scene's camera renders
/// into its scene view image with a native Bevy sub-viewport equal to the
/// active window's content rect, and the scene's root UI nodes target that
/// camera while chrome roots target the screen camera.
#[allow(clippy::type_complexity)]
fn wm_attach(
    windows: Res<Windows>,
    images: Res<ViewImages>,
    mut commands: Commands,
    mut cameras: Query<(Entity, &mut Camera, &mut RenderTarget, Has<ChromeCamera>)>,
    chrome_roots: Query<
        (Entity, Option<&UiTargetCamera>),
        (With<Node>, Without<ChildOf>, With<Chrome>),
    >,
    scene_roots: Query<
        (Entity, Option<&UiTargetCamera>),
        (With<Node>, Without<ChildOf>, Without<Chrome>),
    >,
) {
    let scale = images.scale.max(1.0);
    let mut chrome_cam = None;
    let mut scene_cam = None;
    for (entity, _, _, chrome) in cameras.iter() {
        if chrome {
            chrome_cam = Some(entity);
        } else if scene_cam.is_none() {
            scene_cam = Some(entity);
        }
    }

    let active = windows.active.and_then(|scene| {
        let win = windows.get(scene)?;
        if win.collapsed {
            return None;
        }
        let handle = images.get(scene)?.clone();
        Some((scene, content_rect(win), handle))
    });

    for (entity, mut camera, mut target, chrome) in &mut cameras {
        if chrome {
            camera.clear_color = ClearColorConfig::Custom(kit::DESKTOP);
            camera.output_mode = CameraOutputMode::Write {
                blend_state: None,
                clear_color: ClearColorConfig::Custom(kit::DESKTOP),
            };
            camera.is_active = true;
        } else {
            match &active {
                Some((_, (x, y, width, height), handle)) => {
                    let want = RenderTarget::Image(ImageRenderTarget {
                        handle: handle.clone(),
                        scale_factor: scale,
                    });
                    let already = matches!(
                        &*target,
                        RenderTarget::Image(image)
                            if image.handle == *handle && image.scale_factor == scale
                    );
                    if !already {
                        *target = want;
                    }
                    // Clamp the viewport to the view image (the window may hang
                    // off the desktop edge; a scissor outside the target is a
                    // wgpu validation error that kills the app).
                    let image_w = (DESKTOP.0 * scale).round().max(1.0) as u32;
                    let image_h = (DESKTOP.1 * scale).round().max(1.0) as u32;
                    let px_pos = ((x * scale).round().max(0.0) as u32).min(image_w - 1);
                    let py_pos = ((y * scale).round().max(0.0) as u32).min(image_h - 1);
                    let px_size = ((width * scale).round().max(1.0) as u32)
                        .min(image_w.saturating_sub(px_pos))
                        .max(1);
                    let py_size = ((height * scale).round().max(1.0) as u32)
                        .min(image_h.saturating_sub(py_pos))
                        .max(1);
                    camera.viewport = Some(Viewport {
                        physical_position: UVec2::new(px_pos, py_pos),
                        physical_size: UVec2::new(px_size, py_size),
                        depth: 0.0..1.0,
                    });
                    camera.order = 0;
                    camera.clear_color = ClearColorConfig::Default;
                    camera.output_mode = CameraOutputMode::Write {
                        blend_state: None,
                        clear_color: ClearColorConfig::Default,
                    };
                    camera.is_active = true;
                }
                None => {
                    camera.viewport = None;
                    camera.is_active = false;
                }
            }
        }
        let _ = entity;
    }

    if let Some(chrome_cam) = chrome_cam {
        for (entity, target) in &chrome_roots {
            if target.map(|t| t.0) != Some(chrome_cam) {
                commands.entity(entity).insert(UiTargetCamera(chrome_cam));
            }
        }
    }
    if let Some(scene_cam) = scene_cam {
        for (entity, target) in &scene_roots {
            if target.map(|t| t.0) != Some(scene_cam) {
                commands.entity(entity).insert(UiTargetCamera(scene_cam));
            }
        }
    }
}

/// Mirrored scene-pointer inputs for this frame (a reader and a writer of the
/// same message type can't share a system, so staging is split in two).
#[derive(Resource, Default)]
struct PointerStage(Vec<PointerInput>);

/// Mirror the mouse's `PointerInput` onto the scene pointer, targeting the
/// active scene's view image so UI picking serves the active scene's UI
/// (its camera renders to that image; Bevy UI picking only serves pointers
/// whose target matches the camera's target). Positions are the window's
/// logical coordinates; the image's scale factor matches the window's, so
/// the viewport math in the picking backend lands exactly as it would on a
/// window.
fn wm_pointer_stage(
    windows: Res<Windows>,
    images: Res<ViewImages>,
    mut reader: MessageReader<PointerInput>,
    mut stage: ResMut<PointerStage>,
) {
    stage.0.clear();
    let target = windows
        .active
        .and_then(|scene| images.get(scene).cloned())
        .and_then(|handle| {
            RenderTarget::Image(ImageRenderTarget {
                handle,
                scale_factor: images.scale,
            })
            .normalize(None)
        });
    // The active content area inset by the resize-handle thickness: a mouse
    // press on a window edge/corner belongs to the chrome's resize handle,
    // not to the scene UI underneath it.
    let inner = windows
        .active
        .and_then(|scene| windows.get(scene))
        .filter(|win| !win.collapsed)
        .map(content_rect)
        .map(|(x, y, w, h)| (x + 5.0, y, (w - 10.0).max(0.0), (h - 5.0).max(0.0)));
    let id = scene_pointer_id();
    for input in reader.read() {
        if input.pointer_id != PointerId::Mouse {
            continue;
        }
        let Some(target) = target.clone() else {
            continue;
        };
        let Some((x, y, w, h)) = inner else {
            continue;
        };
        let pos = input.location.position;
        if pos.x < x || pos.x > x + w || pos.y < y || pos.y > y + h {
            continue;
        }
        let location = Location {
            target,
            position: pos,
        };
        stage.0.push(PointerInput::new(id, location, input.action));
    }
}

fn wm_pointer_emit(mut stage: ResMut<PointerStage>, mut writer: MessageWriter<PointerInput>) {
    for input in stage.0.drain(..) {
        writer.write(input);
    }
}

/// Clicking any part of a window focuses it.
fn press_window(press: On<PointerPress>, hits: Query<&Hit>, mut acts: ResMut<WmActs>) {
    if press.button != PointerButton::Primary {
        return;
    }
    if let Ok(hit) = hits.get(press.event_target()) {
        acts.queue.push(WmAct::Focus(hit.0));
    }
}

/// Start dragging a window by its title bar.
fn begin_drag(
    mut start: On<PointerDragStart>,
    titles: Query<&Hit, With<WinTitleBar>>,
    windows: Res<Windows>,
    mut commands: Commands,
) {
    if start.button != PointerButton::Primary {
        return;
    }
    if let Ok(hit) = titles.get(start.event_target())
        && let Some(win) = windows.get(hit.0)
    {
        commands
            .entity(start.event_target())
            .insert(DragAnchor(Vec2::new(win.x, win.y)));
    }
    start.propagate(false);
}

/// Drag the window with the title bar.
fn drag_window(
    mut drag: On<PointerDrag>,
    anchors: Query<(&Hit, &DragAnchor)>,
    mut acts: ResMut<WmActs>,
) {
    if drag.button != PointerButton::Primary {
        return;
    }
    if let Ok((hit, anchor)) = anchors.get(drag.event_target()) {
        let at = anchor.0 + drag.distance;
        acts.queue.push(WmAct::Move(hit.0, at.x, at.y));
    }
    drag.propagate(false);
}

/// End the title-bar drag.
fn end_drag(
    mut end: On<PointerDragEnd>,
    anchors: Query<(), With<DragAnchor>>,
    mut commands: Commands,
) {
    if anchors.contains(end.event_target()) {
        commands.entity(end.event_target()).remove::<DragAnchor>();
    }
    end.propagate(false);
}

/// A click on one of the window's boxes: close, collapse or zoom.
fn click_box(mut click: On<PointerClick>, boxes: Query<&WinBox>, mut acts: ResMut<WmActs>) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Ok(hit) = boxes.get(click.event_target()) {
        acts.queue.push(match hit.1 {
            BoxKind::Close => WmAct::Close(hit.0),
            BoxKind::Collapse => WmAct::ToggleCollapse(hit.0),
            BoxKind::Zoom => WmAct::ToggleZoom(hit.0),
        });
    }
    click.propagate(false);
}

/// Start an edge drag: remember the window's rect and which edge.
fn begin_edge_drag(
    mut start: On<PointerDragStart>,
    edges: Query<&Edge>,
    windows: Res<Windows>,
    mut commands: Commands,
) {
    if start.button != PointerButton::Primary {
        return;
    }
    if let Ok(Edge(scene, kind)) = edges.get(start.event_target())
        && let Some(win) = windows.get(*scene)
    {
        commands.entity(start.event_target()).insert(EdgeDrag {
            scene: *scene,
            kind: *kind,
            x: win.x,
            y: win.y,
            w: win.width,
            h: win.height,
        });
    }
    start.propagate(false);
}

/// Drag an edge / corner: the new rect goes through `WmActs` as a `Move` (for
/// the W/N edges, which shift the origin) and a `Resize` — the same queue
/// every other window change uses.
fn drag_edge(mut drag: On<PointerDrag>, drags: Query<&EdgeDrag>, mut acts: ResMut<WmActs>) {
    if drag.button != PointerButton::Primary {
        return;
    }
    if let Ok(edge) = drags.get(drag.event_target()) {
        let base = (edge.x, edge.y, edge.w, edge.h);
        let (x, y, w, h) = resized_rect(base, edge.kind, drag.distance);
        if x != base.0 || y != base.1 {
            acts.queue.push(WmAct::Move(edge.scene, x, y));
        }
        if w != base.2 || h != base.3 {
            acts.queue.push(WmAct::Resize(edge.scene, w, h));
        }
    }
    drag.propagate(false);
}

/// End the edge drag.
fn end_edge_drag(
    mut end: On<PointerDragEnd>,
    drags: Query<(), With<EdgeDrag>>,
    mut commands: Commands,
) {
    if drags.contains(end.event_target()) {
        commands.entity(end.event_target()).remove::<EdgeDrag>();
    }
    end.propagate(false);
}

// -- headless edge-drag probe (`--edge-probe`) -------------------------------

/// `--edge-probe`: drives the real pointer pipeline headlessly with synthetic
/// `PointerInput` messages — the mouse pointer's messages are mirrored by
/// `wm_pointer_stage`, so this is the same path a human drag takes. It drags
/// the classic window's title bar and every edge/corner handle, checks the
/// `Windows` rect after each drag against `resized_rect` / `moved_rect`, and
/// prints `edge-probe … OK` lines plus `EDGE_OK` or `EDGE_FAIL`, then exits.
pub struct EdgeProbePlugin;

impl Plugin for EdgeProbePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EdgeProbe::new())
            .add_systems(Update, edge_probe_run);
    }
}

/// `--portal-probe` (with `--headless`): clicks the desktop's Hyperspace
/// portal in the menu bar, checks the app's real window opened, then clicks
/// the MUSIC BENCH portal card inside the world and checks Music opened.
/// This drives the same synthetic `PointerInput` → picking → `Portal`
/// observer → `WmActs` path a human click takes.
pub struct PortalProbePlugin;

impl Plugin for PortalProbePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, portal_probe_run);
    }
}

fn portal_probe_run(
    mut writer: MessageWriter<PointerInput>,
    windows: Res<Windows>,
    headless: Option<Res<crate::headless::Headless>>,
    mut phase: Local<u8>,
    mut wait: Local<u32>,
    mut frames: Local<u32>,
    mut menu_ok: Local<bool>,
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
        println!("portal-probe: needs --headless");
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
    let emit = |writer: &mut MessageWriter<PointerInput>, position: Vec2, action| {
        writer.write(PointerInput::new(
            PointerId::Mouse,
            Location {
                target: target.clone(),
                position,
            },
            action,
        ));
    };
    let menu_portal = Vec2::new(320.0, 9.0);
    let music_card = Vec2::new(343.0, 627.0);
    if *wait > 0 {
        *wait -= 1;
        return;
    }
    match *phase {
        1 => {
            emit(
                &mut writer,
                menu_portal,
                PointerAction::Move {
                    delta: Vec2::new(0.001, 0.0),
                },
            );
            *wait = 3;
            *phase = 2;
        }
        2 => {
            emit(
                &mut writer,
                menu_portal,
                PointerAction::Press(PointerButton::Primary),
            );
            *wait = 3;
            *phase = 3;
        }
        3 => {
            emit(
                &mut writer,
                menu_portal,
                PointerAction::Release(PointerButton::Primary),
            );
            *wait = 18;
            *phase = 4;
        }
        4 => {
            let opened = windows.get(Scene::Hyperspace).is_some()
                && windows.active == Some(Scene::Hyperspace);
            *menu_ok = opened;
            println!(
                "portal-probe menu Hyperspace: {}",
                if opened { "OK" } else { "FAIL" }
            );
            if !opened {
                println!("PORTAL_FAIL");
                exit.write(AppExit::error());
                *phase = 99;
                return;
            }
            *phase = 5;
        }
        5 => {
            // The Hyperspace window is at its default rect (200,70,892,632):
            // first portal card (MUSIC BENCH) centres at desktop (343,627).
            emit(
                &mut writer,
                music_card,
                PointerAction::Move {
                    delta: Vec2::new(0.001, 0.0),
                },
            );
            *wait = 3;
            *phase = 6;
        }
        6 => {
            emit(
                &mut writer,
                music_card,
                PointerAction::Press(PointerButton::Primary),
            );
            *wait = 3;
            *phase = 7;
        }
        7 => {
            emit(
                &mut writer,
                music_card,
                PointerAction::Release(PointerButton::Primary),
            );
            *wait = 30;
            *phase = 8;
        }
        8 => {
            let opened =
                windows.get(Scene::Music).is_some() && windows.active == Some(Scene::Music);
            println!(
                "portal-probe card Hyperspace → Music: {}",
                if opened { "OK" } else { "FAIL" }
            );
            if opened && *menu_ok {
                println!("PORTAL_OK");
                exit.write(AppExit::Success);
            } else {
                println!("PORTAL_FAIL");
                exit.write(AppExit::error());
            }
            *phase = 99;
        }
        _ => {}
    }
}

#[derive(Clone)]
struct ProbeCase {
    label: &'static str,
    edge: Option<EdgeKind>,
    delta: Vec2,
}

#[derive(Resource)]
struct EdgeProbe {
    wait: u32,
    case: usize,
    stage: u32,
    frames_in_stage: u32,
    base: Option<(f32, f32, f32, f32)>,
    anchor: Vec2,
    from: Vec2,
    failures: usize,
    passed: usize,
    cases: Vec<ProbeCase>,
    finished: bool,
}

impl EdgeProbe {
    fn new() -> Self {
        Self {
            wait: 0,
            case: 0,
            stage: 0,
            frames_in_stage: 0,
            base: None,
            anchor: Vec2::ZERO,
            from: Vec2::ZERO,
            failures: 0,
            passed: 0,
            finished: false,
            cases: vec![
                ProbeCase {
                    label: "E edge",
                    edge: Some(EdgeKind::E),
                    delta: Vec2::new(-300.0, 0.0),
                },
                ProbeCase {
                    label: "S edge",
                    edge: Some(EdgeKind::S),
                    delta: Vec2::new(0.0, -200.0),
                },
                ProbeCase {
                    label: "SE corner",
                    edge: Some(EdgeKind::Se),
                    delta: Vec2::new(-140.0, -90.0),
                },
                ProbeCase {
                    label: "W edge",
                    edge: Some(EdgeKind::W),
                    delta: Vec2::new(40.0, 0.0),
                },
                ProbeCase {
                    label: "N edge",
                    edge: Some(EdgeKind::N),
                    delta: Vec2::new(0.0, 30.0),
                },
                ProbeCase {
                    label: "SW corner",
                    edge: Some(EdgeKind::Sw),
                    delta: Vec2::new(30.0, 60.0),
                },
                ProbeCase {
                    label: "title drag",
                    edge: None,
                    delta: Vec2::new(40.0, 30.0),
                },
            ],
        }
    }
}

/// Where on the desktop the drag for `kind` starts (inside that handle).
fn probe_anchor(base: (f32, f32, f32, f32), kind: Option<EdgeKind>) -> Vec2 {
    let (x, y, w, h) = base;
    match kind {
        None => Vec2::new(x + w * 0.5, y + 1.0 + kit::TITLE_H * 0.5),
        Some(EdgeKind::N) => Vec2::new(x + w * 0.5, y + 2.0),
        Some(EdgeKind::S) => Vec2::new(x + w * 0.5, y + h - 3.5),
        Some(EdgeKind::E) => Vec2::new(
            x + w - 3.5,
            y + 1.0 + kit::TITLE_H + (h - 2.0 - kit::TITLE_H) * 0.5,
        ),
        Some(EdgeKind::W) => Vec2::new(
            x + 3.5,
            y + 1.0 + kit::TITLE_H + (h - 2.0 - kit::TITLE_H) * 0.5,
        ),
        Some(EdgeKind::Sw) => Vec2::new(x + 5.0, y + h - 7.0),
        Some(EdgeKind::Se) => Vec2::new(x + w - 5.0, y + h - 7.0),
    }
}

#[allow(clippy::too_many_arguments)]
fn edge_probe_run(
    mut probe: ResMut<EdgeProbe>,
    mut writer: MessageWriter<PointerInput>,
    windows: Res<Windows>,
    headless: Option<Res<crate::headless::Headless>>,
    mut exit: MessageWriter<AppExit>,
) {
    if probe.finished {
        return;
    }
    if probe.wait < 40 {
        probe.wait += 1;
        return;
    }
    let Some(headless) = headless else {
        println!("edge-probe: needs --headless");
        probe.finished = true;
        exit.write(AppExit::error());
        return;
    };
    let Some(target) = RenderTarget::Image(ImageRenderTarget {
        handle: headless.image.clone(),
        scale_factor: 1.0,
    })
    .normalize(None) else {
        return;
    };
    const SETTLE: u32 = 14;
    const STAGE_FRAMES: u32 = 2;

    // Begin a case: capture the base rect and anchor, then emit hover.
    if probe.base.is_none() {
        let Some(win) = windows.get(Scene::Classic) else {
            return;
        };
        let base = (win.x, win.y, win.width, win.height);
        let case = probe.cases[probe.case].clone();
        let anchor = probe_anchor(base, case.edge);
        probe.base = Some(base);
        probe.anchor = anchor;
        probe.from = anchor;
        probe.stage = 0;
        probe.frames_in_stage = 0;
    }

    let case = probe.cases[probe.case].clone();
    let base = probe.base.unwrap_or_default();
    let emit = probe.frames_in_stage == 0;
    if emit {
        let (position, action) = match probe.stage {
            0 => (
                probe.anchor,
                PointerAction::Move {
                    delta: Vec2::new(0.001, 0.0),
                },
            ),
            1 => (probe.anchor, PointerAction::Press(PointerButton::Primary)),
            2 | 3 => {
                let step = case.delta / 2.0;
                probe.from += step;
                (probe.from, PointerAction::Move { delta: step })
            }
            4 => (probe.from, PointerAction::Release(PointerButton::Primary)),
            _ => (probe.from, PointerAction::Move { delta: Vec2::ZERO }),
        };
        if probe.stage <= 4 {
            let location = Location { target, position };
            writer.write(PointerInput::new(PointerId::Mouse, location, action));
        }
    }
    probe.frames_in_stage += 1;
    if probe.stage < 5 {
        if probe.frames_in_stage >= STAGE_FRAMES {
            probe.stage += 1;
            probe.frames_in_stage = 0;
        }
        return;
    }
    if probe.frames_in_stage < SETTLE {
        return;
    }

    // Settled: compare the window rect against the expected one.
    let Some(win) = windows.get(Scene::Classic) else {
        return;
    };
    let got = (win.x, win.y, win.width, win.height);
    let want = match case.edge {
        None => moved_rect(base, case.delta),
        Some(kind) => resized_rect(base, kind, case.delta),
    };
    let close = |a: f32, b: f32| (a - b).abs() < 0.75;
    let ok = close(got.0, want.0)
        && close(got.1, want.1)
        && close(got.2, want.2)
        && close(got.3, want.3);
    println!(
        "edge-probe {:<10} got ({:.0},{:.0},{:.0},{:.0}) want ({:.0},{:.0},{:.0},{:.0}) {}",
        case.label,
        got.0,
        got.1,
        got.2,
        got.3,
        want.0,
        want.1,
        want.2,
        want.3,
        if ok { "OK" } else { "FAIL" }
    );
    if ok {
        probe.passed += 1;
    } else {
        probe.failures += 1;
    }
    probe.case += 1;
    probe.base = None;
    probe.stage = 0;
    probe.frames_in_stage = 0;
    if probe.case >= probe.cases.len() {
        probe.finished = true;
        if probe.failures == 0 {
            println!(
                "edge-probe {} / {} cases passed",
                probe.passed,
                probe.cases.len()
            );
            println!("EDGE_OK");
            exit.write(AppExit::Success);
        } else {
            println!(
                "edge-probe {} / {} cases passed",
                probe.passed,
                probe.cases.len()
            );
            println!("EDGE_FAIL");
            exit.write(AppExit::error());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    #[derive(Component)]
    struct Entered;

    fn win(scene: Scene) -> Win {
        let (x, y, width, height) = default_rect(scene);
        Win {
            scene,
            x,
            y,
            width,
            height,
            collapsed: false,
            zoomed: false,
            saved: (x, y, width, height),
            z: 1,
        }
    }

    /// Clicking inside a focused window must not re-enter its scene: the
    /// chrome's press-to-focus and the app's own picking both see one click,
    /// and a same-state transition would despawn the app's UI mid-click.
    #[test]
    fn focusing_the_active_window_does_not_reenter_the_scene() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<Scene>()
            .init_resource::<Windows>()
            .init_resource::<WmActs>()
            .add_systems(Update, wm_apply)
            .add_systems(OnEnter(Scene::Classic), |mut commands: Commands| {
                commands.spawn(Entered);
            });
        app.world_mut()
            .resource_mut::<Windows>()
            .open
            .extend([win(Scene::Classic), win(Scene::Music)]);
        app.world_mut().resource_mut::<Windows>().active = Some(Scene::Classic);
        let entered = |app: &mut App| {
            app.world_mut()
                .query::<&Entered>()
                .iter(app.world())
                .count()
        };

        // Settle the initial state; Classic is the default and active.
        app.update();
        app.update();
        let initial = entered(&mut app);
        assert_eq!(
            *app.world().resource::<State<Scene>>().get(),
            Scene::Classic
        );

        // A press on the active window's body focuses it; it must be a no-op.
        app.world_mut()
            .resource_mut::<WmActs>()
            .queue
            .push(WmAct::Focus(Scene::Classic));
        app.update();
        app.update();
        assert_eq!(
            entered(&mut app),
            initial,
            "focusing the active window respawned its scene"
        );
        assert_eq!(
            *app.world().resource::<State<Scene>>().get(),
            Scene::Classic
        );

        // Focusing another open window still switches the scene.
        app.world_mut()
            .resource_mut::<WmActs>()
            .queue
            .push(WmAct::Focus(Scene::Music));
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<State<Scene>>().get(), Scene::Music);
    }
}
