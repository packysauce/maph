//! Neural Patterns: the neuralpatterns.io 3x3 scalar neural cellular automaton.
//!
//! Source: <https://neuralpatterns.io> / MaxRobinsonTheGreat/NeuralPatterns (MIT).
//! The whole toy is one rule on a wrapped 2D torus:
//!
//! ```text
//! x'(r,c) = activation( sum_{i,j=-1..1} K[i,j] * x(r+i, c+j) )
//! ```
//!
//! with a 3x3 kernel `K` (nine floats), an activation function, optional per-cell persistence
//! (nonzero cells keep their value), optional 8-bit quantization (the web toy stores the state
//! in an UNSIGNED_BYTE RGBA texture), and `skip_frames` running four substeps per displayed
//! frame. The kernel's symmetries are the reflection group on the 3x3 stencil: horizontal and
//! vertical mirrors, and the full D4-invariant form `[a b a; b c b; a b a]`.
//!
//! Search terms: neural cellular automaton, NCA, convolution CA, neuralpatterns, torus CA.

/// Neighbour offsets in the website's kernel order: indices 0..8 are
/// `(1,-1), (0,-1), (-1,-1), (1,0), (0,0), (-1,0), (1,1), (0,1), (-1,1)`.
pub const OFFSETS: [(i32, i32); 9] = [
    (1, -1),
    (0, -1),
    (-1, -1),
    (1, 0),
    (0, 0),
    (-1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
];

/// A 3x3 convolution kernel, row-major in the website's shader order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kernel(pub [f32; 9]);

impl Kernel {
    /// Kernel from row-major display order `[a b c; d e f; g h i]`.
    pub const fn from_rows(rows: [f32; 9]) -> Self {
        Self(rows)
    }

    /// Horizontal mirror: bottom row copies the top row (`k6=k0, k7=k1, k8=k2`).
    pub fn h_symmetric(mut self) -> Self {
        self.0[6] = self.0[0];
        self.0[7] = self.0[1];
        self.0[8] = self.0[2];
        self
    }

    /// Vertical mirror: right column copies the left column (`k2=k0, k5=k3, k8=k6`).
    pub fn v_symmetric(mut self) -> Self {
        self.0[2] = self.0[0];
        self.0[5] = self.0[3];
        self.0[8] = self.0[6];
        self
    }

    /// Full symmetry: `[a b a; b c b; a b a]` (three free parameters).
    pub fn full_symmetric(mut self) -> Self {
        self.0[3] = self.0[1];
        self = self.h_symmetric();
        self = self.v_symmetric();
        self
    }

    /// Deterministic random kernel with the website's range and symmetry switches.
    pub fn random(seed: u64, min: f32, max: f32, h: bool, v: bool, full: bool) -> Self {
        let mut state = seed;
        let mut values = [0.0f32; 9];
        for slot in &mut values {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            let unit = (z >> 11) as f32 / ((1u64 << 53) as f32);
            *slot = min + unit * (max - min);
        }
        let mut kernel = Self(values);
        if full {
            kernel = kernel.full_symmetric();
        } else {
            if h {
                kernel = kernel.h_symmetric();
            }
            if v {
                kernel = kernel.v_symmetric();
            }
        }
        kernel
    }
}

/// Activation functions from the neuralpatterns.io snippets plus the two boolean presets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Activation {
    /// `x`
    Identity,
    /// `sin(x)`
    Sin,
    /// `x^2`
    Square,
    /// `abs(x)`
    Abs,
    /// `abs(scale * x)` (Waves uses 1.2)
    AbsScaled(f32),
    /// `(exp(2x)-1)/(exp(2x)+1)`
    Tanh,
    /// `1 - 2^(-scale * x^2)` (Worms uses 0.6)
    InverseGaussianExp2(f32),
    /// `1 - 1/(scale * x^2 + 1)` (Slime mold 0.89, Mitosis 0.9)
    InverseGaussianQuadratic(f32),
    /// `2^(-(x - center)^2)` (Pathways center 3.5)
    GaussianShifted(f32),
    /// `1` if `x` equals one of the listed integer values (mod small tolerance), else `0`.
    Indicator(&'static [f32]),
}

impl Activation {
    /// A short name, for under-the-hood displays.
    pub fn name(self) -> &'static str {
        match self {
            Activation::Identity => "identity",
            Activation::Sin => "sin",
            Activation::Square => "square",
            Activation::Abs => "abs",
            Activation::AbsScaled(_) => "abs-scaled",
            Activation::Tanh => "tanh",
            Activation::InverseGaussianExp2(_) => "inv-gaussian-exp2",
            Activation::InverseGaussianQuadratic(_) => "inv-gaussian-quad",
            Activation::GaussianShifted(_) => "gaussian-shifted",
            Activation::Indicator(_) => "indicator",
        }
    }

    /// Evaluate the activation.
    pub fn apply(self, x: f32) -> f32 {
        match self {
            Activation::Identity => x,
            Activation::Sin => x.sin(),
            Activation::Square => x * x,
            Activation::Abs => x.abs(),
            Activation::AbsScaled(scale) => (scale * x).abs(),
            Activation::Tanh => x.tanh(),
            Activation::InverseGaussianExp2(scale) => {
                1.0 - (-scale * x * x * core::f32::consts::LN_2).exp()
            }
            Activation::InverseGaussianQuadratic(scale) => 1.0 - 1.0 / (scale * x * x + 1.0),
            Activation::GaussianShifted(center) => {
                let d = x - center;
                (-(d * d) * core::f32::consts::LN_2).exp()
            }
            Activation::Indicator(values) => {
                if values.iter().any(|v| (x - v).abs() < 1e-4) {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    /// The GLSL `activation` function from the website, for shader lowering / reference.
    pub fn glsl_source(self) -> String {
        match self {
            Activation::Identity => "float activation(float x) { return x; }".to_string(),
            Activation::Sin => "float activation(float x) { return sin(x); }".to_string(),
            Activation::Square => "float activation(float x) { return pow(x, 2.); }".to_string(),
            Activation::Abs => "float activation(float x) { return abs(x); }".to_string(),
            Activation::AbsScaled(s) => {
                format!("float activation(float x) {{ return abs({s:.6} * x); }}")
            }
            Activation::Tanh => {
                "float activation(float x) { return (exp(2.*x)-1.)/(exp(2.*x)+1.); }".to_string()
            }
            Activation::InverseGaussianExp2(s) => format!(
                "float activation(float x) {{ return -1./pow(2., ({s:.6}*pow(x,2.)))+1.; }}"
            ),
            Activation::InverseGaussianQuadratic(s) => {
                format!("float activation(float x) {{ return -1./({s:.6}*pow(x,2.)+1.)+1.; }}")
            }
            Activation::GaussianShifted(c) => {
                format!("float activation(float x) {{ return 1./pow(2., (pow(x-{c:.6}, 2.))); }}")
            }
            Activation::Indicator(values) => {
                let joined = values
                    .iter()
                    .map(|v| format!("{v:.0}"))
                    .collect::<Vec<_>>()
                    .join(" || x == ");
                format!(
                    "float activation(float x) {{ if (x == {joined}) {{ return 1.; }} return 0.; }}"
                )
            }
        }
    }
}

/// An NCA configuration: kernel + activation + the website's display knobs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nca {
    pub kernel: Kernel,
    pub activation: Activation,
    /// Nonzero cells keep their value instead of updating.
    pub persistent: bool,
    /// The website's "skip frames": four update substeps per displayed frame.
    pub skip_frames: bool,
    /// Quantize each cell to 8-bit UNSIGNED_BYTE `[0,1]`, as the WebGL texture does.
    pub quantize: bool,
}

/// Initial-state modes from the website.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Initial {
    Empty,
    Random,
    RandomBool,
    Center,
    CenterTop,
}

/// A scalar field on a `width x height` torus.
#[derive(Clone, Debug, PartialEq)]
pub struct ScalarField {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<f32>,
}

impl ScalarField {
    /// An all-zero field.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![0.0; width * height],
        }
    }

    /// Build a field from a flat row-major list.
    pub fn from_cells(width: usize, height: usize, cells: Vec<f32>) -> Self {
        assert_eq!(cells.len(), width * height);
        Self {
            width,
            height,
            cells,
        }
    }

    /// Read a cell with toroidal wrap.
    pub fn get(&self, x: isize, y: isize) -> f32 {
        let xx = x.rem_euclid(self.width as isize) as usize;
        let yy = y.rem_euclid(self.height as isize) as usize;
        self.cells[yy * self.width + xx]
    }

    /// Write a cell with toroidal wrap.
    pub fn set(&mut self, x: isize, y: isize, value: f32) {
        let xx = x.rem_euclid(self.width as isize) as usize;
        let yy = y.rem_euclid(self.height as isize) as usize;
        self.cells[yy * self.width + xx] = value;
    }

    /// Quantize every cell to the nearest 8-bit UNSIGNED_BYTE value in `[0,1]`.
    pub fn quantized(mut self) -> Self {
        for cell in &mut self.cells {
            *cell = quantize(*cell);
        }
        self
    }

    /// One update: 3x3 convolution on the torus, activation, optional persistence/quantization.
    pub fn step(&self, nca: &Nca) -> Self {
        let mut next = Self::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let current = self.cells[y * self.width + x];
                let value = if nca.persistent && current != 0.0 {
                    current
                } else {
                    let mut sum = 0.0f32;
                    for (k, (dx, dy)) in OFFSETS.iter().enumerate() {
                        sum += nca.kernel.0[k]
                            * self.get(x as isize + *dx as isize, y as isize + *dy as isize);
                    }
                    nca.activation.apply(sum)
                };
                next.cells[y * self.width + x] = if nca.quantize { quantize(value) } else { value };
            }
        }
        next
    }

    /// One displayed frame: `skip_frames` runs four substeps, otherwise one.
    pub fn frame(&self, nca: &Nca) -> Self {
        let passes = if nca.skip_frames { 4 } else { 1 };
        let mut field = self.clone();
        for _ in 0..passes {
            field = field.step(nca);
        }
        field
    }

    /// Run `frames` displayed frames.
    pub fn run(&self, nca: &Nca, frames: usize) -> Self {
        let mut field = self.clone();
        for _ in 0..frames {
            field = field.frame(nca);
        }
        field
    }
}

