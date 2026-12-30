//! bite 5: the feathers chrome — the mode strip and the register pane.
//!
//! One rule: the chrome writes control registers (the host's mode and
//! tick cadence, the descent flag) through the same paths the keyboard
//! uses, and reads nothing it does not own. The panel keeps reading.
//! No wall-clock paint. The widgets are scene components, so the whole
//! chrome is one bsn scene spawned at Startup.

use bevy::feathers::{
    FeathersPlugins,
    controls::{FeathersRadio, FeathersSlider, FeathersToggleSwitch},
    display::{caption, label},
};
use bevy::prelude::*;
use bevy::ui::Checked;
use bevy::ui::PositionType;
use bevy::ui_widgets::{
    RadioGroup, SliderRange, SliderValue, ValueChange, checkbox_self_update, radio_self_update,
    slider_self_update,
};

use super::gauge::GaugeState;
use super::machine::{HostResource, Mode, TICK_MS};

/// A view radio's marker: which mode it stands for.
#[derive(Component, Clone, Copy, Default)]
struct ViewRadio(Mode);

/// The tick-rate slider's marker.
#[derive(Component, Clone, Copy, Default)]
struct TickSlider;

/// The descent toggle's marker.
#[derive(Component, Clone, Copy, Default)]
struct DescendToggle;

/// The chrome card's marker: the paint system inks its background and
/// edge from the live `Theme` (and rounds the corners), so the
/// workstation matches the rest of the HUD in both the party and the lab.
#[derive(Component, Clone, Copy, Default)]
pub struct ChromeCard;

pub struct FeathersChromePlugin;

impl Plugin for FeathersChromePlugin {
    fn build(&self, app: &mut App) {
        // the app already registers FeathersPlugins (picking core AND
        // pointer feed included) and the dark UiTheme. The dead-widget
        // root cause was the missing bevy_picking FEATURE: without it
        // bevy_ui compiles without UiPickingPlugin, so no UI hits at all.
        app.add_systems(OnEnter(crate::scene::Scene::Donut), chrome.spawn())
            // CHAINED: the click->register write must land before the register->UI
            // sync reads, or the sync lane re-inserts the old radio's Checked while
            // the mode is still the old one and the pair reverts the click.
            .add_systems(
                Update,
                (radio_modes, sync_views, sync_descend)
                    .chain()
                    .run_if(in_state(crate::scene::Scene::Donut)),
            );
    }
}

fn chrome() -> impl SceneList {
    bsn_list! {
        Node {
            position_type: PositionType::Absolute,
            right: px(12.0),
            top: px(12.0),
            width: px(200.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            row_gap: px(6.0),
            padding: { UiRect::all(px(10.0)) },
        }
        ChromeCard
        BackgroundColor(Srgba::new(0.055, 0.065, 0.10, 0.86))
        Children [
            @label("the workstation")
            -- Node {
                   display: Display::Flex,
                   flex_direction: FlexDirection::Column,
                   row_gap: px(2.0),
               }
               RadioGroup
               on(radio_self_update)
               Children [
                   @FeathersRadio { @caption: bsn! { @caption("lap") } }
                   ViewRadio(Mode::Lap)
                   Checked
                   -- @FeathersRadio { @caption: bsn! { @caption("evolve") } }
                      ViewRadio(Mode::Evolve)
                   -- @FeathersRadio { @caption: bsn! { @caption("nca") } }
                      ViewRadio(Mode::Nca)
                   -- @FeathersRadio { @caption: bsn! { @caption("gauge") } }
                      ViewRadio(Mode::Gauge)
                   -- @FeathersRadio { @caption: bsn! { @caption("slice") } }
                      ViewRadio(Mode::Slice)
                   -- @FeathersRadio { @caption: bsn! { @caption("atlas") } }
                      ViewRadio(Mode::Atlas)
               ]
            -- @label("tick · ms/step")
            -- @FeathersSlider { @min: 16.0, @max: 1000.0 }
               SliderValue({ TICK_MS as f32 })
               TickSlider
               on(slider_self_update)
               on(|change: On<ValueChange<f32>>, mut host: ResMut<HostResource>| {
                   host.0.tick_ms = change.value.round().clamp(16.0, 1000.0) as u32;
               })
            -- @label("descend")
            -- @FeathersToggleSwitch
               DescendToggle
               Checked
               on(checkbox_self_update)
               on(|change: On<ValueChange<bool>>, mut state: ResMut<GaugeState>| {
                   state.descending = change.value;
               })
        ]
    }
}

/// A radio click is a mode register write: the same transitions the
/// keyboard's keys take, verbatim. `Checked` is a presence marker, so a
/// click ADDS it; the changed guard keeps the click owning its frame.
/// The first frames after the scene spawns carry the initial `Checked`
/// inserts (not clicks) — a boot in --nca/--evolve would otherwise read
/// the Lap radio's spawn as a click and reset the mode.
fn radio_modes(
    mut host: ResMut<HostResource>,
    radios: Query<(Entity, &ViewRadio, Ref<Checked>)>,
    mut settled: Local<u32>,
) {
    *settled += 1;
    if *settled <= 2 {
        return;
    }
    for (_entity, view, checked) in radios.iter() {
        if !checked.is_changed() || view.0 == host.0.mode {
            continue;
        }
        match view.0 {
            Mode::Evolve => host.0.toggle_mode(), // lands on evolve from anywhere
            Mode::Nca => host.0.toggle_nca(),     // the texture re-seed path
            Mode::Lap => host.0.reset(),          // back to the census lap
            Mode::Gauge => {
                host.0.mode = Mode::Gauge;
                host.0.generation += 1;
            }
            Mode::Slice => {
                host.0.mode = Mode::Slice;
                host.0.generation += 1;
            }
            Mode::Atlas => {
                host.0.mode = Mode::Atlas;
                host.0.generation += 1;
            }
        }
    }
}

/// The keyboard's lane: the mode register lights the strip. Radios whose
/// Checked just changed are skipped — the click owns its own frame.
fn sync_views(
    mut commands: Commands,
    host: Res<HostResource>,
    radios: Query<(Entity, &ViewRadio, Option<Ref<Checked>>)>,
) {
    for (entity, view, checked) in radios.iter() {
        if checked.as_ref().is_some_and(|c| c.is_changed()) {
            continue; // the click owns its own frame
        }
        let has = checked.is_some();
        let should = view.0 == host.0.mode;
        if has != should {
            if should {
                commands.entity(entity).insert(Checked);
            } else {
                commands.entity(entity).remove::<Checked>();
            }
        }
    }
}

/// The descent toggle follows the D key: one register, two lanes.
fn sync_descend(
    mut commands: Commands,
    state: Res<GaugeState>,
    toggles: Query<(Entity, Option<Ref<Checked>>), With<DescendToggle>>,
) {
    if !state.is_changed() {
        return;
    }
    for (entity, checked) in toggles.iter() {
        if checked.as_ref().is_some_and(|c| c.is_changed()) {
            continue; // the click owns its own frame
        }
        let has = checked.is_some();
        if has != state.descending {
            if state.descending {
                commands.entity(entity).insert(Checked);
            } else {
                commands.entity(entity).remove::<Checked>();
            }
        }
    }
}
