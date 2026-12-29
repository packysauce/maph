//! The temperature door: the string tension across the machine's own
//! temperature axis.
//!
//! The exact engine's reference (N=6, 8x8 closed form — domains L < side
//! only; at L >= side the loop touches the torus width and the
//! inside/outside split degenerates): sigma is a HILL — zero on the cold
//! vacuum, flat area law through the confinement band (sigma = -0.33647
//! at BOTH L=2 and L=4 when q = 2^-2), and <W> -> 0 total decorrelation
//! when hot. The machine should trace the same hill as the threshold
//! bath heats up.
//!
//! Protocol (exact arithmetic in the machine; f64 only in the analysis):
//! a PURE Metropolis bath — no per-generation relax, no matter re-sweep;
//! the earlier design's relax_sweep was a thermostat pinning the
//! ensemble to T = 0 by construction. Each generation proposes `kicks`
//! closed plaquette-loop flips with a FULL-RANGE random step; a flip is
//! accepted iff its exact action change satisfies `Δ <= theta_k`,
//! `theta_k` LCG-drawn in `[0, theta]`. The flip changes FIVE
//! plaquettes — P(x,y) by 4·step and the four share-a-link neighbours
//! by ±step — and the undo is the flip by the NEGATED step.
//!
//! ```text
//! cargo test -q -p maph --release --test gauge_temperature -- --ignored --nocapture
//! ```

use maph::pipeline::link::{
    Links, SIDE, action, blanket_charges, flip_plaquette, flux_distance, plaquette, solve_gauss,
};

/// The five plaquettes a flip at (x, y) touches, as (dx, dy) offsets
/// from (x, y): the flipped face plus its four share-a-link neighbours.
const FLIP_TOUCHES: [(i32, i32); 5] = [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)];

/// Exact action change of the flip: flip, re-read the five touched
/// plaquettes, sum after-minus-before. Leaves the flip applied; the
/// caller negates the step to undo on rejection.
fn delta_action(links: &mut Links, x: usize, y: usize, step: u16) -> i64 {
    let read = |l: &Links| -> i64 {
        FLIP_TOUCHES
            .iter()
            .map(|&(dx, dy)| {
                let px = (x as i32 + dx).rem_euclid(SIDE as i32) as usize;
                let py = (y as i32 + dy).rem_euclid(SIDE as i32) as usize;
                flux_distance(plaquette(l, px, py)) as i64
            })
            .sum()
    };
    let before = read(links);
    flip_plaquette(links, x, y, step);
    read(links) - before
}

/// One pure Metropolis generation at threshold `theta`: propose `kicks`
/// full-range plaquette-loop flips, accept iff the action change is at
/// most the LCG-drawn threshold. Deterministic, reproducible.
fn metropolis_generation(links: &mut Links, rng: &mut u64, kicks: usize, theta: u64) -> usize {
    let mut accepted = 0usize;
    for _ in 0..kicks {
        *rng = rng
            .wrapping_mul(0x5851f42d4c957f2d)
            .wrapping_add(0x14057b7ef767814f);
        let x = ((*rng >> 16) as usize) % SIDE;
        let y = ((*rng >> 33) as usize) % SIDE;
        let step = ((*rng >> 48) as u16) | 1; // full range, never zero
        let d = delta_action(links, x, y, step);
        let threshold = if theta == 0 {
            0
        } else {
            (((*rng >> 32) & 0xffff) as u64 * (theta + 1)) >> 16
        };
        if d <= threshold as i64 {
            accepted += 1;
        } else {
            flip_plaquette(links, x, y, step.wrapping_neg()); // the undo
        }
    }
    accepted
}

/// The exact loop phase of an L×L square rooted at (x0, y0) — the signed
/// u16 sum of the earlier receipts (gauge-invariant, no gauge fix).
fn wilson_phase(links: &Links, x0: usize, y0: usize, l: usize) -> i64 {
    let mut s: i64 = 0;
    for i in 0..l {
        let x = (x0 + i) % SIDE;
        s += links.right(x, y0) as i64;
        s -= links.right(x, (y0 + l) % SIDE) as i64;
    }
    for j in 0..l {
        let y = (y0 + j) % SIDE;
        s += links.up((x0 + l) % SIDE, y) as i64;
        s -= links.up(x0, y) as i64;
    }
    s.rem_euclid(65536)
}

