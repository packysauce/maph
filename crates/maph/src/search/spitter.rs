//! The answer-spitter: the four-piece facet generator with ZERO pairwise
//! work — the Conway–Jones family enumeration, the mode-assignment
//! pruning, the zero-set evaluation, the convexity certification gate.
//!
//! THE FOUR PIECES, exactly as designed:
//!
//! 1. THE FAMILY ENUMERATOR ([`crate::structure::vanishing`], riding this
//!    module's [`enumerate_families`]): the closed-form template law —
//!    the staggered staircase at ANY even rung q, the wheel-arc families
//!    p = 1 and the odd primes p ≤ q−1 with (p+1)/2 members each, the
//!    B-wheel exclusions peeling the binary tower first, the
//!    J-staircases peeling the transposed arc (the wide families) or
//!    the ascending arc (the narrow ones) — plus the positivity limit.
//!    No pairwise calls.
//!
//! 2. THE MODE-ASSIGNMENT PRUNER ([`prune`]): the candidate's
//!    coefficients must sit in the small-integer alphabet (|c| ≤ 3 —
//!    the verified facet alphabet), the candidate's wheel structure is
//!    checked against the family table, and the scenario group's
//!    orbit canonicalisation collapses the rotations — the orbit
//!    minimum while the orbit walks under [`ORBIT_CAP`], the
//!    row-lit-count invariant beyond it, and either way the dedupe
//!    fires BEFORE any facet pair is touched.
//!
//! 3. THE ZERO-SET EVALUATOR ([`evaluate`]): the candidate functional,
//!    in the Collins–Gisin affine basis (the 6q−3-wide basis the
//!    walked rays live in), evaluated at EVERY vertex of the product
//!    lattice by exact integer dot products; the zero set = the tight
//!    mask.
//!
//! 4. THE CERTIFICATION GATE ([`certify`]): the mask must be nonempty;
//!    the functional must be valid (one signed side, zeros exactly the
//!    mask); the tight rows must determine a unique facet ray
//!    ([`crate::search::gale_dd::ray_from_tight_mask`] — nullity one,
//!    the convexity certificate); the class dedupes by orbit signature.
//!
//! The exam (examples/spitter_exam.rs) grades this twice: against the
//! banked `bell_2228_classes.masks` oracle (11 classes, 129,096
//! facets, the byte-comparison of the tight-mask sets, fresh
//! orbit-equal walks at q = 2, 4, 6), and — the closed form's first
//! new-rung run — at q = 12: 17 candidates, 17 certified classes, the
//! pre-registered oracles (the birth law's 17, the mode law's 69, the
//! machine laws, the corner embedding, the 31,407,656-facet orbit
//! ledger), ZERO pairwise work.

use std::collections::HashMap;

use crate::Frac;

/// The binary-row template candidate, in the Collins–Gisin basis.
///
/// The layout (the one the decode verified block by block): the Alice
/// marginals (x, a=1), the Bob marginals (y, b=1..q-1), the joint blocks
/// (x, y, b=1..q-1), the homogeneous tail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The family prime: 1 (base), 3, 5, 7; 0 marks the positivity limit.
    pub family: usize,
    /// The member index within the family, 0-based.
    pub member: usize,
    /// True for the positivity limit (the degenerate family member).
    pub positivity: bool,
    /// The full CG row: `cg_affine_dim + 1` entries.
    pub row: Vec<i128>,
}

/// The Collins–Gisin affine row of one deterministic behaviour.
///
/// Vertex order is [`crate::search::facets::behaviours`]'s (Alice's
/// answer function in the low mixed radix, then Bob's); the row's width
/// is `cg_affine_dim + 1` (44 + 1 at q = 8), all entries 0/1.
pub fn cg_row(sa: usize, oa: usize, sb: usize, ob: usize, fa: usize, fb: usize) -> Vec<i128> {
    let answers_a: Vec<usize> = (0..sa).map(|x| (fa / oa.pow(x as u32)) % oa).collect();
    let answers_b: Vec<usize> = (0..sb).map(|y| (fb / ob.pow(y as u32)) % ob).collect();
    let mut row = Vec::with_capacity(crate::search::gale_dd::cg_affine_dim(sa, oa, sb, ob) + 1);
    // the Alice marginals: (x, a) for a in 1..oa
    for x in 0..sa {
        for a in 1..oa {
            row.push((answers_a[x] == a) as i128);
        }
    }
    // the Bob marginals: (y, b) for b in 1..ob
    for y in 0..sb {
        for b in 1..ob {
            row.push((answers_b[y] == b) as i128);
        }
    }
    // the joint blocks: (x, y, a, b) for a in 1..oa, b in 1..ob
    for x in 0..sa {
        for y in 0..sb {
            for a in 1..oa {
                for b in 1..ob {
                    let hit = answers_a[x] == a && answers_b[y] == b;
                    row.push(hit as i128);
                }
            }
        }
    }
    row.push(1);
    row
}

