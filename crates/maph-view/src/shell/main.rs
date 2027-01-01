//! The shell: the maph workbench — one Bevy window, scenes as plugins.
//!
//! `cargo run` at the workspace root is this binary (`maph-view` is the one
//! default member, its `default-run` is `maph-shell`). A mix of a game and a
//! lab notebook: the window shows one **scene** at a time (`scene::Scene`, a
//! Bevy state) and you switch between scenes with the digit keys `1..9, 0`,
//! `Tab`, or `--scene <name>`. Every scene used to be its own binary with its
//! own `App::new()`; now each is a `Plugin` that adds its resources, its
//! render-world pipelines and its systems gated on `in_state(Scene::…)`, and
//! builds its entities in `OnEnter(Scene::…)`. The app owns only what outlives
//! a switch: the window, the asset server, the glow, the reflection registry,
//! the remote protocol server, and the scene bar. On every switch
//! `scene::clear_scene` despawns everything that is not app furniture, so a
//! scene always enters an empty stage and there is no per-scene teardown to
//! write.
//!
//! ```text
//! 1 donut  · the certified class machine on the torus (the home view: lap, evolve, nca, gauge, slice, atlas)
//! 2 nca    · the f32 MultiNCA on the GPU (variants, palettes, under-the-hood)
//! 3 graph  · the node graph editor with its document and inspector
//! 4 glyphs · the ABC flow sampled as 3D arrows
//! 5 play   · the fullscreen Material2d piece (play.wesl)
//! 6 em     · the 2D electromagnetic field (TMz, compute)
//! 7 em3    · the 3D electromagnetic field (Yee cube, compute)
//! 8 standard · the Standard Model: one generation's exact table (multiplets, 6Y, anomalies, gauge sector) beside the three gauge link fields live (U(1)_Y 256², SU(2)_L Hurwitz 32², SU(3)_c monomials 32² triangular)
//! 9 classic · Back to Classic: the Figma community kit's classic Mac window (`assets/classic/main_window.svg`, Vello) as the workbench's launcher — click a layer row, LOGIN / QUIT, the taskbar tabs
//! 0 music  · the cyclotomic music bench: sheet → rule 110 CA, circle of fifths, exact Z[ζ₁₂] DFT readout, self-playing audio
//! H hyperspace · the synthwave grid world: portals to the music bench, the donut, NCA and Back to Classic
//! ```
//!
//! Scene-specific flags still work as before: they are read from the
//! process arguments by each scene's own plugin (`--atlas`, `--evolve`,
//! `--preset worms`, `--bare`, …). `--screenshot <path>` is one shared system
//! (`shot.rs`): every scene counts frames while it is on screen and asks for
//! its own settle count (donut 150, nca 120, standard 90, graph 30, em/em3
//! `--frames` or 120/40). The flags the app itself reads are
//! `--scene <name>` and two development helpers: `--quit-after <n>`
//! (quit after n frames) and `--auto-switch <frame>:<name>` (switch
//! scenes at a frame, so a switch can be exercised without a keyboard).
//!
//! Adding a scene: a variant in `scene::Scene` (`ALL`, `name`, `title`), a
//! module exporting a `Plugin` (gated on `in_state`), and one line in the
//! `add_plugins` list below. Adding a view inside a scene: the scene's
//! own mode switch (the donut's `Mode` enum is the model).

mod classic;
mod donut;
mod em;
mod em3;
mod glyphs;
mod graph;
mod headless;
mod hyperspace;
mod music;
mod nca;
mod orbit;
mod palette;
mod play;
mod scene;
mod shot;
mod skin;
mod standard;
mod wm;

use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme};
use bevy::prelude::*;

use scene::Scene;

fn main() {
    let start = shot::flag("--scene")
        .as_deref()
        .and_then(Scene::from_name)
        .unwrap_or_default();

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
                    title: "maph · workbench".into(),
                    resolution: (wm::DESKTOP.0 as u32, wm::DESKTOP.1 as u32).into(),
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
    // and the scene camera renders into an offscreen image (see headless.rs).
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
    // window live — entities, components, resources, no restarts.
    // Native only: a browser tab cannot host the HTTP transport, and
    // bevy_remote 0.20 has no web transport.
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins((
        bevy::remote::RemotePlugin::default(),
        bevy::remote::http::RemoteHttpPlugin::default(),
    ));
    // Vello: the vector renderer the skin draws its SVG sources with (UI-space
    // `UiVelloSvg` / `UiVelloScene` compose on cameras carrying `VelloView`).
    app.add_plugins(bevy_vello::VelloPlugin::default());
    // (The UI widget state machines — `Button`'s `Pressed` — come with
    // `FeathersPlugins`; the skin reads `Pressed` beside picking's `Hovered`.)
    app.insert_resource(UiTheme(create_dark_theme()))
        .insert_resource(ClearColor(Color::srgb(0.018, 0.020, 0.026)))
        .insert_state(start)
        .add_plugins((
            scene::SceneBarPlugin,
            skin::SkinPlugin,
            donut::DonutScene,
            nca::NcaScene,
            graph::GraphScene,
            glyphs::GlyphsScene,
            play::PlayScene,
            em::EmScene,
            em3::Em3Scene,
            standard::StandardScene,
            classic::ClassicPlugin,
            wm::WmPlugin,
            music::MusicScene,
            hyperspace::HyperspaceScene,
        ));
    // The live-shot bridge: a `shot::Snap` entity spawned over BRP captures
    // the window to its path without exiting (any scene).
    shot::bridge(&mut app);

    // development helpers: exit after N frames (lets a scripted run end),
    // and switch scenes at a frame (exercise a switch with no keyboard).
    if let Some(frames) = shot::flag("--quit-after").and_then(|n| n.parse::<u32>().ok()) {
        app.insert_resource(FrameLimit { left: frames })
            .add_systems(Update, frame_limit);
    }
    if let Some(spec) = shot::flag("--auto-switch")
        && let Some((frame, name)) = spec.split_once(':')
        && let Some(to) = Scene::from_name(name)
        && let Ok(at) = frame.parse::<u32>()
    {
        app.insert_resource(AutoSwitch { at, to, frame: 0 })
            .add_systems(Update, auto_switch);
    }
    // `--edge-probe` (with `--headless`): synthetic pointer drags over the
    // window chrome — title bar and every resize edge/corner — checked
    // against the window manager state; prints EDGE_OK / EDGE_FAIL and exits.
    if std::env::args().any(|argument| argument == "--edge-probe") {
        app.add_plugins(wm::EdgeProbePlugin);
    }
    // `--portal-probe` (with `--headless`): clicks the desktop's Hyperspace
    // portal and the world's MUSIC BENCH card through the real picking path,
    // checks the windows that open, and exits PORTAL_OK / PORTAL_FAIL.
    if std::env::args().any(|argument| argument == "--portal-probe") {
        app.add_plugins(wm::PortalProbePlugin);
    }
    app.run();
}

/// `--frames N`: quit once the frame counter runs out.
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

/// `--auto-switch FRAME:NAME`: jump to a scene at a frame.
#[derive(Resource)]
struct AutoSwitch {
    at: u32,
    to: Scene,
    frame: u32,
}

fn auto_switch(mut spec: ResMut<AutoSwitch>, mut wm: ResMut<wm::WmActs>) {
    spec.frame += 1;
    if spec.frame == spec.at {
        wm.queue.push(wm::WmAct::Open(spec.to));
    }
}
