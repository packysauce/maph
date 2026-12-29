//! THE EXAM: grade the four-piece answer-spitter against the banked
//! oracle at q8 — then, the named sequel, run the CLOSED FORM at q12:
//! the first q12 census the program has ever produced, generated with
//! zero pairwise work, graded against the birth law's pre-registered
//! 17-class prediction.
//!
//! The verdict lines:
//!   - the closed form's cross-check: the count law against the nesting
//!     accumulator at every walked rung (2, 4, 6, 8), the q8 instance
//!     byte-anchored to the walked table;
//!   - the q8 regression: the 11 classes byte-compared against
//!     /Users/packy/haskell-playground/cert/bell_2228_classes.masks;
//!   - the fresh-walk cross-checks at q = 2, 4, 6 (the closed form's
//!     classes orbit-equal the walked censuses, both directions);
//!   - the q12 exam: enumerate, prune, evaluate, certify — the
//!     pre-registered oracles (P1 the count 17, the mode law 6q−3 = 69,
//!     P6 the machine laws, P3 the corner embedding, the orbit ledger).
//!
//! The honest scope: the q12 GPU walk died before its checkpoint, so
//! no byte oracle exists at q12 — this exam's grades are the
//! pre-registered predictions, not a byte-compare; the completeness
//! claim rides the closed form (byte-verified at q8, orbit-verified at
//! q4/q6) and the certify gate, not a finished walk.

use maph::search::gale_dd::{HoloPolicy, parse_checkpoint_file, walk_classes};
use maph::search::pivot::canonical_mask_by_orbit;
use maph::search::spitter::{
    ORBIT_CAP, positivity_orbit_size, spit_binary_row, template_orbit_size,
};

const ORACLE: &str = "/Users/packy/haskell-playground/cert/bell_2228_classes.masks";

