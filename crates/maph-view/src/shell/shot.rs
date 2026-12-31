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

fn take_shot(mut shot: ResMut<Shot>, mut commands: Commands) {
    shot.frames += 1;
    if shot.frames == shot.at {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(shot.path.clone()))
            .observe(
                |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                },
            );
    }
}
