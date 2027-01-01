//! The shell: the maph desktop — one Bevy app, a classic-Mac System 9
//! desktop, and a coherent suite of windowed apps.
//!
//! `cargo run` at the workspace root is this binary (`maph-view` is the one
//! default member, its `default-run` is `maph-shell`). A mix of a game and a
//! lab notebook: the window is a 1292×820 lavender desktop with a menu bar, a
//! taskbar, and movable/resizable app windows (`desktop/`). Each app lives in
//! its own window rendered through a sub-viewport camera (`apps/`), and the
//! registry in `apps/mod.rs` is the single list of them:
//!
//! ```text
//! 1 donut     · Donut PC — the certified class machine on a torus (lap, evolve, nca, gauge, slice, atlas)
//! 2 nca       · Neural Patterns — the f32 MultiNCA on the GPU (presets, seeds, palettes, readback)
//! 3 standard  · Standard Model — one generation's exact ledger beside three live gauge link fields
//! 4 music     · Music Bench — sheet → rule 110, circle of fifths, exact Z[ζ₁₂] DFT, self-playing audio
//! 5 fields    · Fields — TMz 128² in 2D and the Yee cube 32³ in 3D (V switches)
//! 6 graph     · Node Graph — the node graph editor with its document and inspector
//! 7 pieces    · Pieces — abc.flow as 3D arrows and gyroid.volume as a raymarch (V switches)
//! 8 hyperspace · Hyperspace — the synthwave grid world and its real portal cards (the default app)
//! ```
//!
//! `--app <name>` (or `--scene <name>`) picks the starting app; the old split
//! names still resolve (`em`/`em3` → `fields`, `glyphs`/`play` → `pieces`,
//! with `--fields 3d` / `--piece volume` or the old name choosing the view).
//! Every app's own flags still work as before (`--atlas`, `--evolve`,
//! `--preset worms`, `--bare`, `--music-step`, …).
//!
//! `--screenshot <path>` is one shared system (`shot.rs`): it counts frames
//! while the app is in front and captures once that app's registry `settle`
//! count is reached. The app-level development helpers are `--quit-after <n>`
//! and `--auto-switch <frame>:<name>`. The desktop's `--headless`,
//! `--edge-probe` and `--portal-probe` live in `desktop/wm.rs`.
//!
//! Adding an app: one `AppInfo` entry and an `AppId` variant in `apps/mod.rs`,
//! a module exporting a `Plugin` (gated on `in_state(AppId::…)`), and one
//! `add_plugins` line in `apps/mod.rs`. Adding a view inside an app: a
//! `SubStates` enum plus `OnEnter`/`OnExit` handlers (the fields and pieces
//! apps are the model).

mod apps;
mod desktop;
mod headless;
mod shot;
mod ui;

use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme};
use bevy::prelude::*;

use apps::AppId;

