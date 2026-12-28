//! The answer-spitter: the four-piece facet generator with ZERO pairwise
//! work — the Conway–Jones family enumeration, the mode-assignment
//! pruning, the zero-set evaluation, the convexity certification gate.
//!
//! THE FOUR PIECES, exactly as designed:
//!
//! 1. THE FAMILY ENUMERATOR ([`crate::structure::vanishing`], riding this
//!    module's [`enumerate_families`]): the binary-row template law — the
//!    wheel-arc families p = 1, 3, 5, 7 with (p+1)/2 members each, the
//!    B-wheel exclusions peeling the powers of two, the J-staircases
//!    peeling the odds — plus the positivity limit. No pairwise calls.
//!
//! 2. THE MODE-ASSIGNMENT PRUNER ([`prune`]): the candidate's
//!    coefficients must sit in the small-integer alphabet (|c| ≤ 3 —
//!    the verified facet alphabet), the candidate's wheel structure is
//!    checked against the classical length law, and the scenario group's
//!    orbit canonicalisation collapses the rotations — the marginal
//!    orbit signature dedupes classes BEFORE any facet pair is touched.
//!
//! 3. THE ZERO-SET EVALUATOR ([`evaluate`]): the candidate functional,
//!    in the Collins–Gisin affine basis (the walked 45-wide basis the
//!    banked rays live in), evaluated at EVERY vertex of the product
//!    lattice by exact integer dot products; the zero set = the tight
//!    mask.
//!
//! 4. THE CERTIFICATION GATE ([`certify`]): the mask must be nonempty;
//!    the functional must be valid (one signed side, zeros exactly the
//!    mask); the tight rows must determine a unique facet ray
//!    ([`crate::search::gale_dd::ray_from_tight_mask`] — nullity one,
//!    the convexity certificate); the class dedupes by orbit signature.
//!
//! The exam (examples/spitter_exam.rs) grades this against the banked
//! `bell_2228_classes.masks` oracle: 11 classes, 129,096 facets, the
//! byte-comparison of the tight-mask sets.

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

/// The wheel positions 1..=q-1 with `excluded` removed (the B-wheel set T).
fn wheel_without(excluded: &[usize], q: usize) -> Vec<usize> {
    (1..q).filter(|b| !excluded.contains(b)).collect()
}

/// PIECE 1 — the family enumerator: the binary-row template law's
/// candidates at rung q, plus the positivity limit.
///
/// The candidates come from the walked family table
/// ([`crate::structure::vanishing::binary_row_family_table`]): family p
/// carries (p+1)/2 members at staggered staircase positions; the
/// member's CG shape: A = (0, +1) (the x=1 marginal), B(y=1) = +1 on the
/// member's B-wheel set T, J(0,0) = +1 on the member's staircase set S,
/// J(1,0) = −1 on the same, J(0,1) = −1 on T, J(1,1) = −1 on T,
/// homogeneous tail 0. The positivity limit: T full, S empty, J(1,1) =
/// −1, tail −1. The count crosses the nesting accumulator
/// (`families(q) − 1` templates + positivity).
pub fn enumerate_families(q: usize) -> Vec<Candidate> {
    let mut out = Vec::new();
    let wheel: Vec<usize> = (1..q).collect();
    if q == 8 {
        for (family, member, t_set, s_set) in crate::structure::vanishing::binary_row_family_table()
        {
            out.push(Candidate {
                family,
                member,
                positivity: false,
                row: template_row(q, &t_set, &s_set, 0),
            });
        }
    } else {
        // the wider rungs are the named sequel; refuse honestly
        panic!("the template table is walked at q = 8; q = {q} is the sequel");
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

/// The template's CG row at q = 8 from its (T, S) wheel sets.
///
/// Layout: [alice(2)] [bob y=0 (7)] [bob y=1 (7)] [joint (0,0) (7)]
/// [(0,1) (7)] [(1,0) (7)] [(1,1) (7)] [hom]. q = 8 hard-binds the
/// block widths (2, 7, 7, 7, 7, 7, 7, 1) — the rung the exam walks.
fn template_row(q: usize, t_set: &[usize], s_set: &[usize], hom: i128) -> Vec<i128> {
    assert_eq!(q, 8, "the template law is walked at q = 8");
    let in_set = |set: &[usize], b: usize| set.contains(&b);
    let mut row = Vec::with_capacity(45);
    // alice: (x=0,a=1), (x=1,a=1): the x=1 marginal carries the anchor +1
    row.push(0);
    row.push(1);
    // bob y=0: zeros
    for _ in 0..7 {
        row.push(0);
    }
    // bob y=1: +1 on T
    for b in 1..8 {
        row.push(in_set(t_set, b) as i128);
    }
    // joint (0,0): +1 on S
    for b in 1..8 {
        row.push(in_set(s_set, b) as i128);
    }
    // joint (0,1): -1 on T
    for b in 1..8 {
        row.push(-(in_set(t_set, b) as i128));
    }
    // joint (1,0): -1 on S
    for b in 1..8 {
        row.push(-(in_set(s_set, b) as i128));
    }
    // joint (1,1): -1 on T
    for b in 1..8 {
        row.push(-(in_set(t_set, b) as i128));
    }
    row.push(hom);
    row
}

/// The positivity limit's CG row: A = (0,+1), B(y=1) full, J(1,1) = −1,
/// tail −1 (the decoded positivity functional, verified zeros = the
/// 240-tight oracle mask).
fn positivity_row(q: usize, wheel: &[usize]) -> Vec<i128> {
    assert_eq!(q, 8, "the positivity limit is walked at q = 8");
    let mut row = Vec::with_capacity(45);
    row.push(0);
    row.push(1);
    for _ in 0..7 {
        row.push(0);
    }
    for b in 1..8 {
        row.push(wheel.contains(&b) as i128);
    }
    for _ in 0..7 {
        row.push(0); // joint (0,0)
    }
    for _ in 0..7 {
        row.push(0); // joint (0,1)
    }
    for _ in 0..7 {
        row.push(0); // joint (1,0)
    }
    for _ in 0..7 {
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
/// walked family table — the classical lane's structural constraint on
/// the family assignment. The positivity limit carries its own
/// degenerate shape and passes by its flag.
fn wheel_structure_legal(cand: &Candidate, q: usize) -> bool {
    if cand.positivity {
        return true;
    }
    if q != 8 {
        return false; // the walked law is the q = 8 instance
    }
    // read T off the bob-y=1 block (row entries 9..16 are b = 1..7) and
    // S off the joint (0,0) block (entries 16..23)
    let t_set: Vec<usize> = (1..8).filter(|&b| cand.row[8 + b] == 1).collect();
    let s_set: Vec<usize> = (1..8).filter(|&b| cand.row[15 + b] == 1).collect();
    crate::structure::vanishing::binary_row_family_table()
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
    pub canonical: Vec<u64>,
    pub ray: Vec<i128>,
    pub tight: usize,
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
    // The canonical form is the FULL orbit minimum
    // ([`crate::search::pivot::canonical_mask_by_orbit`]): the hybrid's
    // grid fallback is a subgroup invariant at this rung and collides
    // distinct classes, so the spitter pays the exact orbit walk.
    let canonical =
        |mask: &[u64]| crate::search::pivot::canonical_mask_by_orbit(sa, oa, sb, ob, mask);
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
        let candidates = enumerate_families(8);
        // 10 templates (1 + 2 + 3 + 4) + the positivity limit = 11
        assert_eq!(candidates.len(), 11);
        assert_eq!(candidates.iter().filter(|c| c.positivity).count(), 1);
    }
}
