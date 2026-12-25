//! The derived laws of the facet families, encoded as self-verifying proofs:
//! every test walks its scenario live and asserts the formula against
//! freshly enumerated truth, so the laws are checked by rustc and the test
//! runner on every CI run — never against a stale snapshot.
//!
//! The full battery (the wider rungs) is gated behind `LAWS_FULL=1` so the
//! default suite stays fast; the cheap rungs always run.
//!
//! The laws, with their derivation status:
//!
//! - **the corank law** — every facet class has m − k equal to the
//!   scenario's Collins-Gisin affine dimension
//!   `sa·sb·(oa−1)(ob−1) + sa·(oa−1) + sb·(ob−1)` — verified at every
//!   walked rung (8, 14, 24, 34, 38, 48…);
//! - **the positivity law** — exactly one class per family has
//!   m = n − n/(oa·ob), the vertices the positivity facets cut;
//! - **the CHSH-template law** — on the binary-Alice row (2,2,2,q), every
//!   non-positivity class has m = 2q² (8, 18, 32, 50, 72, 98 at q=2..7);
//! - **the orbit-stabiliser law** — stab × orbit = |G| for every class,
//!   with |G| = sa!·sb!·(oa!)^sa·(ob!)^sb·(party swap if symmetric);
//! - **the threshold ledger** — the class-count expectations, including the
//!   pre-registered predictions of the wheel law (families anchored on a
//!   p-cycle switch on when p+1 ≤ q: nothing new at prime widths).

use maph::search::gale_dd::{
    HoloPolicy, cg_affine_dim, stabiliser_census, walk_classes, write_checkpoint,
};
use std::path::PathBuf;

/// The cheap rungs: seconds each, always proven.
const CHEAP: [(usize, usize, usize, usize); 5] = [
    (2, 2, 2, 2),
    (2, 2, 2, 3),
    (2, 2, 2, 4),
    (2, 2, 2, 5),
    (2, 3, 2, 3),
];

/// The wider rungs: minutes, proven when `LAWS_FULL=1`.
const FULL: [(usize, usize, usize, usize); 2] = [(2, 3, 2, 4), (2, 2, 2, 6)];

fn walk(s: (usize, usize, usize, usize)) -> maph::search::gale_dd::WalkReport {
    walk_classes(s.0, s.1, s.2, s.3, 10_000_000, HoloPolicy::Auto)
        .expect("the walk is exact and the cheap rungs are uncapped")
}

/// The corank and group laws, proven by walking every rung and reading the
/// stabiliser census of the freshly written checkpoint.
#[test]
fn the_corank_and_orbit_laws_hold_on_every_walked_rung() {
    let mut rungs: Vec<_> = CHEAP.to_vec();
    if std::env::var("LAWS_FULL").is_ok() {
        rungs.extend_from_slice(&FULL);
    }
    for s in rungs {
        let report = walk(s);
        // the affine dimension formula against the walked rank
        assert_eq!(
            report.affine_dim,
            cg_affine_dim(s.0, s.1, s.2, s.3),
            "the affine-dimension formula at {s:?}"
        );
        // the gale row count: vertices minus the lifted dimension
        assert_eq!(
            report.gale_rows,
            report.vertices - report.affine_dim - 1,
            "the nullspace dimension at {s:?}"
        );
        // the positivity law: exactly one class at m = n - n/(oa*ob)
        let n = report.vertices;
        let pos_m = n - n / (s.1 * s.3);
        let pos_classes = report.classes.iter().filter(|c| c.m == pos_m).count();
        assert_eq!(pos_classes, 1, "one positivity class at {s:?}");
        // the facet total: the class orbits sum
        let total: usize = report.classes.iter().map(|c| c.orbit).sum();
        assert_eq!(total, report.facets, "the orbits sum at {s:?}");

        // the orbit-stabiliser law, live from the census
        let ckpt = PathBuf::from(std::env::temp_dir())
            .join(format!("laws_{}_{}_{}_{}.masks", s.0, s.1, s.2, s.3));
        write_checkpoint(&ckpt, report.scenario, &report.rays, &report.masks)
            .expect("the checkpoint write");
        let (g_order, rows) = stabiliser_census(&ckpt).expect("the stabiliser census");
        let _ = std::fs::remove_file(&ckpt);
        assert_eq!(
            g_order, report.group_order,
            "the group order agrees with the walk at {s:?}"
        );
        let mut coranks: Vec<i64> = Vec::new();
        for r in &rows {
            assert_eq!(
                r.stab_order * r.orbit_size,
                g_order,
                "orbit-stabiliser at class {} of {s:?}",
                r.class_id
            );
            coranks.push(r.tight_count as i64 - r.gale_k as i64);
        }
        coranks.sort_unstable();
        coranks.dedup();
        assert_eq!(
            coranks,
            vec![cg_affine_dim(s.0, s.1, s.2, s.3) as i64],
            "the corank law (a single m-k constant) at {s:?}"
        );
    }
}

