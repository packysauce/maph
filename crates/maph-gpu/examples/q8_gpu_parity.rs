//! The bridge's parity instrument: a FULL q8 walk — scenario (2,2,2,8), the
//! exact DD, every cut routed through the GPU delegate (min_pairs = 1, so the
//! regime switch engages everywhere) — with the produced checkpoint compared
//! BIT-FOR-BIT against the banked oracle
//! `/Users/packy/haskell-playground/cert/bell_2228_classes.masks`.
//!
//! The banked checkpoint is the sole oracle (no CPU-vs-CPU walks): the walk's
//! masks, their order, and the count 11 must all reproduce exactly — the
//! delegate returns its adjacent pairs sorted by (pi, ni) (the CPU rayon
//! collect's order), so even the class numbering rides across the bridge
//! unchanged.
//!
//! Run: `cargo run --release -p maph-gpu --example q8_gpu_parity [-- <out_path>]`
//! (the banked path can be overridden with `MAPH_Q8_BANKED`).

fn main() -> Result<(), String> {
    let banked = std::env::var("MAPH_Q8_BANKED")
        .unwrap_or_else(|_| "/Users/packy/haskell-playground/cert/bell_2228_classes.masks".into());
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/q8_gpu_parity.masks".into());

    let gpu = maph_gpu::GpuScreenAdj {
        // the parity instrument forces the GPU onto EVERY cut — the regime
        // switch must not hide behind its threshold here
        min_pairs: 1,
        ..Default::default()
    };
    let t0 = std::time::Instant::now();
    let report = maph::search::gale_dd::walk_classes(
        2,
        2,
        2,
        8,
        10_000_000,
        maph::search::gale_dd::HoloPolicy::Auto,
        Some(&gpu),
    )
    .map_err(|e| format!("the GPU-assisted q8 walk failed: {e}"))?;
    let walk_s = t0.elapsed().as_secs_f64();

    // the checkpoint, in the exact `maph gale walk --out` format
    let path = std::path::Path::new(&out);
    maph::search::gale_dd::write_checkpoint(path, report.scenario, &report.rays, &report.masks)?;

    // the bit-for-bit verdict against the banked oracle
    let banked_bytes =
        std::fs::read(&banked).map_err(|e| format!("reading the banked oracle {banked}: {e}"))?;
    let ours = std::fs::read(path).map_err(|e| format!("reading {out}: {e}"))?;
    if ours == banked_bytes {
        println!(
            "Q8 GPU PARITY: BIT-FOR-BIT vs {banked} — {} classes, {} facets, walk+write {:.1}s, checkpoint {out}",
            report.classes.len(),
            report.facets,
            walk_s
        );
        return Ok(());
    }
    // the honest divergence report: which lines, which masks
    let banked_lines: Vec<String> = String::from_utf8_lossy(&banked_bytes)
        .lines()
        .map(String::from)
        .collect();
    let our_lines: Vec<String> = String::from_utf8_lossy(&ours)
        .lines()
        .map(String::from)
        .collect();
    let mut diffs = 0usize;
    for i in 0..banked_lines.len().max(our_lines.len()) {
        let b = banked_lines.get(i).map(String::as_str).unwrap_or("<eof>");
        let o = our_lines.get(i).map(String::as_str).unwrap_or("<eof>");
        if b != o {
            diffs += 1;
            if diffs <= 8 {
                println!("line {}: banked vs ours:\n  {b}\n  {o}", i + 1);
            }
        }
    }
    Err(format!(
        "the GPU-assisted q8 walk DIVERGES from the banked checkpoint: {diffs} differing lines of {}",
        banked_lines.len()
    ))
}