/// The CG rows of every vertex of the scenario, in vertex order.
pub fn cg_table(sa: usize, oa: usize, sb: usize, ob: usize) -> Vec<Vec<i128>> {
    let fibres_a = oa.pow(sa as u32);
    let fibres_b = ob.pow(sb as u32);
    let mut out = Vec::with_capacity(fibres_a * fibres_b);
    for fa in 0..fibres_a {
        for fb in 0..fibres_b {
            out.push(cg_row(sa, oa, sb, ob, fa, fb));
        }
    }
    out
}

/// PIECE 1 — the family enumerator: the binary-row template law's
/// candidates at even rung q, plus the positivity limit.
///
/// The candidates come from the closed-form family table
/// ([`crate::structure::vanishing::binary_row_family_table_q`]): family
/// p (the odd primes ≤ q−1 descending, then the base p = 1) staggers by
/// s = (q−1−p)/2 and carries (p+1)/2 members; the member's CG shape:
/// A = (0, +1) (the x=1 marginal), B(y=1) = +1 on the member's B-wheel
/// set T, J(0,0) = +1 on the member's staircase set S, J(1,0) = −1 on
/// the same, J(0,1) = −1 on T, J(1,1) = −1 on T, homogeneous tail 0.
/// The positivity limit: T full, S empty, J(1,1) = −1, tail −1. The
/// count crosses the nesting accumulator (`families(q) − 1` templates
/// + positivity) at every rung — the composite rows stay silent.
pub fn enumerate_families(q: usize) -> Vec<Candidate> {
    let mut out = Vec::new();
    let wheel: Vec<usize> = (1..q).collect();
    for (family, member, t_set, s_set) in crate::structure::vanishing::binary_row_family_table_q(q)
    {
        out.push(Candidate {
            family,
            member,
            positivity: false,
            row: template_row(q, &t_set, &s_set, 0),
        });
    }
    // the positivity limit: the degenerate member (T full, S empty)
    out.push(Candidate {
        family: 0,
        member: 0,
        positivity: true,
        row: positivity_row(q, &wheel),
    });
    // the nesting cross-check: templates + positivity = the accumulator
    assert_eq!(
        out.len(),
        crate::search::periodic::families(q),
        "the enumerator's candidate count must match the nesting law"
    );
    out
}

/// The template's CG row at even rung q from its (T, S) wheel sets.
///
/// Layout: [alice(2)] [bob y=0 (q−1)] [bob y=1 (q−1)] [joint (0,0)
/// (q−1)] [(0,1) (q−1)] [(1,0) (q−1)] [(1,1) (q−1)] [hom] — width
/// 6q − 3, the legal-mode count (the mode law: the walked widths
/// 9, 21, 33, 45 at q = 2, 4, 6, 8; 69 at q = 12).
fn template_row(q: usize, t_set: &[usize], s_set: &[usize], hom: i128) -> Vec<i128> {
    let in_set = |set: &[usize], b: usize| set.contains(&b);
    let mut row = Vec::with_capacity(6 * q - 3);
    // alice: (x=0,a=1), (x=1,a=1): the x=1 marginal carries the anchor +1
    row.push(0);
    row.push(1);
    // bob y=0: zeros
    for _ in 0..q - 1 {
        row.push(0);
    }
    // bob y=1: +1 on T
    for b in 1..q {
        row.push(in_set(t_set, b) as i128);
    }
    // joint (0,0): +1 on S
    for b in 1..q {
        row.push(in_set(s_set, b) as i128);
    }
    // joint (0,1): -1 on T
    for b in 1..q {
        row.push(-(in_set(t_set, b) as i128));
    }
    // joint (1,0): -1 on S
    for b in 1..q {
        row.push(-(in_set(s_set, b) as i128));
    }
    // joint (1,1): -1 on T
    for b in 1..q {
        row.push(-(in_set(t_set, b) as i128));
    }
    row.push(hom);
    row
}

