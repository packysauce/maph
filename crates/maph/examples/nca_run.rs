//! The neural patterns bin: the maph-lane runner for the neuralpatterns.io
//! NCA (pipeline/nca.rs, the #245 merge) — the sibling's wgpu/Bevy carriers
//! went with the mrna worktree, so this is the honest in-repo run: a few
//! canonical kernel/activation pairs, the growth census, and the
//! still-alive fraction after a fixed frame budget.
//!
//! The primitive map (the rule-110 bridge's doc-comment, #246): the NCA's
//! perception kernel = the machine's linear lane; the pointwise activation
//! (including the Indicator value-set) = the selection bulk. Same
//! two-piece architecture as the machine and rule-110.

use maph::pipeline::nca::{Activation, Initial, Kernel, Nca};

fn alive(f: &maph::pipeline::nca::ScalarField) -> f32 {
    let cells = &f.cells;
    let n = cells.len();
    if n == 0 {
        return 0.0;
    }
    cells.iter().filter(|&&x| x > 0.0).count() as f32 / n as f32
}

fn run_one(name: &str, nca: &Nca, width: usize, height: usize, frames: usize, seed: u64) {
    let f0 = nca.init(Initial::Random, width, height, seed);
    let a0 = alive(&f0);
    let f = f0.run(nca, frames);
    let a = alive(&f);
    let cells = &f.cells;
    let vmax = cells.iter().cloned().fold(0.0f32, f32::max);
    println!("{name:24} alive {a0:.2} -> {a:.2} after {frames} frames, vmax {vmax:.3}",);
}

fn main() {
    let w = 64;
    let h = 64;
    let frames = 64;

    // the D4-symmetric blur-and-threshold: the classic grower shape
    let smooth = Kernel::from_rows([0.1, 0.2, 0.1, 0.2, 0.4, 0.2, 0.1, 0.2, 0.1])
        .h_symmetric()
        .v_symmetric()
        .full_symmetric();
    run_one(
        "smooth+tanh",
        &Nca {
            kernel: smooth,
            activation: Activation::Tanh,
            persistent: false,
            skip_frames: false,
            quantize: false,
        },
        w,
        h,
        frames,
        7,
    );

    // the edge detector with the hard gate: the pattern-carrying shape
    let sobelish = Kernel::from_rows([-1.0, -1.0, -1.0, -1.0, 9.0, -1.0, -1.0, -1.0, -1.0]);
    run_one(
        "sobel+tanh",
        &Nca {
            kernel: sobelish,
            activation: Activation::Tanh,
            persistent: false,
            skip_frames: false,
            quantize: false,
        },
        w,
        h,
        frames,
        11,
    );

    // the indicator value-set activation: the explicit selection-table shape
    // (the bridge's correction lane's cousin) on the smooth kernel
    run_one(
        "smooth+indicator",
        &Nca {
            kernel: smooth,
            activation: Activation::Indicator(&[0.0, 0.25, 0.5, 0.75]),
            persistent: false,
            skip_frames: false,
            quantize: false,
        },
        w,
        h,
        frames,
        13,
    );

    // persistence on: nonzero cells keep their value (the web toy's grow mode)
    run_one(
        "smooth+tanh+persist",
        &Nca {
            kernel: smooth,
            activation: Activation::Tanh,
            persistent: true,
            skip_frames: false,
            quantize: false,
        },
        w,
        h,
        frames,
        17,
    );

    // the quantized web-toy mode (8-bit texture arithmetic)
    run_one(
        "smooth+tanh+8bit",
        &Nca {
            kernel: smooth,
            activation: Activation::Tanh,
            persistent: false,
            skip_frames: false,
            quantize: true,
        },
        w,
        h,
        frames,
        19,
    );

    println!("the neural patterns bin: five configurations, the growth census above.");
}