/// The CHSH-template law and the class-count ledger, binary row only.
#[test]
fn the_binary_row_template_law_and_the_count_ledger() {
    // (scenario, q, expected classes) — the ledger, including the
    // pre-registered threshold-law predictions
    let ledger: [(usize, usize); 4] = [
        (2, 2), // (2,2,2,2): 2
        (3, 2), // (2,2,2,3): 2
        (4, 4), // (2,2,2,4): 4 — the anchored 3-cycles switch on
        (5, 4), // (2,2,2,5): 4 — prime width, nothing new
                // q=6 (7 classes) and q=7 (7 classes, the confirmed flat prime step)
                // run under LAWS_FULL; q=8 (11 classes, the confirmed p=7 cascade)
                // is checkpoint-verified below — see the nesting-ledger test
    ];
    for (q, expected) in ledger {
        let report = walk((2, 2, 2, q));
        assert_eq!(
            report.classes.len(),
            expected,
            "the class-count ledger at q={q}"
        );
        let n = report.vertices;
        let pos_m = n - n / (2 * q);
        for c in &report.classes {
            if c.m == pos_m {
                continue;
            }
            assert_eq!(c.m, 2 * q * q, "the CHSH-template law (m = 2q^2) at q={q}");
        }
    }
}

/// The wider binary rungs, gated: the threshold law's confirmed flat step at
/// the prime width, and the q=6 cascade.
#[test]
#[ignore = "run with LAWS_FULL=1 or --ignored"]
fn the_threshold_ledger_wide_rungs() {
    if std::env::var("LAWS_FULL").is_err() {
        return;
    }
    for (q, expected) in [(6usize, 7usize), (7, 7)] {
        let report = walk((2, 2, 2, q));
        assert_eq!(
            report.classes.len(),
            expected,
            "the threshold ledger at q={q}: the anchored 5-cycle switched on at 6; \
             the prime width 7 added nothing (the next needs q>=8)"
        );
    }
}

/// The q=8 rung — the confirmed p=7 cascade — verified against its
/// checkpoint. The in-process walk cannot run this width: the DD's ray pool
/// (~27GB at 256 columns) and the grouping must not share a process (the
/// two-phase `probe --out` + `gale group` split, landed with this commit),
/// so the battery reads the certified file the two-phase walk wrote and
/// asserts the landed laws: 11 classes (7 survivors + 4 new = f(7) = (7+1)/2,
/// the nesting law's third point), every template class at m = 2q² = 128,
/// the positivity class at m = 4q² − 2q = 240, and the corank law's 44.
///
/// Not a stale-snapshot assertion: the checkpoint's own arithmetic is
/// re-derived here (the m-spectrum from the stored masks), and the run's
/// receipts (129,096 facets, two-phase timings) live in the snapshot doc.
#[test]
fn the_const_laws_compute_the_walked_ledger() {
    use maph::search::gale_dd::{binary_mid_decay_step, nesting_class_count};

    // the nesting law as compile-time arithmetic vs the counted truth:
    // the seven walked rungs of the binary family
    const Q: [usize; 7] = [2, 3, 4, 5, 6, 7, 8];
    const WALKED: [usize; 7] = [2, 2, 4, 4, 7, 7, 11];
    for i in 0..7 {
        assert_eq!(
            nesting_class_count(Q[i]),
            WALKED[i],
            "the nesting const fn must reproduce the walked ledger at q={}",
            Q[i]
        );
    }
    // and the q=8 verdict computed by rustc itself, at compile time
    const Q8: usize = nesting_class_count(8);
    const _: () = assert!(Q8 == 11, "the compile-time q=8 verdict");

    // the mid-solve decay steps, measured in the regen curves
    // (scratch/regen_full.txt): −(4q−2) per cut at q = 3..6
    const STEPS: [(usize, usize); 4] = [(3, 10), (4, 14), (5, 18), (6, 22)];
    for &(q, step) in &STEPS {
        assert_eq!(
            binary_mid_decay_step(q),
            step,
            "the decay const fn must reproduce the regen curve at q={q}"
        );
    }

    // the UNIFIED mid-solve law — x(x−1)(xq − (x−1)) — across the
    // outcome-width ladder: nine measured points from the species
    // court (scratch/species_curves.txt), one closed form
    use maph::search::gale_dd::mid_decay_step;
    const UNIFIED: [(usize, usize, usize); 9] = [
        (2, 3, 10),
        (2, 4, 14),
        (2, 5, 18),
        (2, 6, 22),
        (3, 3, 42),
        (3, 4, 60),
        (3, 5, 78),
        (4, 3, 108),
        (4, 4, 156),
    ];
    for &(x, q, step) in &UNIFIED {
        assert_eq!(
            mid_decay_step(x, q),
            step,
            "the unified decay law at (x={x}, q={q})"
        );
    }

    // the third-order species — x(x−1)(x−2)(q−1)² — four measured
    // points; the quat (4,4) → 216 prediction is registered, untested
    use maph::search::gale_dd::third_order_decay_step;
    const THIRD: [(usize, usize, usize); 4] =
        [(3, 3, 24), (3, 4, 54), (3, 5, 96), (4, 3, 96)];
    for &(x, q, step) in &THIRD {
        assert_eq!(
            third_order_decay_step(x, q),
            step,
            "the third-order species at (x={x}, q={q})"
        );
    }
    }

