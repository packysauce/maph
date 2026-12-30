//! The node graph editor host: a window, the Feathers theme, and [`GraphEditorPlugin`].
//!
//! `cargo run --features bevy --bin bevy-graph`
//! `cargo run --features bevy --bin bevy-graph -- --screenshot out/graph.png` writes one frame and exits,
//! which is how the editor is reviewed without a reviewer.

mod graph;

use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};

use graph::GraphEditorPlugin;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let shot = arguments
        .iter()
        .position(|argument| argument == "--screenshot")
        .and_then(|index| arguments.get(index + 1))
        .cloned();

    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "maph · node graph".into(),
                    resolution: (1440u32, 900u32).into(),
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                meta_check: AssetMetaCheck::Never,
                ..default()
            }),
        FeathersPlugins,
    ))
    .insert_resource(UiTheme(create_dark_theme()))
    .insert_resource(ClearColor(Color::srgb(0.018, 0.020, 0.026)))
    .add_plugins(GraphEditorPlugin);

    if let Some(path) = shot {
        app.insert_resource(Shot { path, frames: 0 })
            .add_systems(Update, take_shot);
    }

    app.run();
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
