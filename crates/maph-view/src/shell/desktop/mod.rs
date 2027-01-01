//! The System 9 desktop: the menu bar, the taskbar, and the window manager.
//!
//! `wm.rs` owns the desktop state ([`wm::Windows`], [`wm::WmActs`]), the
//! window chrome and the sub-viewport compositor; `menu.rs` owns the menu bar
//! and its real Apps/Windows menus; `taskbar.rs` owns the bottom dock of app
//! tabs and the keyboard switcher. Everything here is [`crate::apps::Chrome`]:
//! it outlives every app switch.

pub mod menu;
pub mod taskbar;
pub mod wm;

use bevy::prelude::*;

/// Registers the whole desktop: window manager, menu bar, taskbar.
pub struct DesktopPlugin;

impl Plugin for DesktopPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((wm::WmPlugin, menu::MenuPlugin, taskbar::TaskbarPlugin));
    }
}
