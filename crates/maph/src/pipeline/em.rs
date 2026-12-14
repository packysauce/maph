//! An electromagnetic field, stepped through a maph **step**.
//!
//! # The step
//!
//! The whole simulation is `previous + S * (next - here)`, written in the expression vocabulary — `var`, `add`,
//! `mul`, `neg` — with four parameters:
//!
//! ```text
//! here       this cell's value
//! next       the neighbour the difference reaches for
//! previous   the field being advanced
//! courant    the lattice constant
//! ```
//!
//! A lattice constant is a parameter rather than a literal because the vocabulary's constants are integers, and
//! `1/sqrt(2)` is not. One step, three dialects: [`Advance::STEP`] evaluates here ([`Step::evaluate`]), and
//! [`Step::wgsl`] writes the same graph as a shader function — the emitter resolves `+` and `*` infix and a `var`
//! leaf as the argument it names.
//!
//! # The schedule
//!
//! A step does not know what a lattice is; this module does. A Yee step is four evaluations with different bindings:
//!
//! ```text
//! Hx[i,j] += S * (Ez[i,j+1] - Ez[i,j])
//! Hy[i,j] -= S * (Ez[i+1,j] - Ez[i,j])         the sign is the pair swapped, not a negation
//! t        = Ez[i,j] + S * (Hy[i,j] - Hy[i-1,j])
//! Ez[i,j] = t       + S * (Hx[i,j-1] - Hx[i,j])  and again, swapped
//! ```
//!
//! The nesting — H first from the old E, then E from the **new** H — is the leapfrog, and it is the reason the scheme
//! is stable. None of that ordering is a graph: a graph cannot carry a cycle, and a leapfrog is exactly a cycle in
//! time. The schedule is the host's, and this is the host.
//!
//! The boundaries are perfectly conducting (`Ez = 0` on the rim), and the source is a Ricker wavelet — the derivative
//! of a Gaussian, so it has no DC offset and dies away.

use crate::gl::exp;
use crate::lower::EmitError;
use crate::rewrite::{ADD, BodyGraph, MUL, NEG, Parameter, Source, VAR};
use crate::step::{Step, ToStep};

/// The Courant number. Two dimensions need `S <= 1/sqrt(2)`; this is the limit.
pub const COURANT: f32 = core::f32::consts::FRAC_1_SQRT_2;

/// The lattice the demo runs at, in cells per side.
pub const SIZE: usize = 160;

/// The source's frequency, in cycles per step, and the step its peak lands on.
const FREQUENCY: f32 = 0.055;
const PEAK: f32 = 30.0;

/// The source's value at a step: a Ricker wavelet — the derivative of a Gaussian, so it has no DC offset.
///
/// It is computed here, once per step, and handed to whichever host is running — the CPU loop reads it directly and
/// the GPU reads it from a uniform — so the shader never needs `exp`.
pub fn source(step: usize) -> f32 {
    let t = step as f32;
    let a = core::f32::consts::PI * FREQUENCY * (t - PEAK);
    (1.0 - 2.0 * a * a) * exp(-a * a)
}

/// `previous + courant * (next - here)` — the step every pass of the lattice is.
pub struct Advance;

impl ToStep for Advance {
    const STEP: Step = Step {
        name: "em.advance",
        build: build,
    };
}

#[cfg(feature = "registry")]
inventory::submit! {
    <Advance as ToStep>::STEP
}