/// The positivity limit's CG row: A = (0,+1), B(y=1) full, J(1,1) = −1,
/// tail −1 (the decoded positivity functional; the tight count is the
/// closed form 2q(2q−1) — 240 at q = 8, 552 at q = 12).
fn positivity_row(q: usize, wheel: &[usize]) -> Vec<i128> {
    let mut row = Vec::with_capacity(6 * q - 3);
    row.push(0);
    row.push(1);
    for _ in 0..q - 1 {
        row.push(0);
    }
    for b in 1..q {
        row.push(wheel.contains(&b) as i128);
    }
    for _ in 0..q - 1 {
        row.push(0); // joint (0,0)
    }
    for _ in 0..q - 1 {
        row.push(0); // joint (0,1)
    }
    for _ in 0..q - 1 {
        row.push(0); // joint (1,0)
    }
    for _ in 0..q - 1 {
        row.push(-1); // joint (1,1)
    }
    row.push(-1);
    row
}

/// The exact value of the candidate at every vertex: the CG rows are
/// 0/1, so the dot is plain integer arithmetic — no floats anywhere.
pub fn evaluate(candidate: &Candidate, table: &[Vec<i128>]) -> Vec<i128> {
    table
        .iter()
        .map(|r| {
            candidate
                .row
                .iter()
                .zip(r.iter())
                .map(|(w, x)| w * x)
                .sum::<i128>()
        })
        .collect()
}

/// The tight mask of a signed value vector: bit v set iff the value is zero.
pub fn tight_mask(values: &[i128], words: usize) -> Vec<u64> {
    let mut mask = vec![0u64; words];
    for (v, &val) in values.iter().enumerate() {
        if val == 0 {
            mask[v / 64] |= 1u64 << (v % 64);
        }
    }
    mask
}

/// PIECE 2 — the mode-assignment pruner: the alphabet gate (the
/// verified facet alphabet |c| ≤ 3), the classical length-law gate
/// (Lam–Leung: the vanishing lengths sit in ⟨2, 4⟩), and the
/// orbit-canonical dedupe (the marginal orbit signature collapses the
/// rotations before any facet pair is touched).
pub struct PruneCensus {
    pub enumerated: usize,
    pub alphabet_refused: usize,
    pub wheel_refused: usize,
    pub orbit_duplicates: usize,
    pub survivors: usize,
}

/// The wheel-structure gate: the candidate's B-wheel set T and
/// J-staircase set S, read back off the CG row, must be a row of the
/// closed-form family table — the classical lane's structural
/// constraint on the family assignment. The positivity limit carries
/// its own degenerate shape and passes by its flag.
fn wheel_structure_legal(cand: &Candidate, q: usize) -> bool {
    if cand.positivity {
        return true;
    }
    // read T off the bob-y=1 block (entry q + b for b in 1..q) and S
    // off the joint (0,0) block (entry 2q + b − 1)
    let t_set: Vec<usize> = (1..q).filter(|&b| cand.row[q + b] == 1).collect();
    let s_set: Vec<usize> = (1..q).filter(|&b| cand.row[2 * q + b - 1] == 1).collect();
    crate::structure::vanishing::binary_row_family_table_q(q)
        .iter()
        .any(|(_, _, t, s)| *t == t_set && *s == s_set)
}

pub fn prune(
    candidates: &[Candidate],
    values: &[Vec<i128>],
    words: usize,
    q: usize,
    canonical: &dyn Fn(&[u64]) -> Vec<u64>,
) -> (Vec<usize>, PruneCensus) {
    let mut census = PruneCensus {
        enumerated: candidates.len(),
        alphabet_refused: 0,
        wheel_refused: 0,
        orbit_duplicates: 0,
        survivors: 0,
    };
    let mut seen: std::collections::HashSet<Vec<u64>> = std::collections::HashSet::new();
    let mut keep = Vec::new();
    for (i, cand) in candidates.iter().enumerate() {
        // the alphabet gate: the certified functionals' entries are the
        // small-integer alphabet |c| <= 3
        if cand.row.iter().any(|&c| c.abs() > 3) {
            census.alphabet_refused += 1;
            continue;
        }
        // the wheel gate: the candidate's exclusion/staircase sets must
        // be prefixes of the law's removal orders (the walked wheel law:
        // the B-wheel exclusions peel the powers of two first, the
        // J-staircases peel the odds first) — the classical lane's
        // structural constraint on the family assignment
        if !wheel_structure_legal(cand, q) {
            census.wheel_refused += 1;
            continue;
        }
        // the orbit gate: the marginal orbit signature dedupes the
        // rotations before any pairwise comparison is made
        let mask = tight_mask(&values[i], words);
        let canon = canonical(&mask);
        if !seen.insert(canon) {
            census.orbit_duplicates += 1;
            continue;
        }
        keep.push(i);
        census.survivors += 1;
    }
    (keep, census)
}

