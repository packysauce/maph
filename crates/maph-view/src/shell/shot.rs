//! `--screenshot PATH`: one frame of the active scene, written, then exit.
//!
//! Every scene that takes a screenshot said the same thing in its own words:
//! parse `--screenshot` from the process arguments, count frames while that
//! scene is on screen, spawn a `Screenshot::primary_window()` when the count
//! is reached, save to the path and exit. It lives here once; the scene only
//! names the frame count it needs to settle (donut 150, nca 120, standard 90,
//! graph 30, em/em3 `--frames` or 120/40).

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};

/// BRP hook: spawn an entity carrying this component through the bevy-mcp
/// bridge (`world.spawn_entity`, value `{"path": "…png"}`) and the primary
/// window is captured to `path` a few frames later — no exit, unlike
/// `--screenshot` (live iteration: dial, snap, look, repeat). Registered as
/// a reflect component so BRP can see it.
#[derive(Component, Reflect, Default, Clone, Debug)]
#[reflect(Component)]
pub struct Snap {
    pub path: String,
}

/// Register the live-shot bridge: the `Snap` type for BRP and the system
/// that fires one capture per `Snap` entity (in every scene).
pub fn bridge(app: &mut App) {
    app.register_type::<Snap>().add_systems(Update, take_snap);
}

/// Each `Snap` entity spawned over BRP fires one capture to its path and is
/// despawned right away; the image lands a few frames later asynchronously.
/// With `--headless` it captures the offscreen render target instead.
fn take_snap(
    requests: Query<(Entity, &Snap)>,
    headless: Option<Res<crate::headless::Headless>>,
    mut commands: Commands,
) {
    for (e, snap) in &requests {
        let shot = match &headless {
            Some(headless) => Screenshot::image(headless.image.clone()),
            None => Screenshot::primary_window(),
        };
        commands
            .spawn(shot)
            .observe(save_to_disk(snap.path.clone()));
        commands.entity(e).despawn();
    }
}

/// Where a `--screenshot` run writes its frame, and how many frames it has
/// waited while its scene was on screen.
#[derive(Resource)]
struct Shot {
    path: String,
    frames: u32,
    at: u32,
}

/// A flag's value from the process arguments (`None` on the web: a browser
/// has no argv).
pub fn flag(name: &str) -> Option<String> {
    if cfg!(target_arch = "wasm32") {
        return None;
    }
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    arguments
        .iter()
        .position(|argument| argument == name)
        .and_then(|index| arguments.get(index + 1))
        .cloned()
}

/// `--screenshot PATH`.
pub fn path() -> Option<String> {
    flag("--screenshot")
}

/// Take the frame after `at` frames of `scene` and exit. Frames are counted
/// only while `scene` is active, so a switch keeps the count with the scene
/// it belongs to.
pub fn install<S: States>(app: &mut App, scene: S, at: u32) {
    if let Some(path) = path() {
        app.insert_resource(Shot {
            path,
            frames: 0,
            at,
        })
        .add_systems(Update, take_shot.run_if(in_state(scene)));
    }
}

fn take_shot(
    mut shot: ResMut<Shot>,
    headless: Option<Res<crate::headless::Headless>>,
    mut commands: Commands,
) {
    shot.frames += 1;
    if shot.frames == shot.at {
        let image = match &headless {
            Some(headless) => Screenshot::image(headless.image.clone()),
            None => Screenshot::primary_window(),
        };
        commands
            .spawn(image)
            .observe(save_to_disk(shot.path.clone()))
            .observe(
                |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                },
            );
    }
}
