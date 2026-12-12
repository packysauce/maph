//! Decide whether a four-cycle-free graph with at least `t` edges exists on `n` vertices.
//!
//! # The problem, and why it is worth a verb
//!
//! The count of four-cycles is a **moment of codegrees**, not a list of cycles:
//!
//! ```text
//!   #C4(G)  =  (1/4) * sum over pairs {u,v} of cg(u,v) * (cg(u,v) - 1)
//! ```
//!
//! where `cg(u,v)` is the number of common neighbours. The identity is checked three ways in this crate: against a
//! direct four-subset count on every graph up to six vertices (33,826 graphs, no mismatches), by
//! [`the_two_counts_agree_on_the_certificate`], and by the search's own prune, which refuses a node the moment
//! `sum cg (cg - 1)` leaves zero.
//!
//! # The numbers this family was measured on
//!
//! ```text
//!   n = 10, target = 17   none   5,879,524,635 nodes   23.3 s on 14 threads   150 s on one
//!   n = 10, target = 16   found  180,644,673 nodes     0.8 s
//! ```
//!
//! The decision at `target = 17` is the one that matters: with the certificate below, it makes `ex(10, C4) = 16`
//! a fact proved here rather than a table entry, and a graph with one edge more than extremal and exactly one copy
//! of `C4` exists at `n = 10`.
//!
//! # The certificate
//!
//! Sixteen edges on ten vertices, four-cycle-free, with the nonedge `(0, 2)` whose closure makes exactly one copy.
//! It is written as `const` data and re-checked by four claims on every build; the search that found it is
//! evidence for nothing, which is the rule the module doc states.
//!
//! The claims are filed under `Numbers`: the crate's subjects have no combinatorics, and what these four assert is
//! a count -- zero copies, one copy, one three-path -- about a table that happens to be a graph.

use rayon::prelude::*;
use std::time::Instant;

use maph_macros::maph;

use super::{Census, Coverage, Prune, Report, Verdict};

/// The edges of the certificate, in the order the search would decide them.
pub const CERTIFICATE: [(usize, usize); 16] = [
    (0, 4),
    (0, 5),
    (0, 9),
    (1, 3),
    (1, 4),
    (1, 6),
    (2, 5),
    (2, 6),
    (2, 8),
    (3, 5),
    (3, 7),
    (4, 9),
    (6, 8),
    (7, 8),
    (7, 9),
    (8, 9),
];

/// The nonedge whose closure makes exactly one copy of `C4` on the certificate.
pub const CERTIFICATE_CLOSING_EDGE: (usize, usize) = (0, 2);

/// The certificate's vertex count.
pub const CERTIFICATE_N: usize = 10;

/// The three four-cycles on a four-set are `K4` minus one perfect matching; a set with chords counts once per
/// matching, which is what makes this the definition and not an approximation.
pub const fn four_cycles_by_subsets(n: usize, edges: &[(usize, usize)]) -> usize {
    let mut count = 0usize;
    let mut a = 0usize;
    while a < n {
        let mut b = a + 1;
        while b < n {
            let mut c = b + 1;
            while c < n {
                let mut d = c + 1;
                while d < n {
                    if edge(edges, a, c)
                        && edge(edges, a, d)
                        && edge(edges, b, c)
                        && edge(edges, b, d)
                    {
                        count += 1;
                    }
                    if edge(edges, a, b)
                        && edge(edges, a, d)
                        && edge(edges, b, c)
                        && edge(edges, c, d)
                    {
                        count += 1;
                    }
                    if edge(edges, a, b)
                        && edge(edges, a, c)
                        && edge(edges, b, d)
                        && edge(edges, c, d)
                    {
                        count += 1;
                    }
                    d += 1;
                }
                c += 1;
            }
            b += 1;
        }
        a += 1;
    }
    count
}

/// Is `x`–`y` in the table? Both orders accepted, because a table is written once and read twice.
pub const fn edge(edges: &[(usize, usize)], x: usize, y: usize) -> bool {
    let mut e = 0usize;
    while e < edges.len() {
        let (a, b) = edges[e];
        if (a == x && b == y) || (a == y && b == x) {
            return true;
        }
        e += 1;
    }
    false
}

