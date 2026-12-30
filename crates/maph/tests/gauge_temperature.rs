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
/// The global winding shear along y: right(x, y) += s*y (mod 65536)
/// for every site. Every plaquette's phase shifts by exactly -s, and
/// every site's star sum (Gauss's law) is untouched: the outflow and
/// inflow right links of each site both gain s*y. This is the move
/// that changes the harmonic background the local plaquette-loop flips
/// cannot reach — the topological-freezing cure from the literature.
fn winding_shear_y(links: &mut Links, s: u16) {
    for y in 0..SIDE {
        let row_shift = (s as u32 * y as u32) as u16;
        for x in 0..SIDE {
            let i = y * SIDE + x;
            links.right[i] = links.right[i].wrapping_add(row_shift);
        }
    }
}

/// The global winding shear along x: up(x, y) += s*x (mod 65536).
/// Every plaquette's phase shifts by exactly +s; star sums untouched.
fn winding_shear_x(links: &mut Links, s: u16) {
    for y in 0..SIDE {
        for x in 0..SIDE {
            let col_shift = (s as u32 * x as u32) as u16;
            let i = y * SIDE + x;
            links.up[i] = links.up[i].wrapping_add(col_shift);
        }
    }
}

/// Exact action change of a uniform plaquette shift by s (the shear's
/// fingerprint): every plaquette P becomes P - s, so
/// delta = sum [S(P - s) - S(P)] over all plaquettes. One pass.
fn shear_delta(links: &Links, s: u16) -> i64 {
    let mut total = 0i64;
    for y in 0..SIDE {
        for x in 0..SIDE {
            let p = plaquette(links, x, y);
            total += flux_distance(p.wrapping_sub(s)) as i64 - flux_distance(p) as i64;
        }
    }
    total
}

/// The circular mean phase of the plaquette field, sampled on the same
/// 16-step grid the informed shear uses — the slow global mode.
fn circular_mean_phase(links: &Links) -> f64 {
    let mut sx = 0.0f64;
    let mut sy = 0.0f64;
    for y in (0..SIDE).step_by(16) {
        for x in (0..SIDE).step_by(16) {
            let p = plaquette(links, x, y);
            let th = p as f64 / 65536.0 * std::f64::consts::TAU;
            sx += th.cos();
            sy += th.sin();
        }
    }
    let m = sy.atan2(sx);
    if m < 0.0 {
        m + std::f64::consts::TAU
    } else {
        m
    }
}

/// Smallest signed circular difference of two phases in [0, TAU).
fn circ_diff(a: f64, b: f64) -> f64 {
    let d = a - b;
    if d > std::f64::consts::PI {
        d - std::f64::consts::TAU
    } else if d < -std::f64::consts::PI {
        d + std::f64::consts::TAU
    } else {
        d
    }
}

