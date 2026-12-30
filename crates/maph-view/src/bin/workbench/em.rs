//! The 2D electromagnetic field as a scene: TMz on 128² cells, the kernel
//! emitted by `maph::pipeline::em` and dispatched by Bevy.
//!
//! The pump is included as this scene's own module copy, so its resource
//! types are distinct from `em3`'s — two pump scenes coexist in one app.

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use maph::pipeline::em::{COURANT, SIZE, kernel, source};

use crate::scene::Scene;

#[path = "em_pump.rs"]
mod pump;

use pump::{Dispatch, Spec, UniformX};

/// The plot's side in pixels, and the workgroup's side.
const PIXELS: u32 = SIZE as u32;
const WORKGROUP: u32 = 8;

/// The 2D electromagnetic field scene.
pub struct EmScene;

impl Plugin for EmScene {
    fn build(&self, app: &mut App) {
        let (shot, at) = pump::args_shot_at(120);
        let spec = Spec {
            scene: Scene::Em,
            window: "maph · electromagnetic field (compute)",
            panel_title: "maph / electromagnetic field · compute",
            headline: format!("TMz on {SIZE}\u{b2} cells"),
            blurb: "Two dispatches a step: H from the old E, then E from the new H. The kernel — the \
                    step, the wall, the source and the plot — is emitted by maph; this window only \
                    binds buffers and dispatches.",
            kernel_text: kernel().expect("the kernel emits"),
            plot_format: TextureFormat::Rgba16Float,
            plot_pixels: PIXELS,
            sprite: 880.0,
            buffers: &["em.ez", "em.hx", "em.hy"],
            entries: &["step_h", "step_e"],
            lattice_side: SIZE as u32,
            step_workgroup: [WORKGROUP, WORKGROUP, 1],
            dispatches: &[(0, Dispatch::Lattice), (1, Dispatch::Lattice)],
            uniform_x: UniformX::Source,
            courant: COURANT,
            size: SIZE as u32,
            field_bytes: (SIZE * SIZE * core::mem::size_of::<f32>()) as u64,
            restart_seed: None,
            readout_tail: "gpu",
            default_at: 120,
            uniform_x_source: |step| source(step as usize),
        };
        pump::install(app, Scene::Em, spec, shot, at);
    }
}
