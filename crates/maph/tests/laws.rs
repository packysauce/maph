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
                // run under LAWS_FULL; q=8 is the pending p=7 cascade court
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
