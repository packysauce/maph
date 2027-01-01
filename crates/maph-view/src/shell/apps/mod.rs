//! The app suite: one registry, one stage.
//!
//! The shell is a classic-Mac desktop whose programs are a small, coherent
//! collection of **apps** ([`AppId`]). An app is a plugin that owns a camera,
//! a world and its UI: its systems gate on `in_state(AppId::…)` (or on a
//! view sub-state for apps with several views, [`fields`] and [`pieces`]) and
//! it builds its entities in `OnEnter(AppId::…)`. It is a Bevy state, so
//! exactly one app is in front at a time; the desktop's windows, menu bar and
//! taskbar are the only things that outlive it.
//!
//! [`APPS`] is the single source of truth for the suite: each entry carries
//! the app's id, keyboard key, CLI name, title, one-line blurb, accent, the
//! desktop rect its window opens at and its `--screenshot` settle count. The
//! taskbar, the keyboard, `--app`/`--scene`, the Apps menu and the Hyperspace
//! portal cards are all generated from it — nothing keeps a second list.
//!
//! On exit of an app every root entity that is not app furniture ([`Chrome`]
//! or [`Persistent`]) is despawned, so an app always enters an empty stage
//! and there is no per-app teardown to write. The same [`clear_stage`] runs
//! when an app switches between its own views.

use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::window::Monitor;

use crate::ui::palette;

pub mod donut;
pub mod fields;
pub mod graph;
pub mod hyperspace;
pub mod music;
pub mod nca;
pub mod pieces;
pub mod standard;

/// Which app is in front — the window the desktop is showing.
#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Reflect)]
pub enum AppId {
    Donut,
    Nca,
    Standard,
    Music,
    Fields,
    Graph,
    Pieces,
    #[default]
    Hyperspace,
}

/// Everything the desktop and the docs need to know about one app.
pub struct AppInfo {
    pub id: AppId,
    /// The keyboard key that opens the app's window (digit keys `1..8`).
    pub key: char,
    /// The short identifier: taskbar label, `--app` value, window kind.
    pub name: &'static str,
    /// The display name: window title, Apps menu, portal card.
    pub title: &'static str,
    /// One line for the portal card and the Apps menu.
    pub blurb: &'static str,
    /// Accent: portal card rim, workbench chip.
    pub accent: Color,
    /// Default window rect `(x, y, width, height)` on the desktop.
    pub rect: (f32, f32, f32, f32),
    /// Frames `--screenshot` waits before capturing this app.
    pub settle: u32,
}

/// The whole app suite, in taskbar and keyboard order. Hyperspace, the grid
/// world and portal hub, is the default app and opens at boot.
pub const APPS: [AppInfo; 8] = [
    AppInfo {
        id: AppId::Donut,
        key: '1',
        name: "donut",
        title: "Donut PC",
        blurb: "the certified class machine on a torus",
        accent: palette::NEON,
        rect: (44.0, 30.0, 1204.0, 744.0),
        settle: 150,
    },
    AppInfo {
        id: AppId::Nca,
        key: '2',
        name: "nca",
        title: "Neural Patterns",
        blurb: "the f32 neural cellular automaton",
        accent: palette::HOT,
        rect: (140.0, 40.0, 1010.0, 700.0),
        settle: 120,
    },
    AppInfo {
        id: AppId::Standard,
        key: '3',
        name: "standard",
        title: "Standard Model",
        blurb: "one generation's exact ledger, three live gauge fields",
        accent: palette::LILAC,
        rect: (38.0, 28.0, 1216.0, 752.0),
        settle: 90,
    },
    AppInfo {
        id: AppId::Music,
        key: '4',
        name: "music",
        title: "Music Bench",
        blurb: "a sheet → rule 110 that plays itself",
        accent: palette::GOLD,
        rect: (100.0, 26.0, 1052.0, 768.0),
        settle: 20,
    },
    AppInfo {
        id: AppId::Fields,
        key: '5',
        name: "fields",
        title: "Fields",
        blurb: "TMz 2D and the Yee cube 3D, computed live",
        accent: palette::TEAL,
        rect: (150.0, 50.0, 1000.0, 700.0),
        settle: 120,
    },
    AppInfo {
        id: AppId::Graph,
        key: '6',
        name: "graph",
        title: "Node Graph",
        blurb: "the node graph editor",
        accent: palette::SKY,
        rect: (150.0, 50.0, 980.0, 690.0),
        settle: 30,
    },
    AppInfo {
        id: AppId::Pieces,
        key: '7',
        name: "pieces",
        title: "Pieces",
        blurb: "abc.flow and gyroid.volume, rendered live",
        accent: palette::ORCHID,
        rect: (150.0, 50.0, 980.0, 690.0),
        settle: 30,
    },
    AppInfo {
        id: AppId::Hyperspace,
        key: '8',
        name: "hyperspace",
        title: "Hyperspace",
        blurb: "the synthwave grid world and its portals",
        accent: palette::HOT,
        rect: (160.0, 48.0, 972.0, 700.0),
        settle: 60,
    },
];

