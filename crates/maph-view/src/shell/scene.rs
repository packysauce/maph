//! Scenes: the worlds one window can show.
//!
//! The workbench is one Bevy app. A **scene** is a world: its own camera,
//! meshes, shaders, UI and clock, installed as a `Plugin` that gates all
//! its systems on `in_state(Scene::…)` and builds its entities in
//! `OnEnter(Scene::…)`. The app itself owns only what outlives a switch:
//! the window, the asset server, the glow, and this bar.
//!
//! Switching: digit keys `1..9` and `0` pick a scene directly, `Tab` cycles;
//! `--scene <name>` picks the starting one. On exit of any scene every
//! root entity that is not [`Chrome`] (and not the window) is despawned,
//! so a scene's `OnEnter` always starts from an empty stage: there is no
//! per-scene teardown to write.
//!
//! Adding a scene: a variant here, `name`/`title`, a module that exports a
//! `Plugin`, and one `add_plugins` line in `main.rs`.

use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::window::{Monitor, PrimaryWindow};

/// Which scene the window is showing.
#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Reflect)]
pub enum Scene {
    #[default]
    Donut,
    Nca,
    Graph,
    Glyphs,
    Play,
    Em,
    Em3,
    Standard,
    Skin,
    Music,
}

impl Scene {
    /// Every scene, in digit-key order.
    pub const ALL: [Scene; 10] = [
        Scene::Donut,
        Scene::Nca,
        Scene::Graph,
        Scene::Glyphs,
        Scene::Play,
        Scene::Em,
        Scene::Em3,
        Scene::Standard,
        Scene::Skin,
        Scene::Music,
    ];

    /// The digit that picks the scene (`1..9`, then `0` for the music bench).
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
            Scene::Skin => '9',
            Scene::Music => '0',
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
            Scene::Skin => "skin",
            Scene::Music => "music",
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
            Scene::Skin => "the skin",
            Scene::Music => "cyclotomic music bench",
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

/// One bar label; the paint system lights the active scene.
#[derive(Component)]
struct SceneLabel(Scene);

/// The bottom-right scene bar: digits pick, `Tab` cycles, the active scene
/// is lit.
pub struct SceneBarPlugin;

impl Plugin for SceneBarPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ActiveScene(Scene::default()))
            .add_plugins(ExtractResourcePlugin::<ActiveScene>::default())
            .add_systems(
                bevy::state::state::StateTransition,
                mark_furniture.before(bevy::state::state::StateTransitionSystems::EnterSchedules),
            )
            .add_systems(Startup, spawn_bar)
            .add_systems(Update, (scene_keys, paint_bar));
        for scene in Scene::ALL {
            app.add_systems(OnEnter(scene), (set_title, set_active));
            app.add_systems(OnExit(scene), clear_scene);
        }
    }
}

fn spawn_bar(mut commands: Commands, assets: Res<AssetServer>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(12),
                bottom: px(8),
                flex_direction: FlexDirection::Row,
                column_gap: px(8),
                ..default()
            },
            Chrome,
        ))
        .with_children(|bar| {
            for scene in &Scene::ALL {
                bar.spawn((
                    Text::new(format!("{}{}", scene.key(), scene.name())),
                    TextFont {
                        font: assets.load(bevy::feathers::constants::fonts::MONO).into(),
                        font_size: FontSize::Px(10.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.545, 0.569, 0.788)),
                    SceneLabel(*scene),
                ));
            }
        });
}

/// Digit keys pick a scene, `Tab` cycles. The scene bar is the one place
/// the app reads the keyboard; scenes read it only while active.
fn scene_keys(
    keys: Res<ButtonInput<KeyCode>>,
    current: Res<State<Scene>>,
    mut next: ResMut<NextState<Scene>>,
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
            next.set(Scene::ALL[i]);
        }
    }
    if keys.just_pressed(KeyCode::Tab) {
        let i = Scene::ALL
            .iter()
            .position(|s| s == current.get())
            .unwrap_or(0);
        next.set(Scene::ALL[(i + 1) % Scene::ALL.len()]);
    }
}

fn paint_bar(current: Res<State<Scene>>, mut labels: Query<(&SceneLabel, &mut TextColor)>) {
    if !current.is_changed() {
        return;
    }
    for (label, mut color) in labels.iter_mut() {
        color.0 = if label.0 == *current.get() {
            Color::srgb(1.0, 0.55, 0.94)
        } else {
            Color::srgb(0.545, 0.569, 0.788)
        };
    }
}

fn set_title(scene: Res<State<Scene>>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if let Ok(mut window) = windows.single_mut() {
        window.title = format!("maph · {}", scene.get().title());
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
        assert_eq!(Scene::ALL.len(), 10);
        assert_eq!(Scene::ALL[9], Scene::Music);
        assert_eq!(Scene::Music.key(), '0');
        assert_eq!(Scene::Music.name(), "music");
        assert_eq!(Scene::from_name("music"), Some(Scene::Music));
        assert_eq!(
            Scene::ALL
                .iter()
                .map(|scene| scene.key())
                .collect::<Vec<_>>(),
            vec!['1', '2', '3', '4', '5', '6', '7', '8', '9', '0']
        );
    }
}
