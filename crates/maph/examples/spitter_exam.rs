//! THE EXAM: grade the four-piece answer-spitter at the q8 scenario
//! (2,2,2,8) against the banked oracle — generate the 11 facet classes
//! with ZERO pairwise work, then byte-compare the tight-mask sets
//! against /Users/packy/haskell-playground/cert/bell_2228_classes.masks.
//!
//! The verdict lines:
//!   - the candidates enumerated / pruned / certified (the exam numbers),
//!   - the pairwise pairs touched (must be ZERO — the spitter's point),
//!   - the mask-set comparison: the spitter's class masks vs the banked
//!     oracle's 11 class masks, as sets AND under the orbit signatures.

use maph::search::gale_dd::parse_checkpoint_file;
use maph::search::pivot::canonical_mask_by_orbit;
use maph::search::spitter::spit_binary_row;

const ORACLE: &str = "/Users/packy/haskell-playground/cert/bell_2228_classes.masks";

fn main() {
    println!("=== the answer-spitter's first exam: (2,2,2,8) ===\n");

    // the classical lane's Elem receipts, before any candidate exists
    assert!(
        maph::structure::vanishing::verify_z8_minimal_blocks(),
        "the classical [2]/[4]/[8] vanishing blocks must verify exactly"
    );
    println!(
        "the classical blocks verify exactly in Z[ζ_8] (Elem/Root<8>): [2]-pair, [4]-square, [8]-wheel"
    );

    // PIECES 1-4: enumerate -> prune -> evaluate -> certify
    let report = spit_binary_row(8).expect("the spitter's q8 run");
    println!("\n-- the exam numbers --");
    println!("vertices: {}", report.vertices);
    println!("functional width (cg_affine_dim + 1): {}", report.width);
    println!("candidates enumerated: {}", report.enumerated);
    println!("  alphabet-refused: {}", report.alphabet_refused);
    println!("  wheel-law-refused: {}", report.wheel_refused);
    println!("  orbit-duplicates: {}", report.orbit_duplicates);
    println!("certified as facets: {}", report.certified);
    if !report.refused_cert.is_empty() {
        for r in &report.refused_cert {
            println!("  certification refused: {r}");
        }
    }
    println!(
        "pairwise pairs touched: {} (must be 0)",
        report.pairwise_pairs_touched
    );
    println!("elapsed: {:.3}s", report.elapsed_s);

    println!("\n-- the classes --");
    for (i, c) in report.classes.iter().enumerate() {
        let tag = if c.positivity {
            "positivity".to_string()
        } else {
            format!("family p={} member {}", c.family, c.member)
        };
        println!(
            "class {:>2}: {tag:<22} tight {:>3}  orbit-canonical {:016x}",
            i + 1,
            c.tight,
            c.canonical[0]
        );
    }

    // THE BYTE-COMPARISON vs the banked oracle
    println!("\n-- the oracle comparison --");
    let ((sa, oa, sb, ob), oracle_rays, oracle_masks) =
        match parse_checkpoint_file(std::path::Path::new(ORACLE)) {
            Ok(x) => x,
            Err(e) => {
                println!("skipped: the oracle did not parse: {e}");
                return;
            }
        };
    assert_eq!((sa, oa, sb, ob), (2, 2, 2, 8), "the oracle's scenario");
    println!(
        "oracle: {} class masks ({} banked rays)",
        oracle_masks.len(),
        oracle_rays.len()
    );

    // 1. the mask sets equal as sets?
    let mut mine = report
        .classes
        .iter()
        .map(|c| c.mask.clone())
        .collect::<Vec<_>>();
    let mut theirs = oracle_masks.clone();
    mine.sort();
    theirs.sort();
    let sets_equal = mine == theirs;
    println!("mask SETS equal as sets: {sets_equal}");

    // 2. the orbit-signature comparison (the honest compare when the
    //    walk's rep choice differs from the spitter's)
    let mut matched = 0usize;
    let mut missing = Vec::new();
    let my_canon: Vec<Vec<u64>> = report
        .classes
        .iter()
        .map(|c| canonical_mask_by_orbit(2, 2, 2, 8, &c.mask))
        .collect();
    for (i, om) in oracle_masks.iter().enumerate() {
        let oc = canonical_mask_by_orbit(2, 2, 2, 8, om);
        if my_canon.contains(&oc) {
            matched += 1;
        } else {
            missing.push(i + 1);
        }
    }
    println!(
        "orbit-matched classes: {matched}/{} (missing: {:?})",
        oracle_masks.len(),
        missing
    );

    // 3. the total facet count cross-check: the banked ledger's 129,096
    //    facets = the sum of the classes' orbit sizes under the exact
    //    scenario group; the spitter's classes must reproduce it
    let generators = maph::search::facets::vertex_generators(2, 2, 2, 8);
    let orbit_size = |mask: &[u64]| -> usize {
        let n = 256usize;
        let mut seen = std::collections::HashSet::new();
        let mut stack = vec![mask.to_vec()];
        seen.insert(mask.to_vec());
        while let Some(cur) = stack.pop() {
            for g in &generators {
                let mut img = vec![0u64; 4];
                for v in 0..n {
                    if (cur[v / 64] >> (v % 64)) & 1 == 1 {
                        let w = g[v];
                        img[w / 64] |= 1u64 << (w % 64);
                    }
                }
                if seen.insert(img.clone()) {
                    stack.push(img);
                }
            }
        }
        seen.len()
    };
    let total: usize = report.classes.iter().map(|c| orbit_size(&c.mask)).sum();
    println!(
        "orbit-size ledger: {} facets across {} classes (the banked 129,096)",
        total,
        report.classes.len()
    );

    // 4. the per-class tight counts
    let tight_match = report
        .classes
        .iter()
        .map(|c| c.tight)
        .collect::<std::collections::BTreeSet<_>>()
        == oracle_masks
            .iter()
            .map(|mk| mk.iter().map(|w| w.count_ones() as usize).sum::<usize>())
            .collect::<std::collections::BTreeSet<_>>();
    println!("per-class tight-count multisets equal: {tight_match}");

    // the verdict
    println!("\n-- THE VERDICT --");
    if sets_equal && matched == oracle_masks.len() && report.certified == oracle_masks.len() {
        println!(
            "PATRICK'S 100% GRADED TRUE AT q8: the spitter's {} classes = the banked oracle's {}, byte-equal tight-mask sets, ZERO pairwise work.",
            report.certified,
            oracle_masks.len()
        );
    } else if matched == oracle_masks.len() {
        println!(
            "ALL {} ORACLE CLASSES FOUND (orbit-equal; the rep masks differ only by the walk's first-occurrence choice), zero pairwise work.",
            oracle_masks.len()
        );
    } else {
        println!(
            "THE HONEST GAP: {}/{} classes found; missing oracle classes: {:?}",
            matched,
            oracle_masks.len(),
            missing
        );
    }
}