fn quantize(x: f32) -> f32 {
    ((x.clamp(0.0, 1.0) * 255.0).round()) / 255.0
}

/// Generate an initial state with the website's modes (deterministic for a given seed).
pub fn initial_state(kind: Initial, width: usize, height: usize, seed: u64) -> ScalarField {
    let mut field = ScalarField::new(width, height);
    let mut state = seed;
    let mut next_unit = || -> f32 {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 11) as f32 / ((1u64 << 53) as f32)
    };
    match kind {
        Initial::Empty => {}
        Initial::Random => {
            for cell in &mut field.cells {
                *cell = next_unit();
            }
        }
        Initial::RandomBool => {
            for cell in &mut field.cells {
                *cell = if next_unit() < 0.5 { 0.0 } else { 1.0 };
            }
        }
        Initial::Center => {
            field.set((width / 2) as isize, (height / 2) as isize, 1.0);
        }
        Initial::CenterTop => {
            field.set((width / 2) as isize, 0, 1.0);
        }
    }
    field
}

impl Nca {
    /// Initial state, quantized when `quantize` is set (the web toy's texture is 8-bit).
    pub fn init(&self, kind: Initial, width: usize, height: usize, seed: u64) -> ScalarField {
        let field = initial_state(kind, width, height, seed);
        if self.quantize {
            field.quantized()
        } else {
            field
        }
    }

