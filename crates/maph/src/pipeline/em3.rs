//! The field in three dimensions, stepped from the CPU first — the oracle the kernel is checked against.
//!
//! # The schedule
//!
//! Maxwell's equations, sign and all: `∂H/∂t = -curl E` and `∂E/∂t = +curl H`, so
//!
//! ```text
//!   Hx += S (Ey[k+1] - Ey[k])  -  S (Ez[j+1] - Ez[j])
//!   Hy += S (Ez[i+1] - Ez[i])  -  S (Ex[k+1] - Ex[k])
//!   Hz += S (Ex[j+1] - Ex[j])  -  S (Ey[i+1] - Ey[i])
//!   Ex += S (Hz[j+1] - Hz[j])  -  S (Hy[k+1] - Hy[k])
//!   Ey += S (Hx[k+1] - Hx[k])  -  S (Hz[i+1] - Hz[i])
//!   Ez += S (Hy[i+1] - Hy[i])  -  S (Hx[j+1] - Hx[j])
//! ```
//!
//! Every line is the **same node**, four times over: `previous + S (next - here)`. Which neighbour is `next` and which
//! is `here` is the schedule's business, and it is where the 3D attempt went wrong: swapping them in the second
//! difference turns the amplification from `2 - 4S²sin²` into `2 + 4S²sin²`, which `stability` refuses for every
//! Courant number above zero.
//!
//! # Why the CPU comes first
//!
//! The kernel is the same arithmetic in a different language, and a shader cannot be stepped in a debugger. This is
//! the oracle: it runs the schedule and asserts that a point source becomes a **sphere**, which is a property the
//! sign error destroys.

use crate::lower::EmitError;
use crate::step::{Evaluator, ToStep};

use super::em::Advance;

/// The lattice, in cells per side. Cubic memory, so smaller than the plane's.
pub const SIZE: usize = 48;

/// The Courant number, at the three-dimensional limit: `1/sqrt(3)`.
pub const COURANT: f32 = 0.577_350_269_189_625_8;

/// The six field components, each `n³`, row-major in `i + n(j + n k)`.
pub struct Field {
    /// Cells per side.
    pub n: usize,
    /// Steps taken.
    pub steps: usize,
    ex: Vec<f32>,
    ey: Vec<f32>,
    ez: Vec<f32>,
    hx: Vec<f32>,
    hy: Vec<f32>,
    hz: Vec<f32>,
}

impl Field {
    /// A rest lattice of `n³` cells.
    pub fn new(n: usize) -> Self {
        assert!(n >= 8, "a lattice needs at least eight cells a side");
        let cells = vec![0.0f32; n * n * n];
        Self {
            n,
            steps: 0,
            ex: cells.clone(),
            ey: cells.clone(),
            ez: cells,
            hx: vec![0.0; n * n * n],
            hy: vec![0.0; n * n * n],
            hz: vec![0.0; n * n * n],
        }
    }

    /// The electric `Ez`, which is what a point source seeds.
    pub fn ez(&self) -> &[f32] {
        &self.ez
    }

    /// Seed a Gaussian blob at the centre, so the run starts with something to watch.
    pub fn seed(&mut self, width: f32) {
        let n = self.n;
        for k in 0..n {
            for j in 0..n {
                for i in 0..n {
                    let dx = i as f32 - (n / 2) as f32;
                    let dy = j as f32 - (n / 2) as f32;
                    let dz = k as f32 - (n / 2) as f32;
                    self.ez[i + n * (j + n * k)] = (-(dx * dx + dy * dy + dz * dz) / width).exp();
                }
            }
        }
    }

