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
    /// Evaluate the activation.
    pub fn apply(self, x: f32) -> f32 {
        match self {
            Activation::Identity => x,
            Activation::Sin => x.sin(),
            Activation::Square => x * x,
            Activation::Abs => x.abs(),
            Activation::AbsScaled(scale) => (scale * x).abs(),
            Activation::Tanh => {
                let e = (2.0 * x).exp();
                (e - 1.0) / (e + 1.0)
            }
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