    /// Emit a WGSL compute module for a `size x size` torus, for a GPU host (Bevy/wgpu).
    ///
    /// Bindings: 0 = read-only storage array `f32`, 1 = read-write storage array `f32`,
    /// 2 = `rgba16float` write-only storage texture plot. Entry point: `step`.
    /// The kernel is the same 3x3 convolution + activation on the torus, in full `f32`.
    pub fn wgsl_module(&self, size: usize) -> String {
        let k = self.kernel.0;
        let terms: Vec<String> = (0..9)
            .map(|i| {
                let (dx, dy) = OFFSETS[i];
                format!("    {:.9} * at(xi + {dx}, yi + {dy})", k[i])
            })
            .collect();
        let activation = match self.activation {
            Activation::Identity => "return x;".to_string(),
            Activation::Sin => "return sin(x);".to_string(),
            Activation::Square => "return x * x;".to_string(),
            Activation::Abs => "return abs(x);".to_string(),
            Activation::AbsScaled(s) => format!("return abs({s:.9} * x);"),
            Activation::Tanh => "return tanh(x);".to_string(),
            Activation::InverseGaussianExp2(s) => {
                format!("return 1.0 - exp(-{:.9} * x * x * 0.6931471805599453);", s)
            }
            Activation::InverseGaussianQuadratic(s) => {
                format!("return 1.0 - 1.0 / ({:.9} * x * x + 1.0);", s)
            }
            Activation::GaussianShifted(c) => format!(
                "let d = x - {:.9}; return exp(-(d * d) * 0.6931471805599453);",
                c
            ),
            Activation::Indicator(values) => {
                let checks: Vec<String> = values
                    .iter()
                    .map(|v| format!("abs(x - {v:.6}) < 1e-4"))
                    .collect();
                format!("if ({}) {{ return 1.0; }} return 0.0;", checks.join(" || "))
            }
        };
        let carry = if self.persistent {
            "    if (current != 0.0) { value = current; }\n"
        } else {
            ""
        };
        format!(
            r#"// neuralpatterns-style 3x3 scalar NCA on a {size}x{size} torus (WGSL, full f32)
const SIZE: u32 = {size}u;
const PERSISTENT: bool = {persistent};
@group(0) @binding(0) var<storage, read> src: array<f32>;
@group(0) @binding(1) var<storage, read_write> dst: array<f32>;
@group(0) @binding(2) var plot: texture_storage_2d<rgba16float, write>;


fn at(xi: i32, yi: i32) -> f32 {{
    let s = i32(SIZE);
    let xx = u32(((xi % s) + s) % s);
    let yy = u32(((yi % s) + s) % s);
    return src[yy * SIZE + xx];
}}

fn activate(x: f32) -> f32 {{
    {activation}
}}

@compute @workgroup_size(8, 8)
fn step(@builtin(global_invocation_id) id: vec3<u32>) {{
    if (id.x >= SIZE || id.y >= SIZE) {{
        return;
    }}
    let xi = i32(id.x);
    let yi = i32(id.y);
    let sum =
{sum};
    var value = activate(sum);
    let current = src[id.y * SIZE + id.x];
{carry}    dst[id.y * SIZE + id.x] = value;
    let shade = clamp(value, 0.0, 1.0);
    textureStore(plot, vec2<u32>(id.x, id.y), vec4<f32>(shade, shade, shade, 1.0));
}}
"#,
            sum = terms.join(" +\n"),
            persistent = self.persistent,
            carry = carry
        )
    }
}

