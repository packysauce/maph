//! The bridge's fast instrument: the q2 walk (2,2,2,2) run twice — once the
//! plain CPU path (no delegate), once with the GPU delegate attached to EVERY
//! cut (min_pairs = 1) — and the two reports asserted identical: the class
//! masks, their order, and the rays. The delegate returns its adjacent pairs
//! sorted by (pi, ni) (the CPU rayon collect's order), so even the class
//! numbering must ride across the bridge unchanged. A bridge bug surfaces
//! here in ~0.1s, long before the q8 parity instrument's minutes-scale run.
//!
//! HoloPolicy::Off, and why: at q2's width (W=2, m_base=16 <= 64) the Auto
//! hologram rides word W-1 — and the kernels' hasHolo convention zeroes words
//! W-2 AND W-1, which at W=2 is the ENTIRE mask. The delegate refuses that
//! cut honestly (the assert the q8/q12 walks sail under: their m_base never
//! reaches word W-2). Off disables the hologram at the source, on BOTH sides,
//! so the comparison is the bridge's, not the holo's.
//!
//! With no Metal device the test skips honestly.

use maph::search::gale_dd::{HoloPolicy, walk_classes};
use maph_gpu::GpuScreenAdj;

#[test]
fn the_gpu_bridge_walks_q2_identically_to_the_cpu_path() {
    let cpu = match walk_classes(2, 2, 2, 2, 100_000, HoloPolicy::Off, None) {
        Ok(r) => r,
        Err(e) => panic!("the CPU q2 walk must run: {e}"),
    };
    let gpu = GpuScreenAdj {
        min_pairs: 1,
        ..Default::default()
    };
    let gpu_report = match walk_classes(2, 2, 2, 2, 100_000, HoloPolicy::Off, Some(&gpu)) {
        Ok(r) => r,
        Err(e) if e.contains("no Metal device") => {
            eprintln!("skipped: {e}");
            return;
        }
        Err(e) => panic!("the GPU-assisted q2 walk must run: {e}"),
    };
    assert_eq!(cpu.classes.len(), gpu_report.classes.len(), "class count");
    let keys = |r: &maph::search::gale_dd::WalkReport| {
        r.classes
            .iter()
            .map(|c| (c.id, c.m, c.orbit))
            .collect::<Vec<_>>()
    };
    assert_eq!(keys(&cpu), keys(&gpu_report), "classes (id, m, orbit)");
    assert_eq!(cpu.masks, gpu_report.masks, "the tight masks, in order");
    assert_eq!(
        cpu.rays, gpu_report.rays,
        "the representative rays, in order"
    );
    assert_eq!(cpu.facets, gpu_report.facets, "the facet count");
}