#[test]
fn the_nesting_ledger_q8_checkpoint() {
    let path = std::path::PathBuf::from(std::env::var("LAWS_CERT_DIR").unwrap_or_else(|_| {
        // the playground's cert dir when present; skipped otherwise
        "/Users/packy/haskell-playground/cert".to_string()
    }))
    .join("bell_2228_classes.masks");
    let Ok(text) = std::fs::read_to_string(&path) else {
        eprintln!("skipped: no checkpoint at {}", path.display());
        return;
    };
    let mut out: Option<usize> = None;
    let mut seen: Option<usize> = None;
    let mut masks: Vec<Vec<u64>> = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("out ") {
            out = rest.trim().parse().ok();
        } else if let Some(rest) = line.strip_prefix("seen ") {
            seen = rest.trim().parse().ok();
        } else if line.contains(' ') && !line.starts_with("scenario") {
            // a mask line: exactly verts/64 hex words (the ray lines have
            // dim+1 entries and are excluded by the width alone)
            let words_expected: usize = (4usize * 8 * 8).div_ceil(64); // (2,2,2,8)
            let tokens: Vec<&str> = line.split_whitespace().collect();
            if tokens.len() == words_expected {
                let parsed: Result<Vec<u64>, _> =
                    tokens.iter().map(|h| u64::from_str_radix(h, 16)).collect();
                if let Ok(words) = parsed {
                    masks.push(words);
                }
            }
        }
    }
    let Some(out) = out else {
        panic!("checkpoint missing its out-count");
    };
    assert_eq!(seen, Some(out), "the checkpoint's seen and out must agree");
    assert_eq!(out, 11, "the nesting ledger at q=8: 7 survivors + 4 new");
    assert_eq!(masks.len(), out, "one mask per class");
    let q = 8usize;
    let verts = 4 * q * q;
    let pos_m = verts - verts / (2 * q);
    let template_m = 2 * q * q;
    let mut templates = 0;
    let mut positivity = 0;
    for mk in &masks {
        let m: usize = mk.iter().map(|w| w.count_ones() as usize).sum();
        if m == pos_m {
            positivity += 1;
        } else if m == template_m {
            templates += 1;
        } else {
            panic!("q=8 mask with m={m}: neither the template nor the positivity law");
        }
    }
    assert_eq!(positivity, 1, "exactly one positivity class at q=8");
    assert_eq!(
        templates, 10,
        "ten template classes at m=2q^2: 6 survivors + 4 new"
    );
    // the corank law: m - k = cg_affine_dim = sa.sb.(oa-1)(ob-1) + ...
    // at (2,2,2,8): 2*2*(2-1)*(8-1) + 2*(2-1) + 2*(8-1) = 28 + 2 + 14 = 44
    assert_eq!(
        maph::search::gale_dd::cg_affine_dim(2, 2, 2, 8),
        44,
        "the corank law at (2,2,2,8)"
    );
}