/// The frozen integer Boltzmann table: E[d] = round(2^32 * e^(-beta*d))
/// for d in [0, 131072] (the maximum a flip can raise the action).
/// Built once per beta in the analysis layer; the DYNAMICS only ever
/// compares exact integers against it, so the drive stays reproducible.
fn boltzmann_table(beta: f64) -> Vec<u32> {
    (0..=131072)
        .map(|d| {
            ((2f64.powi(32) * (-beta * d as f64).exp()).round() as u64).min(u32::MAX as u64) as u32
        })
        .collect()
}

/// One Boltzmann generation: accept uphill moves iff the LCG draw beats
/// the frozen exponential table; downhill always accepted. This is the
/// ensemble the exact engine's closed form describes.
fn boltzmann_generation(links: &mut Links, rng: &mut u64, kicks: usize, table: &[u32]) -> usize {
    let mut accepted = 0usize;
    for _ in 0..kicks {
        *rng = rng
            .wrapping_mul(0x5851f42d4c957f2d)
            .wrapping_add(0x14057b7ef767814f);
        let x = ((*rng >> 16) as usize) % SIDE;
        let y = ((*rng >> 33) as usize) % SIDE;
        let step = ((*rng >> 48) as u16) | 1;
        let d = delta_action(links, x, y, step);
        let draw = (*rng >> 32) as u32;
        if d <= 0 || draw < table[d as usize] {
            accepted += 1;
        } else {
            flip_plaquette(links, x, y, step.wrapping_neg());
        }
    }
    accepted
}

#[test]
#[ignore = "a measurement, not a gate: prints the sigma(beta) curve, engine-matched"]
fn sigma_boltzmann_curve() {
    // the machine's plaquette action lives on [0, 32768] — the fine
    // lattice's coupling scale is ~1e-4, three orders below the engine's
    // coarse {0,1,2} action; sweep beta logarithmically across it
    let beta_ladder = [0.0f64, 1e-5, 3e-5, 1e-4, 3e-4, 1e-3, 3e-3, 1e-2];
    let kicks = 512;
    let warmup = 1000;
    let samples = 256;
    let positions = 32;
    let sizes = [2usize, 4, 8, 16];

    println!("\nsigma boltzmann curve (exponential bath, engine-matched q = 2^-h)\n");
    println!(
        "  beta  |  <action>  | acc/gen | mean flux | winding  | -ln<cos> |   sigma per L:  2      4      8     16"
    );

    let mut rng = 0x0ddba11cafe42f00u64;
    for &beta in &beta_ladder {
        let table = boltzmann_table(beta);
        let charges = blanket_charges();
        let mut links: Links = solve_gauss(&charges);

        let mut accepted_total = 0usize;
        for _ in 0..warmup {
            accepted_total += boltzmann_generation(&mut links, &mut rng, kicks, &table);
        }
        let acc_per_gen = accepted_total / warmup;

        let a0 = action(&links);
        let mut flux_sum = 0u64;
        let mut flux_n = 0u64;
        for y in (0..SIDE).step_by(8) {
            for x in (0..SIDE).step_by(8) {
                flux_sum += flux_distance(plaquette(&links, x, y)) as u64;
                flux_n += 1;
            }
        }

        let mut sum_re = vec![0.0f64; sizes.len()];
        let mut sum_im = vec![0.0f64; sizes.len()];
        let mut count = vec![0usize; sizes.len()];
        for s in 0..samples {
            for (k, &size) in sizes.iter().enumerate() {
                for p in 0..positions {
                    let x0 = (p * 37 + s * 5) % SIDE;
                    let y0 = (p * 53 + s * 11 + 7) % SIDE;
                    let phase = wilson_phase(&links, x0, y0, size);
                    let th = phase as f64 / 65536.0 * std::f64::consts::TAU;
                    sum_re[k] += th.cos();
                    sum_im[k] += th.sin();
                    count[k] += 1;
                }
            }
            if s + 1 < samples {
                boltzmann_generation(&mut links, &mut rng, kicks, &table);
            }
        }

        // the topological sector: the two global windings are CONSERVED
        // by closed plaquette-loop flips, so whatever solve_gauss handed
        // us is the only sector this chain can ever visit
        let mut wx = 0i64;
        let mut wy = 0i64;
        for x in 0..SIDE {
            wx += links.right(x, 0) as i64;
        }
        for y in 0..SIDE {
            wy += links.up(0, y) as i64;
        }
        let wx = wx.rem_euclid(65536);
        let wy = wy.rem_euclid(65536);

        let flux_mean = flux_sum as f64 / flux_n as f64;
        // the first harmonic of the equilibrium plaquette phase:
        // the canonical 2D theory says sigma = -ln<cos phi>
        let mut cos_sum = 0.0f64;
        let mut cos_n = 0.0f64;
        for y in (0..SIDE).step_by(4) {
            for x in (0..SIDE).step_by(4) {
                let s = flux_distance(plaquette(&links, x, y)) as f64;
                cos_sum += (s / 65536.0 * std::f64::consts::TAU).cos();
                cos_n += 1.0;
            }
        }
        let cos_mean = cos_sum / cos_n;
        let sigma_theory = -cos_mean.max(1e-12).ln();
        print!(
            "{beta:>8.0e} | {a0:>10} | {acc_per_gen:>7} | {flux_mean:>9.2} | w=({wx},{wy}) | {sigma_theory:>6.4} |"
        );
        for (k, &size) in sizes.iter().enumerate() {
            let w = (sum_re[k] / count[k] as f64, sum_im[k] / count[k] as f64);
            let magnitude = w.0.hypot(w.1);
            let sigma = magnitude.max(1e-12).ln() / (size * size) as f64;
            print!(" {sigma:>6.4}");
        }
        println!();
    }
    println!("\nthe engine's verdict at matched beta: sigma FLAT in the band (area law)");
    println!("— if the machine agrees, the driven ensemble was the deconfined one;");
    println!("if it disagrees, the sampler or the move set is still lying.");
}

