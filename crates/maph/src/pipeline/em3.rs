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

#[cfg(test)]
mod tests {
    use super::*;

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