/// The graph: four leaves, a negation, a difference, a scaling, and a sum.
fn build() -> BodyGraph {
    let mut graph = BodyGraph::new();
    let here = graph.add_parameter(Parameter {
        name: "here",
        algebra: "Real",
    });
    let next = graph.add_parameter(Parameter {
        name: "next",
        algebra: "Real",
    });
    let previous = graph.add_parameter(Parameter {
        name: "previous",
        algebra: "Real",
    });
    let courant = graph.add_parameter(Parameter {
        name: "courant",
        algebra: "Real",
    });
    let read =
        |graph: &mut BodyGraph, index: u8| graph.add_node(&VAR, vec![Source::Parameter(index)]);
    let h = read(&mut graph, here);
    let n = read(&mut graph, next);
    let p = read(&mut graph, previous);
    let s = read(&mut graph, courant);
    let negated = graph.add_node(&NEG, vec![Source::Node(h)]);
    let difference = graph.add_node(&ADD, vec![Source::Node(n), Source::Node(negated)]);
    let scaled = graph.add_node(&MUL, vec![Source::Node(s), Source::Node(difference)]);
    graph.output = graph.add_node(&ADD, vec![Source::Node(p), Source::Node(scaled)]);
    graph
}

/// A TMz field on a square lattice with conducting walls.
pub struct Field {
    size: usize,
    ez: Vec<f32>,
    hx: Vec<f32>,
    hy: Vec<f32>,
    steps: usize,
}

impl Field {
    /// An empty lattice of `size × size` cells, at rest.
    pub fn new(size: usize) -> Self {
        assert!(size >= 8, "a lattice needs at least eight cells a side");
        Self {
            size,
            ez: vec![0.0; size * size],
            hx: vec![0.0; size * size],
            hy: vec![0.0; size * size],
            steps: 0,
        }
    }

    /// How many cells a side.
    pub fn size(&self) -> usize {
        self.size
    }

    /// How many steps have been taken.
    pub fn steps(&self) -> usize {
        self.steps
    }

    /// The electric field, row-major, `size × size`.
    pub fn ez(&self) -> &[f32] {
        &self.ez
    }

    /// Advance the lattice by one step.
    pub fn step(&mut self) {
        let Self {
            size: n,
            ez,
            hx,
            hy,
            ..
        } = self;
        let n = *n;
        let advance = <Advance as ToStep>::STEP;
        let evaluate = |here, next, previous| {
            advance
                .evaluate(&[here, next, previous, COURANT])
                .expect("the lattice step is this crate's own graph, so it evaluates")
        };
        // Hx from the old Ez, with the pair swapped: `-S * (Ez[i,j+1] - Ez[i,j])`.
        for j in 0..n - 1 {
            for i in 0..n {
                let cell = i + j * n;
                let next = i + (j + 1) * n;
                hx[cell] = evaluate(ez[next], ez[cell], hx[cell]);
            }
        }
        // Hy from the old Ez: `+S * (Ez[i+1,j] - Ez[i,j])`. The two mirrors are what keep the pair from
        // feeding back: both flipped is anti-damping, and it grows by ten orders of magnitude in forty steps.
        for j in 0..n {
            for i in 0..n - 1 {
                let cell = i + j * n;
                let next = (i + 1) + j * n;
                hy[cell] = evaluate(ez[cell], ez[next], hy[cell]);
            }
        }
        // Ez from the **new** H: the leapfrog, and the reason the scheme is stable.
        for j in 1..n - 1 {
            for i in 1..n - 1 {
                let cell = i + j * n;
                let left = (i - 1) + j * n;
                let down = i + (j - 1) * n;
                let partial = evaluate(hy[left], hy[cell], ez[cell]);
                ez[cell] = evaluate(hx[cell], hx[down], partial);
            }
        }
        // Conducting walls: the electric field is zero on the rim, so the wave reflects.
        for i in 0..n {
            ez[i] = 0.0;
            ez[i + (n - 1) * n] = 0.0;
            ez[i * n] = 0.0;
            ez[(n - 1) + i * n] = 0.0;
        }
        // A soft source at the centre: a Ricker wavelet, which has no DC offset and dies away.
        let centre = n / 2 + (n / 2) * n;
        ez[centre] += source(self.steps);
        self.steps += 1;
    }

