//! The 3D view of Fields: the Yee cube on 32³ cells, the kernel (with its
//! raymarch) emitted by `maph::pipeline::em3` and dispatched by Bevy.
//!
//! The pump is included as this view's own module copy, so its resource types
//! are distinct from the plane view's — both views coexist in the one app.

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use maph::pipeline::em3::{COURANT, Field, SIZE, kernel};

use super::FieldsView;
use crate::apps::AppId;

#[path = "pump.rs"]
mod pump;

use pump::{Dispatch, Spec, UniformX};

/// The plot's side in pixels, and the two workgroup sides: the lattice steps `4³` at a time, the plot `8²`.
const PIXELS: u32 = 512;
const STEP_GROUP: u32 = 4;

/// Register the cube view's pump, its setup and its per-frame systems.
pub fn install(app: &mut App) {
    // The seed is the CPU `Field`'s own, byte for byte: the oracle decides what the lattice starts as.
    let mut field = Field::new(SIZE);
    field.seed(6.0);
    let field_bytes = (SIZE * SIZE * SIZE * core::mem::size_of::<f32>()) as u64;
    let mut seed = vec![0u8; field_bytes as usize];
    for (index, value) in field.ez().iter().enumerate() {
        seed[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }

    let spec = Spec {
        app: AppId::Fields,
        panel_title: "maph / fields · 3d compute",
        headline: format!("Yee cube, {SIZE}\u{b3} cells"),
        blurb: "Six components, two dispatches a step: H from the old E forward, then E from the \
                new H backward — the alternation the stability criterion asks for. The kernel, \
                including the raymarch, is emitted by maph; this app binds and dispatches.",
        kernel_text: kernel().expect("the kernel emits"),
        plot_format: TextureFormat::Rgba8Unorm,
        plot_pixels: PIXELS,
        // The raymarch renders into a square texture; 600 px fits the window's
        // content area whole, with the panel overlaid at the left.
        sprite: 600.0,
        buffers: &["em3.ex", "em3.ey", "em3.ez", "em3.hx", "em3.hy", "em3.hz"],
        entries: &["step_h", "step_e", "plot_volume"],
        lattice_side: SIZE as u32,
        step_workgroup: [STEP_GROUP, STEP_GROUP, STEP_GROUP],
        dispatches: &[
            (0, Dispatch::Lattice),
            (1, Dispatch::Lattice),
            (2, Dispatch::Plot),
        ],
        uniform_x: UniformX::Yaw,
        courant: COURANT,
        size: SIZE as u32,
        field_bytes,
        // H is zero at rest; E is the seed, taken from the same `Field` the CPU oracle runs. Writing zeros here
        // instead is a black cube at any step count, which reads exactly like a broken shader.
        restart_seed: Some((2, seed)),
        readout_tail: "gpu 3d",
        uniform_x_source: |_| f32::NAN,
    };
    pump::install(app, FieldsView::Volume, spec);
}
