//! The q12 GPU walk, READY TO LAUNCH (not launched by this task — the launch
//! is the parent's call). It runs the full scenario walk (2,2,2,12) through
//! [`maph::search::gale_dd::walk_classes`] with the GPU delegate attached
//! under the measured regime: the GPU takes the giant cuts only (min_pairs
//! 10^8 — the small pools stay on the CPU path where they are microseconds),
//! and the exact i128 ray synthesis stays CPU. The checkpoint lands in the
//! exact `maph gale walk --out` format, comparable bit-for-bit against a
//! future banked oracle.
//!
//! The width regime: (2,2,2,12) has 576 vertices -> the DD runs Pow2Mask<16>
//! with the coprime-stride hologram on (m_base 576 <= 960 = HOLO_CAP), and the
//! delegate's hologram convention assert holds (576 <= (16-2)*64 = 896), so
//! the GPU route is certified for this width.
//!
//! Launch: `cargo run --release -p maph-gpu --example q12_gpu_walk -- <out_path> <ray_cap>`
//! (defaults: `q12_gpu.masks`, cap 10,000,000 — the walk errors honestly at
//! the cap; raise it if the intermediates demand).

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "q12_gpu.masks".into());
    let cap: usize = args
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10_000_000);

    let gpu = maph_gpu::GpuScreenAdj::default();
    let t0 = std::time::Instant::now();
    let report = maph::search::gale_dd::walk_classes(
        2,
        2,
        2,
        12,
        cap,
        maph::search::gale_dd::HoloPolicy::Auto,
        Some(&gpu),
    )
    .map_err(|e| format!("the q12 GPU walk failed: {e}"))?;
    let walk_s = t0.elapsed().as_secs_f64();

    let path = std::path::Path::new(&out);
    maph::search::gale_dd::write_checkpoint(path, report.scenario, &report.rays, &report.masks)?;
    println!(
        "Q12 GPU WALK: {} vertices, gale rows {}, {} facets in {} classes, {:.1}s, checkpoint {}",
        report.vertices,
        report.gale_rows,
        report.facets,
        report.classes.len(),
        walk_s,
        out
    );
    for c in &report.classes {
        println!("  Class #{:<2}: m={:<3} orbit={}", c.id, c.m, c.orbit);
    }
    Ok(())
}