    /// The field as a function of position in `[0, 1]²` — what a field plot samples.
    ///
    /// The colour is diverging: warm where `Ez` points one way, cool where it points the other, and the wall of the
    /// conductor dark.
    pub fn sample(&self, at: [f32; 2]) -> [f32; 4] {
        let n = self.size;
        let i = ((at[0] * n as f32) as usize).min(n - 1);
        let j = ((at[1] * n as f32) as usize).min(n - 1);
        let value = self.ez[i + j * n];
        let level = (value / 0.6).clamp(-1.0, 1.0);
        let weight = level.abs().powf(0.55);
        let ink = if level >= 0.0 {
            [1.0, 0.55, 0.22]
        } else {
            [0.28, 0.72, 1.0]
        };
        let base = [0.035, 0.04, 0.05];
        let mut colour = [0.0; 4];
        for channel in 0..3 {
            colour[channel] = base[channel] + (ink[channel] - base[channel]) * weight;
        }
        colour[3] = 1.0;
        colour
    }

    /// A `width × height` RGBA buffer, one sample per pixel, top row first.
    pub fn plot(&self, width: u32, height: u32) -> Vec<u8> {
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            // Image rows run down, the lattice runs up.
            let v = 1.0 - (y as f32 + 0.5) / height as f32;
            for x in 0..width {
                let u = (x as f32 + 0.5) / width as f32;
                let [red, green, blue, _] = self.sample([u, v]);
                pixels.push(encode(red));
                pixels.push(encode(green));
                pixels.push(encode(blue));
                pixels.push(255);
            }
        }
        pixels
    }
}

impl Default for Field {
    fn default() -> Self {
        Self::new(SIZE)
    }
}

/// One channel, clamped, encoded from linear light to sRGB, and rounded.
fn encode(value: f32) -> u8 {
    let value = value.clamp(0.0, 1.0);
    let srgb = if value <= 0.003_130_8 {
        12.92 * value
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0 + 0.5) as u8
}

/// The **whole compute shader**: the step, the two dispatches, the walls, the source, and the plot.
///
/// The arithmetic is [`Advance::STEP`], generated by the emitter. What surrounds it is the schedule — which buffer a
/// neighbour comes from, where the wall is, when the source fires — and the colour rule, which is presentation. Both
/// live here rather than in the host, so a host uploads this text and writes no WGSL of its own.
///
/// ```text
/// Params     size, courant, source       one uniform, source is the Ricker value at this step
/// step_h     H from the old E            one dispatch
/// step_e     E from the new H, the wall, the source, and the plot   one dispatch
/// ```
///
/// The two dispatches are the leapfrog, and they are ordered within one pass: a storage write from the first is
/// visible to the second, which is the same statement the host loop makes by running `step_h` before `step_e`.
pub fn kernel() -> Result<String, EmitError> {
    let step = <Advance as ToStep>::STEP.wgsl()?;
    Ok(format!("{step}\n{WRAPPER}"))
}

/// The schedule, the wall, the source, and the colour rule. No arithmetic of the update is here.
const WRAPPER: &str = r#"
struct Params {
    size: u32,
    courant: f32,
    source: f32,
    pad: f32,
};

@group(0) @binding(0) var<storage, read_write> ez_values: array<f32>;
@group(0) @binding(1) var<storage, read_write> hx_values: array<f32>;
@group(0) @binding(2) var<storage, read_write> hy_values: array<f32>;
@group(0) @binding(3) var plot: texture_storage_2d<rgba16float, write>;
@group(0) @binding(4) var<uniform> params: Params;

/// The plot writes **emission** over a near-black ground: the field glows, the ground does not.
///
/// The strength is the Blender scene's, and it multiplies the ink and not the base — an emissive object against a
/// black world, not a bright photograph of both. The target is `rgba16float`, so the values above one survive to the
/// tonemapper and the bloom.
fn plot_colour(value: f32) -> vec4<f32> {
    let level = clamp(value / 0.6, -1.0, 1.0);
    let weight = pow(abs(level), 0.55);
    var ink = vec3<f32>(0.30, 0.72, 1.0);
    if level >= 0.0 { ink = vec3<f32>(1.0, 0.52, 0.18); }
    let ground = vec3<f32>(0.004, 0.005, 0.007);
    return vec4<f32>(ground + ink * weight * 2.6, 1.0);
}

