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
use crate::structure::chart::{Chart, SQUARE_DIRECTIONS, square_colour};
use crate::structure::lattice_loop::LoopLinks;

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

impl LoopLinks for Links {
    type Link = u16;
    const SIDE: usize = crate::pipeline::link::SIDE;

    fn link_at(&self, dir: usize, x: usize, y: usize) -> u16 {
        if dir % 2 == 0 {
            self.right(x, y)
        } else {
            self.up(x, y)
        }
    }

    fn identity() -> u16 {
        0
    }

    fn forward(acc: u16, link: u16) -> u16 {
        acc.wrapping_add(link)
    }

    fn backward(acc: u16, link: u16) -> u16 {
        acc.wrapping_sub(link)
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

/// The matter field: one phase per site, the charged scalar living on
/// top of the link field. The gauge-invariant local observable is the
/// covariant difference `D_mu = theta_mu + phi(neighbour) - phi(site)`
/// — the combination whose g-factors cancel exactly, unlike the bare
/// divergence. Everything below reads the field only through `D_mu`,
/// so gauge invariance is a bit-exact integer identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matter {
    pub phase: Vec<u16>,
}

impl Matter {
    pub fn zero() -> Self {
        Matter {
            phase: vec![0; SIDE * SIDE],
        }
    }
    pub fn at(&self, x: usize, y: usize) -> u16 {
        self.phase[(y % SIDE) * SIDE + x % SIDE]
    }
    fn at_set(&mut self, x: usize, y: usize, v: u16) {
        self.phase[(y % SIDE) * SIDE + x % SIDE] = v;
    }
}

/// The blanket as a `Z/2` condensate: bright cells carry a half turn
/// (32768 phases), dark cells none. The charged scalar starts on the
/// certified map itself.
pub fn matter_from_blanket() -> Matter {
    let map = blanket_derived();
    Matter {
        phase: (0..SIDE * SIDE)
            .map(|i| {
                let (y, x) = (i / SIDE, i % SIDE);
                if map.get(y, x) { 32768u16 } else { 0u16 }
            })
            .collect(),
    }
}

/// The covariant difference across the right link at `(x, y)`:
/// `theta_right + phi(x+1) - phi(x)`, mod 65536. Gauge-invariant.
pub fn covariant_right(links: &Links, matter: &Matter, x: usize, y: usize) -> u16 {
    links
        .right(x, y)
        .wrapping_add(matter.at(x + 1, y))
        .wrapping_sub(matter.at(x, y))
}

/// The covariant difference across the up link: gauge-invariant.
pub fn covariant_up(links: &Links, matter: &Matter, x: usize, y: usize) -> u16 {
    links
        .up(x, y)
        .wrapping_add(matter.at(x, y + 1))
        .wrapping_sub(matter.at(x, y))
}

/// The coupled action: the circular distance of every covariant
/// difference from zero — the compact Higgs energy, exact.
pub fn coupled_action(links: &Links, matter: &Matter) -> i64 {
    let mut total = 0i64;
    for y in 0..SIDE {
        for x in 0..SIDE {
            total += flux_distance(covariant_right(links, matter, x, y)) as i64;
            total += flux_distance(covariant_up(links, matter, x, y)) as i64;
        }
    }
    total
}

/// One greedy matter sweep: at every site, shift the phase by the
/// dyadic candidate that drops the local coupled energy the most. The
/// rule reads only covariant differences, so it is gauge-equivariant.
pub fn matter_sweep(links: &Links, matter: &mut Matter) -> u64 {
    const CANDIDATES: [u16; 15] = [
        1, 2, 4, 8, 16, 32, 64, 128, 65535, 65534, 65532, 65528, 65520, 65504, 65408,
    ];
    let mut moved = 0u64;
    for y in 0..SIDE {
        for x in 0..SIDE {
            let here = matter.at(x, y);
            let local = |m: &Matter| -> i32 {
                flux_distance(covariant_right(links, m, x, y))
                    + flux_distance(covariant_up(links, m, x, y))
                    + flux_distance(covariant_right(links, m, (x + SIDE - 1) % SIDE, y))
                    + flux_distance(covariant_up(links, m, x, (y + SIDE - 1) % SIDE))
            };
            let before = local(matter);
            let mut best = 0i32;
            let mut best_delta = 0u16;
            for &d in &CANDIDATES {
                matter.at_set(x, y, here.wrapping_add(d));
                let after = local(matter);
                matter.at_set(x, y, here);
                if before.wrapping_sub(after) > best {
                    best = before.wrapping_sub(after);
                    best_delta = d;
                }
            }
            if best_delta != 0 {
                matter.at_set(x, y, here.wrapping_add(best_delta));
                moved += 1;
            }
        }
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::lattice_loop::{loop_walk, winding_walk};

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
        // a Wilson loop: a 37x11 rectangle, the shared walk
        let loop_before = loop_walk(&links, 40, 91, 37, 11);
        gauge_transform(&mut links, &g);
        let flux_after: Vec<u16> = (0..SIDE * SIDE)
            .map(|i| plaquette(&links, i % SIDE, i / SIDE))
            .collect();
        let loop_after = loop_walk(&links, 40, 91, 37, 11);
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
    fn the_shared_loop_walk_is_the_signed_phase_sum() {
        let mut links = Links::zero();
        let mut state = 0xba5e_0001u64;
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
        for &(x0, y0, w, h) in &[
            (0usize, 0usize, 1usize, 1usize),
            (17, 203, 37, 11),
            (250, 250, 9, 13),
        ] {
            let mut s: i64 = 0;
            for i in 0..w {
                let x = (x0 + i) % SIDE;
                s += links.right(x, y0) as i64;
                s -= links.right(x, (y0 + h) % SIDE) as i64;
            }
            for j in 0..h {
                let y = (y0 + j) % SIDE;
                s += links.up((x0 + w) % SIDE, y) as i64;
                s -= links.up(x0, y) as i64;
            }
            let expected = s.rem_euclid(65536) as u16;
            assert_eq!(
                loop_walk(&links, x0, y0, w, h),
                expected,
                "loop ({x0},{y0}) {w}x{h}"
            );
        }
        let wx: u16 = links.right[0..SIDE]
            .iter()
            .fold(0u16, |a, &b| a.wrapping_add(b));
        let wy: u16 = (0..SIDE)
            .map(|y| links.up[y * SIDE])
            .fold(0u16, |a, b| a.wrapping_add(b));
        assert_eq!(winding_walk(&links, 0), wx);
        assert_eq!(winding_walk(&links, 1), wy);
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
    #[test]
    fn covariant_differences_are_gauge_invariant_bit_exactly() {
        let charges = blanket_charges();
        let links = solve_gauss(&charges);
        let matter = matter_from_blanket();
        let g = random_gauge(0x2424);
        let mut dressed_links = links.clone();
        let mut dressed_matter = matter.clone();
        gauge_transform(&mut dressed_links, &g);
        for i in 0..SIDE * SIDE {
            dressed_matter.phase[i] = dressed_matter.phase[i].wrapping_add(g[i]);
        }
        for i in 0..SIDE * SIDE {
            let (y, x) = (i / SIDE, i % SIDE);
            assert_eq!(
                covariant_right(&links, &matter, x, y),
                covariant_right(&dressed_links, &dressed_matter, x, y),
                "the covariant right difference moved at ({x}, {y})"
            );
            assert_eq!(
                covariant_up(&links, &matter, x, y),
                covariant_up(&dressed_links, &dressed_matter, x, y),
                "the covariant up difference moved at ({x}, {y})"
            );
        }
        assert_eq!(
            coupled_action(&links, &matter),
            coupled_action(&dressed_links, &dressed_matter),
            "the coupled action moved under a gauge transform"
        );
    }

    #[test]
    fn the_coupled_dynamics_is_gauge_equivariant_bit_exactly() {
        let charges = blanket_charges();
        let links = solve_gauss(&charges);
        let matter = matter_from_blanket();
        let g = random_gauge(0x2433);
        let mut dressed_links = links.clone();
        let mut dressed_matter = matter.clone();
        gauge_transform(&mut dressed_links, &g);
        for i in 0..SIDE * SIDE {
            dressed_matter.phase[i] = dressed_matter.phase[i].wrapping_add(g[i]);
        }
        let mut bare_matter = matter.clone();
        for sweep in 0..4 {
            matter_sweep(&links, &mut bare_matter);
            matter_sweep(&dressed_links, &mut dressed_matter);
            for i in 0..SIDE * SIDE {
                assert_eq!(
                    dressed_matter.phase[i],
                    bare_matter.phase[i].wrapping_add(g[i]),
                    "equivariance broke at sweep {sweep}, site {i}"
                );
            }
        }
    }

    #[test]
    fn the_coupled_system_relaxes_and_keeps_gauss() {
        let charges = blanket_charges();
        let mut links = solve_gauss(&charges);
        let mut matter = matter_from_blanket();
        let div_before: Vec<u16> = (0..SIDE * SIDE)
            .map(|i| divergence(&links, i % SIDE, i / SIDE))
            .collect();
        let start = coupled_action(&links, &matter);
        let mut previous = start;
        for _ in 0..8 {
            matter_sweep(&links, &mut matter);
            let now = coupled_action(&links, &matter);
            assert!(
                now <= previous,
                "the matter sweep raised the coupled action"
            );
            previous = now;
        }
        let div_after: Vec<u16> = (0..SIDE * SIDE)
            .map(|i| divergence(&links, i % SIDE, i / SIDE))
            .collect();
        assert_eq!(div_before, div_after, "the matter sweep touched the links");
        println!("coupled action: {start} -> {previous} over 8 matter sweeps");
    }
}

/// The square 2-grid chart as a [`Chart`]: four directions, the
/// 3-colouring `(x + y) mod 3`.
impl Chart for Links {
    const SIDE: usize = crate::pipeline::link::SIDE;
    const DIRECTIONS: usize = 4;

    fn wrap(v: i32) -> usize {
        v.rem_euclid(crate::pipeline::link::SIDE as i32) as usize
    }

    fn neighbour(x: usize, y: usize, dir: usize) -> (usize, usize) {
        let (dx, dy) = SQUARE_DIRECTIONS[dir % 4];
        (Self::wrap(x as i32 + dx), Self::wrap(y as i32 + dy))
    }

    fn colour_at(x: usize, y: usize) -> u8 {
        square_colour(x as i32, y as i32)
    }
}
