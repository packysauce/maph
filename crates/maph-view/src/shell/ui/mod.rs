//! UI: the System 9 widget kit, the workbench card palette, and the SDF skin.
//!
//! The **kit** (`kit.rs`) is the Back to Classic Figma kit rebuilt as real,
//! pickable, focusable Bevy UI components — tokens, windows, title bars,
//! tabs, panels, buttons, fields, editable text, list rows. The desktop's
//! menu bar and the Hyperspace portal cards use its tokens; the Apps and
//! Windows menus are built from its rows and run on its `Button`/`FocusRing`
//! state.
//!
//! The **palette** (`palette.rs`) is the shared paint of the workbench's
//! dark card views: card ink, the heat ramp, the app accents, and the RGBA
//! image builders.
//!
//! The **skin** (`skin/`) turns the SVG sheet (`assets/skin/shell.svg`) into
//! an exact signed-distance atlas painted by a `UiMaterial` on any node
//! wearing `SkinNode` — the stretchy silhouettes the kit's tabs, rows and
//! buttons wear.

pub mod kit;
pub mod palette;
pub mod skin;

use bevy::prelude::*;

/// Registers the kit and the skin: the widget infrastructure the desktop and
/// the apps share.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((kit::KitPlugin, skin::SkinPlugin));
    }
}
