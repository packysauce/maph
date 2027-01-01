//! The 2D view of Fields: TMz on 128² cells, the kernel emitted by
//! `maph::pipeline::em` and dispatched by Bevy.
//!
//! The pump is included as this view's own module copy, so its resource types
//! are distinct from the cube view's — both views coexist in the one app.

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use maph::pipeline::em::{COURANT, SIZE, kernel, source};

use super::FieldsView;
use crate::apps::AppId;

#[path = "pump.rs"]
mod pump;

use pump::{Dispatch, Spec, UniformX};

/// The plot's side in pixels, and the workgroup's side.
const PIXELS: u32 = SIZE as u32;
const WORKGROUP: u32 = 8;

/// Register the plane view's pump, its setup and its per-frame systems.
pub fn install(app: &mut App) {
    let spec = Spec {
        app: AppId::Fields,
        panel_title: "maph / fields · 2d compute",
        headline: format!("TMz on {SIZE}\u{b2} cells"),
        blurb: "Two dispatches a step: H from the old E, then E from the new H. The kernel — the \
                step, the wall, the source and the plot — is emitted by maph; this app only \
                binds buffers and dispatches.",
        kernel_text: kernel().expect("the kernel emits"),
        plot_format: TextureFormat::Rgba16Float,
        plot_pixels: PIXELS,
        // The window's content area is ~998×677: a 640 px plot fits whole,
        // with the panel overlaid at the left.
        sprite: 640.0,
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
        readout_tail: "gpu 2d",
        uniform_x_source: |step| source(step as usize),
    };
    pump::install(app, FieldsView::Plane, spec);
}