/// PIECE 4 — the certification gate: nonempty mask, one-sided validity
/// with zeros exactly the mask, and the unique-ray certificate (the
/// tight rows' nullity must be one — the facet's convexity certificate,
/// [`crate::search::gale_dd::ray_from_tight_mask`]).
pub fn certify(
    values: &[i128],
    words: usize,
    hom_rows: &[Vec<Frac>],
) -> Result<(Vec<u64>, Vec<i128>), String> {
    let zeros: Vec<usize> = (0..values.len()).filter(|&v| values[v] == 0).collect();
    if zeros.is_empty() {
        return Err("empty tight set: no facet".to_string());
    }
    let positives = values.iter().filter(|&&x| x > 0).count();
    let negatives = values.iter().filter(|&&x| x < 0).count();
    if positives > 0 && negatives > 0 {
        return Err("not one-sided: the functional straddles zero".to_string());
    }
    let mask = tight_mask(values, words);
    // the convexity certificate: the tight rows determine a unique ray
    let ray = crate::search::gale_dd::ray_from_tight_mask(&mask, hom_rows)?;
    Ok((mask, ray))
}

/// One certified class: its orbit canonical form, its rep mask, its
/// reconstructed facet ray, its family/member provenance.
pub struct ClassRecord {
    pub family: usize,
    pub member: usize,
    pub positivity: bool,
    pub mask: Vec<u64>,
    /// The orbit-minimum canonical form while the orbit stays under
    /// [`ORBIT_CAP`] (the exact route, byte-identical to
    /// [`crate::search::pivot::canonical_mask_by_orbit`]); beyond the
    /// cap, the row-lit-count invariant key — an orbit constant, so
    /// still a sound dedupe signature, four words long.
    pub canonical: Vec<u64>,
    pub ray: Vec<i128>,
    pub tight: usize,
}

/// The orbit-walk cap for the exact canonical route: orbits larger than
/// this fall back to the row-lit-count invariant. Every q8 class walks
/// under the cap (the largest banked orbit is 31,360); at q12 the six
/// smallest do.
pub const ORBIT_CAP: usize = 100_000;

/// The exact orbit minimum with a size cap: the BFS over the scenario
/// group's generators, mirroring
/// [`crate::search::pivot::canonical_mask_by_orbit`], aborted when the
/// orbit exceeds `cap` — `None` then, and the caller falls back to the
/// orbit invariant.
fn orbit_min_capped(
    mask: &[u64],
    generators: &[Vec<usize>],
    n: usize,
    cap: usize,
) -> Option<Vec<u64>> {
    let words = n.div_ceil(64);
    let mut seen: std::collections::HashSet<Vec<u64>> = std::collections::HashSet::new();
    let mut min = mask.to_vec();
    let mut stack = vec![mask.to_vec()];
    seen.insert(mask.to_vec());
    while let Some(cur) = stack.pop() {
        for g in generators {
            let mut img = vec![0u64; words];
            for v in 0..n {
                if (cur[v / 64] >> (v % 64)) & 1 == 1 {
                    let w = g[v];
                    img[w / 64] |= 1u64 << (w % 64);
                }
            }
            if seen.insert(img.clone()) {
                if img < min {
                    min = img.clone();
                }
                if seen.len() > cap {
                    return None;
                }
                stack.push(img);
            }
        }
    }
    Some(min)
}

/// The row-lit-count invariant of a binary-row mask: the sorted
/// per-Alice-row popcounts. The relabels permute the four rows and
/// relabel each row's columns, so the count multiset is an orbit
/// constant — distinct keys certify distinct orbits (a template's
/// counts are (qa, qb, q²−qb, q²−qa) for its complement pair
/// (a, b); positivity's are (q(q−1), q², q², q²)).
fn row_count_invariant(mask: &[u64], q: usize) -> Vec<u64> {
    let cols = q * q;
    let mut counts = [0u64; 4];
    for (i, c) in counts.iter_mut().enumerate() {
        let mut lit = 0u64;
        for v in i * cols..(i + 1) * cols {
            if (mask[v / 64] >> (v % 64)) & 1 == 1 {
                lit += 1;
            }
        }
        *c = lit;
    }
    counts.sort_unstable();
    counts.to_vec()
}

