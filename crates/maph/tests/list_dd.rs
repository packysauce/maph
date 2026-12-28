//! The list-DD prototype's gates (the cdd/Fukuda maintained adjacency lists
//! against the brute screen's certified coplanarity predicate):
//!
//! 1. the self-parity: the Parity regime runs the maintained walk AND the
//!    full O(n^2) brute oracle per cut and asserts the graphs EQUAL as sets
//!    inside the DD (`gale_dd`'s instrument) — plus the walk reports equal;
//! 2. the q2 byte gate: the maintained walk's checkpoint BYTE-COMPARES
//!    against a fresh CPU (Brute) walk's — the fresh-walk-as-oracle pattern
//!    (the banked bell_2222 is a stale-frame oracle per the wrangler's
//!    finding, so the fresh walk is the honest reference);
//! 3. the q8 aspiration (ignored by default: the full walks take minutes):
//!    the maintained q8 walk byte-compares against the banked
//!    bell_2228_classes.masks (the verified byte oracle) and the Brute walk's
//!    checkpoint, with the pair-space measurement printed.
use std::fs;

use maph::search::gale_dd::{
    AdjacencyMode, DdStats, HoloPolicy, WalkReport, walk_classes_with_mode, write_checkpoint,
};

fn walk(
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
    mode: AdjacencyMode,
    stats: Option<&mut DdStats>,
) -> WalkReport {
    walk_classes_with_mode(
        sa,
        oa,
        sb,
        ob,
        10_000_000,
        HoloPolicy::Auto,
        None,
        mode,
        stats,
    )
    .unwrap()
}

fn checkpoint_bytes(report: &WalkReport, path: &std::path::Path) -> Vec<u8> {
    write_checkpoint(path, report.scenario, &report.rays, &report.masks).unwrap();
    fs::read(path).unwrap()
}

/// GATE 2a: the self-parity at q2 — the DD's internal instrument asserts the
/// maintained graph equals the full brute oracle at EVERY cut; this test adds
/// the walk-level equality (masks, rays, classes) and the counters.
#[test]
fn list_maint_self_parity_q2() {
    let brute = walk(2, 2, 2, 2, AdjacencyMode::Brute, None);
    let mut st = DdStats::default();
    let list = walk(2, 2, 2, 2, AdjacencyMode::Parity, Some(&mut st));
    assert_eq!(
        brute.masks, list.masks,
        "the maintained walk's facet masks diverged from the brute walk's"
    );
    assert_eq!(brute.rays, list.rays);
    assert_eq!(brute.classes, list.classes);
    assert_eq!(brute.facets, list.facets);
    assert_eq!(
        st.candidate_rejects, 0,
        "the maintained lists nominated a candidate the exact test rejected"
    );
    assert_eq!(st.hits, st.list_pair_touches, "every candidate verified");
    println!(
        "q2 self-parity green: brute_pair_touches={} list_pair_touches={} hits={} rule1_pairs={} rule2_pairs={} rule3_pairs={} update_probes={} graph_edge_max={}",
        st.brute_pair_touches,
        st.list_pair_touches,
        st.hits,
        st.rule1_pairs,
        st.rule2_pairs,
        st.rule3_pairs,
        st.update_probes,
        st.graph_edge_max
    );
}

/// The self-parity insurance on the next rungs up (still cheap): 2223 and
/// 2224 in Parity mode, masks equal to the Brute walks'. (The 2227 rung's
/// parity was exercised live through its 18.8k-ray degenerate pools — the
/// instrument held — but its O(n^2)-per-cut oracle is too slow for the test
/// suite; 2224 is the finite stand-in.)
#[test]
fn list_maint_self_parity_2223_2224() {
    for (sa, oa, sb, ob) in [(2, 2, 2, 3), (2, 2, 2, 4)] {
        let brute = walk(sa, oa, sb, ob, AdjacencyMode::Brute, None);
        let mut st = DdStats::default();
        let list = walk(sa, oa, sb, ob, AdjacencyMode::Parity, Some(&mut st));
        assert_eq!(brute.masks, list.masks, "rung ({sa},{oa},{sb},{ob})");
        assert_eq!(st.candidate_rejects, 0);
    }
}