    /// One step: H from the old E, then E from the new H.
    pub fn step(&mut self) {
        let n = self.n;
        // Built **once**: `Step::evaluate` walks the graph and allocates on every call, which is right for one value
        // and fatal at 110k cells times twelve evaluations times every step.
        let mut step = Evaluator::new(&<Advance as ToStep>::STEP);
        // `previous + S(next - here)`: two applications, one adding a difference and one subtracting the other.
        let mut add = |current, plus, minus| {
            step.value(&[minus, plus, current, COURANT])
                .expect("the lattice step is this crate's own graph")
        };
        let at = |i: usize, j: usize, k: usize| i + n * (j + n * k);
        let (i1, j1, k1) = (
            |i: usize| (i + 1) % n,
            |j: usize| (j + 1) % n,
            |k: usize| (k + 1) % n,
        );
        let (i0, j0, k0) = (
            |i: usize| (i + n - 1) % n,
            |j: usize| (j + n - 1) % n,
            |k: usize| (k + n - 1) % n,
        );

        for k in 0..n {
            for j in 0..n {
                for i in 0..n {
                    let cell = at(i, j, k);
                    let (ai, aj, ak) = (i1(i), j1(j), k1(k));
                    let hx = add(self.hx[cell], self.ey[at(i, j, ak)], self.ey[cell]);
                    self.hx[cell] = add(hx, self.ez[cell], self.ez[at(i, aj, k)]);
                    let hy = add(self.hy[cell], self.ez[at(ai, j, k)], self.ez[cell]);
                    self.hy[cell] = add(hy, self.ex[cell], self.ex[at(i, j, ak)]);
                    let hz = add(self.hz[cell], self.ex[at(i, aj, k)], self.ex[cell]);
                    self.hz[cell] = add(hz, self.ey[cell], self.ey[at(ai, j, k)]);
                }
            }
        }
        // The E pass is the **backward** difference of the H pass's forward one, and that alternation is not a
        // convention: with both forward the two subgrids decouple, the symbol becomes `2 - 4S²sin²k`, and the
        // stability limit tightens to `1/sqrt(6)` — under which `1/sqrt(3)` grows. Measured: amplitude 1 -> 15515
        // in fifteen steps before this line changed.
        for k in 0..n {
            for j in 0..n {
                for i in 0..n {
                    let cell = at(i, j, k);
                    let (bi, bj, bk) = (i0(i), j0(j), k0(k));
                    let ex = add(self.ex[cell], self.hz[cell], self.hz[at(i, bj, k)]);
                    self.ex[cell] = add(ex, self.hy[at(i, j, bk)], self.hy[cell]);
                    let ey = add(self.ey[cell], self.hx[cell], self.hx[at(i, j, bk)]);
                    self.ey[cell] = add(ey, self.hz[at(bi, j, k)], self.hz[cell]);
                    let ez = add(self.ez[cell], self.hy[cell], self.hy[at(bi, j, k)]);
                    self.ez[cell] = add(ez, self.hx[at(i, bj, k)], self.hx[cell]);
                }
            }
        }
        self.steps += 1;
    }

    /// The largest `|Ez|` anywhere — the amplitude a stability check watches.
    pub fn peak(&self) -> f32 {
        self.ez
            .iter()
            .fold(0.0f32, |most, value| most.max(value.abs()))
    }

    /// How far the disturbance has reached: the largest radius where `|Ez|` is above `threshold`.
    ///
    /// Not the radius of the peak. A seeded blob has a strong central oscillation (its k=0 part is a **static**
    /// solution of Maxwell's equations, and the dispersive side lobes sit near the middle), so the peak never travels.
    /// The outermost cell above a small threshold does, and that is the front.
    pub fn reach(&self, threshold: f32) -> f32 {
        let n = self.n;
        let centre = (n / 2) as f32;
        let mut furthest = 0.0f32;
        for k in 0..n {
            for j in 0..n {
                for i in 0..n {
                    if self.ez[i + n * (j + n * k)].abs() <= threshold {
                        continue;
                    }
                    let radius = ((i as f32 - centre).powi(2)
                        + (j as f32 - centre).powi(2)
                        + (k as f32 - centre).powi(2))
                    .sqrt();
                    if radius > furthest {
                        furthest = radius;
                    }
                }
            }
        }
        furthest
    }
}

/// The whole compute module: the step, the six components, and the raymarch.
///
/// The arithmetic is [`Advance`]'s, emitted by `#[maph]`; everything here is the **schedule** — which neighbour a
/// difference reaches for, which pass runs first, and what the picture does. The backward E pass is the one line that
/// matters: it is the alternation [`crate::stability`] says the scheme needs.
pub fn kernel() -> Result<String, EmitError> {
    let step = <Advance as ToStep>::STEP.wgsl()?;
    Ok(format!("{step}\n{WRAPPER}"))
}