#[test]
#[ignore = "a measurement, not a gate: prints the sigma(theta) curve"]
fn sigma_melt_curve() {
    let theta_ladder = [0u64, 1024, 4096, 16384, 65536, 262144];
    let kicks = 512;
    let warmup = 1000;
    let samples = 48;
    let positions = 12;
    let sizes = [2usize, 4, 8, 16];

    println!(
        "sigma melt curve: pure bath, kicks = {kicks}/generation, {samples} samples x {positions} placements per theta\n"
    );
    println!(
        "theta |  <action>  | acc/gen | mean flux |   sigma (ln<W>/L^2) per L:  2      4      8     16"
    );

    let mut rng = 0x9e3779b97f4a7c15u64;
    // a fresh solve per theta keeps the rungs independent
    for &theta in &theta_ladder {
        let charges = blanket_charges();
        let mut links: Links = solve_gauss(&charges);

        let mut accepted_total = 0usize;
        for _ in 0..warmup {
            accepted_total += metropolis_generation(&mut links, &mut rng, kicks, theta);
        }
        let acc_per_gen = accepted_total / warmup;

        // steady state: action and flux context
        let a0 = action(&links);
        let mut flux_sum = 0u64;
        let mut flux_n = 0u64;
        for y in (0..SIDE).step_by(8) {
            for x in (0..SIDE).step_by(8) {
                flux_sum += flux_distance(plaquette(&links, x, y)) as u64;
                flux_n += 1;
            }
        }

        // the Wilson loops
        let mut sum_re = vec![0.0f64; sizes.len()];
        let mut sum_im = vec![0.0f64; sizes.len()];
        let mut count = vec![0usize; sizes.len()];
        for s in 0..samples {
            for (k, &size) in sizes.iter().enumerate() {
                for p in 0..positions {
                    let x0 = (p * 37 + s * 5) % SIDE;
                    let y0 = (p * 53 + s * 11 + 7) % SIDE;
                    let phase = wilson_phase(&links, x0, y0, size);
                    let th = phase as f64 / 65536.0 * std::f64::consts::TAU;
                    sum_re[k] += th.cos();
                    sum_im[k] += th.sin();
                    count[k] += 1;
                }
            }
            if s + 1 < samples {
                metropolis_generation(&mut links, &mut rng, kicks, theta);
            }
        }

        let flux_mean = flux_sum as f64 / flux_n as f64;
        print!("{theta:>6} | {a0:>10} | {acc_per_gen:>7} | {flux_mean:>9.2} |");
        for (k, &size) in sizes.iter().enumerate() {
            let w = (sum_re[k] / count[k] as f64, sum_im[k] / count[k] as f64);
            let magnitude = w.0.hypot(w.1);
            let sigma = magnitude.max(1e-12).ln() / (size * size) as f64;
            print!(" {sigma:>6.4}");
        }
        println!();
    }
    println!("\nthe engine's reference shape: a hill — sigma ~ 0 on the cold vacuum,");
    println!("flat area law through the confinement band, <W> -> 0 when hot.");
}
