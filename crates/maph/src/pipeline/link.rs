//! The U(1) link layer on the blanket lattice: local gauge dynamics, exact.
//!
//! This is the Susskind thread's first non-linear rung. The lattice is
//! the certified blanket (`pipeline::universe::blanket_derived`), the
//! link variables are U(1) phases held as integers in `Z/65536` — a
//! `u16` *is* the group, since it wraps into itself — and per the
//! `lattice_qcd` house rule nothing is sampled and no float appears.
//! The matter charges are the blanket's own bits: every site of the
//! perfect map carries one unit of charge, sign from the bit, and the
//! universe sums to exactly zero, which is why a solution exists.
//!
//! The measures, all bit-exact integer equalities:
//! - the plaquette `R(x) U(x+e_x) R(x+e_y)^{-1} U(x)^{-1}` is the
//!   magnetic flux through the 2x2 loop — four phase additions;
//! - Gauss's law, gauge-fixed: the lattice divergence of the links
//!   equals the charge sheet, everywhere. The divergence of the links
//!   is not itself gauge-invariant — the star touches four different
//!   sites and its g-factors do not cancel; the invariant Gauss data
//!   lives on the electric field. The construction below solves the
//!   law in a definite gauge, which is the honest statement.
//! - a gauge transform `g: sites -> Z/65536` sends each link to
//!   `g(source) + link - g(target)`, leaving every plaquette and the
//!   divergence untouched;
//! - the dynamics is the local flip: one phase unit around one
//!   plaquette — a closed loop, so Gauss's law survives every step —
//!   taken when the local action drops.
//!
//! Search terms: gauge, U(1), link, lattice, plaquette, Gauss,
//! Susskind, vortex.

use super::universe::{Blanket, blanket_derived};

/// The lattice side: the blanket is square.
pub const SIDE: usize = 256;
/// The charge sheet demands this much divergence per unit charge.
pub const CHARGE_QUANTUM: u16 = 256;

/// The two link fields of a square lattice: `right[(y, x)]` points
/// from `(x, y)` to `(x + 1, y)`, `up[(y, x)]` from `(x, y)` to
/// `(x, y + 1)`. Both wrap; the `u16` arithmetic is the group law.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Links {
    pub right: Vec<u16>,
    pub up: Vec<u16>,
}

impl Links {
    pub fn zero() -> Self {
        Links {
            right: vec![0; SIDE * SIDE],
            up: vec![0; SIDE * SIDE],
        }
    }

    pub fn right(&self, x: usize, y: usize) -> u16 {
        self.right[(y % SIDE) * SIDE + x % SIDE]
    }
    pub fn up(&self, x: usize, y: usize) -> u16 {
        self.up[(y % SIDE) * SIDE + x % SIDE]
    }
    fn right_set(&mut self, x: usize, y: usize, v: u16) {
        self.right[(y % SIDE) * SIDE + x % SIDE] = v;
    }
    fn up_set(&mut self, x: usize, y: usize, v: u16) {
        self.up[(y % SIDE) * SIDE + x % SIDE] = v;
    }
    fn right_add(&mut self, x: usize, y: usize, d: u16) {
        let i = (y % SIDE) * SIDE + x % SIDE;
        self.right[i] = self.right[i].wrapping_add(d);
    }
    fn up_add(&mut self, x: usize, y: usize, d: u16) {
        let i = (y % SIDE) * SIDE + x % SIDE;
        self.up[i] = self.up[i].wrapping_add(d);
    }
}

/// The magnetic flux through the plaquette whose bottom-left corner is
/// `(x, y)`: `R(x) + U(x+e_x) - R(x+e_y) - U(x)`, mod 65536.
pub fn plaquette(links: &Links, x: usize, y: usize) -> u16 {
    links
        .right(x, y)
        .wrapping_add(links.up(x + 1, y))
        .wrapping_sub(links.right(x, y + 1))
        .wrapping_sub(links.up(x, y))
}

/// The lattice divergence at `(x, y)`: what flows out minus what flows
/// in. On a solution of Gauss's law this equals the charge, exactly.
pub fn divergence(links: &Links, x: usize, y: usize) -> u16 {
    links
        .right(x, y)
        .wrapping_add(links.up(x, y))
        .wrapping_sub(links.right(x.wrapping_sub(1) % SIDE, y))
        .wrapping_sub(links.up(x, (y + SIDE - 1) % SIDE))
}