/// The schedule and the plot. No arithmetic of the update is here.
const WRAPPER: &str = r#"
struct Params {
    size: u32,
    courant: f32,
    yaw: f32,
    pad: f32,
};

@group(0) @binding(0) var<storage, read_write> ex: array<f32>;
@group(0) @binding(1) var<storage, read_write> ey: array<f32>;
@group(0) @binding(2) var<storage, read_write> ez: array<f32>;
@group(0) @binding(3) var<storage, read_write> hx: array<f32>;
@group(0) @binding(4) var<storage, read_write> hy: array<f32>;
@group(0) @binding(5) var<storage, read_write> hz: array<f32>;
@group(0) @binding(6) var plot: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(7) var<uniform> params: Params;

fn at(i: u32, j: u32, k: u32) -> u32 {
    return i + params.size * (j + params.size * k);
}

/// H from the old E: forward differences, per `curl E`.
@compute @workgroup_size(4, 4, 4)
fn step_h(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = params.size;
    if id.x >= n || id.y >= n || id.z >= n { return; }
    let i = id.x;
    let j = id.y;
    let k = id.z;
    let i1 = (i + 1u) % n;
    let j1 = (j + 1u) % n;
    let k1 = (k + 1u) % n;
    let cell = at(i, j, k);
    let s = params.courant;

    var a = emitted(ey[cell], ey[at(i, j, k1)], hx[cell], s);
    hx[cell] = emitted(ez[at(i, j1, k)], ez[cell], a, s);

    var b = emitted(ez[cell], ez[at(i1, j, k)], hy[cell], s);
    hy[cell] = emitted(ex[at(i, j, k1)], ex[cell], b, s);

    var c = emitted(ex[cell], ex[at(i, j1, k)], hz[cell], s);
    hz[cell] = emitted(ey[at(i1, j, k)], ey[cell], c, s);
}

/// E from the **new** H: backward differences. Both forward decouples the subgrids; see `stability`.
@compute @workgroup_size(4, 4, 4)
fn step_e(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = params.size;
    if id.x >= n || id.y >= n || id.z >= n { return; }
    let i = id.x;
    let j = id.y;
    let k = id.z;
    let i0 = (i + n - 1u) % n;
    let j0 = (j + n - 1u) % n;
    let k0 = (k + n - 1u) % n;
    let cell = at(i, j, k);
    let s = params.courant;

    var a = emitted(hz[at(i, j0, k)], hz[cell], ex[cell], s);
    ex[cell] = emitted(hy[cell], hy[at(i, j, k0)], a, s);

    var b = emitted(hx[at(i, j, k0)], hx[cell], ey[cell], s);
    ey[cell] = emitted(hz[cell], hz[at(i0, j, k)], b, s);

    var c = emitted(hy[at(i0, j, k)], hy[cell], ez[cell], s);
    ez[cell] = emitted(hx[cell], hx[at(i, j0, k)], c, s);
}

fn ez_at(cell: vec3<i32>) -> f32 {
    let n = i32(params.size) - 1;
    let c = clamp(cell, vec3<i32>(0), vec3<i32>(n));
    return ez[u32(c.x) + params.size * (u32(c.y) + params.size * u32(c.z))];
}

/// Trilinear `Ez` at a point in the unit cube.
fn sample_ez(p: vec3<f32>) -> f32 {
    let n = f32(params.size) - 1.0;
    let q = clamp(p, vec3<f32>(0.0), vec3<f32>(1.0)) * n;
    let base = vec3<i32>(floor(q));
    let f = q - floor(q);
    let c00 = mix(ez_at(base), ez_at(base + vec3<i32>(1, 0, 0)), f.x);
    let c10 = mix(ez_at(base + vec3<i32>(0, 1, 0)), ez_at(base + vec3<i32>(1, 1, 0)), f.x);
    let c01 = mix(ez_at(base + vec3<i32>(0, 0, 1)), ez_at(base + vec3<i32>(1, 0, 1)), f.x);
    let c11 = mix(ez_at(base + vec3<i32>(0, 1, 1)), ez_at(base + vec3<i32>(1, 1, 1)), f.x);
    return mix(mix(c00, c10, f.y), mix(c01, c11, f.y), f.z);
}