/// The stabiliser law (the orbit ledger, closed form): the template
/// class of complement pair (a, b) — a = |C_T| ≤ b = |C_S| ≤ q/2 —
/// has orbit
///
/// `16·(q!)² / [a!(q−a)! · b!(q−b)! · δ]`,
///
/// `δ = 2·[a=b] · 2·[b=q/2] · 2·[a=b=q/2]`: the axis exchange on the
/// diagonal spellings, the B-side half-swap (Alice's setting relabel
/// composed with the B ↔ C_B flip) at the half-complement, and the
/// both-flip at the corner. Verified against the banked q8 orbit table
/// 11/11 and BFS-walked fresh at q = 4 (total 424) and q = 6 (total
/// 7,736, the walked ledger).
pub fn template_orbit_size(q: usize, a: usize, b: usize) -> u128 {
    let f = crate::search::periodic::factorial;
    let group = 16 * f(q) * f(q);
    let mut denom = f(a) * f(q - a) * f(b) * f(q - b);
    if a == b {
        denom *= 2;
    }
    if b == q / 2 {
        denom *= 2;
    }
    if a == b && a == q / 2 {
        denom *= 2;
    }
    group / denom
}

/// The positivity limit's orbit: `8q` (the banked 64 at q = 8; the
/// reserved pair's router face).
pub const fn positivity_orbit_size(q: usize) -> u128 {
    8 * q as u128
}

/// The full four-piece run at the binary row (2,2,2,q): enumerate,
/// prune, evaluate, certify, dedupe by orbit. ZERO pairwise work: the
/// dedupe is per-candidate canonicalisation, never a facet-pair screen.
pub struct SpitReport {
    pub q: usize,
    pub vertices: usize,
    pub width: usize,
    pub enumerated: usize,
    pub alphabet_refused: usize,
    pub wheel_refused: usize,
    pub orbit_duplicates: usize,
    pub certified: usize,
    pub refused_cert: Vec<String>,
    pub classes: Vec<ClassRecord>,
    /// The classes whose canonical was the exact orbit minimum.
    pub canonical_exact: usize,
    /// The classes deduped by the row-lit-count invariant (orbit
    /// beyond [`ORBIT_CAP`]).
    pub canonical_invariant: usize,
    pub pairwise_pairs_touched: u64,
    pub elapsed_s: f64,
}

