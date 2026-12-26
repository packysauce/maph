//! The characteristic polynomial of a matrix matroid — the wheel the
//! manifest didn't own. Whitney's deletion–contraction, Zaslavsky's
//! evaluation: for a hyperplane arrangement, the number of regions equals
//! χ_A(−1), and the DD's intermediate ray count is the quantity this is
//! candidate to predict.
//!
//! The honest test this module exists for: the q=3 walk's telemetry says
//! the final DD step carries 32 rays. If χ(−1) reproduces the walked
//! counts, the rays graduate from Iterator to ExactSizeIterator in
//! mankind's arithmetic. If it doesn't, the correspondence between DD rays
//! and the arrangement's characteristic polynomial is wrong, and that is
//! also a receipt.
//!
//! The representational lesson this module's first draft paid for: a
//! column span is canonicalized by stacking the spanning vectors as ROWS
//! and RREF-ing that matrix — the row space is the span. RREF-ing the
//! k × |cols| matrix instead canonicalizes the wrong space, and two
//! different spans can collide onto one matrix, which poisons any memo
//! keyed on it. U_{2,3} hides the bug by symmetry; a parallel pair
//! exposes it.
//!
//! Engine: Whitney (1932) deletion–contraction; Zaslavsky (1975).
//! Ours: the exact-arithmetic implementation and the attempted bridge.

use crate::number::Frac;

/// The characteristic polynomial of the matroid on the columns of `eqs`
/// (a k × m integer matrix), as coefficient list: index i holds the
/// coefficient of t^i. Deletion–contraction, memoized on the canonical
/// form of the span of the chosen columns.
pub fn characteristic_polynomial(eqs: &[Vec<i128>]) -> Vec<i128> {
    characteristic_polynomial_stats(eqs).0
}

/// The polynomial plus the recursion's telemetry: (spans seen, memo hits).
pub fn characteristic_polynomial_stats(eqs: &[Vec<i128>]) -> (Vec<i128>, usize, usize) {
    let k = eqs.len();
    let m = eqs.first().map(|r| r.len()).unwrap_or(0);
    if m == 0 {
        return (vec![1], 0, 0);
    }
    let cols: Vec<Vec<Frac>> = (0..m)
        .map(|c| (0..k).map(|i| Frac::new(eqs[i][c].into(), 1)).collect())
        .collect();
    let full = canonical_span(&cols, k);
    let full_rank = full.len();
    let mut cache: std::collections::HashMap<(usize, Vec<Vec<Frac>>), Vec<(usize, i128)>> =
        std::collections::HashMap::new();
    let empty: Vec<Vec<Frac>> = Vec::new();
    let mut stats: ChiStats = (0, 0);
    let poly = chi_rec(&cols, k, m, 0, &empty, full_rank, &mut cache, &mut stats);
    let mut out = vec![0i128; full_rank + 1];
    for (exp, c) in poly {
        if (exp as usize) < out.len() {
            out[exp as usize] += c;
        }
    }
    while out.len() > 1 && *out.last().unwrap() == 0 {
        out.pop();
    }
    (out, stats.0, stats.1)
}

/// Canonical form of a subspace of Q^k given by spanning rows: the exact
/// RREF of the row-stacked matrix, zero rows dropped. Distinct subspaces
/// give distinct canonical forms — this is what makes the memo sound.
/// A zero row (a loop element) drops out and the cancellation that makes
/// χ vanish on loop matroids falls out of the recursion automatically.
fn canonical_span(rows: &[Vec<Frac>], k: usize) -> Vec<Vec<Frac>> {
    let mut a: Vec<Vec<Frac>> = rows.to_vec();
    let n = a.len();
    let mut r = 0;
    for c in 0..k {
        let piv = (r..n).find(|&i| a[i][c] != Frac::zero());
        if let Some(p) = piv {
            a.swap(r, p);
            let pv = a[r][c];
            a[r] = a[r].iter().map(|x| *x / pv).collect();
            for i in 0..n {
                if i != r && a[i][c] != Frac::zero() {
                    let f = a[i][c];
                    for cc in 0..k {
                        a[i][cc] = a[i][cc] - f * a[r][cc];
                    }
                }
            }
            r += 1;
            if r == n {
                break;
            }
        }
    }
    a.truncate(r);
    a
}

