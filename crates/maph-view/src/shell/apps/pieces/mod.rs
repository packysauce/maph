//! Pieces: the render host as one app with two views.
//!
//! `abc.flow` (`glyphs.rs`) is the ABC vector field sampled on a 6³ grid and
//! drawn as 3D arrows; `gyroid.volume` (`volume.rs`) is a raymarched gyroid
//! surface running in `assets/play.wesl`. Both are maph render pieces; both
//! share the keyboard orbit controller (`orbit.rs`). `V` switches between
//! them; `--piece volume` or the old `--scene play` starts on the gyroid.
//!
//! Switching is a sub-state transition: the old piece's entities are cleared
//! by [`clear_stage`] and the new piece's `OnEnter` builds it from scratch.

use bevy::prelude::*;
use bevy::sprite_render::Material2dPlugin;

use crate::apps::{AppId, clear_stage, requested_name};

mod glyphs;
mod orbit;
mod volume;

use orbit::{Orbit, reset_orbit};

/// Which piece is on screen.
#[derive(SubStates, Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Reflect)]
#[source(AppId = AppId::Pieces)]
pub enum PieceView {
    #[default]
    Glyphs,
    Volume,
}

/// The Pieces app plugin.
pub struct PiecesApp;

impl Plugin for PiecesApp {
    fn build(&self, app: &mut App) {
        app.insert_resource(Orbit::default())
            .add_plugins(Material2dPlugin::<volume::MaphMaterial>::default())
            .add_sub_state::<PieceView>()
            .register_type_state::<PieceView>()
            .add_systems(OnEnter(AppId::Pieces), boot_view)
            .add_systems(Update, switch_piece.run_if(in_state(AppId::Pieces)))
            .add_systems(OnExit(PieceView::Glyphs), clear_stage)
            .add_systems(OnExit(PieceView::Volume), clear_stage)
            .add_systems(OnEnter(PieceView::Glyphs), (reset_orbit, glyphs::setup))
            .add_systems(Update, glyphs::animate.run_if(in_state(PieceView::Glyphs)))
            .add_systems(OnEnter(PieceView::Volume), (reset_orbit, volume::setup))
            .add_systems(Update, volume::animate.run_if(in_state(PieceView::Volume)));
    }
}

/// `--piece volume` (or the old `--scene play` name) starts on the gyroid.
fn boot_view(mut next: ResMut<NextState<PieceView>>) {
    let volume = matches!(requested_name().as_deref(), Some("play"))
        || crate::shot::flag("--piece").as_deref() == Some("volume");
    if volume {
        next.set(PieceView::Volume);
    }
}

/// `V` flips between the ABC flow and the gyroid.
fn switch_piece(
    keys: Res<ButtonInput<KeyCode>>,
    view: Res<State<PieceView>>,
    mut next: ResMut<NextState<PieceView>>,
) {
    if keys.just_pressed(KeyCode::KeyV) {
        next.set(match view.get() {
            PieceView::Glyphs => PieceView::Volume,
            PieceView::Volume => PieceView::Glyphs,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    #[test]
    fn v_switches_the_piece_view() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<AppId>()
            .add_sub_state::<PieceView>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, switch_piece);
        app.world_mut()
            .resource_mut::<NextState<AppId>>()
            .set(AppId::Pieces);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<PieceView>>().get(),
            PieceView::Glyphs
        );

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyV);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyV);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.update();
        assert_eq!(
            *app.world().resource::<State<PieceView>>().get(),
            PieceView::Volume
        );
    }
}