/// The plot palettes, applied where the WGSL writes the picture. Index
/// 0 is the plain grayscale the web toy shows; 1-4 are cosine
/// gradients (a + b*cos(2pi(c*t + d))) tuned to the house palette.
pub const PALETTES: [&str; 5] = ["gray", "ember", "ice", "orchid", "spectrum"];

const PAINT_WGSL: &str = r#"
struct Paint {
    pal: u32,
    _p0: u32,
    _p1: u32,
    _p2: u32,
};
@group(0) @binding(3) var<uniform> paint: Paint;

fn cos_palette(t: f32, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    return clamp(a + b * cos(6.2831853 * (c * t + d)), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn paint_colour(t: f32) -> vec3<f32> {
    switch paint.pal {
        case 1u: { return cos_palette(t, vec3<f32>(0.46, 0.34, 0.20), vec3<f32>(0.55, 0.48, 0.38), vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.04, 0.14, 0.26)); } // ember
        case 2u: { return cos_palette(t, vec3<f32>(0.20, 0.34, 0.42), vec3<f32>(0.36, 0.42, 0.46), vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.60, 0.84, 0.04)); } // ice
        case 3u: { return cos_palette(t, vec3<f32>(0.44, 0.24, 0.40), vec3<f32>(0.44, 0.38, 0.40), vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.30, 0.74, 0.54)); } // orchid
        case 4u: { return cos_palette(t, vec3<f32>(0.50, 0.50, 0.50), vec3<f32>(0.50, 0.50, 0.50), vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.00, 0.33, 0.67)); } // spectrum
        default:  { return vec3<f32>(t, t, t); } // gray
    }
}
"#;

/// Four channels per cell: visible channels (the RGB plot) and hidden carriers ("proteins",
/// "virtual photons") that participate in the update but are never drawn unless selected.
pub const CHANNELS: usize = 4;

