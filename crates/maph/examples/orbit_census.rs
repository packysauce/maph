//! The orbit-DD's collapse-curve instrument: run the traced DD at a small
//! rung and print the per-step rays-vs-orbits counts. The ratio is the
//! orbit-wise DD's collapse factor, measured where it's cheap — the
//! bracket for the design's worth at the wide rungs.

use maph::search::orbit_dd::collapse_curve;

fn main() {
    for (sa, oa, sb, ob) in [(2usize, 2, 2, 3), (2, 2, 2, 4), (2, 2, 2, 5)] {
        println!(
            "=== the collapse curve at ({sa},{oa},{sb},{ob}) ==="
        );
        match collapse_curve(sa, oa, sb, ob) {
            Ok(curve) => {
                let mut peak = (0usize, 0usize, 0usize);
                for (step, rays, orbits) in &curve {
                    if *rays > peak.1 {
                        peak = (*step, *rays, *orbits);
                    }
                    println!("  step {step:3}: rays {rays:6}  orbits {orbits:6}");
                }
                if peak.2 > 0 {
                    println!(
                        "  peak: step {} rays {} orbits {} — factor {:.1}",
                        peak.0,
                        peak.1,
                        peak.2,
                        peak.1 as f64 / peak.2 as f64
                    );
                }
            }
            Err(e) => println!("  refused: {e}"),
        }
    }
}
