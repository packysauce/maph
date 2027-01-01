//! Scenes: the worlds one window can show.
//!
//! The workbench is one Bevy app. A **scene** is a world: its own camera,
//! meshes, shaders, UI and clock, installed as a `Plugin` that gates all
//! its systems on `in_state(Scene::…)` and builds its entities in
//! `OnEnter(Scene::…)`. The app itself owns only what outlives a switch:
//! the window, the asset server, the glow, and this bar.
//!
//! Switching: digit keys `1..9` and `0` pick an app directly, `Tab` cycles;
//! `--scene <name>` picks the starting one. On exit of any scene every
//! root entity that is not [`Chrome`] (and not the window) is despawned,
//! so a scene's `OnEnter` always starts from an empty stage: there is no
//! per-scene teardown to write.
//!
//! Adding a scene: a variant here, `name`/`title`, a module that exports a
//! `Plugin`, and one `add_plugins` line in `main.rs`.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::ui_render::prelude::MaterialNode;
use bevy::window::Monitor;

use crate::skin::SkinMaterial;
use crate::skin::material::SkinNode;
use crate::skin::node_rect;

/// Which scene the window is showing.
#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Reflect)]
pub enum Scene {
    Donut,
    Nca,
    Graph,
    Glyphs,
    Play,
    Em,
    Em3,
    Standard,
    #[default]
    Classic,
    Music,
    Hyperspace,
}

impl Scene {
    /// Every scene, in digit-key order.
    pub const ALL: [Scene; 11] = [
        Scene::Donut,
        Scene::Nca,
        Scene::Graph,
        Scene::Glyphs,
        Scene::Play,
        Scene::Em,
        Scene::Em3,
        Scene::Standard,
        Scene::Classic,
        Scene::Music,
        Scene::Hyperspace,
    ];

    /// The digit that picks the app (`1..9`, `0` for music; `H` labels
    /// Hyperspace, which opens from the taskbar, the classic launcher or a
    /// portal).
    pub fn key(self) -> char {
        match self {
            Scene::Donut => '1',
            Scene::Nca => '2',
            Scene::Graph => '3',
            Scene::Glyphs => '4',
            Scene::Play => '5',
            Scene::Em => '6',
            Scene::Em3 => '7',
            Scene::Standard => '8',
            Scene::Classic => '9',
            Scene::Music => '0',
            Scene::Hyperspace => 'H',
        }
    }

    /// The name on the bar and on `--scene`.
    pub fn name(self) -> &'static str {
        match self {
            Scene::Donut => "donut",
            Scene::Nca => "nca",
            Scene::Graph => "graph",
            Scene::Glyphs => "glyphs",
            Scene::Play => "play",
            Scene::Em => "em",
            Scene::Em3 => "em3",
            Scene::Standard => "standard",
            Scene::Classic => "classic",
            Scene::Music => "music",
            Scene::Hyperspace => "hyperspace",
        }
    }

    /// The window title for the scene.
    pub fn title(self) -> &'static str {
        match self {
            Scene::Donut => "workbench · donut PC",
            Scene::Nca => "NCA · f32 compute",
            Scene::Graph => "node graph",
            Scene::Glyphs => "abc.flow",
            Scene::Play => "play · the piece",
            Scene::Em => "electromagnetic field · 2d",
            Scene::Em3 => "electromagnetic field · 3d",
            Scene::Standard => "the standard model",
            Scene::Classic => "back to classic",
            Scene::Music => "cyclotomic music bench",
            Scene::Hyperspace => "hyperspace",
        }
    }

    /// `--scene` lookup.
    pub fn from_name(name: &str) -> Option<Scene> {
        Scene::ALL.iter().copied().find(|s| s.name() == name)
    }
}

/// Entities the app owns across scene switches (the bar). Everything else
/// at the root belongs to the scene and is despawned on exit.
#[derive(Component)]
pub struct Chrome;

/// App furniture: everything that existed before any scene entered (the
/// window and its monitor, plugin-installed observers, the remote
/// protocol's registry, the picking pointer, …). Written once by
/// [`mark_furniture`] in the startup `StateTransition` schedule;
/// [`clear_scene`] never touches it.
#[derive(Component)]
pub struct Persistent;

/// Stamp every entity that exists before the first scene's `OnEnter` as
/// [`Persistent`].
///
/// This runs inside the startup-state `StateTransition` schedule, ordered
/// before `EnterSchedules`: Bevy places that schedule *before* `PreStartup`
/// (it is where the initial state's `OnEnter` runs), so a `PostStartup`
/// stamp would already include the first scene's entities — which then
/// survive every later switch. `Local<bool>` makes it one-shot; the
/// schedule also runs after `PreUpdate` each frame.
fn mark_furniture(mut commands: Commands, all: Query<Entity>, mut done: Local<bool>) {
    if *done {
        return;
    }
    *done = true;
    for e in &all {
        commands.entity(e).insert(Persistent);
    }
}

/// The scene the app is showing, mirrored into the render world each
/// frame so render-frame systems can stand down while their scene is not
/// active (a scene's GPU pipelines and buffers outlive a switch; its
/// dispatch must not keep running behind the window).
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default, Reflect, ExtractResource)]
#[extract_app(RenderApp)]
pub struct ActiveScene(pub Scene);

fn set_active(scene: Res<State<Scene>>, mut active: ResMut<ActiveScene>) {
    active.0 = *scene.get();
}

/// The scene bar: one classic-Mac tab per scene, bottom right. Digits pick,
/// `Tab` cycles, the active tab is the light (selected) one; the bar steps
/// aside in Back to Classic, whose layer list is the same navigation.
pub struct SceneBarPlugin;