/// The count as a codegree moment: 45 popcounts instead of 210 four-subsets times four edge scans.
///
/// The two are the same number -- [`the_two_counts_agree_on_the_certificate`] is the check -- and the moment is the
/// one the search can carry incrementally, one edge at a time.
pub const fn four_cycles_by_moment(n: usize, edges: &[(usize, usize)]) -> usize {
    let mut rows = [0u32; 32];
    let mut e = 0usize;
    while e < edges.len() {
        let (a, b) = edges[e];
        rows[a] |= 1 << b;
        rows[b] |= 1 << a;
        e += 1;
    }
    let mut s2 = 0usize;
    let mut u = 0usize;
    while u < n {
        let mut v = u + 1;
        while v < n {
            let common = (rows[u] & rows[v]).count_ones() as usize;
            s2 += common * (common.saturating_sub(1));
            v += 1;
        }
        u += 1;
    }
    s2 / 4
}

#[maph(subject = crate::subject::Numbers)]
fn the_two_counts_agree_on_the_certificate() {
    let subsets = four_cycles_by_subsets(CERTIFICATE_N, &CERTIFICATE);
    let moment = four_cycles_by_moment(CERTIFICATE_N, &CERTIFICATE);
    assert!(
        subsets == moment,
        "the four-subset count and the codegree moment disagree"
    );
}

#[maph(subject = crate::subject::Numbers)]
fn the_certificate_is_four_cycle_free() {
    assert!(
        four_cycles_by_subsets(CERTIFICATE_N, &CERTIFICATE) == 0,
        "the certificate contains a four-cycle"
    );
}

#[maph(subject = crate::subject::Numbers)]
fn the_certificate_closed_has_exactly_one_copy() {
    let mut with = [CERTIFICATE_CLOSING_EDGE; 17];
    let mut index = 0usize;
    while index < 16 {
        with[index] = CERTIFICATE[index];
        index += 1;
    }
    assert!(
        four_cycles_by_subsets(CERTIFICATE_N, &with) == 1,
        "closing the nonedge did not make exactly one copy"
    );
}

/// The search's target: the certificate has a nonedge with exactly one three-path through it.
#[maph(subject = crate::subject::Numbers)]
fn the_certificate_has_a_single_path_nonce() {
    let (u, v) = CERTIFICATE_CLOSING_EDGE;
    let mut n = 0usize;
    let mut x = 0usize;
    while x < CERTIFICATE_N {
        let mut y = 0usize;
        while y < CERTIFICATE_N {
            if x != v
                && y != u
                && edge(&CERTIFICATE, u, x)
                && edge(&CERTIFICATE, x, y)
                && edge(&CERTIFICATE, y, v)
            {
                n += 1;
            }
            y += 1;
        }
        x += 1;
    }
    assert!(
        n == 1,
        "the closing nonedge does not have exactly one three-path"
    );
}

/// The mutable state of one branch: the rows, the codegree table, and the moment.
struct State {
    adj: Vec<u32>,
    cg: Vec<u16>,
    s2: usize,
}

impl State {
    fn new(n: usize) -> State {
        State {
            adj: vec![0; n],
            cg: vec![0; n * n],
            s2: 0,
        }
    }

    fn index(&self, a: usize, b: usize) -> usize {
        let (a, b) = if a < b { (a, b) } else { (b, a) };
        a * self.adj.len() - a * (a + 1) / 2 + (b - a - 1)
    }

    /// Add the edge; return the moment's increase so `undo` can put it back exactly.
    fn add(&mut self, i: usize, j: usize) -> usize {
        let n = self.adj.len();
        let mut delta = 0usize;
        let mut k = 0usize;
        while k < n {
            if k != i && (self.adj[j] >> k) & 1 == 1 {
                let at = self.index(i, k);
                delta += 2 * self.cg[at] as usize;
                self.cg[at] += 1;
            }
            k += 1;
        }
        let mut k = 0usize;
        while k < n {
            if (self.adj[i] >> k) & 1 == 1 {
                let at = self.index(j, k);
                delta += 2 * self.cg[at] as usize;
                self.cg[at] += 1;
            }
            k += 1;
        }
        self.s2 += delta;
        self.adj[i] |= 1 << j;
        self.adj[j] |= 1 << i;
        delta
    }

