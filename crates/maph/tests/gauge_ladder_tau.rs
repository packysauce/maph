//! The ladder's relaxation times: does big stuff decorrelate slower?
//!
//! Protocol (exact arithmetic in the machine; f64 only in the analysis):
//! the blanket's U(1) links are solved in a definite gauge, then driven
//! dissipatively at steady state — each generation kicks a few plaquettes
//! and runs one greedy relax sweep. For every ladder level, a fixed sample
//! of blocks has its circular-mean direction tracked each generation; the
//! level's relaxation time is the average lag where each sampled block's
//! vector autocorrelation falls to 1/e. The claim under test ("mother
//! nature's computer pain"): the relaxation time grows with block size.
//!
//! ```text
//! cargo test -p maph --test gauge_ladder_tau -- --ignored --nocapture
//! ```

use maph::pipeline::link::{
    Links, Matter, SIDE, action, blanket_charges, flip_plaquette, matter_from_blanket,
    matter_sweep, plaquette, relax_sweep, solve_gauss,
};

/// Kick and relax once (a deterministic LCG drive: reproducible, not sampled
/// by the world). `kicks` plaquettes flipped blind, then one greedy sweep.
fn one_generation(links: &mut Links, matter: &mut Matter, rng: &mut u64, kicks: usize) {
    for _ in 0..kicks {
        *rng = rng
            .wrapping_mul(0x5851f42d4c957f2d)
            .wrapping_add(0x14057b7ef767814f);
        let site = (*rng >> 16) as usize % (SIDE * SIDE);
        let step = if *rng >> 48 & 1 == 0 { 1u16 } else { u16::MAX };
        flip_plaquette(links, site % SIDE, site / SIDE, step);
    }
    relax_sweep(links);
    matter_sweep(links, matter);
}

/// A level's circular-mean direction for every SAMPLED block (cos, sin).
/// Sampled on a fixed 5×5 grid of block indices, so all levels share the
/// same spatial samples and the comparison is apples to apples.
fn sampled_block_means(matter: &Matter, block: usize, samples: usize) -> Vec<(f64, f64)> {
    let n = SIDE / block;
    let stride = n / samples.max(1);
    let mut out = Vec::with_capacity(samples * samples);
    for sy in 0..samples {
        for sx in 0..samples {
            let (mut c, mut s) = (0.0f64, 0.0f64);
            for dy in 0..block {
                for dx in 0..block {
                    let x = (sx * stride + dx) % SIDE;
                    let y = (sy * stride + dy) % SIDE;
                    let phase = matter.at(x, y) as f64 / 65536.0 * std::f64::consts::TAU;
                    c += phase.cos();
                    s += phase.sin();
                }
            }
            out.push((c, s));
        }
    }
    out
}

/// A block's vector autocorrelation at `lag`: the mean normalized dot
/// product between its direction now and `lag` generations ago. 1.0 =
/// unchanged direction, 0.0 = decorrelated, negative = flipped.
fn lag_correlation(series: &[Vec<(f64, f64)>], block: usize, lag: usize) -> f64 {
    let mut total = 0.0f64;
    let mut count = 0usize;
    for t in 0..series.len() - lag {
        let (pa, pb) = (&series[t][block], &series[t + lag][block]);
        let (na, nb) = (pa.0.hypot(pa.1), pb.0.hypot(pb.1));
        if na * nb < 1e-9 {
            continue;
        }
        let dot = (pa.0 * pb.0 + pa.1 * pb.1) / (na * nb);
        total += dot.clamp(-1.0, 1.0);
        count += 1;
    }
    if count == 0 {
        1.0
    } else {
        total / count as f64
    }
}

#[test]
#[ignore = "a diagnostic: how far does the matter field actually move per generation?"]
fn mobility_receipt() {
    let charges = blanket_charges();
    let mut links: Links = solve_gauss(&charges);
    let mut matter = matter_from_blanket();
    for _ in 0..4 {
        matter_sweep(&links, &mut matter);
    }
    let mut rng = 0x9e3779b97f4a7c15u64;
    let kicks = 512;
    for _ in 0..100 {
        one_generation(&mut links, &mut matter, &mut rng, kicks);
    }
    // Measure the per-generation motion of the matter field directly.
    let before: Vec<u16> = (0..SIDE * SIDE)
        .map(|i| matter.at(i % SIDE, i / SIDE))
        .collect();
    one_generation(&mut links, &mut matter, &mut rng, kicks);
    let mut moved_cells = 0usize;
    let mut total_step = 0u64;
    for (i, &b) in before.iter().enumerate() {
        let after = matter.at(i % SIDE, i / SIDE);
        let d = b.abs_diff(after);
        if d != 0 {
            moved_cells += 1;
            total_step += d as u64;
        }
    }
    println!(
        "mobility at {kicks} kicks/generation:\n  cells that moved: {moved_cells}/{} per generation\n  mean step per moved cell: {:.1} of 65536 ({:.3}% of a circle)",
        SIDE * SIDE,
        if moved_cells > 0 {
            total_step as f64 / moved_cells as f64
        } else {
            0.0
        },
        if moved_cells > 0 {
            total_step as f64 / moved_cells as f64 / 65536.0 * 100.0
        } else {
            0.0
        }
    );
}