impl Plugin for SceneBarPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ActiveScene(Scene::default()))
            .add_plugins(ExtractResourcePlugin::<ActiveScene>::default())
            .add_systems(
                bevy::state::state::StateTransition,
                mark_furniture.before(bevy::state::state::StateTransitionSystems::EnterSchedules),
            )
            .add_systems(Startup, (spawn_bar, paint_bar).chain())
            .add_systems(Update, (scene_keys, paint_bar));
        for scene in Scene::ALL {
            app.add_systems(OnEnter(scene), set_active);
            app.add_systems(OnExit(scene), clear_scene);
        }
    }
}

/// The bar's root: a `Chrome` row of tabs at the window's bottom right.
#[derive(Component)]
struct SceneBar;

/// A tab in the scene bar, wearing the skin sheet's `tab` shape.
#[derive(Component)]
struct SceneTab(Scene);

const BAR_INK: Color = Color::srgb(0.102, 0.102, 0.102);
const BAR_PAPER: Color = Color::srgb(0.867, 0.867, 0.867);
const BAR_WHITE: Color = Color::srgb(1.0, 1.0, 1.0);

/// The skin sheet's `tab` shape in SVG units (assets/skin/shell.svg).
const TAB_SHAPE: (f32, f32) = (44.0, 18.0);

fn spawn_bar(mut commands: Commands, assets: Res<AssetServer>, current: Res<State<Scene>>) {
    let mono: Handle<Font> = assets.load(bevy::feathers::constants::fonts::MONO);
    // 68×18 visible tabs, 2 px apart: eleven of them sit as the taskbar.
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
            SceneBar,
            Chrome,
        ))
        .with_children(|bar| {
            for scene in Scene::ALL {
                let label = format!("{} {}", scene.key(), scene.name());
                let selected = scene == active;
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
                    SceneTab(scene),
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

/// Clicking a tab opens (or focuses) its scene's window.
fn click_tab(
    mut click: On<PointerClick>,
    tabs: Query<&SceneTab>,
    mut wm: ResMut<crate::wm::WmActs>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Ok(tab) = tabs.get(click.event_target()) {
        wm.queue.push(crate::wm::WmAct::Open(tab.0));
    }
    click.propagate(false);
}

/// Digit keys open a scene's window, `Tab` cycles to the next one.
fn scene_keys(
    keys: Res<ButtonInput<KeyCode>>,
    current: Res<State<Scene>>,
    mut wm: ResMut<crate::wm::WmActs>,
) {
    const DIGITS: [KeyCode; 10] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
        KeyCode::Digit0,
    ];
    for (i, key) in DIGITS.iter().enumerate() {
        if keys.just_pressed(*key) && *current.get() != Scene::ALL[i] {
            wm.queue.push(crate::wm::WmAct::Open(Scene::ALL[i]));
        }
    }
    if keys.just_pressed(KeyCode::Tab) {
        let i = Scene::ALL
            .iter()
            .position(|s| s == current.get())
            .unwrap_or(0);
        wm.queue.push(crate::wm::WmAct::Open(
            Scene::ALL[(i + 1) % Scene::ALL.len()],
        ));
    }
}

/// Paint the bar: the active tab's material turns white (the selected tab of
/// the classic tab strip), the rest stay paper grey. The bar is the desktop's
/// window dock and is always visible.
fn paint_bar(
    current: Res<State<Scene>>,
    tabs: Query<(&SceneTab, &MaterialNode<SkinMaterial>)>,
    mut materials: ResMut<Assets<SkinMaterial>>,
) {
    let scene = *current.get();
    for (tab, handle) in &tabs {
        let want = if tab.0 == scene { BAR_WHITE } else { BAR_PAPER }.to_linear();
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

/// Every root entity that is not app furniture ([`Persistent`]: the
/// window, its monitor, plugin observers, the remote-protocol registry,
/// the picking pointer, a resource-entity value) goes; its children go
/// with it (`despawn` is recursive in Bevy 0.16+). A scene switch
/// therefore starts from an empty stage and needs no teardown of its own.
///
/// Keep the furniture list honest: despawning a plugin's observer — the
/// `Add<Window>` observer that attaches `SyncToRenderWorld`, say — leaves
/// the window alive but stops new scenes from presenting, and despawning
/// the monitor entity closes the window outright ("No windows are open").
/// `Observer` and `PointerId` entities are excluded outright as well:
/// observers exist before the stamp (so are `Persistent`) or ride on their
/// target's `ObservedBy`, and the picking pointer is spawned on first
/// input, long after the stamp.
fn clear_scene(
    mut commands: Commands,
    roots: Query<
        Entity,
        (
            Without<Chrome>,
            Without<Persistent>,
            Without<Window>,
            Without<Monitor>,
            Without<ChildOf>,
            Without<bevy::ecs::resource::IsResource>,
            Without<bevy::ecs::observer::Observer>,
            Without<bevy::picking::pointer::PointerId>,
        ),
    >,
) {
    for e in &roots {
        commands.entity(e).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_music_bench_is_scene_zero() {
        assert_eq!(Scene::ALL.len(), 11);
        assert_eq!(Scene::ALL[8], Scene::Classic);
        assert_eq!(Scene::ALL[9], Scene::Music);
        assert_eq!(Scene::ALL[10], Scene::Hyperspace);
        assert_eq!(Scene::Music.key(), '0');
        assert_eq!(Scene::Music.name(), "music");
        assert_eq!(Scene::from_name("music"), Some(Scene::Music));
        assert_eq!(Scene::from_name("hyperspace"), Some(Scene::Hyperspace));
        assert_eq!(
            Scene::ALL
                .iter()
                .map(|scene| scene.key())
                .collect::<Vec<_>>(),
            vec!['1', '2', '3', '4', '5', '6', '7', '8', '9', '0', 'H']
        );
    }
}