/// GATE 3: the q2 BYTE GATE — the maintained walk's checkpoint byte-compares
/// against a fresh Brute walk's checkpoint. (The banked bell_2222 is NOT used
/// as the oracle: the wrangler's stale-checkpoint finding showed its
/// representatives differ from the current core's walk.)
#[test]
fn list_maint_byte_gate_q2() {
    let brute = walk(2, 2, 2, 2, AdjacencyMode::Brute, None);
    let mut st = DdStats::default();
    let list = walk(2, 2, 2, 2, AdjacencyMode::Maintained, Some(&mut st));
    let dir = std::env::temp_dir();
    let a = dir.join("maph_listdd_q2_brute.ckpt");
    let b = dir.join("maph_listdd_q2_list.ckpt");
    let ba = checkpoint_bytes(&brute, &a);
    let bb = checkpoint_bytes(&list, &b);
    assert_eq!(
        ba, bb,
        "the q2 maintained checkpoint diverged byte-wise from the fresh brute walk's"
    );
    println!(
        "q2 byte gate green: {} bytes identical; brute_pair_touches={} list_pair_touches={} hits={} ({}x)",
        ba.len(),
        st.brute_pair_touches,
        st.list_pair_touches,
        st.hits,
        st.brute_pair_touches as f64 / st.list_pair_touches.max(1) as f64
    );
}

/// GATE 4 (the aspiration, `cargo test --release -- --ignored --nocapture`):
/// the full q8 walk under the list-DD byte-vs-banked bell_2228 — the real
/// prize — plus the measured pair-space reduction against the Brute walk.
#[test]
#[ignore]
fn list_maint_q8_byte_gate_and_measurement() {
    let banked =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2228_classes.masks");
    let banked_bytes = fs::read(banked).unwrap();

    let mut sb = DdStats::default();
    let t_b = std::time::Instant::now();
    let brute = walk(2, 2, 2, 8, AdjacencyMode::Brute, Some(&mut sb));
    let sb_elapsed = t_b.elapsed().as_secs_f64();
    let mut sl = DdStats::default();
    let t_l = std::time::Instant::now();
    let list = walk(2, 2, 2, 8, AdjacencyMode::Maintained, Some(&mut sl));
    let sl_elapsed = t_l.elapsed().as_secs_f64();

    let dir = std::env::temp_dir();
    let a = dir.join("maph_listdd_q8_brute.ckpt");
    let b = dir.join("maph_listdd_q8_list.ckpt");
    let ba = checkpoint_bytes(&brute, &a);
    let bb = checkpoint_bytes(&list, &b);
    assert_eq!(
        ba, bb,
        "the q8 maintained checkpoint diverged from the fresh brute walk's"
    );
    assert_eq!(
        bb, banked_bytes,
        "the q8 maintained checkpoint diverged from the banked bell_2228_classes.masks"
    );
    assert_eq!(sl.candidate_rejects, 0);

    let brute_ratio = sb.brute_pair_touches as f64 / sb.hits.max(1) as f64;
    let list_total = sl.list_pair_touches
        + sl.rule1_pairs as u128
        + sl.rule2_pairs as u128
        + sl.rule3_pairs as u128;
    // the honest per-route reduction: the list route's cuts' brute-equivalent
    // pair space (total minus the fallback cuts') against the list route's
    // actual pair evaluations on those same cuts
    let list_route_brute = sl.brute_pair_touches - sl.fallback_brute_touches;
    let list_route_ratio = list_route_brute as f64 / list_total.max(1) as f64;
    let fallback_share = sl.fallback_brute_touches as f64 / sl.brute_pair_touches.max(1) as f64;
    println!(
        "q8 gates green: {} bytes identical to brute AND banked bell_2228",
        bb.len()
    );
    println!(
        "q8 brute: pair_touches={} hits={} screen-to-hit={}x",
        sb.brute_pair_touches, sb.hits, brute_ratio
    );
    println!(
        "q8 lists: list-route cuts' brute-equivalent={} list-spend={} -> {}x on the cuts where the lists ran; fallback cuts carried {} ({}% of the total pair space, the honest wall's share)",
        list_route_brute,
        list_total,
        list_route_ratio,
        sl.fallback_brute_touches,
        fallback_share * 100.0
    );
    println!(
        "q8 lists detail: cands={} rule1={} rule2={} rule3={} rejects={} update_probes={} graph_edge_max={}",
        sl.list_pair_touches,
        sl.rule1_pairs,
        sl.rule2_pairs,
        sl.rule3_pairs,
        sl.candidate_rejects,
        sl.update_probes,
        sl.graph_edge_max
    );
    println!(
        "q8 timing: brute walk {:.1}s, maintained walk {:.1}s",
        sb_elapsed, sl_elapsed
    );
    assert_eq!(brute.classes, list.classes);
}
