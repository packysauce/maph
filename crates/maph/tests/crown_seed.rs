//! Crown probe (untracked, never committed): the (2,4,2,4) seed — the
//! grammar's prediction, spike 001's class-16 aggregate (every vertex except
//! the corner block rows {0..4} x cols {12..16} of the 16x16 strategy grid)
//! — certified live by the landed ISA, its ray computed exactly, and the
//! capped-walk cost measured at the crown.

use maph::search::gale_dd::{HoloPolicy, walk_classes};
use maph::search::pivot_isa::{Face, FaceDir, Rows};

#[test]
fn the_crown_seed_certifies() {
    let rows = Rows::of_scenario(2, 4, 2, 4).expect("the scenario certifies");
    assert_eq!((rows.count(), rows.width()), (256, 49));

    // the grammar's prediction: every vertex except the corner block
    let verts: Vec<usize> = (0..256)
        .filter(|&v| {
            let (a, b) = (v / 16, v % 16);
            !(a < 4 && b >= 12)
        })
        .collect();
    assert_eq!(verts.len(), 240);

    let t0 = std::time::Instant::now();
    let face = Face::certify(&rows, verts).expect("the predicted facet certifies");
    eprintln!(
        "crown: the 240-vertex facet ranks {} (width-1 = {}) in {:?}",
        rows.rank_of(face.verts()),
        rows.width() - 1,
        t0.elapsed()
    );

    let t1 = std::time::Instant::now();
    let _h = FaceDir::certify(&face).expect("the exposing direction certifies");
    eprintln!(
        "crown: FaceDir certified in {:?} — the grammar's prediction is a hull facet",
        t1.elapsed()
    );

    let t2 = std::time::Instant::now();
    let (ray, den) = rows.facet_ray(face.verts()).expect("the ray computes");
    eprintln!(
        "crown: ray computed in {:?} (den {den}), first entries {:?}",
        t2.elapsed(),
        &ray[..6]
    );
    println!(
        "===CROWN_RAY===\n{}\n===END===",
        serde_json::to_string(&ray).expect("the ray serialises")
    );
}

#[test]
fn the_crown_walk_cost_is_measured() {
    // gated: a long-running measurement (the full (2,4,2,4) class walk
    // outgrows any CI-sized ray cap — the certified machine's own
    // census is 34 classes / 11.6M facets), launched deliberately
    // with CROWN_WALK=1 and a cap sized for the run.
    if std::env::var("CROWN_WALK").is_err() {
        eprintln!("skipped: CROWN_WALK gates the walk cost measurement");
        return;
    }
    let t0 = std::time::Instant::now();
    let report = walk_classes(2, 4, 2, 4, 20_000, HoloPolicy::Auto, None).expect("the walk");
    eprintln!(
        "crown walk (cap 20000): facets {} classes {} capped {} in {:?}",
        report.facets,
        report.classes.len(),
        report.capped,
        t0.elapsed()
    );
}

#[test]
fn the_crown_adm_closure() {
    // gated: a long-running measurement, launched deliberately with CROWN_ADM=1
    // (and ADM_MEMO=<path> for closure resumability)
    if std::env::var("CROWN_ADM").is_err() {
        eprintln!("skipped: CROWN_ADM gates the closure");
        return;
    }
    use maph::search::adm::close_facet_by_recursive_adm;
    let rows = Rows::of_scenario(2, 4, 2, 4).expect("the scenario certifies");
    let verts: Vec<usize> = (0..256)
        .filter(|&v| {
            let (a, b) = (v / 16, v % 16);
            !(a < 4 && b >= 12)
        })
        .collect();
    let (ray, _den) = rows.facet_ray(&verts).expect("the ray computes");
    let t0 = std::time::Instant::now();
    let report = close_facet_by_recursive_adm(2, 4, 2, 4, 32, &ray, &[]);
    eprintln!(
        "crown ADM: stab {} ridge_orbits {} total_ridges {} max_ridge_verts {} max_sub_gale_k {} truncated {} in {:?}",
        report.stab_order,
        report.ridge_orbits,
        report.total_ridges,
        report.max_ridge_verts,
        report.max_sub_gale_k,
        report.truncated,
        t0.elapsed()
    );
    eprintln!(
        "crown ADM: classes_hit {:?} unlisted {}",
        report.classes_hit,
        report.unlisted.len()
    );
}
