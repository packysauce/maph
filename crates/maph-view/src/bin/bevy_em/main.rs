//! The field on the GPU: maph writes the compute kernel, Bevy dispatches it.
//!
//! There is no shader source in this file. [`maph::pipeline::em::kernel`] emits the whole module — the generated step
//! function, the two dispatches, the wall, the source and the plot — and this file only decides what the family is:
//! three field buffers, two lattice dispatches, the Ricker wavelet in the uniform's third slot. The pump itself is the
//! shared [`pump`] module.
//!
//! `cargo run -p maph-view --features bevy --bin bevy-em`
//! `cargo run -p maph-view --features bevy --bin bevy-em -- --screenshot out/em.png` writes one frame and exits.

use bevy::render::render_resource::TextureFormat;

use maph::pipeline::em::{COURANT, SIZE, kernel, source};

#[path = "../em/mod.rs"]
mod pump;

use pump::{Dispatch, Spec, UniformX};

/// The plot's side in pixels, and the workgroup's side.
const PIXELS: u32 = SIZE as u32;
const WORKGROUP: u32 = 8;

fn main() {
    let (shot, at) = pump::args_shot_at(120);
    let spec = Spec {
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
    pump::run(spec, shot, at);
}
