//! The node graph editor as a scene; the editor itself lives in `editor`.

mod editor;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};

use crate::scene::Scene;
use editor::GraphEditorPlugin;

/// The node graph editor scene.
pub struct GraphScene;

impl Plugin for GraphScene {
    fn build(&self, app: &mut App) {
        app.add_plugins(GraphEditorPlugin);
        // `--screenshot PATH`: one frame at 30 frames, then exit (as the
        // standalone host did).
        if let Some(path) = shot_path() {
            app.insert_resource(Shot { path, frames: 0 })
                .add_systems(Update, take_shot.run_if(in_state(Scene::Graph)));
        }
    }
}

fn shot_path() -> Option<String> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    arguments
        .iter()
        .position(|argument| argument == "--screenshot")
        .and_then(|index| arguments.get(index + 1))
        .cloned()
}

/// Where a `--screenshot` run writes its frame, and how long it has waited for layout to settle.
#[derive(Resource)]
struct Shot {
    path: String,
    frames: u32,
}

fn take_shot(mut shot: ResMut<Shot>, mut commands: Commands) {
    shot.frames += 1;
    // Layout, fonts, and the queued scene spawns all settle well inside thirty frames.
    if shot.frames == 30 {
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