/// The WGSL body of an activation function.
fn activation_wgsl(activation: Activation) -> String {
    match activation {
        Activation::Identity => "return x;".to_string(),
        Activation::Sin => "return sin(x);".to_string(),
        Activation::Square => "return x * x;".to_string(),
        Activation::Abs => "return abs(x);".to_string(),
        Activation::AbsScaled(s) => format!("return abs({s:.9} * x);"),
        Activation::Tanh => "return tanh(x);".to_string(),
        Activation::InverseGaussianExp2(s) => {
            format!("return 1.0 - exp(-{:.9} * x * x * 0.6931471805599453);", s)
        }
        Activation::InverseGaussianQuadratic(s) => {
            format!("return 1.0 - 1.0 / ({:.9} * x * x + 1.0);", s)
        }
        Activation::GaussianShifted(c) => format!(
            "let d = x - {:.9}; return exp(-(d * d) * 0.6931471805599453);",
            c
        ),
        Activation::Indicator(values) => {
            let checks: Vec<String> = values
                .iter()
                .map(|v| format!("abs(x - {v:.6}) < 1e-4"))
                .collect();
            format!("if ({}) {{ return 1.0; }} return 0.0;", checks.join(" || "))
        }
    }
}

/// A multi-channel NCA: four channels per cell, arbitrary stencil radius `r` (side `2r+1`),
/// and a per-output-channel 3D kernel `K[out][inp][dy][dx]`.
///
/// The first three channels are the display's RGB; channel 3 (and any channel not selected)
/// is a hidden carrier. This is the step past neuralpatterns.io: full `f32` storage, cross-channel
/// coupling, arbitrary activation per channel, and stencils wider than 3x3.
#[derive(Clone, Debug, PartialEq)]
pub struct MultiNca {
    pub radius: usize,
    /// Row-major `[out][inp][dy+r][dx+r]`, length `CHANNELS*CHANNELS*side*side`.
    pub kernels: Vec<f32>,
    pub activations: [Activation; CHANNELS],
    pub bias: [f32; CHANNELS],
    pub persistent: bool,
    pub quantize: bool,
    pub skip_frames: bool,
    /// True: plot channels 0,1,2 as RGB; false: plot channel 0 as grayscale.
    pub rgb: bool,
}

impl MultiNca {
    /// Stencil side length: `2 * radius + 1`.
    pub fn side(&self) -> usize {
        2 * self.radius + 1
    }

    /// Build a four-channel NCA with zero kernels and the given activations.
    pub fn blank(radius: usize, activation: Activation, rgb: bool) -> Self {
        let side = 2 * radius + 1;
        Self {
            radius,
            kernels: vec![0.0; CHANNELS * CHANNELS * side * side],
            activations: [activation; CHANNELS],
            bias: [0.0; CHANNELS],
            persistent: false,
            quantize: false,
            skip_frames: false,
            rgb,
        }
    }

    /// Set one stencil weight, `dx` and `dy` in `-radius..=radius`.
    pub fn set_weight(&mut self, out: usize, inp: usize, dx: isize, dy: isize, value: f32) {
        let r = self.radius as isize;
        assert!(out < CHANNELS && inp < CHANNELS);
        assert!(dx.abs() <= r && dy.abs() <= r, "weight outside the stencil");
        let side = self.side();
        let index =
            (out * CHANNELS + inp) * side * side + (dy + r) as usize * side + (dx + r) as usize;
        self.kernels[index] = value;
    }

    /// Read one stencil weight.
    pub fn weight(&self, out: usize, inp: usize, dx: isize, dy: isize) -> f32 {
        let r = self.radius as isize;
        let side = self.side();
        self.kernels
            [(out * CHANNELS + inp) * side * side + (dy + r) as usize * side + (dx + r) as usize]
    }

    /// Lift a scalar `Nca` into channel 0; the three hidden channels start with zero kernels.
    pub fn from_scalar(nca: Nca) -> Self {
        let mut multi = Self::blank(1, nca.activation, false);
        multi.persistent = nca.persistent;
        multi.quantize = nca.quantize;
        multi.skip_frames = nca.skip_frames;
        for (k, (dx, dy)) in OFFSETS.iter().enumerate() {
            multi.set_weight(0, 0, *dx as isize, *dy as isize, nca.kernel.0[k]);
        }
        multi
    }