impl AppId {
    /// Every app, in taskbar and keyboard order (`1..8`).
    pub const ALL: [AppId; 8] = [
        AppId::Donut,
        AppId::Nca,
        AppId::Standard,
        AppId::Music,
        AppId::Fields,
        AppId::Graph,
        AppId::Pieces,
        AppId::Hyperspace,
    ];

    /// The registry entry for this app.
    pub fn info(self) -> &'static AppInfo {
        APPS.iter()
            .find(|info| info.id == self)
            .expect("every AppId has an AppInfo entry")
    }

    /// The keyboard key that opens this app (also its digit shortcut).
    pub fn key(self) -> char {
        self.info().key
    }

    /// The short identifier: taskbar label, `--app` value, window kind.
    pub fn name(self) -> &'static str {
        self.info().name
    }

    /// The display name: window title, menu entry, portal card.
    pub fn title(self) -> &'static str {
        self.info().title
    }

    /// `--app` / `--scene` lookup. The old split names are aliases for the
    /// apps they were folded into (`em`/`em3` → `fields`, `glyphs`/`play` →
    /// `pieces`).
    pub fn from_name(name: &str) -> Option<AppId> {
        Some(match name {
            "donut" => AppId::Donut,
            "nca" => AppId::Nca,
            "standard" => AppId::Standard,
            "music" => AppId::Music,
            "fields" | "em" | "em2d" | "em3" => AppId::Fields,
            "graph" => AppId::Graph,
            "pieces" | "glyphs" | "play" => AppId::Pieces,
            "hyperspace" => AppId::Hyperspace,
            _ => return None,
        })
    }
}

/// The name passed to `--app` (or the older `--scene` spelling), if any.
pub fn requested_name() -> Option<String> {
    crate::shot::flag("--app").or_else(|| crate::shot::flag("--scene"))
}

/// The app the desktop starts with: `--app`/`--scene` if it names one, else
/// the registry default (Hyperspace, the grid world).
pub fn boot() -> AppId {
    requested_name()
        .as_deref()
        .and_then(AppId::from_name)
        .unwrap_or_default()
}

/// Entities the desktop owns across app switches (the menu bar, the taskbar,
/// the windows). Everything else at the root belongs to the app in front and
/// is despawned on exit.
#[derive(Component)]
pub struct Chrome;

/// App furniture: everything that existed before any app entered (the window
/// and its monitor, plugin-installed observers, the remote protocol's
/// registry, the picking pointer, …). Written once by [`mark_furniture`] in
/// the startup `StateTransition` schedule; [`clear_stage`] never touches it.
#[derive(Component)]
pub struct Persistent;

/// The app in front, mirrored into the render world each frame so
/// render-world systems can stand down while their app is not on screen (an
/// app's GPU pipelines and buffers outlive a switch; its dispatch must not
/// keep running behind the desktop).
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default, Reflect, ExtractResource)]
#[extract_app(RenderApp)]
pub struct ActiveApp(pub AppId);

fn set_active(app: Res<State<AppId>>, mut active: ResMut<ActiveApp>) {
    active.0 = *app.get();
}

/// Stamp every entity that exists before the first app's `OnEnter` as
/// [`Persistent`].
///
/// This runs inside the startup-state `StateTransition` schedule, ordered
/// before `EnterSchedules`: Bevy places that schedule *before* `PreStartup`
/// (it is where the initial state's `OnEnter` runs), so a `PostStartup`
/// stamp would already include the first app's entities — which then survive
/// every later switch. `Local<bool>` makes it one-shot; the schedule also
/// runs after `PreUpdate` each frame.
fn mark_furniture(mut commands: Commands, all: Query<Entity>, mut done: Local<bool>) {
    if *done {
        return;
    }
    *done = true;
    for e in &all {
        commands.entity(e).insert(Persistent);
    }
}

