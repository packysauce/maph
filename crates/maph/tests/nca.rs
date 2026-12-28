//! Neural Patterns tests: the neuralpatterns.io 3x3 scalar CA on a torus.

use maph::pipeline::nca::{
    Activation, Initial, Kernel, Nca, ScalarField, initial_state, preset, presets,
};

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn full_symmetry_reduces_the_stencil_to_three_parameters() {
    let k = Kernel::random(7, -1.0, 1.0, false, false, true);
    let v = k.0;
    assert_eq!([v[0], v[2], v[6], v[8]], [v[0]; 4], "corners");
    assert_eq!([v[1], v[3], v[5], v[7]], [v[1]; 4], "edges");
    assert_eq!(k.full_symmetric(), k, "full symmetry is idempotent");
    let h = Kernel::random(7, -1.0, 1.0, true, false, false);
    assert_eq!([h.0[6], h.0[7], h.0[8]], [h.0[0], h.0[1], h.0[2]]);
    let vv = Kernel::random(7, -1.0, 1.0, false, true, false);
    assert_eq!([vv.0[2], vv.0[5], vv.0[8]], [vv.0[0], vv.0[3], vv.0[6]]);
}

#[test]
fn game_of_life_blinker_oscillates_on_the_torus() {
    let (nca, _) = preset("game_of_life").expect("preset");
    let mut field = ScalarField::new(8, 8);
    for y in 2..=4 {
        field.set(3, y, 1.0);
    }
    let horizontal = field.step(&nca);
    for x in 2..=4 {
        assert!(
            approx(horizontal.get(x as isize, 3), 1.0),
            "horizontal at {x}"
        );
    }
    let mut expected = ScalarField::new(8, 8);
    for x in 2..=4 {
        expected.set(x, 3, 1.0);
    }
    assert_eq!(horizontal, expected);
    let vertical_again = horizontal.step(&nca);
    assert_eq!(vertical_again, field);
}

