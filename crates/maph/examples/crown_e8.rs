//! The crown-vs-E8 probe (untracked): the free association "8-sylow ↔
//! octonion" routes through E8 (the octonion integers' symmetry lattice).
//! E8's root system has 240 roots — the crown facet has 240 vertices. E8's
//! signature: each root meets the others at inner products +1 (56 of them),
//! −1 (56), 0 (126), −2 (its antipode). Our rows have norm 8 (eight
//! non-zero slots), not 2 — so the test is the HISTOGRAM SHAPE: one
//! antipode at −8, symmetric ±a counts, the zero mass, the specific
//! counts-per-value pattern. If the shape matches (scaled), the crown
//! facet realizes E8's root geometry and the association graduates; if
//! not, 240 was a coincidence.

use maph::search::integer_rows::dot_int;
use maph::search::pivot_isa::Rows;

fn main() {
    let rows = Rows::of_scenario(2, 4, 2, 4).expect("the scenario certifies");
    let n = rows.count();
    // the crown seed: all 256 vertices except the corner block
    // (fa in 0..4, fb in 12..16) — the grammar's predicted 240-vertex facet
    let verts: Vec<usize> = (0..n)
        .filter(|&v| {
            let fa = v / 16;
            let fb = v % 16;
            !(fa < 4 && fb >= 12)
        })
        .collect();
    assert_eq!(verts.len(), 240, "the grammar's predicted facet size");
    // the norms
    let mut norms = std::collections::BTreeMap::<i128, usize>::new();
    for &v in &verts {
        *norms.entry(dot_int(rows.row(v), rows.row(v))).or_default() += 1;
    }
    println!("the self-norms: {norms:?}");
    // the pairwise dot histogram
    let mut hist = std::collections::BTreeMap::<i128, usize>::new();
    for (i, &vi) in verts.iter().enumerate() {
        for &vj in verts.iter().skip(i + 1) {
            *hist.entry(dot_int(rows.row(vi), rows.row(vj))).or_default() += 1;
        }
    }
    let total: usize = hist.values().sum();
    println!("the pairwise dots over {} pairs:", total);
    for (d, c) in &hist {
        println!("  dot {d:>3}: {c}");
    }
    // per-row uniformity: does every row see the SAME pattern?
    let mut per_row_uniform = true;
    let mut first_pattern: Option<Vec<(i128, usize)>> = None;
    for (ri, &vi) in verts.iter().enumerate() {
        let mut h = std::collections::BTreeMap::<i128, usize>::new();
        for &vj in verts.iter() {
            if vj != vi {
                *h.entry(dot_int(rows.row(vi), rows.row(vj))).or_default() += 1;
            }
        }
        let pattern: Vec<(i128, usize)> = h.iter().map(|(d, c)| (*d, *c)).collect();
        match &first_pattern {
            None => first_pattern = Some(pattern),
            Some(f) => {
                if *f != pattern {
                    per_row_uniform = false;
                    if ri < 5 {
                        println!("row {ri}: pattern differs");
                    }
                }
            }
        }
    }
    println!("per-row uniform: {per_row_uniform}");
    if let Some(f) = first_pattern {
        println!("the per-row pattern: {f:?}");
        println!(
            "(E8 scaled to norm 8 would be: antipode −8 ×1, ±4 ×? pairs, the zero mass, one antipode per row)"
        );
    }
}