@compute @workgroup_size(8, 8, 1)
fn step_h(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = params.size;
    if id.x >= n || id.y >= n { return; }
    let i = id.x;
    let j = id.y;
    let cell = i + j * n;
    let up = i + ((j + 1u) % n) * n;
    let right = ((i + 1u) % n) + j * n;
    hx_values[cell] = emitted(ez_values[up], ez_values[cell], hx_values[cell], params.courant);
    hy_values[cell] = emitted(ez_values[cell], ez_values[right], hy_values[cell], params.courant);
}

@compute @workgroup_size(8, 8, 1)
fn step_e(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = params.size;
    if id.x >= n || id.y >= n { return; }
    let i = id.x;
    let j = id.y;
    let cell = i + j * n;
    let left = ((i + n - 1u) % n) + j * n;
    let down = i + ((j + n - 1u) % n) * n;
    let partial = emitted(hy_values[left], hy_values[cell], ez_values[cell], params.courant);
    var value = emitted(hx_values[cell], hx_values[down], partial, params.courant);
    if i == 0u || j == 0u || i == n - 1u || j == n - 1u {
        value = 0.0;
    }
    if i == n / 2u && j == n / 2u {
        value = value + params.source;
    }
    ez_values[cell] = value;
    textureStore(plot, vec2<i32>(i32(i), i32(j)), plot_colour(value));
}
"#;

#[cfg(test)]
mod tests {
    use crate::nodegraph::points_backwards;

    use super::*;

    /// The kernel is the step plus the schedule: naga parses it and validates its bindings.
    #[test]
    fn the_compute_kernel_is_a_valid_module() {
        let kernel = kernel().expect("a kernel");
        let module = naga::front::wgsl::parse_str(&kernel).expect("the kernel parses");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("the kernel validates");
    }

    /// The step is a row: registered by its marker, and drilled with the four parameters the lattice binds.
    #[cfg(feature = "registry")]
    #[test]
    fn the_step_registered_itself() {
        let names: Vec<&str> = crate::step::steps().map(|step| step.name).collect();
        assert!(names.contains(&"em.advance"), "{names:?}");

        let wgsl = <Advance as ToStep>::STEP.wgsl().expect("a shader");
        assert!(
            wgsl.contains("(here: f32, next: f32, previous: f32, courant: f32)"),
            "{wgsl}"
        );
    }

    /// The run is bounded, which is what the Courant number is for.
    #[test]
    fn the_field_stays_bounded() {
        let mut field = Field::new(64);
        let mut amplitude: f32 = 0.0;
        for _ in 0..400 {
            field.step();
            amplitude = field
                .ez()
                .iter()
                .fold(amplitude, |most, value| most.max(value.abs()));
        }
        assert!(
            amplitude < 40.0,
            "the amplitude grew to {amplitude}, so the lattice is over the Courant limit"
        );
        assert!(
            amplitude > 0.01,
            "the field never moved, so the source is disconnected"
        );
    }

    /// When the front first reaches a cell `distance` above the source.
    fn arrival(distance: usize) -> usize {
        let mut field = Field::new(96);
        let cell = 48 + (48 + distance) * 96;
        for step in 0..(PEAK as usize) + (distance as f32 / COURANT) as usize + 20 {
            field.step();
            if field.ez()[cell].abs() > 1e-3 {
                return step;
            }
        }
        panic!("the front never reached {distance} cells");
    }

    /// The front travels at the Courant number: two cells' reach differs by the distance divided by `S`.
    ///
    /// Measured as a difference, so the source's own delay cancels out — the wavelet has to be emitted before
    /// anything can travel.
    #[test]
    fn the_front_travels_at_the_courant_number() {
        let near = arrival(12) as f32;
        let far = arrival(24) as f32;
        let expected = 12.0 / COURANT;
        assert!(
            (far - near - expected).abs() <= 3.0,
            "the front crossed 12 cells in {} steps; the Courant number asks for {expected:.1}",
            far - near
        );
    }
}
