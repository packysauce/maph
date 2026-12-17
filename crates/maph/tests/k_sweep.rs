//! How big is the K-sweep over the class list? Run the ridge-of-seed route and see where it blows up.
use maph::search::pivot::{
    class_masks_for, order_compression_report, seed_block_ridge_hits, seed_ridge_rank_histogram,
    seed_ridge_scan_report_g, shifted_family_test,
};

#[test]
#[ignore = "measurement probe"]
fn k_sweep_report() {
    let masks = class_masks_for(2, 3, 2, 4);
    eprintln!("{}", seed_ridge_scan_report_g(2, 3, 2, 4, &masks));
    eprintln!("rank: {}", seed_ridge_rank_histogram(2, 3, 2, 4, &masks));
    eprintln!("{}", order_compression_report(2, 3, 2, 4, &masks));
    eprintln!(
        "shifted (2,2,2,2): {}",
        shifted_family_test(2, 2, 2, 2, &class_masks_for(2, 2, 2, 2))
    );
    eprintln!(
        "shifted (2,3,2,4): {}",
        shifted_family_test(2, 3, 2, 4, &masks)
    );
    // target: class masks from the cap-1M checkpoint (ray line then 4 hex words)
    let text = std::fs::read_to_string("/tmp/ckpt2424").expect("checkpoint");
    let masks24: Vec<Vec<u64>> = text
        .lines()
        .filter(|l| l.split_whitespace().count() == 4)
        .map(|l| {
            l.split_whitespace()
                .map(|w| u64::from_str_radix(w, 16).unwrap())
                .collect()
        })
        .collect();
    eprintln!("target class masks {}", masks24.len());
    eprintln!("{}", seed_ridge_scan_report_g(2, 4, 2, 4, &masks24));
}

/// The positivity facet's ridge closure on the target, by the digit-block complement: every class must have a
/// block whose deletion drops its tight-set rank to dim - 1.
#[test]
#[ignore = "exact Frac ranks over 34 x 64 blocks; run explicitly"]
fn the_positivity_facets_ridge_closure_covers_every_class() {
    let text = std::fs::read_to_string("/tmp/ckpt2424").expect("checkpoint");
    let masks: Vec<Vec<u64>> = text
        .lines()
        .filter(|l| l.split_whitespace().count() == 4)
        .map(|l| {
            l.split_whitespace()
                .map(|w| u64::from_str_radix(w, 16).unwrap())
                .collect()
        })
        .collect();
    assert_eq!(masks.len(), 34);
    let t0 = std::time::Instant::now();
    let hits = seed_block_ridge_hits(2, 4, 2, 4, &masks);
    let mut covered: Vec<usize> = hits.iter().map(|h| h.0).collect();
    covered.sort_unstable();
    covered.dedup();
    eprintln!(
        "seed block closure: {} classes with a rank-47 witness, of {}  t {:.1}s",
        covered.len(),
        masks.len(),
        t0.elapsed().as_secs_f64()
    );
    eprintln!("witnesses {:?}", hits);
    assert_eq!(
        covered.len(),
        34,
        "every class adjacent to the positivity facet"
    );
}