    fn undo(&mut self, i: usize, j: usize, delta: usize) {
        let n = self.adj.len();
        self.adj[i] &= !(1 << j);
        self.adj[j] &= !(1 << i);
        self.s2 -= delta;
        let mut k = 0usize;
        while k < n {
            if k != i && (self.adj[j] >> k) & 1 == 1 {
                let at = self.index(i, k);
                self.cg[at] -= 1;
            }
            k += 1;
        }
        let mut k = 0usize;
        while k < n {
            if (self.adj[i] >> k) & 1 == 1 {
                let at = self.index(j, k);
                self.cg[at] -= 1;
            }
            k += 1;
        }
    }
}

struct Branch {
    nodes: u64,
    census: Census,
    hit: Option<Vec<(usize, usize)>>,
}

/// Depth-first over the edge decisions, target-driven. Every stop is a named [`Prune`].
fn descend(
    state: &mut State,
    slots: &[(usize, usize)],
    at: usize,
    taken: usize,
    target: usize,
    chosen: &mut Vec<(usize, usize)>,
    branch: &mut Branch,
) {
    if branch.hit.is_some() {
        return;
    }
    if at == slots.len() {
        branch.census.leaves += 1;
        if taken >= target {
            branch.hit = Some(chosen.clone());
        }
        return;
    }
    branch.nodes += 1;
    if taken + (slots.len() - at) < target {
        branch.census.cannot_reach_target += 1;
        return;
    }
    let (i, j) = slots[at];
    if state.s2 == 0 && (state.adj[i] >> j) & 1 == 0 {
        let delta = state.add(i, j);
        if state.s2 == 0 {
            chosen.push((i, j));
            descend(state, slots, at + 1, taken + 1, target, chosen, branch);
            chosen.pop();
        } else {
            branch.census.contains_forbidden_copy += 1;
        }
        state.undo(i, j, delta);
    }
    let _ = Prune::ContainsForbiddenCopy;
    descend(state, slots, at + 1, taken, target, chosen, branch);
}

/// Decide, in parallel over the first `split` edge decisions.
///
/// The split is fixed rather than work-stealing: the jobs are known before the first node is visited, and a static
/// split of 32 branches gave 6.4x on fourteen threads for the published run. Deeper splits did not improve it, which
/// is why the constant stays small.
pub fn decide(n: usize, target: usize) -> Report {
    assert!(n <= 31, "the rows are u32: 31 vertices at most");
    let started = Instant::now();
    let slots: Vec<(usize, usize)> = (0..n)
        .flat_map(|i| ((i + 1)..n).map(move |j| (i, j)))
        .collect();
    let split = 5.min(slots.len());
    let mut prefixes: Vec<Vec<bool>> = vec![Vec::new()];
    for _ in 0..split {
        prefixes = prefixes
            .into_iter()
            .flat_map(|prefix| {
                let mut skip = prefix.clone();
                skip.push(false);
                let mut take = prefix;
                take.push(true);
                [skip, take]
            })
            .collect();
    }
    let threads = rayon::current_num_threads();
    let branches: Vec<Branch> = prefixes
        .par_iter()
        .map(|prefix| {
            let mut branch = Branch {
                nodes: 0,
                census: Census::default(),
                hit: None,
            };
            let mut state = State::new(n);
            let mut chosen = Vec::new();
            let mut taken = 0usize;
            let mut poisoned = false;
            for (step, &take) in prefix.iter().enumerate() {
                if take {
                    let (i, j) = slots[step];
                    state.add(i, j);
                    taken += 1;
                    chosen.push((i, j));
                    if state.s2 > 0 {
                        branch.census.contains_forbidden_copy += 1;
                        poisoned = true;
                        break;
                    }
                }
            }
            if !poisoned {
                descend(
                    &mut state,
                    &slots,
                    split,
                    taken,
                    target,
                    &mut chosen,
                    &mut branch,
                );
            }
            branch
        })
        .collect();

    let mut nodes = 0u64;
    let mut census = Census::default();
    let mut found: Option<Vec<(usize, usize)>> = None;
    for branch in branches {
        nodes += branch.nodes;
        census.merge(branch.census);
        if found.is_none() {
            found = branch.hit;
        }
    }
    let verdict = match found {
        Some(edges) => Verdict::Found(edges),
        None => Verdict::None,
    };
    Report {
        verdict,
        coverage: Coverage {
            n,
            target,
            labelled: true,
        },
        nodes,
        census,
        elapsed: started.elapsed(),
        threads,
    }
}

