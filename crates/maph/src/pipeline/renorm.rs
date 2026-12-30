//! The dyadic tower: one board per scale, each running its own NCA, wired by
//! truncated representatives.
//!
//! ```text
//!   1x1        <- the top rung (1 cell)
//!    ^v
//!   2x2
//!    ^v
//!   4x4
//!    ^v
//!    ...
//!  256x256     <- the fine board (rungs[0])
//! ```
//!
//! Each rung is a [`crate::pipeline::nca::ScalarField`] on a torus plus its
//! own [`crate::pipeline::nca::Nca`] rule (the same kernel + activation the
//! scalar NCA presets use). One tick of the tower:
//!
//! 1. **Every rung runs its own rule** for one step (`ScalarField::step`).
//! 2. **Up**: each parent cell receives the mean of its 2×2 block of children,
//!    *truncated* to the parent's guard width — [`truncate`] zeroes the low
//!    mantissa bits, the guard | detail split of a float word. The parent's
//!    next state mixes its own rule output with that representative by the
//!    `up` weight.
//! 3. **Down**: every child cell receives the broadcast of its parent's mixed
//!    state, mixed in by the `down` weight.
//!
//! So the whole object is a coupled-map lattice on the dyadic tree: within a
//! rung the NCA's stencil is the coupling, between rungs the dyadic edges.
//!
//! Truncation on the value line is a staircase (step size proportional to the
//! binade), monotone, idempotent (`truncate(truncate(x, g), g) == truncate(x, g)`)
//! and scale-covariant (`truncate(2x, g) == 2*truncate(x, g)`); the relative
//! error is at most `2^-guard`. With the guard ladder 23, 20, 17, ... (three
//! bits fewer per rung) the top rung keeps a handful of bits, the leaf keeps
//! the whole mantissa.
//!
//! Size: a side-256 tower holds `256^2 + 128^2 + ... + 1 = 87381` cells — 4/3
//! of the leaf board.
//!
//! Search terms: renormalization, dyadic tower, q-tree, neural cellular
//! automaton, coupled map lattice, truncation, mantissa guard.

use crate::pipeline::nca::{Initial, Nca, ScalarField};

/// Mantissa bits of an `f32`.
pub const MANTISSA_BITS: u32 = 23;

/// Guard width of the rung at `level` (0 = finest): three mantissa bits fewer
/// per rung up, never below one.
pub const fn guard_for_level(level: usize) -> u32 {
    let g = MANTISSA_BITS as i32 - 3 * level as i32;
    if g < 1 { 1 } else { g as u32 }
}

/// Truncate `x` to the top `guard` mantissa bits of an `f32`: the nonlinear
/// staircase on the value line, done on the bits (sign and exponent kept, the
/// low mantissa bits zeroed). Idempotent, monotone, scale-covariant.
pub fn truncate(x: f32, guard: u32) -> f32 {
    let g = guard.min(MANTISSA_BITS);
    let drop = MANTISSA_BITS - g;
    if drop == 0 {
        return x;
    }
    let mask = !((1u32 << drop) - 1);
    f32::from_bits(x.to_bits() & mask)
}

/// One rung: a board, its rule, and the guard width of the representatives it
/// sends up to the rung above.
#[derive(Clone, Debug, PartialEq)]
pub struct Rung {
    pub side: usize,
    pub level: usize,
    pub guard: u32,
    pub rule: Nca,
    pub field: ScalarField,
}

/// A tower of dyadic boards wired fine <-> coarse.
#[derive(Clone, Debug, PartialEq)]
pub struct Tower {
    /// Finest first: `rungs[0].side == side`, then halves, ending at 1.
    pub rungs: Vec<Rung>,
    /// Weight of the child representative in a parent's next state.
    pub up: f32,
    /// Weight of the parent broadcast in a child's next state.
    pub down: f32,
    /// The largest `|mean - truncate(mean)|` seen on the last tick, per rung
    /// (rung 0 sends nothing up, so its entry is 0).
    pub truncation_error: Vec<f32>,
}

impl Tower {
    /// Build the tower from a fine side (a power of two, at least 2): one rung
    /// per halving down to 1×1, each seeded independently from `seed`.
    pub fn new(side: usize, rule: Nca, seed: u64) -> Self {
        assert!(
            side.is_power_of_two() && side >= 2,
            "the tower is dyadic: side is a power of two >= 2"
        );
        let mut rungs = Vec::new();
        let mut s = side;
        let mut level = 0usize;
        loop {
            let rung_seed = seed ^ 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(level as u64 + 1);
            let field = rule.init(Initial::Random, s, s, rung_seed);
            rungs.push(Rung {
                side: s,
                level,
                guard: guard_for_level(level),
                rule,
                field,
            });
            if s == 1 {
                break;
            }
            s /= 2;
            level += 1;
        }
        let n = rungs.len();
        Self {
            rungs,
            up: 0.5,
            down: 0.25,
            truncation_error: vec![0.0; n],
        }
    }

    /// Sum of `side * side` over the rungs.
    pub fn total_cells(&self) -> usize {
        self.rungs.iter().map(|r| r.side * r.side).sum()
    }

    /// One tick: every rung steps its own rule; representatives go up
    /// (truncated block means, mixed in by `up`); parents broadcast down
    /// (mixed in by `down`). Returns the per-rung largest truncation error.
    pub fn step(&mut self) -> Vec<f32> {
        let n = self.rungs.len();
        let up = self.up.clamp(0.0, 1.0);
        let down = self.down.clamp(0.0, 1.0);
        // 1. every rung runs its own rule for one step
        let mut next: Vec<ScalarField> = self.rungs.iter().map(|r| r.field.step(&r.rule)).collect();
        let mut error = vec![0.0f32; n];
        // 2. up, top-most first so every representative is taken from the
        //    pure stepped child (a simultaneous exchange)
        for j in (1..n).rev() {
            let guard = self.rungs[j].guard;
            let p = self.rungs[j].side;
            let c = self.rungs[j - 1].side;
            let (lower, upper) = next.split_at_mut(j);
            let child = &lower[j - 1];
            let parent = &mut upper[0];
            for py in 0..p {
                for px in 0..p {
                    let mut sum = 0.0f32;
                    for dy in 0..2 {
                        for dx in 0..2 {
                            sum += child.cells[(2 * py + dy) * c + 2 * px + dx];
                        }
                    }
                    let mean = sum * 0.25;
                    let rep = truncate(mean, guard);
                    error[j] = error[j].max((mean - rep).abs());
                    let i = py * p + px;
                    parent.cells[i] = (1.0 - up) * parent.cells[i] + up * rep;
                }
            }
        }
        // 3. down, top-most first so a child hears its parent's final state
        for j in (0..n.saturating_sub(1)).rev() {
            let p = self.rungs[j + 1].side;
            let c = self.rungs[j].side;
            let (lower, upper) = next.split_at_mut(j + 1);
            let child = &mut lower[j];
            let parent = &upper[0];
            for y in 0..c {
                for x in 0..c {
                    let value = parent.cells[(y / 2) * p + (x / 2)];
                    let i = y * c + x;
                    child.cells[i] = (1.0 - down) * child.cells[i] + down * value;
                }
            }
        }
        for (rung, field) in self.rungs.iter_mut().zip(next) {
            rung.field = field;
        }
        self.truncation_error = error.clone();
        error
    }
}
