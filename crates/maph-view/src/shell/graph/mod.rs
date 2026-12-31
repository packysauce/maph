//! The node graph editor as a scene; the editor itself lives in `editor`.

mod editor;

use bevy::prelude::*;

use crate::scene::Scene;
use editor::GraphEditorPlugin;

/// The node graph editor scene.
pub struct GraphScene;

impl Plugin for GraphScene {
    fn build(&self, app: &mut App) {
        app.add_plugins(GraphEditorPlugin);
        // Layout, fonts, and the queued scene spawns all settle well inside thirty frames.
        crate::shot::install(app, Scene::Graph, 30);
    }
}