/// Every root entity that is not app furniture ([`Persistent`]: the window,
/// its monitor, plugin observers, the remote-protocol registry, the picking
/// pointer, a resource-entity value; or [`Chrome`]: the desktop's menu bar,
/// taskbar and windows) goes; its children go with it (`despawn` is
/// recursive in Bevy 0.16+). An app switch — or a switch between an app's
/// views — therefore starts from an empty stage and needs no teardown of its
/// own.
///
/// Keep the furniture list honest: despawning a plugin's observer — the
/// `Add<Window>` observer that attaches `SyncToRenderWorld`, say — leaves
/// the window alive but stops new apps from presenting, and despawning the
/// monitor entity closes the window outright ("No windows are open").
/// `Observer` and `PointerId` entities are excluded outright as well:
/// observers exist before the stamp (so are `Persistent`) or ride on their
/// target's `ObservedBy`, and the picking pointer is spawned on first input,
/// long after the stamp.
pub(crate) fn clear_stage(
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

/// The app suite: registers every app plugin and the shared stage lifecycle.
pub struct AppsPlugin;

impl Plugin for AppsPlugin {
    fn build(&self, app: &mut App) {
        app.register_type_state::<AppId>()
            .insert_resource(ActiveApp(AppId::default()))
            .add_plugins(ExtractResourcePlugin::<ActiveApp>::default())
            .add_systems(
                bevy::state::state::StateTransition,
                mark_furniture.before(bevy::state::state::StateTransitionSystems::EnterSchedules),
            )
            .add_systems(Update, set_active);
        for id in AppId::ALL {
            app.add_systems(OnEnter(id), set_active);
            app.add_systems(OnExit(id), clear_stage);
        }
        app.add_plugins((
            donut::DonutApp,
            nca::NcaApp,
            standard::StandardApp,
            music::MusicApp,
            fields::FieldsApp,
            graph::GraphApp,
            pieces::PiecesApp,
            hyperspace::HyperspaceApp,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::wm::{DESKTOP, MENU_H};

    #[test]
    fn the_registry_is_the_single_list() {
        assert_eq!(APPS.len(), AppId::ALL.len());
        for (info, id) in APPS.iter().zip(AppId::ALL) {
            assert_eq!(info.id, id, "APPS and ALL are in the same order");
        }
    }

    #[test]
    fn keys_names_and_titles_are_unique() {
        let mut keys = std::collections::BTreeSet::new();
        let mut names = std::collections::BTreeSet::new();
        let mut titles = std::collections::BTreeSet::new();
        for info in &APPS {
            assert!(keys.insert(info.key), "duplicate key {}", info.key);
            assert!(names.insert(info.name), "duplicate name {}", info.name);
            assert!(titles.insert(info.title), "duplicate title {}", info.title);
            assert_eq!(AppId::from_name(info.name), Some(info.id));
            assert_eq!(info.id.key(), info.key);
            assert_eq!(info.id.name(), info.name);
            assert_eq!(info.id.title(), info.title);
        }
        assert_eq!(
            APPS.iter().map(|info| info.key).collect::<Vec<_>>(),
            vec!['1', '2', '3', '4', '5', '6', '7', '8']
        );
    }

    #[test]
    fn the_old_split_names_are_aliases() {
        assert_eq!(AppId::from_name("em"), Some(AppId::Fields));
        assert_eq!(AppId::from_name("em3"), Some(AppId::Fields));
        assert_eq!(AppId::from_name("glyphs"), Some(AppId::Pieces));
        assert_eq!(AppId::from_name("play"), Some(AppId::Pieces));
        assert_eq!(AppId::from_name("classic"), None);
        assert_eq!(AppId::from_name("skin"), None);
        assert_eq!(AppId::default(), AppId::Hyperspace);
    }

    #[test]
    fn every_default_window_fits_the_desktop_above_the_taskbar() {
        for info in &APPS {
            let (x, y, width, height) = info.rect;
            assert!(
                x >= 0.0 && y >= MENU_H,
                "{} starts on the desktop",
                info.name
            );
            assert!(
                x + width <= DESKTOP.0,
                "{} stays on the desktop horizontally",
                info.name
            );
            // Leave the bottom strip (y ≥ 795.2) to the floating taskbar.
            assert!(
                y + height <= 794.0,
                "{} leaves its bottom edge above the taskbar",
                info.name
            );
            assert!(
                width >= 220.0 && height >= 64.0,
                "{} is resizable",
                info.name
            );
            assert!(info.settle > 0, "{} settles before a screenshot", info.name);
        }
    }
}