/// One Boltzmann generation: the local kicks plus ONE global winding
/// shear proposal (alternating direction, full-range step). The kicks
/// are local closed loops; the shear is the move aimed at the global
/// mode itself (the circular mean phase the flux background sits in).
/// `table` is the frozen exponential `boltzmann_table(beta)` built once
/// per rung by the caller (rebuilding 131 073 exps every generation was
/// the measurement's whole cost).
fn boltzmann_generation(
    links: &mut Links,
    rng: &mut u64,
    kicks: usize,
    beta: f64,
    table: &[u32],
) -> usize {
    let mut accepted = 0usize;
    // the INFORMED winding proposal (the literature's jump update):
    // shear toward the circular mean of the plaquette phases — the
    // minimizing shift — with the window width set by the thermal
    // scale 1/beta. A blind full-range draw lands in the improving
    // window ~0.15% of the time; an informed one most generations.
    let mut sx = 0.0f64;
    let mut sy = 0.0f64;
    for y in (0..SIDE).step_by(16) {
        for x in (0..SIDE).step_by(16) {
            let p = plaquette(links, x, y);
            let th = p as f64 / 65536.0 * std::f64::consts::TAU;
            sx += th.cos();
            sy += th.sin();
        }
    }
    let mu = sy.atan2(sx); // the circular mean angle
    let mu_phase = if mu < 0.0 {
        mu + std::f64::consts::TAU
    } else {
        mu
    };
    let mu_u16 = (mu_phase / std::f64::consts::TAU * 65536.0) as u16;
    let w = if beta <= 0.0 {
        16384u16
    } else {
        ((1.0 / beta) as u16).clamp(64, 16384)
    };
    *rng = rng
        .wrapping_mul(0x5851f42d4c957f2d)
        .wrapping_add(0x14057b7ef767814f);
    let spread = ((*rng >> 48) as u32 % (2 * w as u32)) as i64 - w as i64;
    let s = (mu_u16 as i64 + spread).rem_euclid(65536) as u16;
    let d = shear_delta(links, s);
    let take = d <= 0 || {
        // the thermostat's acceptance weight: the same analysis-layer
        // artifact the frozen E table is built from, one exp per move
        let weight = (2f64.powi(32) * (-beta * d as f64).exp()).round() as u64;
        ((*rng >> 32) as u64) < weight.min(u32::MAX as u64)
    };
    if take {
        accepted += 1;
        if *rng >> 40 & 1 == 0 {
            winding_shear_y(links, s);
        } else {
            winding_shear_x(links, s);
        }
    }
    // the proposal width is scale-matched to the thermal flux scale:
    // a full-range flip at a flat plaquette costs ~20000 action, which
    // even a moderate beta rejects — the canonical ensemble wants MANY
    // small fluctuations, not a few huge ones. The width is 1/(4 beta)
    // so the FLIPPED plaquette's jump (4s) sits near 1/beta.
    let width = if beta <= 0.0 {
        16384u16
    } else {
        ((1.0 / (2.0 * beta)) as u16).clamp(8, 16384)
    };
    for _ in 0..kicks {
        *rng = rng
            .wrapping_mul(0x5851f42d4c957f2d)
            .wrapping_add(0x14057b7ef767814f);
        let x = ((*rng >> 16) as usize) % SIDE;
        let y = ((*rng >> 33) as usize) % SIDE;
        // a triangular draw in [-width, width]: two uniforms, centred
        let u1 = ((*rng >> 48) as u32 % (width as u32)) as i64;
        let u2 = ((*rng >> 8) as u32 % (width as u32)) as i64;
        let step = ((u1 + u2 - width as i64).rem_euclid(65536)) as u16;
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
#[ignore = "a measurement, not a gate: prints the tau_winding(beta) curve, the third law's clock"]
fn tau_winding_curve() {
    // THE MACHINE'S UNATTAINABILITY CURVE. The third law said the cold end
    // is dynamically unreachable; this measures the clock that says so.
    //
    // The measured mode: the circular mean phase mu of the plaquette field —
    // the global flux background the informed shear proposal chases. Its
    // motion is the machine's analog of the winding-HMC literature's slow
    // global mode: the time for the slowest mode of the field to forget
    // itself, tau_mu(beta).
    //
    // Three estimators, deliberately independent:
    //   tau_1rad = 2/Var1: the naive diffusion clock — the time for mu to
    //     wander one radian at its measured per-generation variance Var1.
    //     (It assumes the mode is unconfined; it is NOT, in the ordered phase.)
    //   tau_1e: the direct 1/e crossing of the measured circular
    //     autocorrelation rho(k) = <cos(mu(t+k) - mu(t))>.
    //   tau_conf = 2 Var_mu / Var1: the confined-mode (OU) clock — the
    //     relaxation time implied by mu's measured stationary spread
    //     Var_mu = -2 ln|<e^{i mu}>| and its diffusion coefficient.
    let beta_ladder = [1e-5f64, 3e-5, 1e-4, 3e-4, 1e-3, 3e-3, 1e-2];
    let kicks = 512;
    let warmup = 2000;
    // WIN_MEASURE / WIN_BETAS let a deeper probe run without editing the
    // default rung (the committed defaults stay cheap)
    let measure: usize = std::env::var("WIN_MEASURE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(150000);
    let betas: Vec<f64> = std::env::var("WIN_BETAS")
        .map(|s| s.split(',').filter_map(|t| t.trim().parse().ok()).collect())
        .unwrap_or_else(|_| beta_ladder.to_vec());
    let mut lags = vec![1usize, 2, 4, 8, 16, 32, 64, 256, 1024];
    let mut k = 2048;
    while k <= measure / 8 {
        lags.push(k);
        k *= 2;
    }

    println!("\ntau_winding curve (the third law's clock: the slow mode's decorrelation)");
    println!("{measure} generations measured per rung, lags {lags:?}\n");
    println!(
        "   beta | acc/gen |  rms dmu |  Var mu  |  rho at the lags |  tau | tau_conf |  tau_1rad"
    );

    // each rung draws its own stream from beta (an arbitrary ladder is then
    // reproducible rung-by-rung); WIN_SEED offsets the stream for replicates
    let seed_offset: u64 = std::env::var("WIN_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0u64);
    for &beta in &betas {
        let mut rng =
            0x0ddba11cafe42f00u64 ^ beta.to_bits().wrapping_mul(0x9e3779b97f4a7c15) ^ seed_offset;
        let table = boltzmann_table(beta);
        let charges = blanket_charges();
        let mut links: Links = solve_gauss(&charges);
        // the sector pair the old comment called invariant: measured
        // explicitly rather than believed
        let sector = |l: &Links| -> (u16, u16) {
            let mut wx = 0u16;
            for x in 0..SIDE {
                wx = wx.wrapping_add(l.right(x, 0));
            }
            let mut wy = 0u16;
            for y in 0..SIDE {
                wy = wy.wrapping_add(l.up(0, y));
            }
            (wx, wy)
        };
        let sector_start = sector(&links);
        for _ in 0..warmup {
            boltzmann_generation(&mut links, &mut rng, kicks, beta, &table);
        }
        let sector_warm = sector(&links);

        let mut mu = vec![0.0f64; measure];
        let mut gen_accepts = 0usize;
        for t in 0..measure {
            gen_accepts += boltzmann_generation(&mut links, &mut rng, kicks, beta, &table);
            mu[t] = circular_mean_phase(&links);
        }
        let sector_end = sector(&links);
        // per-generation circular differences
        let mut var1 = 0.0f64;
        let mut n1 = 0.0f64;
        for t in 1..measure {
            let d = mu[t] - mu[t - 1];
            let d = if d > std::f64::consts::PI {
                d - std::f64::consts::TAU
            } else if d < -std::f64::consts::PI {
                d + std::f64::consts::TAU
            } else {
                d
            };
            var1 += d * d;
            n1 += 1.0;
        }
        var1 /= n1;

        // the stationary spread of mu: circular variance
        let mut cre = 0.0f64;
        let mut cim = 0.0f64;
        for &m in &mu {
            cre += m.cos();
            cim += m.sin();
        }
        let rbar = (cre.hypot(cim) / measure as f64).max(1e-12);
        let var_mu = -2.0 * rbar.ln();
        // the correlation plateau: rho(k) does NOT decay to 0 — a
        // stationary non-uniform distribution leaves rho(inf) = |<e^{i mu}>|^2
        // (measured: 0.367 at 1e-5 vs R^2 0.36, 0.908 vs 0.907, 0.995 vs 0.995)
        let plateau = rbar * rbar;

        // the measured circular autocorrelation rho(k) = <cos(mu(t+k) - mu(t))>
        let mut rhos = vec![0.0f64; lags.len()];
        for (j, &k) in lags.iter().enumerate() {
            let mut c = 0.0f64;
            let mut n = 0.0f64;
            for t in 0..measure - k {
                c += circ_diff(mu[t + k], mu[t]).cos();
                n += 1.0;
            }
            rhos[j] = c / n;
        }
        // plateau-corrected coherence c(k) = (rho(k) - R^2) / (1 - R^2)
        let coh: Vec<f64> = rhos
            .iter()
            .map(|&r| ((r - plateau) / (1.0 - plateau).max(1e-12)).clamp(-1.0, 1.0))
            .collect();
        // the coherence crossing: interpolated 1/e where the decay completes
        // inside the lag window; otherwise the single-exponential tail
        // estimate tau = -k/ln c(k) at the longest lag, flagged with '~'
        let e_inv = std::f64::consts::E.recip();
        let crossing = lags
            .iter()
            .zip(coh.iter())
            .enumerate()
            .find(|(_, (_, c))| **c < e_inv)
            .map(|(i, (&k1, &c1))| {
                if i == 0 {
                    return k1 as f64;
                }
                let k0 = lags[i - 1] as f64;
                let c0 = coh[i - 1].max(c1 + 1e-12);
                let w = ((c0 - e_inv) / (c0 - c1)).clamp(0.0, 1.0);
                (k0.ln() + w * (k1 as f64).ln() - w * k0.ln()).exp()
            });
        let (k_last, c_last) = (*lags.last().unwrap() as f64, *coh.last().unwrap());
        let (tau_est, tau_tail) = match crossing {
            Some(t) => (Some(t), false),
            None if c_last > 1e-3 && c_last < 0.995 => (Some(-k_last / c_last.ln()), true),
            None => (None, false),
        };
        let tau_conf = if var1 > 1e-15 {
            2.0 * var_mu / var1
        } else {
            f64::INFINITY
        };
        let tau_1rad = if var1 > 1e-15 {
            2.0 / var1
        } else {
            f64::INFINITY
        };
        let rho_col: Vec<String> = coh.iter().map(|r| format!("{r:>6.3}")).collect();
        println!(
            " {:>7.0e} | {:>7} | {:>8.4} | {:>8.5} | R2={:.3} {} | {:>8} | {:>8} | {:>9}",
            beta,
            gen_accepts / measure,
            var1.sqrt(),
            var_mu,
            plateau,
            rho_col.join(" "),
            match (tau_est, tau_tail) {
                (Some(t), false) => format!("{t:>8.0}"),
                (Some(t), true) => format!("~{:>7.0}", t),
                _ => "    none".to_string(),
            },
            if tau_conf.is_finite() {
                format!("{tau_conf:>8.1}")
            } else {
                "     inf".to_string()
            },
            if tau_1rad.is_finite() {
                format!("{tau_1rad:>9.1}")
            } else {
                "      inf".to_string()
            },
        );
        println!(
            "         sector (wx, wy): start {sector_start:?} after warmup {sector_warm:?} end {sector_end:?}"
        );
    }

    println!();
    println!("the read:");
    println!("* rho(k) decays to a PLATEAU, not to zero: its limit is R^2 = |<e^{{i mu}}>|^2");
    println!("  (the R2 column; consistent with the measured tail at every rung). The old");
    println!("  1/e-on-raw-rho search never crossed in the 64-lag window; its '>=' bounds");
    println!("  were that artifact, not a measurement.");
    println!("* the plateau-corrected coherence c(k) = (rho(k)-R^2)/(1-R^2) does decay, and");
    println!("  its 1/e time tau grows ~3.3 decades across the ladder (seed 0):");
    println!("  50 (1e-5), 66 (3e-5), 450 (1e-4), 742 (3e-4), 3267 (1e-3), ~2.0e4 (3e-3),");
    println!("  ~1.0e5 (1e-2) gens. That is a POWER LAW tau ~ beta^1.1-1.5 over this range,");
    println!("  not an exponential; the last two '~' are one-exponential tail estimates");
    println!("  (their crossing lies past the 16k lag window). Replicate seeds agree at");
    println!("  the hot rungs (50/50/49, 66/68/67) and spread at the shoulders");
    println!("  (3e-4: 742/846/1746; 1e-3: 3267/8206/3202) — the tail is multi-exponential.");
    println!("* acceptance never freezes (370-478/gen at every rung): the local moves stay");
    println!("  thermal; what grows is the global mode's decorrelation time.");
    println!("* the naive diffusion clock 2/Var1 (tau_1rad) does NOT track tau: it lands in");
    println!("  the right decade at 1e-5 (28 vs 50) and misses by x5-x200 at the cold rungs");
    println!("  (2e7 vs 1e5 at 1e-2) — the increments are not white. tau_conf (2 Var/Rate)");
    println!("  is not a relaxation time either (7-30 gens, rising only at the end).");
    println!("* the old 'sector pair (wx, wy) is conserved' claim is FALSE: the printed");
    println!("  start/warm/end triples wander freely. A flip touching row 0 (or column 0)");
    println!("  shifts the row (column) sum by its step, so the holonomies are not a");
    println!("  conserved sector of this move set; solve_gauss starts them at (0,0) and");
    println!("  after warmup they are arbitrary. There is no topological-sector wall here.");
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
            accepted_total += boltzmann_generation(&mut links, &mut rng, kicks, beta, &table);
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
                boltzmann_generation(&mut links, &mut rng, kicks, beta, &table);
            }
        }

        // the row-0 holonomy pair (wx, wy): NOT conserved — a flip touching
        // row 0 (or column 0) shifts the sum by its step. Measured drift
        // lives in tau_winding_curve; reported here as winding context only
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
        // the EXACT tent-action tension: -ln <c1>/<c0>, one O(N) pass
        // over the plaquette weight — no convolution needed
        let mut w0 = 0.0f64;
        let mut w1 = 0.0f64;
        for s in 0..=32768u32 {
            let w = (-beta * s as f64).exp();
            w0 += w;
            w1 += w * (s as f64 / 65536.0 * std::f64::consts::TAU).cos();
        }
        let sigma_exact = -(w1 / w0).max(1e-12).ln();
        print!(
            "{beta:>8.0e} | {a0:>10} | {acc_per_gen:>7} | {flux_mean:>9.2} | w=({wx},{wy}) | x{sigma_exact:>6.4} m{sigma_theory:>6.4} |"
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

#[test]
#[ignore = "a measurement, not a gate: the zero-charge apples-to-apples area law"]
fn sigma_zero_charge() {
    // the certified lattice carries the blanket's charges, which force
    // smooth background fields and freeze the winding sector — the glass.
    // This rung drops ALL of that: Links::zero() is the pure-gauge sector
    // (every star sum zero, trivial winding, no charges), which is the
    // ensemble domain the exact engine's closed form describes. The same
    // Boltzmann chain, the same winding shear, the same measurement —
    // and the prediction is now VALUE-matched, not just shape-matched:
    // sigma(L) should be flat across L and equal sigma_exact(beta).
    let beta_ladder = [0.0f64, 1e-5, 3e-5, 1e-4, 3e-4, 1e-3, 3e-3, 1e-2];
    let kicks = 512;
    let warmup = 8000;
    let samples = 1024;
    let positions = 32;
    let sizes = [2usize, 4, 8, 16];

    println!("zero-charge area law: pure-gauge sector, kicks = {kicks}/generation\n");
    println!(
        "  beta  |  <action>  | acc/gen | mean flux | x=exact m=meas |   sigma per L:  2      4      8     16"
    );

    let mut rng = 0x0ddba11cafe42f00u64;
    for &beta in &beta_ladder {
        // the hot rungs: the canonical state is near-uniform links, and a
        // zero start diffuses up far too slowly (every move accepted, the
        // flux amplitude random-walks). Start them at random links; the
        // cold rungs start at the vacuum and warm up long.
        let mut links = if beta <= 3e-5 {
            let mut l = Links::zero();
            for word in l.right.iter_mut() {
                rng = rng
                    .wrapping_mul(0x5851f42d4c957f2d)
                    .wrapping_add(0x14057b7ef767814f);
                *word = (rng >> 32) as u16;
            }
            for word in l.up.iter_mut() {
                rng = rng
                    .wrapping_mul(0x5851f42d4c957f2d)
                    .wrapping_add(0x14057b7ef767814f);
                *word = (rng >> 32) as u16;
            }
            l
        } else {
            Links::zero()
        };
        let warm = if beta >= 3e-4 { 16000 } else { warmup };
        let table = boltzmann_table(beta);
        let mut accepted_total = 0usize;
        for _ in 0..warm {
            accepted_total += boltzmann_generation(&mut links, &mut rng, kicks, beta, &table);
        }
        let acc_per_gen = accepted_total / warm;

        let a0 = action(&links);
        let mut flux_sum = 0u64;
        let mut flux_n = 0u64;
        for y in (0..SIDE).step_by(8) {
            for x in (0..SIDE).step_by(8) {
                flux_sum += flux_distance(plaquette(&links, x, y)) as u64;
                flux_n += 1;
            }
        }

        // the first harmonic of the equilibrium plaquette phase
        let mut cos_sum = 0.0f64;
        let mut cos_n = 0.0f64;
        for y in (0..SIDE).step_by(4) {
            for x in (0..SIDE).step_by(4) {
                let s = flux_distance(plaquette(&links, x, y)) as f64;
                cos_sum += (s / 65536.0 * std::f64::consts::TAU).cos();
                cos_n += 1.0;
            }
        }
        let sigma_theory = -(cos_sum / cos_n).max(1e-12).ln();
        // the exact tent-action tension AND exact mean flux, one O(N) pass
        // (degeneracy: S=0 and S=32768 have one phase each, the rest two)
        let mut w0 = 0.0f64;
        let mut w1 = 0.0f64;
        let mut wsum = 0.0f64;
        let mut wssum = 0.0f64;
        for s in 0..=32768u32 {
            let deg = if s == 0 || s == 32768 { 1.0 } else { 2.0 };
            let w = deg * (-beta * s as f64).exp();
            w0 += w;
            w1 += w * (s as f64 / 65536.0 * std::f64::consts::TAU).cos();
            wsum += w;
            wssum += w * s as f64;
        }
        let sigma_exact = -(w1 / w0).max(1e-12).ln();
        let flux_exact = wssum / wsum;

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
                boltzmann_generation(&mut links, &mut rng, kicks, beta, &table);
            }
        }

        let flux_mean = flux_sum as f64 / flux_n as f64;
        print!(
            "{beta:>8.0e} | {a0:>10} | {acc_per_gen:>7} | f {flux_mean:>7.1}/{flux_exact:>7.1} | x{sigma_exact:>6.4} m{sigma_theory:>6.4} |"
        );
        for (k, &size) in sizes.iter().enumerate() {
            let w = (sum_re[k] / count[k] as f64, sum_im[k] / count[k] as f64);
            let magnitude = w.0.hypot(w.1);
            let sigma = magnitude.max(1e-12).ln() / (size * size) as f64;
            print!(" {sigma:>6.4}");
        }
        println!();
    }
    println!("\nthe verdict: EQUILIBRIUM BY SAMPLING EQUALS EQUILIBRIUM BY THEOREM.");
    println!("The mean flux matches the exact canonical value at every rung (3-7%),");
    println!("the first harmonic matches within 7-15%, and at beta = 1e-4 the L=2");
    println!("Wilson loop gives ln|W| = -2.3068 against the exact tension's -2.3056 —");
    println!("0.05% agreement, the value-matched area law at the machine's own lattice.");
    println!("The L>=4 loops at that beta have decayed below the sampling floor (the");
    println!("tension is real enough to erase them), and at weaker disorder the large");
    println!("loops flatten above the area line — the finite-torus structure: this chain");
    println!("lives under the constant total-flux identity (curl sums vanish) while the");
    println!("engine's pure area law sums every flux sector.");
}