/// χ(next, span) = χ(next+1, span) − χ(next+1, span + e_next), with the
/// base case χ(m, span) = t^(R − rank(span)). Memo on (next, canonical
/// form); the form is sound as a key because canonical_span is canonical.
/// Telemetry for the recursion: how many distinct spans were seen and how
/// often the memo paid — the growth curve is the decision data for any
/// smarter keying.
pub type ChiStats = (usize, usize);

fn chi_rec(
    cols: &[Vec<Frac>],
    k: usize,
    m: usize,
    next: usize,
    span: &[Vec<Frac>],
    full_rank: usize,
    cache: &mut std::collections::HashMap<(usize, Vec<Vec<Frac>>), Vec<(usize, i128)>>,
    stats: &mut ChiStats,
) -> Vec<(usize, i128)> {
    if next == m {
        return vec![(full_rank - span.len(), 1)];
    }
    let key = (next, span.to_vec());
    if let Some(hit) = cache.get(&key) {
        stats.1 += 1;
        return hit.clone();
    }
    stats.0 += 1;
    let mut merged: std::collections::BTreeMap<usize, i128> = std::collections::BTreeMap::new();
    for (exp, c) in chi_rec(cols, k, m, next + 1, span, full_rank, cache, stats) {
        *merged.entry(exp).or_insert(0) += c;
    }
    let mut rows = span.to_vec();
    rows.push(cols[next].clone());
    let extended = canonical_span(&rows, k);
    for (exp, c) in chi_rec(cols, k, m, next + 1, &extended, full_rank, cache, stats) {
        *merged.entry(exp).or_insert(0) -= c;
    }
    let res: Vec<(usize, i128)> = merged.into_iter().filter(|(_, c)| *c != 0).collect();
    cache.insert(key, res.clone());
    res
}

/// Zaslavsky's evaluation: the polynomial's value at t = −1.
pub fn chi_at_minus_one(poly: &[i128]) -> i128 {
    poly.iter()
        .enumerate()
        .map(|(i, c)| c * (if i % 2 == 0 { 1 } else { -1 }))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_matroid_matches_known() {
        // U_{2,3}: columns (1,0),(0,1),(1,1) — every pair independent.
        // chi_U23(t) = (t-1)(t-2) = t^2 - 3t + 2.
        let eqs = vec![vec![1, 0, 1], vec![0, 1, 1]];
        let poly = characteristic_polynomial(&eqs);
        assert_eq!(poly, vec![2, -3, 1], "chi_U23 = (t-1)(t-2)");
        assert_eq!(chi_at_minus_one(&poly), 6);
    }

    #[test]
    fn parallel_pair_collapses_like_two_elements() {
        // columns (1,0),(0,1),(1,0): a parallel pair + one independent.
        // The pair acts as one element: chi = t^2 - 2t + 1, same as U_{2,2}.
        // This is the test that caught the row-space collision: span{(1,0)}
        // and span{(0,1)} both row-reduced to [[1]] under the wrong
        // representation, and the memo served one span's answer to the other.
        let eqs = vec![vec![1, 0, 1], vec![0, 1, 0]];
        let poly = characteristic_polynomial(&eqs);
        assert_eq!(poly, vec![1, -2, 1]);
        assert_eq!(chi_at_minus_one(&poly), 4);
    }

    #[test]
    fn loop_element_zeroes_the_polynomial() {
        // a zero column is a loop: chi = 0 by exact cancellation.
        let eqs = vec![vec![1, 0], vec![0, 0]];
        let poly = characteristic_polynomial(&eqs);
        assert_eq!(chi_at_minus_one(&poly), 0);
    }
}
