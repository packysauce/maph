//! How big is the K-sweep over the class list? Run the ridge-of-seed route and see where it blows up.
use maph::search::pivot::{
    class_masks_for, order_compression_report, seed_ridge_rank_histogram, seed_ridge_scan_report_g,
    shifted_family_test,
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
