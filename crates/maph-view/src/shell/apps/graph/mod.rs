//! The node graph editor as an app; the editor itself lives in `editor`.

mod editor;

use bevy::prelude::*;

use editor::GraphEditorPlugin;

/// The Node Graph app.
pub struct GraphApp;

impl Plugin for GraphApp {
    fn build(&self, app: &mut App) {
        app.add_plugins(GraphEditorPlugin);
        // Layout, fonts, and the queued spawns settle well inside thirty frames.
    }
}