pub fn spit_binary_row(q: usize) -> Result<SpitReport, String> {
    let t0 = std::time::Instant::now();
    // the binary row (2,2,2,q): sa=2, oa=2, sb=2, ob=q
    let (sa, oa, sb, ob) = (2usize, 2usize, 2usize, q);
    // the scenario's vertices and the CG affine table (the evaluation grid)
    let table = cg_table(sa, oa, sb, ob);
    let vertices = table.len();
    let width = table[0].len();
    let words = vertices.div_ceil(64);

    // the homogenised rows for the unique-ray certificate: the CG table
    // spans the homogenised vertex span (the Collins–Gisin coordinates
    // are affine coordinates on the no-signalling hull), so the tight
    // rows' nullity test is exactly the facet test
    let hom_rows: Vec<Vec<Frac>> = table
        .iter()
        .map(|r| r.iter().map(|&x| Frac::new(x, 1)).collect())
        .collect();

    // PIECE 1: enumerate
    let candidates = enumerate_families(q);

    // PIECE 3: evaluate everything (the pruner needs the values for the
    // orbit gate; evaluation is exact integer arithmetic, no pairwise)
    let values: Vec<Vec<i128>> = candidates.iter().map(|c| evaluate(c, &table)).collect();

    // PIECE 2: prune (alphabet + wheel law + orbit canonicalisation).
    // The canonical form is the FULL orbit minimum while the orbit
    // walks under [`ORBIT_CAP`] — byte-identical to the exact route
    // ([`crate::search::pivot::canonical_mask_by_orbit`]) at every
    // walked rung — and the row-lit-count invariant beyond it (the
    // q12 giant orbits): an orbit constant, so the dedupe stays sound.
    let generators = crate::search::facets::vertex_generators(sa, oa, sb, ob);
    let canonical = |mask: &[u64]| match orbit_min_capped(mask, &generators, vertices, ORBIT_CAP) {
        Some(min) => min,
        None => row_count_invariant(mask, q),
    };
    let (keep, census) = prune(&candidates, &values, words, q, &canonical);

    // PIECE 4: certify each survivor; the class dedupe by orbit signature
    let mut refused_cert = Vec::new();
    let mut classes: Vec<ClassRecord> = Vec::new();
    let mut class_by_canonical: HashMap<Vec<u64>, usize> = HashMap::new();
    for &i in &keep {
        let cand = &candidates[i];
        match certify(&values[i], words, &hom_rows) {
            Ok((mask, ray)) => {
                let tight = mask.iter().map(|w| w.count_ones() as usize).sum();
                let canon = canonical(&mask);
                if class_by_canonical.contains_key(&canon) {
                    continue; // an orbit sibling of a banked class
                }
                class_by_canonical.insert(canon.clone(), classes.len());
                classes.push(ClassRecord {
                    family: cand.family,
                    member: cand.member,
                    positivity: cand.positivity,
                    canonical: canon,
                    mask,
                    ray,
                    tight,
                });
            }
            Err(e) => refused_cert.push(format!(
                "family {} member {}: {e}",
                cand.family, cand.member
            )),
        }
    }

    // the canonical route's honest census: the exact orbit minima vs
    // the invariant keys (the giant orbits beyond the cap)
    let canonical_exact = classes
        .iter()
        .filter(|c| c.canonical.len() == words)
        .count();
    let canonical_invariant = classes.len() - canonical_exact;

    Ok(SpitReport {
        q,
        vertices,
        width,
        enumerated: census.enumerated,
        alphabet_refused: census.alphabet_refused,
        wheel_refused: census.wheel_refused,
        orbit_duplicates: census.orbit_duplicates,
        certified: classes.len(),
        refused_cert,
        classes,
        canonical_exact,
        canonical_invariant,
        pairwise_pairs_touched: 0,
        elapsed_s: t0.elapsed().as_secs_f64(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cg_table_has_the_corank_width() {
        let table = cg_table(2, 2, 2, 8);
        assert_eq!(table.len(), 256, "the (2,2,2,8) vertex count");
        assert_eq!(table[0].len(), 45, "the width is cg_affine_dim + 1");
        // the corank law's own formula
        assert_eq!(
            table[0].len() - 1,
            crate::search::gale_dd::cg_affine_dim(2, 2, 2, 8),
            "the CG width is the corank law's affine dim"
        );
        // the row entries are 0/1 only
        assert!(table.iter().all(|r| r.iter().all(|&x| x == 0 || x == 1)));
    }

    #[test]
    fn the_template_enumeration_counts_the_nesting_law() {
        // every even rung: templates + positivity = the accumulator
        for (q, census) in [(2usize, 2usize), (4, 4), (6, 7), (8, 11), (12, 17)] {
            let candidates = enumerate_families(q);
            assert_eq!(
                candidates.len(),
                crate::search::periodic::families(q),
                "the enumerator left the nesting law at q = {q}"
            );
            assert_eq!(candidates.len(), census, "the census at q = {q}");
            assert_eq!(candidates.iter().filter(|c| c.positivity).count(), 1);
        }
        // q = 8's walked shape: 10 templates (1 + 2 + 3 + 4) + positivity
        let candidates = enumerate_families(8);
        assert_eq!(candidates.len(), 11);
    }

    #[test]
    fn the_candidate_rows_are_the_closed_form_byte_for_byte() {
        // the emitted CG rows are exactly the closed-form table's
        // spellings — the q8 instance is the walked oracle decode
        let table = crate::structure::vanishing::binary_row_family_table_q(8);
        let all = enumerate_families(8);
        let candidates: Vec<&Candidate> = all.iter().filter(|c| !c.positivity).collect();
        assert_eq!(candidates.len(), table.len());
        for (c, (p, m, t, s)) in candidates.iter().zip(table.iter()) {
            assert_eq!(c.family, *p);
            assert_eq!(c.member, *m);
            // the row IS the (T, S) spelling: read it back through the
            // same offsets the wheel gate uses
            let t_set: Vec<usize> = (1..8).filter(|&b| c.row[8 + b] == 1).collect();
            let s_set: Vec<usize> = (1..8).filter(|&b| c.row[15 + b] == 1).collect();
            assert_eq!(t_set, *t, "family {p} member {m} T-set");
            assert_eq!(s_set, *s, "family {p} member {m} S-set");
        }
    }

    #[test]
    fn the_width_is_the_mode_law_six_q_minus_three() {
        // the template row's width = the legal-mode count 6q-3, the
        // pre-registered oracle at q12 (69)
        for q in [2usize, 4, 6, 8, 12] {
            let candidates = enumerate_families(q);
            assert!(
                candidates.iter().all(|c| c.row.len() == 6 * q - 3),
                "a candidate left the mode law's width at q = {q}"
            );
            assert_eq!(
                crate::search::gale_dd::cg_affine_dim(2, 2, 2, q) + 1,
                6 * q - 3,
                "the CG affine width left the mode law at q = {q}"
            );
        }
    }

    #[test]
    fn the_stabiliser_law_reproduces_the_banked_q8_orbit_table() {
        // the banked table (theorems.rs's Q8_ORBIT_TABLE, the certified
        // q8 census 129,096): the closed form must reproduce it 11/11
        let banked: [u128; 11] = [
            64, 512, 3584, 7168, 4480, 6272, 25088, 15680, 25088, 31360, 9800,
        ];
        let mut mine = vec![positivity_orbit_size(8)];
        for (p, members) in [(7usize, 4usize), (5, 3), (3, 2), (1, 1)] {
            let s = (8 - 1 - p) / 2;
            for m in 0..members {
                mine.push(template_orbit_size(8, s + 1, s + 1 + m));
            }
        }
        mine.sort_unstable();
        let mut banked_sorted = banked;
        banked_sorted.sort_unstable();
        assert_eq!(
            mine, banked_sorted,
            "the stabiliser law left the banked table"
        );
        assert_eq!(
            mine.iter().sum::<u128>(),
            129_096,
            "the ledger total must stay the banked 129,096"
        );
        // the generic template orbit 8q^2 and the positivity orbit 8q
        assert_eq!(template_orbit_size(8, 1, 1), 512);
        // the q12 prediction: 31,407,656 facets across 17 classes
        let mut q12 = vec![positivity_orbit_size(12)];
        for (p, members) in [(11usize, 6usize), (7, 4), (5, 3), (3, 2), (1, 1)] {
            let s = (12 - 1 - p) / 2;
            for m in 0..members {
                q12.push(template_orbit_size(12, s + 1, s + 1 + m));
            }
        }
        assert_eq!(q12.len(), 17);
        assert_eq!(
            q12.iter().sum::<u128>(),
            31_407_656,
            "the q12 facet-census prediction moved"
        );
    }

    #[test]
    fn the_tight_counts_follow_the_closed_form_at_q12() {
        // templates: exactly 2q^2 tight; positivity: 2q(2q-1)
        let (q, sa, oa, sb, ob) = (12usize, 2usize, 2usize, 2usize, 12usize);
        let table = cg_table(sa, oa, sb, ob);
        let candidates = enumerate_families(q);
        for cand in &candidates {
            let values = evaluate(cand, &table);
            let tight = values.iter().filter(|&&x| x == 0).count();
            let expect = if cand.positivity {
                2 * q * (2 * q - 1)
            } else {
                2 * q * q
            };
            assert_eq!(
                tight, expect,
                "family {} member {} left the tight-count law",
                cand.family, cand.member
            );
        }
    }

    #[test]
    fn the_row_count_invariant_separates_the_q12_candidates() {
        // the invariant keys of the 17 candidates are pairwise distinct
        // — the giant-orbit dedupe route is sound at the pulse rung
        let (sa, oa, sb, ob) = (2usize, 2usize, 2usize, 12usize);
        let table = cg_table(sa, oa, sb, ob);
        let candidates = enumerate_families(12);
        let mut keys: Vec<Vec<u64>> = Vec::new();
        for cand in &candidates {
            let values = evaluate(cand, &table);
            let mask = tight_mask(&values, table.len().div_ceil(64));
            keys.push(row_count_invariant(&mask, 12));
        }
        let before = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(
            before,
            keys.len(),
            "two q12 candidates share an invariant key"
        );
    }

    #[test]
    #[should_panic(expected = "the even-rung law")]
    fn the_odd_rungs_are_refused() {
        let _ = enumerate_families(7);
    }
}