    /// Deterministic random multi-channel NCA with a wider stencil; activation `Tanh` keeps
    /// the search bounded while the kernel is sampled.
    pub fn random(radius: usize, seed: u64, rgb: bool) -> Self {
        let side = 2 * radius + 1;
        let mut nca = Self::blank(radius, Activation::Tanh, rgb);
        let mut state = seed;
        let unit = |state: &mut u64| -> f32 {
            *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = *state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            (z >> 11) as f32 / ((1u64 << 53) as f32)
        };
        let scale = 1.25 / side as f32;
        for out in 0..CHANNELS {
            for inp in 0..CHANNELS {
                for dy in -(radius as isize)..=(radius as isize) {
                    for dx in -(radius as isize)..=(radius as isize) {
                        let value = (unit(&mut state) * 2.0 - 1.0) * scale;
                        nca.set_weight(out, inp, dx, dy, value);
                    }
                }
            }
        }
        nca
    }

    /// Initial field in the multi-channel representation. Random modes fill all four channels;
    /// the localized modes put a seed in visible channel 0.
    pub fn init(&self, kind: Initial, width: usize, height: usize, seed: u64) -> MultiField {
        let scalar = initial_state(kind, width, height, seed);
        let mut field = MultiField::new(width, height);
        let replicate = matches!(kind, Initial::Random | Initial::RandomBool);
        for y in 0..height {
            for x in 0..width {
                let value = scalar.cells[y * width + x];
                let channels = if replicate {
                    [value; CHANNELS]
                } else {
                    [value, 0.0, 0.0, 0.0]
                };
                field.set(x as isize, y as isize, channels);
            }
        }
        if self.quantize {
            field = field.quantized();
        }
        field
    }

    /// Emit a WGSL compute module for a `size x size` torus with four-channel storage.
    ///
    /// Bindings: 0 = read-only `array<vec4<f32>>`, 1 = read-write `array<vec4<f32>>`,
    /// 2 = `rgba16float` write-only storage texture. Entry point: `step`.
    pub fn wgsl_module(&self, size: usize) -> String {
        let side = self.side();
        let r = self.radius as isize;
        let components = ["x", "y", "z", "w"];
        let activations: Vec<String> = self
            .activations
            .iter()
            .enumerate()
            .map(|(i, a)| {
                format!(
                    "fn act{i}(x: f32) -> f32 {{\n    {}\n}}",
                    activation_wgsl(*a)
                )
            })
            .collect();
        let mut updates = Vec::new();
        for out in 0..CHANNELS {
            let mut accum = format!("    var s{out} = {:.9};\n", self.bias[out]);
            for inp in 0..CHANNELS {
                for dy in -r..=r {
                    for dx in -r..=r {
                        let weight = self.weight(out, inp, dx, dy);
                        if weight != 0.0 {
                            accum.push_str(&format!(
                                "    s{out} += {:.9} * at(xi + {dx}, yi + {dy}).{};\n",
                                weight, components[inp]
                            ));
                        }
                    }
                }
            }
            let carry = if self.persistent {
                format!(
                    "    if (cur.{} != 0.0) {{ v{out} = cur.{}; }}\n",
                    components[out], components[out]
                )
            } else {
                String::new()
            };
            updates.push(format!(
                "{accum}    var v{out} = act{out}(s{out});\n{carry}"
            ));
        }
        let plot = if self.rgb {
            "    let colour = vec3<f32>(clamp(abs(v0), 0.0, 1.0), clamp(abs(v1), 0.0, 1.0), clamp(abs(v2), 0.0, 1.0));"
        } else {
            "    let g = clamp(v0, 0.0, 1.0);\n    let colour = paint_colour(g);"
        };
        format!(
            r#"// multi-channel NCA on a {size}x{size} torus: 4 channels, radius {radius} (side {side}), full f32
const SIZE: u32 = {size}u;
@group(0) @binding(0) var<storage, read> src: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> dst: array<vec4<f32>>;
@group(0) @binding(2) var plot: texture_storage_2d<rgba16float, write>;


{paint}

fn at(xi: i32, yi: i32) -> vec4<f32> {{
    let s = i32(SIZE);
    let xx = u32(((xi % s) + s) % s);
    let yy = u32(((yi % s) + s) % s);
    return src[yy * SIZE + xx];
}}

{activations}

@compute @workgroup_size(8, 8)
fn step(@builtin(global_invocation_id) id: vec3<u32>) {{
    if (id.x >= SIZE || id.y >= SIZE) {{
        return;
    }}
    let xi = i32(id.x);
    let yi = i32(id.y);
    let cur = src[id.y * SIZE + id.x];
{updates}
    dst[id.y * SIZE + id.x] = vec4<f32>(v0, v1, v2, v3);
{plot}
    textureStore(plot, vec2<u32>(id.x, id.y), vec4<f32>(colour, 1.0));
}}
"#,
            radius = self.radius,
            activations = activations.join("\n\n"),
            updates = updates.join("\n"),
            paint = PAINT_WGSL,
        )
    }
}

