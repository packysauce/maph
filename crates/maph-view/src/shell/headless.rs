//! Headless rendering for live iteration: `--headless` drops the window and
//! renders the scene into an offscreen target image instead, so the
//! bevy-mcp/BRP loop can dial values and take screenshots without a window,
//! without focus, and without black frames from an occluded surface.
//!
//! - `main` disables `WinitPlugin` and runs `ScheduleRunnerPlugin` at 60 Hz
//!   with `primary_window: None` / `ExitCondition::DontExit`;
//! - [`HeadlessPlugin`] creates a `1292×820` `Rgba8UnormSrgb` target texture
//!   at `Startup` and points every `Camera2d` at it (`PostUpdate`, before the
//!   first render) — scenes spawn their cameras in `OnEnter`;
//! - `shot::Snap` (BRP) and `--screenshot PATH` capture that image
//!   (`Screenshot::image`) instead of the primary window.

use std::time::Duration;

use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

/// The offscreen frame's size (the kit's own frame).
pub const WIDTH: u32 = 1292;
pub const HEIGHT: u32 = 820;

/// `--headless`: the offscreen render target.
#[derive(Resource)]
pub struct Headless {
    pub image: Handle<Image>,
}

/// True when `--headless` was passed (a bare switch, no value).
pub fn flag() -> bool {
    if cfg!(target_arch = "wasm32") {
        return false;
    }
    std::env::args()
        .skip(1)
        .any(|argument| argument == "--headless")
}

/// The fixed-step runner rate for headless mode (60 fps).
pub const STEP: Duration = Duration::from_nanos(1_000_000_000 / 60);

pub struct HeadlessPlugin;

impl Plugin for HeadlessPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(PostUpdate, aim);
    }
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let image = images.add(Image::new_target_texture(
        WIDTH,
        HEIGHT,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    commands.insert_resource(Headless { image });
}

/// Point the screen (chrome) camera at the offscreen target. The active
/// scene's camera targets its own view image (see `wm.rs`), which is where
/// the windowing system renders — so only the chrome camera is retargeted.
fn aim(
    headless: Res<Headless>,
    mut cameras: Query<&mut RenderTarget, With<crate::desktop::wm::ChromeCamera>>,
) {
    for mut target in &mut cameras {
        let already = matches!(
            &*target,
            RenderTarget::Image(image)
                if image.handle == headless.image && image.scale_factor == 1.0
        );
        if !already {
            *target = RenderTarget::Image(ImageRenderTarget {
                handle: headless.image.clone(),
                scale_factor: 1.0,
            });
        }
    }
}