/// The blanket's own charge sheet: one quantum on every site, sign
/// from the bit. Half the map is bright, so the total is zero and the
/// torus accepts a solution.
pub fn blanket_charges() -> Vec<u16> {
    let map = blanket_derived();
    (0..SIDE * SIDE)
        .map(|i| {
            let (y, x) = (i / SIDE, i % SIDE);
            if map.get(y, x) {
                CHARGE_QUANTUM
            } else {
                CHARGE_QUANTUM.wrapping_neg()
            }
        })
        .collect()
}

/// Solve Gauss's law exactly for a charge sheet whose total is zero.
///
/// Each column carries its own right-link budget on the bottom row, so
/// the budgets close the torus by the zero-total condition; the up
/// links then accumulate the charge up each column, with the top row
/// overwritten by the wrap-around correction so the bottom row's
/// equation holds exactly. Every step is `u16` arithmetic: the group
/// is the type.
pub fn solve_gauss(charges: &[u16]) -> Links {
    assert_eq!(charges.len(), SIDE * SIDE, "one charge per site");
    let mut links = Links::zero();
    // column budgets: s(x) = s(x-1) + column charge of column x, with
    // s(0) = 0; the total-zero condition closes s(SIDE-1) exactly.
    let mut budget = vec![0u32; SIDE];
    for x in 1..SIDE {
        let mut column = 0u32;
        for y in 0..SIDE {
            column = column.wrapping_add(charges[y * SIDE + x] as u32);
        }
        budget[x] = budget[x - 1].wrapping_add(column);
    }
    for x in 0..SIDE {
        links.right_set(x, 0, budget[x] as u16);
    }
    // pass one: accumulate the charge up each column, assuming the top
    // row's up link is zero when the bottom row's equation needs it
    let mut below = vec![0u16; SIDE];
    for y in 0..SIDE {
        for x in 0..SIDE {
            let u = charges[y * SIDE + x]
                .wrapping_add(links.right((x + SIDE - 1) % SIDE, y))
                .wrapping_sub(links.right(x, y))
                .wrapping_add(below[x]);
            below[x] = u;
            links.up_set(x, y, u);
        }
    }
    // wrap-around correction: the top row's up link must make the
    // bottom row's divergence exact
    for x in 0..SIDE {
        let u = links
            .up(x, 0)
            .wrapping_sub(charges[x])
            .wrapping_sub(links.right((x + SIDE - 1) % SIDE, 0))
            .wrapping_add(links.right(x, 0));
        links.up_set(x, SIDE - 1, u);
    }
    links
}

/// A random gauge field `g`, deterministic in the seed.
pub fn random_gauge(seed: u64) -> Vec<u16> {
    let mut state = seed;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as u16
    };
    (0..SIDE * SIDE).map(|_| next()).collect()
}

/// Apply a gauge transform in place: every link picks up
/// `g(source) - g(target)`.
pub fn gauge_transform(links: &mut Links, g: &[u16]) {
    let right = links.right.clone();
    let up = links.up.clone();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let at = g[y * SIDE + x];
            let east = g[y * SIDE + (x + 1) % SIDE];
            let north = g[((y + 1) % SIDE) * SIDE + x];
            links.right[y * SIDE + x] = right[y * SIDE + x].wrapping_add(at).wrapping_sub(east);
            links.up[y * SIDE + x] = up[y * SIDE + x].wrapping_add(at).wrapping_sub(north);
        }
    }
}

/// The action's local piece: how far the plaquette sits from zero flux,
/// measured as the circular distance in `Z/65536` (an integer 0..32768).
pub fn flux_distance(phase: u16) -> i32 {
    phase.min(phase.wrapping_neg()) as i32
}

/// Add one phase unit around the plaquette at `(x, y)`: a closed loop,
/// so the divergence is untouched. `+1` walks the loop forward, `-1`
/// backward.
pub fn flip_plaquette(links: &mut Links, x: usize, y: usize, step: u16) {
    links.right_add(x, y, step);
    links.up_add(x + 1, y, step);
    links.right_add(x, y + 1, step.wrapping_neg());
    links.up_add(x, y, step.wrapping_neg());
}

/// The local action at `(x, y)`: the flux distance of the four
/// plaquettes whose corners touch the site.
fn local_action(links: &Links, x: usize, y: usize) -> i32 {
    flux_distance(plaquette(links, x, y))
        + flux_distance(plaquette(links, (x + SIDE - 1) % SIDE, y))
        + flux_distance(plaquette(links, x, (y + SIDE - 1) % SIDE))
        + flux_distance(plaquette(
            links,
            (x + SIDE - 1) % SIDE,
            (y + SIDE - 1) % SIDE,
        ))
}