#[test]
#[ignore = "a measurement, not a gate: prints the ladder's tau receipt"]
fn ladder_tau_receipt() {
    let charges = blanket_charges();
    let mut links: Links = solve_gauss(&charges);
    let mut matter = matter_from_blanket();
    for _ in 0..4 {
        matter_sweep(&links, &mut matter);
    }
    println!(
        "solved: action {} over {} sites",
        action(&links),
        SIDE * SIDE
    );

    let blocks = [32usize, 16, 8, 4, 2, 1];
    let samples = 5; // a 5×5 sample of blocks per level
    let kicks = 512;
    let warmup = 200;
    let run = 1500;
    let window = 300;
    let mut rng = 0x9e3779b97f4a7c15u64;

    for _ in 0..warmup {
        one_generation(&mut links, &mut matter, &mut rng, kicks);
    }

    // Record every sampled block's direction, every generation.
    let mut series: Vec<Vec<Vec<(f64, f64)>>> = vec![Vec::new(); blocks.len()];
    for _ in 0..run {
        one_generation(&mut links, &mut matter, &mut rng, kicks);
        for (k, &block) in blocks.iter().enumerate() {
            series[k].push(sampled_block_means(&matter, block, samples));
        }
    }

    println!(
        "\nladder relaxation times (lag to 1/e of the vector autocorrelation;\nsteady state at {kicks} kicks/generation, {run} generations, {samples}×{samples} sampled blocks):"
    );
    let mut taus = Vec::new();
    for (k, &block) in blocks.iter().enumerate() {
        // Average the 1/e lag over the sampled blocks.
        let mut sum = 0.0f64;
        let mut counted = 0usize;
        for b in 0..samples * samples {
            for lag in 1..window {
                if lag_correlation(&series[k], b, lag) < std::f64::consts::E.recip() {
                    sum += lag as f64;
                    counted += 1;
                    break;
                }
            }
        }
        let tau = if counted == 0 {
            f64::INFINITY
        } else {
            sum / counted as f64
        };
        taus.push(tau);
        println!(
            "block {block:>3}² ({:5} cells): τ = {}",
            block * block,
            if tau.is_infinite() {
                format!("> {window} (never decorrelated)")
            } else {
                format!("{tau:.1}")
            }
        );
    }
    if let (Some(coarse), Some(fine)) = (taus.first(), taus.last()) {
        if fine.is_finite() && *fine > 0.0 {
            println!("\ncoarse/fine ratio: {:.2}", coarse / fine);
        }
    }
    // The fixed-lag table: even where tau is censored, the correlation
    // VALUES at a shared lag compare the levels directly — the question
    // "did big stuff correlate faster?" reads off this table.
    let lags = [10usize, 50, 100, 300.min(window - 1)];
    println!("\nfixed-lag correlations (mean over sampled blocks):");
    print!("  lag |");
    for &block in &blocks {
        print!(" {:>7}²", block);
    }
    println!();
    for &lag in &lags {
        print!(" {:>4} |", lag);
        for (k, _) in blocks.iter().enumerate() {
            let mut c = 0.0f64;
            for b in 0..samples * samples {
                c += lag_correlation(&series[k], b, lag);
            }
            print!(" {:8.4}", c / (samples * samples) as f64);
        }
        println!();
    }
    // Coherence: the mean |sum|/n² per level. A block whose sum vector is
    // near zero has no well-defined direction — its "fast decorrelation"
    // is a noise lottery, not motion. This column separates real mobility
    // from incoherent jitter.
    print!("  coh |");
    for (k, &block) in blocks.iter().enumerate() {
        let mut coh = 0.0f64;
        let n2 = (block * block) as f64;
        for b in 0..samples * samples {
            for t in 0..series[k].len() {
                let (c, s) = series[k][t][b];
                coh += (c.hypot(s)) / n2;
            }
        }
        let count = (samples * samples * series[k].len()) as f64;
        print!(" {:8.4}", coh / count);
    }
    println!();
}