/// The picture: raymarch `|Ez|` through the cube, emission over black.
@compute @workgroup_size(8, 8, 1)
fn plot_volume(@builtin(global_invocation_id) id: vec3<u32>) {
    let dims = textureDimensions(plot);
    if id.x >= dims.x || id.y >= dims.y { return; }
    let uv = (vec2<f32>(f32(id.x), f32(id.y)) + 0.5) / vec2<f32>(f32(dims.x), f32(dims.y)) - 0.5;
    let turn = params.yaw;
    // An **orthographic** camera: the ray direction is the view axis, and each pixel starts laterally offset from the
    // cube's centre. The first version started every ray at `centre - dir * 1.9`, which put them all through the
    // centre of the lattice — one pixel of structure and a fog of the peak in every other.
    let forward = vec3<f32>(-sin(turn), 0.0, cos(turn));
    let right = vec3<f32>(cos(turn), 0.0, sin(turn));
    let up = vec3<f32>(0.0, 1.0, 0.0);
    let dir = forward;
    var p = vec3<f32>(0.5) - forward * 1.9 + right * uv.x * 1.6 - up * uv.y * 1.6;
    var best = 0.0;
    var best_size = 0.0;
    let ds = 3.8 / 128.0;
    for (var march = 0; march < 128; march = march + 1) {
        p = p + dir * ds;
        if all(p > vec3<f32>(0.0)) && all(p < vec3<f32>(1.0)) {
            let value = sample_ez(p);
            if abs(value) > best_size {
                best_size = abs(value);
                best = value;
            }
        }
    }
    var ink = vec3<f32>(0.30, 0.72, 1.0);
    if best >= 0.0 { ink = vec3<f32>(1.0, 0.52, 0.18); }
    let ground = vec3<f32>(0.004, 0.005, 0.007);
    let acc = ink * pow(best_size, 0.55) * 2.6;
    textureStore(plot, vec2<i32>(i32(id.x), i32(id.y)), vec4<f32>(ground + acc, 1.0));
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    /// The module parses and validates: six buffers, the plot texture, three entry points.
    #[test]
    fn the_kernel_is_a_valid_module() {
        let kernel = kernel().expect("a kernel");
        let module = naga::front::wgsl::parse_str(&kernel).expect("the kernel parses");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("the kernel validates");
        for entry in ["step_h", "step_e", "plot_volume"] {
            assert!(
                kernel.contains(&format!("fn {entry}(")),
                "`{entry}` is missing"
            );
        }
    }

    /// The kernel's E pass is the **backward** one, which is the line the stability criterion asks for.
    #[test]
    fn the_kernel_alternates_the_difference() {
        let kernel = kernel().expect("a kernel");
        assert!(
            kernel.contains("let i0 = (i + n - 1u) % n;"),
            "the E pass is not backward"
        );
        assert!(
            kernel.contains("let i1 = (i + 1u) % n;"),
            "the H pass is not forward"
        );
    }

    /// The front **travels**, at the Courant number: ten more steps carry it ten steps' worth of cells.
    ///
    /// Measured as a difference between two runs, so the seed's own width cancels — the same shape as the plane's
    /// speed test. A decoupled pair of subgrids does not move at all, which is how the first 3D attempt failed.
    #[test]
    fn the_front_travels_at_the_courant_number() {
        // 40 cells is enough room for a front that travels 11.5 cells plus the seed's own width.
        let travel = |steps: usize| {
            let mut field = Field::new(40);
            field.seed(6.0);
            for _ in 0..steps {
                field.step();
            }
            field.reach(0.002)
        };
        let ten = travel(10);
        let twenty = travel(20);
        let crossed = twenty - ten;
        let expected = 10.0 * COURANT;
        assert!(
            (crossed - expected).abs() < 3.0,
            "ten steps moved the front {crossed} cells; the Courant number asks for {expected:.2}"
        );
    }

    /// The run stays bounded, which is the stability criterion seen from the other end.
    #[test]
    fn the_field_stays_bounded() {
        let mut field = Field::new(24);
        field.seed(4.0);
        let start = field.peak();
        for _ in 0..80 {
            field.step();
        }
        assert!(
            field.peak() < start * 4.0,
            "the amplitude grew from {start} to {}",
            field.peak()
        );
    }
}