/// A four-channel field on a `width x height` torus.
#[derive(Clone, Debug, PartialEq)]
pub struct MultiField {
    pub width: usize,
    pub height: usize,
    /// Row-major `[y][x][channel]`, length `width * height * CHANNELS`.
    pub cells: Vec<f32>,
}

impl MultiField {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![0.0; width * height * CHANNELS],
        }
    }

    fn index(&self, x: isize, y: isize) -> usize {
        let xx = x.rem_euclid(self.width as isize) as usize;
        let yy = y.rem_euclid(self.height as isize) as usize;
        (yy * self.width + xx) * CHANNELS
    }

    /// Read all four channels with toroidal wrap.
    pub fn get(&self, x: isize, y: isize) -> [f32; CHANNELS] {
        let i = self.index(x, y);
        [
            self.cells[i],
            self.cells[i + 1],
            self.cells[i + 2],
            self.cells[i + 3],
        ]
    }

    /// Write all four channels with toroidal wrap.
    pub fn set(&mut self, x: isize, y: isize, value: [f32; CHANNELS]) {
        let i = self.index(x, y);
        self.cells[i..i + CHANNELS].copy_from_slice(&value);
    }

    /// Quantize every channel to 8-bit `[0,1]`.
    pub fn quantized(mut self) -> Self {
        for cell in &mut self.cells {
            *cell = quantize(*cell);
        }
        self
    }

    /// One NCA update over all four channels.
    pub fn step(&self, nca: &MultiNca) -> Self {
        let mut next = Self::new(self.width, self.height);
        let r = nca.radius as isize;
        for y in 0..self.height {
            for x in 0..self.width {
                let current = self.get(x as isize, y as isize);
                let mut out = [0.0f32; CHANNELS];
                for (channel, slot) in out.iter_mut().enumerate() {
                    let value = if nca.persistent && current[channel] != 0.0 {
                        current[channel]
                    } else {
                        let mut sum = nca.bias[channel];
                        for inp in 0..CHANNELS {
                            for dy in -r..=r {
                                for dx in -r..=r {
                                    let weight = nca.weight(channel, inp, dx, dy);
                                    if weight != 0.0 {
                                        let n = self.get(x as isize + dx, y as isize + dy);
                                        sum += weight * n[inp];
                                    }
                                }
                            }
                        }
                        nca.activations[channel].apply(sum)
                    };
                    *slot = if nca.quantize { quantize(value) } else { value };
                }
                next.set(x as isize, y as isize, out);
            }
        }
        next
    }

    /// One displayed frame (`skip_frames` runs four substeps).
    pub fn frame(&self, nca: &MultiNca) -> Self {
        let passes = if nca.skip_frames { 4 } else { 1 };
        let mut field = self.clone();
        for _ in 0..passes {
            field = field.step(nca);
        }
        field
    }

    /// Run `frames` displayed frames.
    pub fn run(&self, nca: &MultiNca, frames: usize) -> Self {
        let mut field = self.clone();
        for _ in 0..frames {
            field = field.frame(nca);
        }
        field
    }
}

