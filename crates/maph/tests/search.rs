//! The search verb's contract: the verdict agrees with brute force, and the coverage says what it proved.
//!
//! The brute force here is deliberately the slow one -- every graph on `Fin n`, a direct four-subset count -- because
//! a test that re-implements the search's own prune agrees with the search by construction.

use maph::search::Verdict;
use maph::search::four_cycles::{
    CERTIFICATE, CERTIFICATE_CLOSING_EDGE, CERTIFICATE_N, decide, every_nonce_has_two_paths,
    four_cycles_by_moment, four_cycles_by_subsets, survey_h1,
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

#[test]
fn the_survey_counts_what_brute_force_counts() {
    // n = 6, target 7: ex(6, C4) = 7, so these are exactly the extremal graphs.
    let brute: Vec<Vec<(usize, usize)>> = every_graph(6, 7)
        .into_iter()
        .filter(|edges| four_cycles_by_subsets(6, edges) == 0)
        .collect();
    let violating = brute
        .iter()
        .filter(|edges| {
            let mut adj = [0u32; 6];
            for &(a, b) in edges.iter() {
                adj[a] |= 1 << b;
                adj[b] |= 1 << a;
            }
            !every_nonce_has_two_paths(&adj)
        })
        .count();
    let survey = survey_h1(6, 7);
    assert_eq!(
        survey.graphs as usize,
        brute.len(),
        "the survey's count disagrees with brute force"
    );
    assert_eq!(
        survey.violating as usize, violating,
        "the survey's split disagrees with brute force"
    );
    assert_eq!(survey.graphs, 900, "the labelled extremal count at n = 6");
    assert_eq!(
        survey.violating, 900,
        "every extremal graph at n = 6 violates R1.H1"
    );
}

#[test]
fn the_survey_sentence_says_four_cycle_free() {
    let survey = survey_h1(7, 9);
    // The measured row the docstring carries: 6,615 extremal, 6,510 violating, 105 satisfying.
    assert_eq!(survey.graphs, 6_615);
    assert_eq!(survey.violating, 6_510);
    assert_eq!(survey.satisfying(), 105);
    let sentence = survey.sentence();
    assert!(
        sentence.contains("four-cycle-free"),
        "the space is not named: {sentence}"
    );
    assert!(
        sentence.contains("exactly 9 edge(s)"),
        "the target is not named: {sentence}"
    );
}