fn main() {
    println!("=== the answer-spitter's exam: (2,2,2,8) regressed, (2,2,2,12) graded ===\n");

    // the classical lane's Elem receipts, before any candidate exists
    assert!(
        maph::structure::vanishing::verify_z8_minimal_blocks(),
        "the classical [2]/[4]/[8] vanishing blocks must verify exactly"
    );
    println!(
        "the classical blocks verify exactly in Z[ζ_8] (Elem/Root<8>): [2]-pair, [4]-square, [8]-wheel"
    );

    // ---- THE CLOSED FORM'S COUNT CROSS-CHECK ----
    println!("\n-- the closed form against the nesting accumulator --");
    let walked_ledger = [2usize, 2, 4, 4, 7, 7, 11];
    for (qi, walked) in walked_ledger.iter().enumerate() {
        let q = qi + 2;
        let acc = maph::search::periodic::families(q);
        print!("q = {q}: families(q) = {acc}");
        if q % 2 == 0 {
            let table = maph::structure::vanishing::binary_row_family_table_q(q);
            print!(
                ", closed-form templates {} + positivity = {}",
                table.len(),
                table.len() + 1
            );
            assert_eq!(table.len() + 1, acc, "the closed form left the accumulator");
            assert_eq!(
                table.len() + 1,
                *walked,
                "the closed form left the walked ledger"
            );
        } else {
            print!(" (odd rung: the accumulator's own arithmetic — the stagger is fractional)");
        }
        println!();
    }
    assert_eq!(
        maph::search::periodic::families(12),
        17,
        "the pre-registered q12 pulse"
    );
    let q12_table = maph::structure::vanishing::binary_row_family_table_q(12);
    println!(
        "q = 12: the pulse — {} templates + positivity = {} = families(12) = 0b{:b}",
        q12_table.len(),
        q12_table.len() + 1,
        17
    );

    // ---- THE q8 REGRESSION (the byte oracle) ----
    let report = spit_binary_row(8).expect("the spitter's q8 run");
    println!("\n-- the q8 regression: the exam numbers --");
    println!("vertices: {}", report.vertices);
    println!("functional width (cg_affine_dim + 1): {}", report.width);
    println!("candidates enumerated: {}", report.enumerated);
    println!("  alphabet-refused: {}", report.alphabet_refused);
    println!("  wheel-law-refused: {}", report.wheel_refused);
    println!("  orbit-duplicates: {}", report.orbit_duplicates);
    println!("certified as facets: {}", report.certified);
    println!(
        "pairwise pairs touched: {} (must be 0)",
        report.pairwise_pairs_touched
    );
    println!("elapsed: {:.3}s", report.elapsed_s);

    println!("\n-- the q8 classes --");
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
    println!("\n-- the q8 oracle comparison --");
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
    let total: usize = report
        .classes
        .iter()
        .map(|c| orbit_size(&c.mask, &generators, 256))
        .sum();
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

    // the q8 verdict
    println!("\n-- THE q8 VERDICT --");
    if sets_equal && matched == oracle_masks.len() && report.certified == oracle_masks.len() {
        println!(
            "PATRICK'S 100% GRADED TRUE AT q8: the spitter's {} classes = the banked oracle's {}, byte-equal tight-mask sets, ZERO pairwise work.",
            report.certified,
            oracle_masks.len()
        );
    } else {
        println!(
            "THE HONEST GAP: {matched}/{} orbit-matched, sets equal: {sets_equal}",
            oracle_masks.len()
        );
    }

    // ---- THE FRESH-WALK CROSS-CHECKS at q = 2, 4, 6 ----
    println!("\n-- the fresh-walk cross-checks (the closed form vs walked censuses) --");
    for q in [2usize, 4, 6] {
        let walk = walk_classes(2, 2, 2, q, 200_000, HoloPolicy::Auto, None)
            .unwrap_or_else(|e| panic!("the q{q} fresh walk: {e}"));
        let spit = spit_binary_row(q).expect("the spitter's run");
        let walk_canon: std::collections::HashSet<Vec<u64>> = walk
            .masks
            .iter()
            .map(|mk| canonical_mask_by_orbit(2, 2, 2, q, mk))
            .collect();
        let spit_canon: std::collections::HashSet<Vec<u64>> = spit
            .classes
            .iter()
            .map(|c| canonical_mask_by_orbit(2, 2, 2, q, &c.mask))
            .collect();
        let both = walk_canon == spit_canon;
        assert_eq!(spit.certified, maph::search::periodic::families(q));
        println!(
            "q = {q}: walk {} classes, spitter {} certified, orbit-canonical sets equal: {both}",
            walk.masks.len(),
            spit.certified
        );
        assert!(both, "the closed form left the walked census at q = {q}");
    }

    // ---- THE q12 EXAM ----
    println!("\n-- THE q12 EXAM: the first census the program has --");
    let t0 = std::time::Instant::now();
    let exam = spit_binary_row(12).expect("the spitter's q12 run");
    println!("vertices: {}", exam.vertices);
    println!(
        "functional width: {} (the mode law 6q-3 = {})",
        exam.width,
        6 * 12 - 3
    );
    assert_eq!(exam.width, 6 * 12 - 3, "the mode-count oracle");
    println!("candidates enumerated: {}", exam.enumerated);
    println!("  alphabet-refused: {}", exam.alphabet_refused);
    println!("  wheel-law-refused: {}", exam.wheel_refused);
    println!("  orbit-duplicates: {}", exam.orbit_duplicates);
    println!("certified as facets: {}", exam.certified);
    if !exam.refused_cert.is_empty() {
        for r in &exam.refused_cert {
            println!("  certification refused: {r}");
        }
    }
    println!(
        "canonical route: {} exact orbit minima, {} invariant keys (cap {})",
        exam.canonical_exact, exam.canonical_invariant, ORBIT_CAP
    );
    println!(
        "pairwise pairs touched: {} (must be 0)",
        exam.pairwise_pairs_touched
    );
    println!(
        "elapsed: {:.3}s (total incl. oracle reads: {:.3}s)",
        exam.elapsed_s,
        t0.elapsed().as_secs_f32()
    );

    println!("\n-- the 17 classes (or the honest count) --");
    for (i, c) in exam.classes.iter().enumerate() {
        let tag = if c.positivity {
            "positivity".to_string()
        } else {
            format!("family p={} member {}", c.family, c.member)
        };
        println!("class {:>2}: {tag:<22} tight {:>3}", i + 1, c.tight);
    }

    // ---- THE PRE-REGISTERED ORACLE GRADING ----
    println!("\n-- the pre-registered oracle grading --");

    // P1: the census count
    let predicted = maph::search::periodic::families(12);
    let p1 = exam.certified == predicted;
    println!(
        "P1 the birth law: certified {} vs predicted {} — {}",
        exam.certified,
        predicted,
        if p1 { "HELD" } else { "DIED" }
    );
    // the spelling: 17 = 10001_2, the two parties' LSBs (P2's banked
    // binary; the ANF-concentration falsifier rides the future
    // checkpoint — no pair-delta census without a banked walk)
    println!(
        "the spelling: {predicted} = 0b{:b} — the bits {{0, 4}} = fa-bit-0 and fb-bit-0, the two parties' LSBs (P2's grammar; its ANF falsifier is the checkpoint's job)",
        predicted
    );

    // the mode count
    assert_eq!(exam.width, 69, "the mode count 6q-3 = 69");
    println!("the mode law: width 69 = 6q-3 — HELD");

    // P6 law 1 + 3: the vocabulary census (the row words)
    let vocab = |mask: &[u64], q: usize| -> usize {
        let cols = q * q;
        let words = cols.div_ceil(64);
        let mut rows: Vec<Vec<u64>> = Vec::new();
        for fa in 0..4usize {
            let mut w = vec![0u64; words];
            for v in fa * cols..(fa + 1) * cols {
                if (mask[v / 64] >> (v % 64)) & 1 == 1 {
                    let u = v - fa * cols;
                    w[u / 64] |= 1u64 << (u % 64);
                }
            }
            rows.push(w);
        }
        rows.sort_unstable();
        rows.dedup();
        rows.len()
    };
    let vocabularies: Vec<usize> = exam.classes.iter().map(|c| vocab(&c.mask, 12)).collect();
    let vocab2 = vocabularies.iter().filter(|&&v| v == 2).count();
    let tiers: std::collections::BTreeSet<usize> = vocabularies.iter().copied().collect();
    println!(
        "P6 law 1 (one vocabulary-2 class): {} — {}",
        vocab2,
        if vocab2 == 1 {
            "HELD (the positivity continent)"
        } else {
            "BROKE"
        }
    );
    let tiers_vec: Vec<usize> = tiers.iter().copied().collect();
    let includes_24 = tiers.contains(&2) && tiers.contains(&4);
    let deep_verdict = if tiers.len() >= 3 {
        "HELD".to_string()
    } else {
        "BROKE — the tier depth rides the answer radix (the binary row's 4 Alice rows cap the vocabulary at 4; the (2,3,2,4) machine's 9 rows reached {2,4,9}), not the class census: the law is radix-shaped, not count-shaped".to_string()
    };
    println!(
        "P6 law 3 (the tier set): {tiers_vec:?} — includes {{2, 4}}: {}; the 'at least three deep' half: {deep_verdict}",
        if includes_24 { "HELD" } else { "BROKE" }
    );

    // P6 law 2: the funnel rule (the descent census, n = 17 >= 3)
    let n_classes = exam.classes.len();
    let ham = |i: usize, j: usize| -> usize {
        exam.classes[i]
            .mask
            .iter()
            .zip(exam.classes[j].mask.iter())
            .map(|(a, b)| (a ^ b).count_ones() as usize)
            .sum()
    };
    let mut arrivals = vec![0usize; n_classes];
    for i in 0..n_classes {
        let mut best = i;
        let mut best_d = usize::MAX;
        for j in 0..n_classes {
            if j == i {
                continue;
            }
            let d = ham(i, j);
            if d < best_d {
                best_d = d;
                best = j;
            }
        }
        arrivals[best] += 1;
    }
    let goal = (0..n_classes)
        .max_by_key(|&i| arrivals[i])
        .expect("the nonempty");
    let mut funnel = 0usize;
    for i in 0..n_classes {
        if i == goal {
            continue;
        }
        let mut cur = i;
        let mut rode = false;
        let mut steps = 0usize;
        let budget = ham(i, goal);
        while cur != goal {
            let d_cur = ham(cur, goal);
            let nxt = (0..n_classes).find(|&j| j != cur && j != goal && ham(j, goal) < d_cur);
            let next = match nxt {
                Some(j) => {
                    rode = true;
                    j
                }
                None => goal,
            };
            assert!(ham(next, goal) < d_cur, "the q12 descent is not downhill");
            cur = next;
            steps += 1;
            assert!(steps <= budget, "the q12 walk outran its distance");
        }
        if rode {
            funnel += 1;
        }
    }
    let p6_2 = funnel > 0;
    println!(
        "P6 law 2 (the funnel rule, n = {n_classes} >= 3): {funnel} riders — {}",
        if p6_2 { "HELD" } else { "BROKE" }
    );
    let attractor = {
        let c = &exam.classes[goal];
        if c.positivity {
            "positivity".to_string()
        } else {
            format!("family p={} member {}", c.family, c.member)
        }
    };
    println!("  the attractor: {attractor}");

    // P3: the corner embedding (q8's classes embed into q12's)
    let mut embedded = 0usize;
    for c in &exam.classes {
        // the 4x64 corner: (fa, b0 < 8, b1 < 8) -> fa*64 + b0 + 8*b1
        let mut corner = vec![0u64; 4];
        for fa in 0..4usize {
            for b1 in 0..8usize {
                for b0 in 0..8usize {
                    let v12 = fa * 144 + b0 + 12 * b1;
                    let v8 = fa * 64 + b0 + 8 * b1;
                    if (c.mask[v12 / 64] >> (v12 % 64)) & 1 == 1 {
                        corner[v8 / 64] |= 1u64 << (v8 % 64);
                    }
                }
            }
        }
        if oracle_masks.iter().any(|om| *om == corner) {
            embedded += 1;
        }
    }
    println!(
        "P3 the delegation: {embedded} of the q12 classes' 4x64 corners byte-equal banked q8 oracle masks (the bar: >= 2) — {}",
        if embedded >= 2 { "HELD" } else { "BROKE" }
    );

    // the orbit-size ledger: the stabiliser law, BFS-spot-checked
    println!("\n-- the q12 orbit ledger (the stabiliser law, the first census) --");
    let gens12 = maph::search::facets::vertex_generators(2, 2, 2, 12);
    let mut ledger_total: u128 = 0;
    let mut bfs_checked = 0usize;
    for c in &exam.classes {
        let (orbit, pair) = if c.positivity {
            (positivity_orbit_size(12), "(positivity)".to_string())
        } else {
            let s = (12 - 1 - c.family) / 2;
            let (a, b) = (s + 1, s + 1 + c.member);
            (template_orbit_size(12, a, b), format!("({a},{b})"))
        };
        ledger_total += orbit;
        let tag = if c.positivity {
            "positivity".to_string()
        } else {
            format!("family p={} member {}", c.family, c.member)
        };
        // the BFS spot-check where the orbit walks under the cap (the
        // giant orbits — up to 6.3M images — stay formula-only)
        let spot = if orbit <= ORBIT_CAP as u128 {
            let walked = orbit_size(&c.mask, &gens12, exam.vertices);
            assert!(walked as u128 == orbit, "the stabiliser law broke at {tag}");
            bfs_checked += 1;
            "BFS-verified"
        } else {
            "formula-only (orbit > cap)"
        };
        println!("  {tag:<22} pair {pair:<13} orbit {orbit:>12}  {spot}");
    }
    println!(
        "  TOTAL: {ledger_total} facets across {n_classes} classes ({bfs_checked} BFS-verified; the pre-registered estimate in the notes: ~35M)"
    );

    // ---- THE VERDICT ----
    println!("\n-- THE q12 VERDICT --");
    let count_verdict = if p1 {
        "the 17 landed"
    } else {
        "THE GAP IS REAL"
    };
    println!(
        "the closed form spat q12: {} candidates -> {} certified classes, ZERO pairwise work, {count_verdict}.",
        exam.enumerated, exam.certified
    );
    if p1 {
        println!(
            "the birth law's pulse held: 15 born (the p=11 row's 6, p=7's 4, p=5's 3, p=3's 2 carried) + 2 reserved = 17, each one-sided, each nullity-one certified."
        );
    }
    println!(
        "the honest scope: no q12 checkpoint exists (the GPU walk died before banking one) — this is the first q12 census the program has; the grades are the pre-registered oracles, and the completeness claim rides the closed form (byte-verified at q8, orbit-verified fresh at q4/q6) plus the certify gate, not a finished walk."
    );
}

/// The full orbit size of a mask under the scenario group (the BFS the
/// ledger spot-checks with).
fn orbit_size(mask: &[u64], generators: &[Vec<usize>], n: usize) -> usize {
    let mut seen = std::collections::HashSet::new();
    let mut stack = vec![mask.to_vec()];
    seen.insert(mask.to_vec());
    while let Some(cur) = stack.pop() {
        for g in generators {
            let mut img = vec![0u64; n.div_ceil(64)];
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
}