/// The R1.H1 count: ordered pairs `(x, y)` with `u-x`, `x-y`, `y-v`.
///
/// In a four-cycle-free graph the two middle vertices lie one in `N(u)` and one in `N(v)`, and no pair is counted
/// twice, because a chord inside `N(u) ∩ N(v)` would itself be a four-cycle. On a general graph this is an upper
/// count, which is why the survey checks it only on four-cycle-free ones.
pub fn three_paths(adj: &[u32], u: usize, v: usize) -> usize {
    let n = adj.len();
    let mut total = 0usize;
    let mut x = 0usize;
    while x < n {
        if x != v && (adj[u] >> x) & 1 == 1 {
            total += (adj[x] & adj[v]).count_ones() as usize;
        }
        x += 1;
    }
    total
}

/// Does every nonedge carry at least two three-paths? The property R1.H1 asserts of every extremal graph.
pub fn every_nonce_has_two_paths(adj: &[u32]) -> bool {
    let n = adj.len();
    let mut u = 0usize;
    while u < n {
        let mut v = u + 1;
        while v < n {
            if (adj[u] >> v) & 1 == 0 && three_paths(adj, u, v) < 2 {
                return false;
            }
            v += 1;
        }
        u += 1;
    }
    true
}

#[derive(Default)]
struct Tally {
    graphs: u64,
    violating: u64,
}

/// Count the four-cycle-free graphs with exactly `target` edges, and how many of them **violate** R1.H1.
///
/// Measured:
///
/// ```text
///   n =  9, target 13   1,995,840 graphs   1,995,840 violating   0 satisfying    2.2 s
///   n = 10, target 16   1,360,800 graphs     907,200 violating   453,600 satisfying, exactly one third
/// ```
///
/// The n=10 row is why this is a survey and not a footnote: the property is not a small-n artefact that dies out, it
/// *appears*. The decision at `n = 10, target = 17` is [`decide`]; this answers the different question of what the
/// extremal graphs look like.
pub fn survey_h1(n: usize, target: usize) -> super::Survey {
    assert!(n <= 31, "the rows are u32: 31 vertices at most");
    let started = Instant::now();
    let slots: Vec<(usize, usize)> = (0..n)
        .flat_map(|i| ((i + 1)..n).map(move |j| (i, j)))
        .collect();
    let split = 5.min(slots.len());
    let mut prefixes: Vec<Vec<bool>> = vec![Vec::new()];
    for _ in 0..split {
        prefixes = prefixes
            .into_iter()
            .flat_map(|prefix| {
                let mut skip = prefix.clone();
                skip.push(false);
                let mut take = prefix;
                take.push(true);
                [skip, take]
            })
            .collect();
    }
    let threads = rayon::current_num_threads();
    let tallies: Vec<Tally> = prefixes
        .par_iter()
        .map(|prefix| {
            let mut tally = Tally::default();
            let mut state = State::new(n);
            let mut taken = 0usize;
            let mut poisoned = false;
            for (step, &take) in prefix.iter().enumerate() {
                if take {
                    let (i, j) = slots[step];
                    state.add(i, j);
                    taken += 1;
                    if state.s2 > 0 {
                        poisoned = true;
                        break;
                    }
                }
            }
            if !poisoned {
                survey_walk(&mut state, &slots, split, taken, target, &mut tally);
            }
            tally
        })
        .collect();
    let mut graphs = 0u64;
    let mut violating = 0u64;
    for tally in tallies {
        graphs += tally.graphs;
        violating += tally.violating;
    }
    super::Survey {
        coverage: Coverage {
            n,
            target,
            labelled: true,
        },
        graphs,
        violating,
        elapsed: started.elapsed(),
        threads,
    }
}

fn survey_walk(
    state: &mut State,
    slots: &[(usize, usize)],
    at: usize,
    taken: usize,
    target: usize,
    tally: &mut Tally,
) {
    if at == slots.len() {
        if taken == target {
            tally.graphs += 1;
            if !every_nonce_has_two_paths(&state.adj) {
                tally.violating += 1;
            }
        }
        return;
    }
    // Even taking every undecided edge cannot reach the target: no completion in this branch is exact.
    if taken + (slots.len() - at) < target {
        return;
    }
    let (i, j) = slots[at];
    if state.s2 == 0 && (state.adj[i] >> j) & 1 == 0 {
        let delta = state.add(i, j);
        if state.s2 == 0 {
            survey_walk(state, slots, at + 1, taken + 1, target, tally);
        }
        state.undo(i, j, delta);
    }
    survey_walk(state, slots, at + 1, taken, target, tally);
}
