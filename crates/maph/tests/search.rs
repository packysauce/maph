//! The search verb's contract: the verdict agrees with brute force, and the coverage says what it proved.
//!
//! The brute force here is deliberately the slow one -- every graph on `Fin n`, a direct four-subset count -- because
//! a test that re-implements the search's own prune agrees with the search by construction.

use maph::search::Verdict;
use maph::search::four_cycles::{
    CERTIFICATE, CERTIFICATE_CLOSING_EDGE, CERTIFICATE_N, decide, four_cycles_by_moment,
    four_cycles_by_subsets,
};

/// Every graph on `n` vertices with exactly `target` edges, as an edge list; the slow enumeration, for a test.
fn every_graph(n: usize, target: usize) -> Vec<Vec<(usize, usize)>> {
    let slots: Vec<(usize, usize)> = (0..n)
        .flat_map(|i| ((i + 1)..n).map(move |j| (i, j)))
        .collect();
    let mut out = Vec::new();
    let mut chosen = Vec::new();
    fn walk(
        slots: &[(usize, usize)],
        at: usize,
        target: usize,
        chosen: &mut Vec<(usize, usize)>,
        out: &mut Vec<Vec<(usize, usize)>>,
    ) {
        if chosen.len() == target {
            out.push(chosen.clone());
            return;
        }
        if at == slots.len() || chosen.len() + (slots.len() - at) < target {
            return;
        }
        chosen.push(slots[at]);
        walk(slots, at + 1, target, chosen, out);
        chosen.pop();
        walk(slots, at + 1, target, chosen, out);
    }
    walk(&slots, 0, target, &mut chosen, &mut out);
    out
}

#[test]
fn the_search_agrees_with_brute_force_on_the_small_cases() {
    // n = 6: ex(6, C4) = 7, so 8 edges is impossible and 7 is possible.
    for (n, target, expected) in [
        (5usize, 7usize, false),
        (5, 6, true),
        (6, 8, false),
        (6, 7, true),
    ] {
        let report = decide(n, target);
        let brute = every_graph(n, target)
            .iter()
            .find(|edges| four_cycles_by_subsets(n, edges) == 0)
            .is_some();
        assert_eq!(
            matches!(report.verdict, Verdict::Found(_)),
            expected,
            "n={n} target={target}: the search disagreed with the known extremal value"
        );
        assert_eq!(
            brute, expected,
            "n={n} target={target}: the brute force disagreed"
        );
        assert!(
            matches!(report.verdict, Verdict::None) == !expected,
            "n={n} target={target}: verdict and expectation differ"
        );
    }
}

#[test]
fn a_found_witness_is_four_cycle_free_and_meets_the_target() {
    let report = decide(7, 9);
    let Verdict::Found(edges) = &report.verdict else {
        panic!("9 edges with no four-cycle on 7 vertices exists: ex(7, C4) = 9");
    };
    assert_eq!(edges.len(), 9);
    assert_eq!(
        four_cycles_by_subsets(7, edges),
        0,
        "the witness has a four-cycle"
    );
    assert_eq!(
        four_cycles_by_moment(7, edges),
        0,
        "the two counts disagree on the witness"
    );
}

#[test]
fn a_none_verdict_carries_its_coverage() {
    // Small enough for a test, impossible all the same: ex(6, C4) = 7, so 8 edges cannot be free of C4.
    let report = decide(6, 8);
    assert!(
        matches!(report.verdict, Verdict::None),
        "ex(6, C4) = 7, so 8 edges is impossible"
    );
    assert!(
        report.coverage.labelled,
        "the enumeration is over labellings, and must say so"
    );
    let sentence = report.coverage.sentence();
    assert!(
        sentence.contains("labelled"),
        "the sentence must say which space: {sentence}"
    );
    assert!(
        sentence.contains("6 vertices"),
        "the sentence must name the space: {sentence}"
    );
    assert!(
        report.census.contains_forbidden_copy > 0,
        "the census is empty: every prune must be counted"
    );
    assert!(
        report.census.cannot_reach_target > 0,
        "the census is empty: every prune must be counted"
    );
}

#[test]
fn the_certificate_is_the_one_the_claims_check() {
    // The claims in `search::four_cycles` check the same constants; this re-checks the statements a reader uses.
    assert_eq!(four_cycles_by_subsets(CERTIFICATE_N, &CERTIFICATE), 0);
    let mut closed = CERTIFICATE.to_vec();
    closed.push(CERTIFICATE_CLOSING_EDGE);
    assert_eq!(four_cycles_by_subsets(CERTIFICATE_N, &closed), 1);
    assert_eq!(four_cycles_by_moment(CERTIFICATE_N, &CERTIFICATE), 0);
}