impl MultiNca {
    /// A multi-channel preset: the nine scalar presets lifted into channel 0, plus
    /// `virtual_photons` (worms in the visible channel, three coupled hidden carriers).
    pub fn from_preset(name: &str) -> Option<(MultiNca, Initial)> {
        if name == "virtual_photons" {
            let (base, init) = preset("worms")?;
            let mut nca = MultiNca::from_scalar(base);
            nca.rgb = true;
            nca.activations = [
                base.activation,
                Activation::Identity,
                Activation::Tanh,
                Activation::Tanh,
            ];
            for k in 0..9 {
                let (dx, dy) = OFFSETS[k];
                let (dx, dy) = (dx as isize, dy as isize);
                let w = base.kernel.0[k];
                nca.set_weight(0, 3, dx, dy, 0.10 * w);
                nca.set_weight(1, 0, dx, dy, 0.50 * w);
                nca.set_weight(2, 0, dx, dy, 0.35 * w);
                nca.set_weight(2, 1, dx, dy, 0.35 * w);
                nca.set_weight(3, 0, dx, dy, 0.30 * w);
                nca.set_weight(3, 1, dx, dy, 0.20 * w);
            }
            return Some((nca, init));
        }
        let (scalar, init) = preset(name)?;
        Some((MultiNca::from_scalar(scalar), init))
    }
}

/// The nine neuralpatterns.io presets: (name, config, initial mode).
pub fn presets() -> Vec<(&'static str, Nca, Initial)> {
    vec![
        (
            "game_of_life",
            Nca {
                kernel: Kernel([1.0, 1.0, 1.0, 1.0, 9.0, 1.0, 1.0, 1.0, 1.0]),
                activation: Activation::Indicator(&[3.0, 11.0, 12.0]),
                persistent: false,
                skip_frames: false,
                quantize: true,
            },
            Initial::RandomBool,
        ),
        (
            "rule30",
            Nca {
                kernel: Kernel([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 4.0]),
                activation: Activation::Indicator(&[1.0, 2.0, 3.0, 4.0]),
                persistent: true,
                skip_frames: false,
                quantize: true,
            },
            Initial::CenterTop,
        ),
        (
            "worms",
            Nca {
                kernel: Kernel([0.68, -0.9, 0.68, -0.9, -0.66, -0.9, 0.68, -0.9, 0.68]),
                activation: Activation::InverseGaussianExp2(0.6),
                persistent: false,
                skip_frames: true,
                quantize: true,
            },
            Initial::Random,
        ),
        (
            "fabric",
            Nca {
                kernel: Kernel([
                    0.036_794_517,
                    0.430_045_63,
                    -0.736_802_34,
                    0.405_608_2,
                    -0.321_387_35,
                    -0.318_832_46,
                    -0.457_770_53,
                    0.415_586_62,
                    0.478_233_16,
                ]),
                activation: Activation::Tanh,
                persistent: false,
                skip_frames: false,
                quantize: true,
            },
            Initial::Random,
        ),
        (
            "stars",
            Nca {
                kernel: Kernel([
                    0.564_6, -0.715_9, 0.564_6, -0.758_6, 0.626_9, -0.758_6, 0.564_6, -0.715_9,
                    0.564_6,
                ]),
                activation: Activation::Abs,
                persistent: false,
                skip_frames: false,
                quantize: true,
            },
            Initial::Random,
        ),
        (
            "slime_mold",
            Nca {
                kernel: Kernel([0.8, -0.85, 0.8, -0.85, -0.2, -0.85, 0.8, -0.85, 0.8]),
                activation: Activation::InverseGaussianQuadratic(0.89),
                persistent: false,
                skip_frames: true,
                quantize: true,
            },
            Initial::Random,
        ),
        (
            "waves",
            Nca {
                kernel: Kernel([
                    0.564_6, -0.715_9, 0.564_6, -0.715_9, 0.626_9, -0.715_9, 0.564_6, -0.715_9,
                    0.564_6,
                ]),
                activation: Activation::AbsScaled(1.2),
                persistent: false,
                skip_frames: false,
                quantize: true,
            },
            Initial::Random,
        ),
        (
            "mitosis",
            Nca {
                kernel: Kernel([-0.939, 0.88, -0.939, 0.88, 0.4, 0.88, -0.939, 0.88, -0.939]),
                activation: Activation::InverseGaussianQuadratic(0.9),
                persistent: false,
                skip_frames: true,
                quantize: true,
            },
            Initial::Random,
        ),
        (
            "pathways",
            Nca {
                kernel: Kernel([0.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0]),
                activation: Activation::GaussianShifted(3.5),
                persistent: false,
                skip_frames: false,
                quantize: true,
            },
            Initial::Random,
        ),
    ]
}

/// Look up a preset by name.
pub fn preset(name: &str) -> Option<(Nca, Initial)> {
    presets()
        .into_iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, nca, init)| (nca, init))
}
