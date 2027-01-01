//! Fields: the electromagnetic family as one app with two views.
//!
//! `2D` is the TMz lattice on 128² cells (`plane.rs`); `3D` is the Yee cube on
//! 32³ cells with its raymarch (`cube.rs`). Both run the same compute pump
//! (`pump.rs`, included once per view so their GPU resources are distinct
//! types) and both are emitted by `maph`'s kernels — this app only binds
//! buffers and dispatches.
//!
//! `V` (or clicking the app's view tabs) switches views; `--fields 3d` or the
//! old `--scene em3` starts on the cube. Switching views is a sub-state
//! transition: the old view's entities are cleared by [`clear_stage`], its
//! pump is paused, and the new view's `OnEnter` builds it from scratch — the
//! same lifecycle an app switch has.
//!
//! Keys: `space` run/pause, `R` restart the lattice, `V` switch 2D ↔ 3D.

use bevy::prelude::*;

use crate::apps::{AppId, clear_stage, requested_name};

mod cube;
mod plane;

/// Which dimension of the field is on screen.
#[derive(SubStates, Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Reflect)]
#[source(AppId = AppId::Fields)]
pub enum FieldsView {
    #[default]
    Plane,
    Volume,
}

/// The Fields app plugin.
pub struct FieldsApp;

impl Plugin for FieldsApp {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<FieldsView>()
            .register_type_state::<FieldsView>()
            .add_systems(OnEnter(AppId::Fields), boot_view)
            .add_systems(Update, switch_view.run_if(in_state(AppId::Fields)))
            .add_systems(OnExit(FieldsView::Plane), clear_stage)
            .add_systems(OnExit(FieldsView::Volume), clear_stage);
        plane::install(app);
        cube::install(app);
    }
}

/// `--fields 3d` (or the old `--scene em3` name) starts on the Yee cube.
fn boot_view(mut next: ResMut<NextState<FieldsView>>) {
    let three = matches!(requested_name().as_deref(), Some("em3"))
        || crate::shot::flag("--fields").as_deref() == Some("3d");
    if three {
        next.set(FieldsView::Volume);
    }
}

/// `V` flips between the plane and the cube.
fn switch_view(
    keys: Res<ButtonInput<KeyCode>>,
    view: Res<State<FieldsView>>,
    mut next: ResMut<NextState<FieldsView>>,
) {
    if keys.just_pressed(KeyCode::KeyV) {
        next.set(match view.get() {
            FieldsView::Plane => FieldsView::Volume,
            FieldsView::Volume => FieldsView::Plane,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    #[test]
    fn v_switches_the_fields_view() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<AppId>()
            .add_sub_state::<FieldsView>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, switch_view);
        app.world_mut()
            .resource_mut::<NextState<AppId>>()
            .set(AppId::Fields);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<FieldsView>>().get(),
            FieldsView::Plane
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
            *app.world().resource::<State<FieldsView>>().get(),
            FieldsView::Volume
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
            *app.world().resource::<State<FieldsView>>().get(),
            FieldsView::Plane
        );
    }
}