#[test]
fn the_convolution_wraps_around_the_torus() {
    let nca = Nca {
        kernel: Kernel([0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        activation: Activation::Identity,
        persistent: false,
        skip_frames: false,
        quantize: false,
    };
    let mut field = ScalarField::new(8, 8);
    field.set(3, 7, 1.0);
    let next = field.step(&nca);
    // index 1 is offset (0,-1): target (3,0) reads source (3,7) across the wrap.
    assert!(approx(next.get(3, 0), 1.0));
    assert_eq!(next.cells.iter().filter(|v| **v != 0.0).count(), 1);
}

#[test]
fn quantization_is_the_websites_eight_bit_rounding() {
    let nca = Nca {
        kernel: Kernel([0.0; 9]).with_center(),
        activation: Activation::Identity,
        persistent: false,
        skip_frames: false,
        quantize: true,
    };
    let mut field = ScalarField::new(4, 4);
    field.set(1, 1, 0.3);
    let next = field.step(&nca);
    assert!(approx(next.get(1, 1), (0.3f32 * 255.0).round() / 255.0));
}

trait WithCenter {
    fn with_center(self) -> Self;
}
impl WithCenter for Kernel {
    fn with_center(mut self) -> Self {
        self.0[4] = 1.0;
        self
    }
}

#[test]
fn initial_states_are_deterministic_and_shaped() {
    let a = initial_state(Initial::Random, 8, 8, 99);
    let b = initial_state(Initial::Random, 8, 8, 99);
    let c = initial_state(Initial::Random, 8, 8, 100);
    assert_eq!(a, b);
    assert_ne!(a, c);
    let center = initial_state(Initial::Center, 8, 8, 0);
    assert!(approx(center.get(4, 4), 1.0));
    assert_eq!(center.cells.iter().filter(|v| **v != 0.0).count(), 1);
    let top = initial_state(Initial::CenterTop, 8, 8, 0);
    assert!(approx(top.get(4, 0), 1.0));
    let bits = initial_state(Initial::RandomBool, 8, 8, 5);
    assert!(bits.cells.iter().all(|v| *v == 0.0 || *v == 1.0));
}

#[test]
fn every_preset_steps_finitely_and_stays_in_range_where_quantized() {
    let names: Vec<&str> = presets().iter().map(|(name, _, _)| *name).collect();
    assert_eq!(names.len(), 9);
    for (name, nca, init) in presets() {
        let field = nca.init(init, 16, 16, 42);
        let after = field.run(&nca, 8);
        assert!(
            after.cells.iter().all(|v| v.is_finite()),
            "{name}: non-finite cell"
        );
        if nca.quantize {
            assert!(
                after.cells.iter().all(|v| (0.0..=1.0).contains(v)),
                "{name}: quantized cell outside [0,1]"
            );
        }
    }
}

#[test]
fn the_worms_activation_fixes_zero_and_the_pathways_gaussian_peaks_at_its_center() {
    let worms = preset("worms").expect("worms").0;
    assert!(approx(worms.activation.apply(0.0), 0.0));
    assert!(worms.activation.apply(1.0) > 0.0);
    let pathways = preset("pathways").expect("pathways").0;
    assert!(approx(pathways.activation.apply(3.5), 1.0));
    assert!(pathways.activation.apply(0.0) < 1.0);
}

#[test]
fn python_style_source_snippet_is_present_for_each_activation() {
    for activation in [
        Activation::Identity,
        Activation::Sin,
        Activation::Square,
        Activation::Abs,
        Activation::AbsScaled(1.2),
        Activation::Tanh,
        Activation::InverseGaussianExp2(0.6),
        Activation::InverseGaussianQuadratic(0.89),
        Activation::GaussianShifted(3.5),
        Activation::Indicator(&[3.0, 11.0, 12.0]),
    ] {
        let source = activation.glsl_source();
        assert!(source.contains("float activation(float x)"));
    }
}

#[test]
fn rule30_uses_the_persistent_latch() {
    let (nca, init) = preset("rule30").expect("rule30");
    assert!(nca.persistent);
    let field = nca.init(init, 16, 4, 0);
    let after = field.step(&nca);
    // persistent: the centre_top cell stays live forever
    assert!(approx(after.get(8, 0), 1.0));
}

#[test]
fn the_gpu_module_carries_the_bindings_and_activation() {
    let (nca, _) = preset("worms").expect("worms");
    let wgsl = nca.wgsl_module(256);
    assert!(wgsl.contains("@group(0) @binding(0) var<storage, read> src: array<f32>"));
    assert!(wgsl.contains("texture_storage_2d<rgba16float, write>"));
    assert!(wgsl.contains("@compute @workgroup_size(8, 8)"));
    assert!(wgsl.contains("const SIZE: u32 = 256u;"));
    assert!(wgsl.contains("exp("));
}

use maph::pipeline::nca::{CHANNELS, MultiField, MultiNca};

#[test]
fn a_lifted_scalar_preset_matches_the_scalar_field_in_channel_zero() {
    let (scalar, _) = preset("game_of_life").expect("gol");
    let multi = MultiNca::from_scalar(scalar);
    let start_scalar = scalar.init(Initial::RandomBool, 8, 8, 11);
    let start_multi = multi.init(Initial::RandomBool, 8, 8, 11);
    let a = start_scalar.run(&scalar, 4);
    let b = start_multi.run(&multi, 4);
    for y in 0..8 {
        for x in 0..8 {
            assert!(approx(a.get(x, y), b.get(x as isize, y as isize)[0]));
        }
    }
}

#[test]
fn a_wide_stencil_wraps_around_the_torus() {
    let mut nca = MultiNca::blank(2, Activation::Identity, false);
    assert_eq!(nca.side(), 5);
    nca.set_weight(0, 0, 2, 0, 1.0);
    let mut field = MultiField::new(8, 8);
    field.set(2, 0, [1.0, 0.0, 0.0, 0.0]);
    let next = field.step(&nca);
    // target (0,0) reads source (2,0) through the radius-2 stencil
    assert!(approx(next.get(0, 0)[0], 1.0));
    assert_eq!(next.get(1, 0)[0], 0.0);
}

#[test]
fn virtual_photons_use_the_hidden_channel_and_stay_finite() {
    let (nca, init) = MultiNca::from_preset("virtual_photons").expect("virtual_photons");
    assert_eq!(nca.activations.len(), CHANNELS);
    assert!(nca.rgb);
    let field = nca.init(init, 16, 16, 3);
    let after = field.run(&nca, 5);
    assert!(after.cells.iter().all(|v| v.is_finite()));
    let hidden_nonzero = (0..16)
        .flat_map(|y| (0..16).map(move |x| (x, y)))
        .filter(|&(x, y)| after.get(x, y)[3] != 0.0)
        .count();
    assert!(hidden_nonzero > 0, "the hidden channel must participate");
    let visible_nonzero = (0..16)
        .flat_map(|y| (0..16).map(move |x| (x, y)))
        .filter(|&(x, y)| after.get(x, y)[0] != 0.0)
        .count();
    assert!(visible_nonzero > 0);
}

#[test]
fn multi_channel_gpu_module_carries_vec4_bindings_and_hidden_channel_terms() {
    let (nca, _) = MultiNca::from_preset("virtual_photons").expect("virtual_photons");
    let wgsl = nca.wgsl_module(256);
    assert!(wgsl.contains("var<storage, read> src: array<vec4<f32>>"));
    assert!(wgsl.contains("var<storage, read_write> dst: array<vec4<f32>>"));
    assert!(wgsl.contains("vec4<f32>(v0, v1, v2, v3)"));
    assert!(wgsl.contains(".w"), "hidden channel terms must be emitted");
    assert!(wgsl.contains("fn act3"));
}

#[test]
fn random_radius_two_multi_nca_stays_finite() {
    let nca = MultiNca::random(2, 42, true);
    let field = nca.init(Initial::Random, 12, 12, 1);
    let after = field.run(&nca, 3);
    assert!(after.cells.iter().all(|v| v.is_finite()));
}

#[test]
fn tanh_does_not_overflow_for_large_inputs() {
    for x in [50.0f32, -50.0, 1.0e6, -1.0e6] {
        let y = Activation::Tanh.apply(x);
        assert!(y.is_finite(), "tanh({x}) = {y}");
        assert!((y.abs() - 1.0).abs() < 1e-6);
    }
    assert_eq!(Activation::Tanh.apply(0.0), 0.0);
}
