//! An electromagnetic field, stepped **through the node graph**.
//!
//! # One shape, four evaluations
//!
//! The whole simulation is `previous + S * (next - here)`, and that is four nodes:
//!
//! ```text
//! 0 multiply  a ← here,     b ← -1        -> -here
//! 1 add       a ← next,     b ← 0         -> next - here
//! 2 multiply  a ← 1,        b ← S         -> S * (next - here)
//! 3 add       a ← previous, b ← 2         -> previous + S * (next - here)
//! ```
//!
//! `here`, `next` and `previous` are the host's registers — which array feeds them is the only thing that changes —
//! and `S` is the Courant number, also a register, because the graph's constants are integers and a lattice constant
//! is not.
//!
//! A step on a Yee lattice (TMz) is that shape four times per cell:
//!
//! ```text
//! Hx[i,j] += S * (Ez[i,j+1] - Ez[i,j])
//! Hy[i,j] -= S * (Ez[i+1,j] - Ez[i,j])         the sign is the pair swapped, not a negation
//! t        = Ez[i,j] + S * (Hy[i,j] - Hy[i-1,j])
//! Ez[i,j] = t       + S * (Hx[i,j-1] - Hx[i,j])  and again, swapped
//! ```
//!
//! The boundaries are perfectly conducting (`Ez = 0` on the rim), and the source is a Ricker wavelet — the derivative
//! of a Gaussian, so it has no DC offset and dies away.
//!
//! # Why the loop is not in the graph
//!
//! A [`Graph`] can only point backwards, and `TheNumberingExistsExactlyWhenThereIsNoCycle` is the claim that a
//! picture exists exactly when there is no cycle. A field that evolves is the loop outside the picture; the *step*
//! is the picture.

use crate::gl::exp;
use crate::nodegraph::{Add, Graph, Multiply, Source, ToNodeKind};

/// The Courant number. Two dimensions need `S <= 1/sqrt(2)`; this is the limit.
pub const COURANT: f32 = core::f32::consts::FRAC_1_SQRT_2;

/// The lattice the demo runs at, in cells per side.
pub const SIZE: usize = 160;

/// The source's frequency, in cycles per step, and the step its peak lands on.
const FREQUENCY: f32 = 0.055;
const PEAK: f32 = 30.0;

/// `previous + courant * (next - here)`: the whole simulation, as four nodes.
pub fn advance() -> Graph {
    let mut graph = Graph::default();
    let negate = graph.push_kind(Multiply::KIND);
    let difference = graph.push_kind(Add::KIND);
    let scaled = graph.push_kind(Multiply::KIND);
    let result = graph.push_kind(Add::KIND);
    // The negation reads its operand from a register, so only the constant is written here.
    graph
        .feed(negate, "b", Source::Fixed(-1))
        .expect("a constant is not a link");
    for (to, from) in [(difference, negate), (scaled, difference), (result, scaled)] {
        graph
            .feed(
                to,
                "b",
                Source::Back {
                    node: from,
                    port: 0,
                },
            )
            .expect("a step is a chain, so every link points backwards");
    }
    graph
}

/// What one evaluation reads: the two fields the difference reaches for, the field being advanced, and the lattice
/// constant.
#[derive(Clone, Copy, Default)]
pub struct Registers {
    /// This cell's own value.
    pub here: f32,
    /// The neighbour the difference reaches for.
    pub next: f32,
    /// The field being advanced.
    pub previous: f32,
    /// The Courant number.
    pub courant: f32,
}

/// The host's half of the interface: which register each free socket reads.
fn register(node: u32, socket: &str, registers: Registers) -> Option<f32> {
    Some(match (node, socket) {
        (0, "a") => registers.here,
        (1, "a") => registers.next,
        // The scaling node's *difference* is its `b` link, so the lattice constant is its `a`.
        (2, "a") => registers.courant,
        (3, "a") => registers.previous,
        _ => return None,
    })
}

/// Evaluate the graph for one cell, in numbered order, into `values`.
///
/// The scratch buffer is the caller's: a step is four evaluations per cell, and a `Vec` per evaluation would be the
/// simulation's whole cost.
pub fn evaluate(graph: &Graph, registers: Registers, values: &mut Vec<f32>) -> f32 {
    values.clear();
    for (index, node) in graph.nodes().iter().enumerate() {
        let index = index as u32;
        let value = {
            let operand = |socket: &str| -> f32 {
                if let Some(value) = register(index, socket, registers) {
                    return value;
                }
                match node
                    .inputs
                    .iter()
                    .find(|input| input.name == socket)
                    .map(|input| &input.source)
                {
                    Some(Source::Back { node, .. }) => values[*node as usize],
                    Some(Source::Fixed(value)) => *value as f32,
                    None => 0.0,
                }
            };
            match node.kind.as_str() {
                "add" => operand("a") + operand("b"),
                "multiply" => operand("a") * operand("b"),
                other => panic!("this host does not evaluate `{other}`"),
            }
        };
        values.push(value);
    }
    *values.last().expect("a step has a last node")
}

/// A TMz field on a square lattice with conducting walls.
pub struct Field {
    size: usize,
    ez: Vec<f32>,
    hx: Vec<f32>,
    hy: Vec<f32>,
    steps: usize,
    graph: Graph,
    values: Vec<f32>,
}

impl Field {
    /// An empty lattice of `size × size` cells, at rest.
    pub fn new(size: usize) -> Self {
        assert!(size >= 8, "a lattice needs at least eight cells a side");
        let graph = advance();
        let values = Vec::with_capacity(graph.nodes().len());
        Self {
            size,
            ez: vec![0.0; size * size],
            hx: vec![0.0; size * size],
            hy: vec![0.0; size * size],
            steps: 0,
            graph,
            values,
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
            graph,
            values,
            ..
        } = self;
        let n = *n;
        let courant = COURANT;
        let mut evaluate = |here, next, previous| {
            super::em::evaluate(
                graph,
                Registers {
                    here,
                    next,
                    previous,
                    courant,
                },
                values,
            )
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
        let t = self.steps as f32;
        let a = core::f32::consts::PI * FREQUENCY * (t - PEAK);
        let centre = n / 2 + (n / 2) * n;
        ez[centre] += (1.0 - 2.0 * a * a) * exp(-a * a);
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

#[cfg(test)]
mod tests {
    use crate::nodegraph::points_backwards;

    use super::*;

    /// The step is a chain: every link points backwards, which is the condition under which a picture exists.
    #[test]
    fn the_step_is_a_chain() {
        let graph = advance();
        let links: Vec<(u32, u32)> = graph
            .nodes()
            .iter()
            .enumerate()
            .flat_map(|(to, node)| {
                node.inputs
                    .iter()
                    .filter_map(move |input| match &input.source {
                        Source::Back { node: from, .. } => Some((*from, to as u32)),
                        Source::Fixed(_) => None,
                    })
            })
            .collect();
        assert_eq!(links.len(), 3, "three links: negate, difference, sum");
        assert!(points_backwards(&links), "a forward link: {links:?}");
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