fn main() {
    let start = apps::boot();

    // Assets resolve against the crate (crates/maph-view/assets) so the
    // binary runs straight from target/debug, not only under `cargo run`.
    #[cfg(not(target_arch = "wasm32"))]
    let asset_plugin = AssetPlugin {
        meta_check: AssetMetaCheck::Never,
        file_path: format!("{}/assets", env!("CARGO_MANIFEST_DIR")),
        ..default()
    };
    #[cfg(target_arch = "wasm32")]
    let asset_plugin = AssetPlugin {
        meta_check: AssetMetaCheck::Never,
        ..default()
    };

    let headless = headless::flag();
    let mut app = App::new();
    let defaults = DefaultPlugins
        .set(WindowPlugin {
            primary_window: if headless {
                None
            } else {
                Some(Window {
                    #[cfg(target_arch = "wasm32")]
                    canvas: Some("#bevy".into()),
                    title: "maph · desktop".into(),
                    resolution: (desktop::wm::DESKTOP.0 as u32, desktop::wm::DESKTOP.1 as u32)
                        .into(),
                    ..default()
                })
            },
            exit_condition: if headless {
                bevy::window::ExitCondition::DontExit
            } else {
                bevy::window::ExitCondition::OnAllClosed
            },
            close_when_requested: !headless,
            ..default()
        })
        .set(asset_plugin);
    // `--headless`: no winit window — the app runs on ScheduleRunnerPlugin
    // and the desktop (chrome) camera renders into an offscreen image (see
    // headless.rs).
    let defaults = if headless {
        defaults.disable::<bevy::winit::WinitPlugin>()
    } else {
        defaults
    };
    app.add_plugins((defaults, FeathersPlugins));
    if headless {
        app.add_plugins((
            bevy::app::ScheduleRunnerPlugin::run_loop(headless::STEP),
            headless::HeadlessPlugin,
        ));
    }
    // The Bevy Remote Protocol: the MCP bridge (bevy_mcp) drives the
    // desktop live — entities, components, resources, no restarts.
    // Native only: a browser tab cannot host the HTTP transport, and
    // bevy_remote 0.20 has no web transport.
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins((
        bevy::remote::RemotePlugin::default(),
        bevy::remote::http::RemoteHttpPlugin::default(),
    ));
    // (The UI widget state machines — `Button`'s `Pressed` — come with
    // `FeathersPlugins`; the skin and the kit read `Pressed` beside picking's
    // `Hovered`.)
    app.insert_resource(UiTheme(create_dark_theme()))
        .insert_resource(ClearColor(Color::srgb(0.018, 0.020, 0.026)))
        .insert_state(start)
        .add_plugins((ui::UiPlugin, apps::AppsPlugin, desktop::DesktopPlugin));
    // The shared live-shot bridge (`shot::Snap` over BRP) and the
    // `--screenshot` settle countdown.
    shot::bridge(&mut app);
    shot::install(&mut app);

    // development helpers: exit after N frames (lets a scripted run end),
    // and open an app at a frame (exercise a switch with no keyboard).
    if let Some(frames) = shot::flag("--quit-after").and_then(|n| n.parse::<u32>().ok()) {
        app.insert_resource(FrameLimit { left: frames })
            .add_systems(Update, frame_limit);
    }
    if let Some(spec) = shot::flag("--auto-switch")
        && let Some((frame, name)) = spec.split_once(':')
        && let Some(to) = AppId::from_name(name)
        && let Ok(at) = frame.parse::<u32>()
    {
        app.insert_resource(AutoSwitch { at, to, frame: 0 })
            .add_systems(Update, auto_switch);
    }
    // `--edge-probe` (with `--headless`): synthetic pointer drags over the
    // window chrome — title bar and every resize edge/corner — checked
    // against the window manager state; prints EDGE_OK / EDGE_FAIL and exits.
    if std::env::args().any(|argument| argument == "--edge-probe") {
        app.add_plugins(desktop::wm::EdgeProbePlugin);
    }
    // `--portal-probe` (with `--headless`): clicks the desktop's Hyperspace
    // portal and the world's MUSIC BENCH card through the real picking path,
    // checks the windows that open, and exits PORTAL_OK / PORTAL_FAIL.
    if std::env::args().any(|argument| argument == "--portal-probe") {
        app.add_plugins(desktop::wm::PortalProbePlugin);
    }
    // `--menu-probe` (with `--headless`): opens the Apps menu, activates the
    // Fields row, opens the Windows menu and activates Close Front Window
    // through the kit's real buttons; prints MENU_OK / MENU_FAIL.
    if std::env::args().any(|argument| argument == "--menu-probe") {
        app.add_plugins(desktop::menu::MenuProbePlugin);
    }
    app.run();
}

/// `--quit-after N`: quit once the frame counter runs out.
#[derive(Resource)]
struct FrameLimit {
    left: u32,
}

fn frame_limit(mut limit: ResMut<FrameLimit>, mut exit: MessageWriter<AppExit>) {
    limit.left = limit.left.saturating_sub(1);
    if limit.left == 0 {
        exit.write(AppExit::Success);
    }
}

/// `--auto-switch FRAME:NAME`: open an app at a frame.
#[derive(Resource)]
struct AutoSwitch {
    at: u32,
    to: AppId,
    frame: u32,
}

fn auto_switch(mut spec: ResMut<AutoSwitch>, mut wm: ResMut<desktop::wm::WmActs>) {
    spec.frame += 1;
    if spec.frame == spec.at {
        wm.queue.push(desktop::wm::WmAct::Open(spec.to));
    }
}