/// One greedy sweep: at every site, take the plaquette flip (forward,
/// backward, or none) that drops the local action the most. All exact.
pub fn relax_sweep(links: &mut Links) -> i64 {
    let mut moved = 0i64;
    for y in 0..SIDE {
        for x in 0..SIDE {
            let before = local_action(links, x, y);
            let mut best = 0i32;
            let mut best_step = 0u16;
            for step in [1u16, u16::MAX] {
                flip_plaquette(links, x, y, step);
                let after = local_action(links, x, y);
                flip_plaquette(links, x, y, step.wrapping_neg());
                if before.wrapping_sub(after) > best {
                    best = before.wrapping_sub(after);
                    best_step = step;
                }
            }
            if best_step != 0 {
                flip_plaquette(links, x, y, best_step);
                moved += 1;
            }
        }
    }
    moved
}

/// The total action: the flux distance over all plaquettes.
pub fn action(links: &Links) -> i64 {
    (0..SIDE * SIDE)
        .map(|i| {
            let (y, x) = (i / SIDE, i % SIDE);
            flux_distance(plaquette(links, x, y)) as i64
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gauge_transforms_are_bit_exact_symmetries() {
        let mut links = Links::zero();
        let g = random_gauge(0x2424);
        // seed the links deterministically
        let mut state = 0x5eedu64;
        let mut next = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as u16
        };
        for i in 0..SIDE * SIDE {
            links.right[i] = next();
            links.up[i] = next();
        }
        let flux_before: Vec<u16> = (0..SIDE * SIDE)
            .map(|i| plaquette(&links, i % SIDE, i / SIDE))
            .collect();
        // a Wilson loop: a 37x11 rectangle, walked right along the
        // bottom, up the east side, left along the top, down the west
        let wilson = |links: &Links, x0: usize, y0: usize, w: usize, h: usize| -> u16 {
            let mut sum = 0u16;
            for i in 0..w {
                sum = sum.wrapping_add(links.right[(y0 % SIDE) * SIDE + (x0 + i) % SIDE]);
            }
            for j in 0..h {
                sum = sum.wrapping_add(links.up[((y0 + j) % SIDE) * SIDE + (x0 + w) % SIDE]);
            }
            for i in 0..w {
                sum = sum.wrapping_sub(links.right[((y0 + h) % SIDE) * SIDE + (x0 + i) % SIDE]);
            }
            for j in 0..h {
                sum = sum.wrapping_sub(links.up[((y0 + j) % SIDE) * SIDE + x0 % SIDE]);
            }
            sum
        };
        let flux_before: Vec<u16> = (0..SIDE * SIDE)
            .map(|i| plaquette(&links, i % SIDE, i / SIDE))
            .collect();
        let loop_before = wilson(&links, 40, 91, 37, 11);
        gauge_transform(&mut links, &g);
        let flux_after: Vec<u16> = (0..SIDE * SIDE)
            .map(|i| plaquette(&links, i % SIDE, i / SIDE))
            .collect();
        let loop_after = wilson(&links, 40, 91, 37, 11);
        assert_eq!(
            flux_before, flux_after,
            "flux moved under a gauge transform"
        );
        assert_eq!(
            loop_before, loop_after,
            "a Wilson loop moved under a gauge transform"
        );
    }

    #[test]
    fn the_blanket_charges_solve_gauss_exactly() {
        let charges = blanket_charges();
        // total charge zero: the torus accepts a solution
        let total: u16 = charges.iter().fold(0u16, |acc, &q| acc.wrapping_add(q));
        assert_eq!(total, 0, "the blanket's charge sheet must sum to zero");
        let links = solve_gauss(&charges);
        for i in 0..SIDE * SIDE {
            let (y, x) = (i / SIDE, i % SIDE);
            assert_eq!(
                divergence(&links, x, y),
                charges[i],
                "Gauss's law broken at ({x}, {y})"
            );
        }
    }

    #[test]
    fn plaquette_flips_preserve_gauss_and_lower_the_action() {
        let charges = blanket_charges();
        let mut links = solve_gauss(&charges);
        let div_before: Vec<u16> = (0..SIDE * SIDE)
            .map(|i| divergence(&links, i % SIDE, i / SIDE))
            .collect();
        let start = action(&links);
        let mut previous = start;
        for sweep in 0..8 {
            let moved = relax_sweep(&mut links);
            let now = action(&links);
            assert!(
                now <= previous,
                "the greedy sweep raised the action at sweep {sweep}"
            );
            previous = now;
            let _ = moved;
        }
        let div_after: Vec<u16> = (0..SIDE * SIDE)
            .map(|i| divergence(&links, i % SIDE, i / SIDE))
            .collect();
        assert_eq!(div_before, div_after, "the flips broke Gauss's law");
        println!("action: {start} -> {previous} over 8 sweeps (start {start})");
    }
}
