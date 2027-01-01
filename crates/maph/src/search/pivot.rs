//! Facets by **gift wrapping**: walk the facet graph across ridges instead of intersecting half-spaces one row
//! at a time.
//!
//! Why: the double description in [`crate::search::facets`] keeps every extreme ray of every intermediate cone,
//! and the state grows by a factor of about 1.105 per row (measured: `FACETS_TRACE` on the 48-dimensional target
//! gives 122,331 rays at row 161 of 256, 246 s for that row). The wall is the *intermediate* state; the answer
//! is only the facet classes. Here the state is the current facet's tight vertex set plus a queue, so memory is
//! the answer and not the intermediates.
//!
//! # The moves
//!
//! A facet of the polytope is its **tight vertex set** `T` (the vertices on it), with the rows `(x_i, 1)` of
//! `T` having rank `D - 1` in `D = d + 1` homogenised coordinates. Its **ridges** are the facets of the facet
//! polytope `conv(T)` -- a double description on the facet's own vertices, which is a small problem for the
//! small rungs. Across a ridge `R` (rank `D - 2`) the two facets sharing it are the two extreme rays of the
//! 2-dimensional cone `{y : a_r . y = 0 for r in R} cap C`; both are found by testing the boundary directions
//! `(q_j, -p_j)` of the two-dimensional system `p_j alpha + q_j beta >= 0` for feasibility. That is an O(n · D)
//! step, not an LP.

use crate::Frac;
use crate::search::facets::{
    GridGroup, affine_coordinates, behaviours, canonical_mask_grid_slice, canonical_mask_slice,
    extreme_rays, extreme_rays_capped, grid_group, orbit_of_mask, rank, tight_mask,
    vertex_generators,
};
use std::collections::{HashMap, HashSet, VecDeque};

fn dot(a: &[Frac], b: &[Frac]) -> Frac {
    let mut total = Frac::zero();
    for (x, y) in a.iter().zip(b.iter()) {
        total = total.add(&x.mul(y));
    }
    total
}

fn to_frac(v: &[i128]) -> Vec<Frac> {
    v.iter().map(|x| Frac::new(*x, 1)).collect()
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    if a < 0 {
        a = -a;
    }
    if b < 0 {
        b = -b;
    }
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Scale a rational vector to a primitive integer vector, keeping its direction (sign included).
fn primitive(v: &[Frac]) -> Vec<i128> {
    let mut common = 1i128;
    for x in v {
        common = common / gcd(common, x.denominator()) * x.denominator();
    }
    let mut ints: Vec<i128> = v
        .iter()
        .map(|x| x.numerator() * (common / x.denominator()))
        .collect();
    let mut g = 0i128;
    for x in &ints {
        g = gcd(g, *x);
    }
    if g > 1 {
        for x in &mut ints {
            *x /= g;
        }
    }
    ints
}

/// Reduced row echelon form over the rationals, with the pivot columns.
fn reduce(rows: &[Vec<Frac>], dim: usize) -> (Vec<Vec<Frac>>, Vec<usize>) {
    let mut m: Vec<Vec<Frac>> = rows.to_vec();
    let mut pivots: Vec<usize> = Vec::new();
    let mut r = 0usize;
    for column in 0..dim {
        let mut found = None;
        for (row_index, row) in m.iter().enumerate().skip(r) {
            if !row[column].is_zero() {
                found = Some(row_index);
                break;
            }
        }
        let Some(p) = found else { continue };
        m.swap(r, p);
        let value = m[r][column];
        for cell in &mut m[r] {
            *cell = cell.div(&value);
        }
        let top: Vec<Frac> = m[r].clone();
        for (row_index, row) in m.iter_mut().enumerate() {
            if row_index != r && !row[column].is_zero() {
                let factor = row[column];
                for (cell, lead) in row.iter_mut().zip(top.iter()) {
                    *cell = cell.sub(&lead.mul(&factor));
                }
            }
        }
        pivots.push(column);
        r += 1;
        if r == m.len() {
            break;
        }
    }
    (m, pivots)
}

/// A basis of the null space of `rows`, one vector per free column.
fn null_basis(rows: &[Vec<Frac>], dim: usize) -> Vec<Vec<Frac>> {
    let (reduced, pivots) = reduce(rows, dim);
    let mut out: Vec<Vec<Frac>> = Vec::new();
    for free in 0..dim {
        if pivots.contains(&free) {
            continue;
        }
        let mut v = vec![Frac::zero(); dim];
        v[free] = Frac::one();
        for (i, p) in pivots.iter().enumerate() {
            v[*p] = reduced[i][free].neg();
        }
        out.push(v);
    }
    out
}

/// Which rows are tight (vanish) at the ray.
fn tight_of(y: &[Frac], rows: &[Vec<Frac>]) -> Vec<usize> {
    (0..rows.len())
        .filter(|i| dot(&rows[*i], y).is_zero())
        .collect()
}

/// The ridges of the facet whose tight vertices are `tight`: the facets of `conv(tight)`, each given as the
/// subset of `tight` lying on it.
fn ridges(tight: &[usize], vertices: &[Vec<i128>]) -> Vec<Vec<usize>> {
    ridges_with_retry(tight, vertices, None, 1).expect("no cap means no attempt is abandoned")
}

/// The action of a permutation of the rows on the dual rays: the linear map taking `y` to the `y'` with
/// `y' . a_{perm[j]} = y . a_j` for every row `j`.
///
/// A facet's symmetry group acts by permuting its rows (the tight vertices). Keeping a double description's
/// rays as orbit representatives means carrying the whole permutation group along, and on the rays a row
/// permutation acts *contragrediently*: the rays live in the dual space, so this is a linear map, not a
/// permutation of the ray's entries.
pub fn ray_action(rows: &[Vec<Frac>], perm: &[usize]) -> Vec<Vec<Frac>> {
    let dim = rows[0].len();
    let mut chosen: Vec<usize> = Vec::new();
    let mut span: Vec<Vec<Frac>> = Vec::new();
    for (j, _) in rows.iter().enumerate() {
        let image = rows[perm[j]].clone();
        let mut candidate = span.clone();
        candidate.push(image.clone());
        if rank(&candidate) > span.len() {
            span.push(image);
            chosen.push(j);
            if span.len() == dim {
                break;
            }
        }
    }
    assert_eq!(chosen.len(), dim, "the rows do not span their space");
    // B has the images a_{perm[j_k]} as rows and C has a_{j_k}. The condition y' . a_{perm[j_k]} = y . a_{j_k}
    // reads B y' = C y as column vectors, so y' = B^{-1} C y.
    let b: Vec<Vec<Frac>> = chosen.iter().map(|j| rows[perm[*j]].clone()).collect();
    let c: Vec<Vec<Frac>> = chosen.iter().map(|j| rows[*j].clone()).collect();
    let inverse = inverse_matrix(&b);
    let mut m = vec![vec![Frac::zero(); dim]; dim];
    for (r, row) in m.iter_mut().enumerate() {
        for (cidx, cell) in row.iter_mut().enumerate() {
            let mut total = Frac::zero();
            for k in 0..dim {
                total = total.add(&inverse[r][k].mul(&c[k][cidx]));
            }
            *cell = total;
        }
    }
    m
}

/// The action of a row permutation on a list of integer rays (already primitive): each ray is mapped
/// through [`ray_action`] and brought back to a primitive integer vector.
///
/// This is the piece an orbit-wise double description needs to carry rays as K-orbit representatives:
/// the linear map on the dual space, applied to integer ray coordinates, then canonicalised.
pub fn ray_action_on_rays(
    rows: &[Vec<Frac>],
    perm: &[usize],
    rays: &[Vec<i128>],
) -> Vec<Vec<i128>> {
    let m = ray_action(rows, perm);
    let dim = m.len();
    rays.iter()
        .map(|ray| {
            let z: Vec<Frac> = (0..dim)
                .map(|r| {
                    let mut total = Frac::zero();
                    for (c, cell) in m[r].iter().enumerate() {
                        if *cell != Frac::zero() && ray[c] != 0 {
                            total = total.add(&cell.mul(&Frac::new(ray[c], 1)));
                        }
                    }
                    total
                })
                .collect();
            primitive(&z)
        })
        .collect()
}

/// The cleared-denominator integer matrix of [`ray_action`], widened to `Wide<W>`; applying it to a
/// primitive ray and re-primitive-ing gives the same projective ray as `ray_action_on_rays`.
pub fn ray_action_matrix_wide<const DIM: usize, const W: usize>(
    rows: &[Vec<Frac>],
    perm: &[usize],
) -> [[crate::search::wide::Wide<W>; DIM]; DIM] {
    use crate::search::wide::Wide;
    let m = ray_action(rows, perm);
    assert_eq!(m.len(), DIM, "ray_action dimension mismatch");
    let mut scale: i128 = 1;
    for r in 0..DIM {
        for c in 0..DIM {
            let d = m[r][c].denominator();
            let mut a = scale;
            let mut b = d;
            while b != 0 {
                let t = a % b;
                a = b;
                b = t;
            }
            scale = (scale / a) * d;
        }
    }
    let mut out = [[Wide::<W>::zero(); DIM]; DIM];
    for r in 0..DIM {
        for c in 0..DIM {
            let cell = m[r][c];
            let v = cell.numerator() * (scale / cell.denominator());
            out[r][c] = Wide::<W>::from_i128(v);
        }
    }
    out
}

/// Generators of the subgroup of the group generated by `generators` that fixes `point`.
///
/// Schreier's lemma over the orbit traversal: with a transversal `t_beta` taking `point` to `beta`,
/// every `t_{g beta}^{-1} g t_beta` fixes `point` and these generate the point stabiliser.
pub fn stabiliser_of_point(generators: &[Vec<usize>], point: usize, n: usize) -> Vec<Vec<usize>> {
    let identity: Vec<usize> = (0..n).collect();
    let compose = |p: &[usize], q: &[usize]| -> Vec<usize> { (0..n).map(|i| p[q[i]]).collect() };
    let inverse = |p: &[usize]| -> Vec<usize> {
        let mut r = vec![0usize; n];
        for (i, &v) in p.iter().enumerate() {
            r[v] = i;
        }
        r
    };
    let mut transversal: std::collections::HashMap<usize, Vec<usize>> =
        std::collections::HashMap::new();
    transversal.insert(point, identity.clone());
    let mut queue = std::collections::VecDeque::new();
    queue.push_back(point);
    while let Some(beta) = queue.pop_front() {
        let t_beta = transversal[&beta].clone();
        for g in generators.iter() {
            let gamma = g[beta];
            if !transversal.contains_key(&gamma) {
                transversal.insert(gamma, compose(g, &t_beta));
                queue.push_back(gamma);
            }
        }
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    for (&beta, t_beta) in transversal.iter() {
        for g in generators.iter() {
            let gamma = g[beta];
            let t_gamma = &transversal[&gamma];
            let s = compose(&inverse(t_gamma), &compose(g, t_beta));
            if s != identity && !out.contains(&s) {
                out.push(s);
            }
        }
    }
    out
}

/// A recursive block decomposition of a row set under a group: fix a point in each orbit, restrict to
/// its point stabiliser, and recurse on what is left. Returns the leaf blocks (each either a singleton
/// or a block added whole) in processing order, with the block sizes at each level flattened.
///
/// This is the schedule an orbit-block DD walks: the current stabiliser stays fixed while whole
/// sub-blocks are added, so the ray state can be compressed after every finished block.
pub fn orbit_block_plan(generators: &[Vec<usize>], rows: &[usize], n: usize) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    fn orbits_of(gens: &[Vec<usize>], rows: &[usize]) -> Vec<Vec<usize>> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for &start in rows.iter() {
            if seen.contains(&start) {
                continue;
            }
            let mut stack = vec![start];
            seen.insert(start);
            let mut block = Vec::new();
            while let Some(x) = stack.pop() {
                block.push(x);
                for g in gens.iter() {
                    let y = g[x];
                    if rows.contains(&y) && seen.insert(y) {
                        stack.push(y);
                    }
                }
            }
            block.sort_unstable();
            out.push(block);
        }
        out
    }
    fn walk(gens: &[Vec<usize>], rows: &[usize], n: usize, out: &mut Vec<Vec<usize>>) {
        if rows.is_empty() {
            return;
        }
        if gens.is_empty() || rows.len() == 1 {
            for b in orbits_of(gens, rows) {
                if b.len() == 1 {
                    out.push(b);
                } else {
                    // fixed subgroup leaves the block as one orbit; add it whole
                    out.push(b);
                }
            }
            return;
        }
        for block in orbits_of(gens, rows) {
            if block.len() == 1 || gens.is_empty() {
                out.push(block);
                continue;
            }
            let r0 = block[0];
            out.push(vec![r0]);
            let rest: Vec<usize> = block[1..].to_vec();
            if !rest.is_empty() {
                let h = stabiliser_of_point(gens, r0, n);
                walk(&h, &rest, n, out);
            }
        }
    }
    walk(generators, rows, n, &mut out);
    out
}

/// Compress an integer ray list that is invariant under the group generated by `generators` into one
/// representative per orbit, with each orbit's size and the orbit index of every input ray.
///
/// The action is [`ray_action_on_rays`] (contragredient on the dual). Every image must already be in
/// `rays`; a missing image is a bug in the caller's group or invariant set and is reported by returning
/// `None`, so a symmetry claim can never silently collapse an orbit.
pub fn orbit_reduce_rays(
    rows: &[Vec<Frac>],
    generators: &[Vec<usize>],
    rays: &[Vec<i128>],
) -> Option<(Vec<Vec<i128>>, Vec<usize>, Vec<usize>)> {
    use std::collections::HashMap;
    let index_of: HashMap<&[i128], usize> = rays
        .iter()
        .enumerate()
        .map(|(i, r)| (r.as_slice(), i))
        .collect();
    let images: Vec<Vec<i128>> = generators
        .iter()
        .flat_map(|g| ray_action_on_rays(rows, g, rays).into_iter())
        .collect();
    let stride = rays.len();
    let mut orbit_of = vec![usize::MAX; rays.len()];
    let mut reps: Vec<Vec<i128>> = Vec::new();
    let mut sizes: Vec<usize> = Vec::new();
    for start in 0..rays.len() {
        if orbit_of[start] != usize::MAX {
            continue;
        }
        let id = reps.len();
        let mut stack = vec![start];
        orbit_of[start] = id;
        let mut count = 0usize;
        while let Some(k) = stack.pop() {
            count += 1;
            for (gi, _) in generators.iter().enumerate() {
                let image = &images[gi * stride + k];
                let j = *index_of.get(image.as_slice())?;
                if orbit_of[j] == usize::MAX {
                    orbit_of[j] = id;
                    stack.push(j);
                }
            }
        }
        reps.push(rays[start].clone());
        sizes.push(count);
    }
    Some((reps, sizes, orbit_of))
}

/// The inverse of a square matrix over the rationals, by Gauss-Jordan.
fn inverse_matrix(a: &[Vec<Frac>]) -> Vec<Vec<Frac>> {
    let dim = a.len();
    let mut m: Vec<Vec<Frac>> = a
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let mut r = row.clone();
            r.extend((0..dim).map(|j| if i == j { Frac::one() } else { Frac::zero() }));
            r
        })
        .collect();
    for c in 0..dim {
        let pivot = (c..dim)
            .find(|r| !m[*r][c].is_zero())
            .expect("singular matrix");
        m.swap(c, pivot);
        let value = m[c][c];
        for cell in &mut m[c] {
            *cell = cell.div(&value);
        }
        let top: Vec<Frac> = m[c].clone();
        for (r, row) in m.iter_mut().enumerate() {
            if r != c && !row[c].is_zero() {
                let factor = row[c];
                for (cell, lead) in row.iter_mut().zip(top.iter()) {
                    *cell = cell.sub(&factor.mul(lead));
                }
            }
        }
    }
    m.into_iter().map(|row| row[dim..].to_vec()).collect()
}

/// The ridges of the facet on `tight`, in the order those vertices are given; `None` if a sweep's
/// intermediate ray list passes `cap` (only when a cap is set).
fn ridges_attempt(
    tight: &[usize],
    vertices: &[Vec<i128>],
    cap: Option<usize>,
) -> Option<Vec<Vec<usize>>> {
    let points: Vec<Vec<i128>> = tight.iter().map(|i| vertices[*i].clone()).collect();
    let (coordinates, _dim) = affine_coordinates(&points);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let rays = match cap {
        Some(cap) => extreme_rays_capped(&rows, cap)?,
        None => extreme_rays(&rows),
    };
    let mut out: Vec<Vec<usize>> = Vec::new();
    for ray in &rays {
        let y = to_frac(ray);
        let ridge: Vec<usize> = tight_of(&y, &rows).iter().map(|j| tight[*j]).collect();
        out.push(ridge);
    }
    Some(out)
}

/// The ridges, retried in shuffled row orders until an attempt stays under `cap` rays.
///
/// The ridge list is the facet's own, so an attempt whose intermediate ray list is blowing up can be
/// thrown away and the same rows presented again in another order. (The wall at (2,4,2,4) is exactly that:
/// the seed facet's ridge double description passes a million rays at row 196 of 240.)
pub fn ridges_with_retry(
    tight: &[usize],
    vertices: &[Vec<i128>],
    cap: Option<usize>,
    attempts: u64,
) -> Option<Vec<Vec<usize>>> {
    ridges_with_retry_in_group(tight, vertices, cap, attempts, &[], 0)
}

/// The orbits of the group generated by `generators` (a stabiliser of the tight set) on the tight rows.
fn row_orbits(tight: &[usize], generators: &[Vec<usize>], n: usize) -> Vec<Vec<usize>> {
    let mask = mask_of(tight, n);
    // the orbit of the mask is the whole stabiliser: a facet's stabiliser is a few hundred or thousand
    // strong, so the enumeration has to be allowed to run past the 4000 the dedupe cap uses
    let Some(stab) = stabiliser_generators(&mask, generators, n, 500_000) else {
        return Vec::new();
    };
    let mut seen: HashSet<usize> = HashSet::new();
    let mut out: Vec<Vec<usize>> = Vec::new();
    for &start in tight {
        if seen.contains(&start) {
            continue;
        }
        let mut orbit = vec![start];
        seen.insert(start);
        let mut head = 0usize;
        while head < orbit.len() {
            let v = orbit[head];
            head += 1;
            for g in &stab {
                let w = g[v];
                if !seen.contains(&w) {
                    seen.insert(w);
                    orbit.push(w);
                }
            }
        }
        out.push(orbit);
    }
    out
}

/// Generators of the facet stabiliser in G, as permutations of the vertices (order `outcomes_a^settings_a *
/// outcomes_b^settings_b`). `None` when the G-orbit of the facet exceeds the traversal limit.
pub fn stabiliser_generators_of(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    mask: &[u64],
) -> Option<Vec<Vec<usize>>> {
    let n = outcomes_a.pow(settings_a as u32) * outcomes_b.pow(settings_b as u32);
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    stabiliser_generators(mask, &generators, n, 500_000)
}

/// The orbits of a facet's tight rows under the facet's own stabiliser (the row orbits the orbit-wise DD
/// would process as blocks). One Vec per orbit of vertices, each sorted.
pub fn tight_row_orbits(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    mask: &[u64],
) -> Vec<Vec<usize>> {
    let n = outcomes_a.pow(settings_a as u32) * outcomes_b.pow(settings_b as u32);
    let tight: Vec<usize> = (0..n)
        .filter(|i| (mask[i / 64] >> (i % 64)) & 1 == 1)
        .collect();
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let mut orbits = row_orbits(&tight, &generators, n);
    for o in orbits.iter_mut() {
        o.sort();
    }
    orbits.sort();
    orbits
}

/// The same as [`ridges_with_retry`], with the group that stabilises the tight set, so one of the attempts
/// can be orbit blocked: the rows of one orbit of the stabiliser, then the next. The rays of a cone are
/// invariant under the stabiliser of the rows that made it, so that order is the one that keeps the
/// intermediate table symmetric at the end of every orbit.
pub fn ridges_with_retry_in_group(
    tight: &[usize],
    vertices: &[Vec<i128>],
    cap: Option<usize>,
    attempts: u64,
    generators: &[Vec<usize>],
    n: usize,
) -> Option<Vec<Vec<usize>>> {
    let traced = std::env::var("PIVOT_TRACE").is_ok();
    let weight = |v: usize| vertices[v].iter().filter(|x| **x != 0).count();
    let orbits: Vec<Vec<usize>> = if generators.is_empty() || n == 0 {
        Vec::new()
    } else {
        row_orbits(tight, generators, n)
    };
    if traced && !orbits.is_empty() {
        let mut sizes: Vec<usize> = orbits.iter().map(|o| o.len()).collect();
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        println!("ridges: orbit blocked rows, orbit sizes {sizes:?}");
    }
    let mut order: Vec<usize> = tight.to_vec();
    for attempt in 0..attempts.max(1) {
        // The structured orders come before the shuffles: they are the ones that have ever been good.
        match attempt {
            0 => {}
            1 => order.reverse(),
            2 => order.sort_by_key(|v| (weight(*v), *v)),
            3 => order.sort_by_key(|v| (std::cmp::Reverse(weight(*v)), std::cmp::Reverse(*v))),
            4 if !orbits.is_empty() => {
                let mut blocks = orbits.clone();
                blocks.sort_by_key(|b| std::cmp::Reverse(b.len()));
                order = blocks.concat();
            }
            seed => {
                let mut state = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                for i in (1..order.len()).rev() {
                    state = state
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    let j = (state >> 33) as usize % (i + 1);
                    order.swap(i, j);
                }
            }
        }
        let label = match attempt {
            0 => "natural",
            1 => "reversed",
            2 => "weight asc",
            3 => "weight desc",
            4 if !orbits.is_empty() => "orbit blocked",
            _ => "shuffle",
        };
        let start = std::time::Instant::now();
        match ridges_attempt(&order, vertices, cap) {
            Some(ridges) => {
                if traced {
                    println!(
                        "ridges: attempt {attempt} ({label}) gave {} ridges in {:.1}s",
                        ridges.len(),
                        start.elapsed().as_secs_f64()
                    );
                }
                return Some(ridges);
            }
            None => {
                if traced {
                    println!(
                        "ridges: attempt {attempt} ({label}) abandoned at the cap in {:.1}s",
                        start.elapsed().as_secs_f64()
                    );
                }
            }
        }
    }
    None
}

/// The facet across a ridge: the extreme ray of `{y : a_r . y = 0 for r in ridge} cap C` that is not `current`.
pub(crate) fn neighbour(
    ridge: &[usize],
    rows: &[Vec<Frac>],
    current: &[i128],
    dim: usize,
) -> Vec<i128> {
    let subset: Vec<Vec<Frac>> = ridge.iter().map(|&i| rows[i].clone()).collect();
    let basis = null_basis(&subset, dim);
    assert!(
        basis.len() == 2,
        "a ridge's rows should leave a 2-dimensional null space, got {} (rank {})",
        basis.len(),
        dim - basis.len()
    );
    let (u, v) = (&basis[0], &basis[1]);
    // row . u and row . v are the same for every candidate: compute them once, not once per (candidate, row) pair
    let pu: Vec<Frac> = rows.iter().map(|row| dot(row, u)).collect();
    let qv: Vec<Frac> = rows.iter().map(|row| dot(row, v)).collect();
    let mut candidates: Vec<Vec<i128>> = Vec::new();
    for j in 0..rows.len() {
        let p = &pu[j];
        let q = &qv[j];
        if p.is_zero() && q.is_zero() {
            continue;
        }
        for sign in [1i128, -1i128] {
            let alpha = q.mul(&Frac::new(sign, 1));
            let beta = p.mul(&Frac::new(-sign, 1));
            let mut feasible = true;
            for i in 0..rows.len() {
                if pu[i].mul(&alpha).add(&qv[i].mul(&beta)).numerator() < 0 {
                    feasible = false;
                    break;
                }
            }
            if feasible {
                let y: Vec<Frac> = (0..dim)
                    .map(|k| u[k].mul(&alpha).add(&v[k].mul(&beta)))
                    .collect();
                let ray = primitive(&y);
                if ray != current {
                    candidates.push(ray);
                }
            }
        }
    }
    assert!(
        !candidates.is_empty(),
        "a ridge produced no second facet besides the current one"
    );
    candidates[0].clone()
}

/// The facets of the local polytope of the scenario by gift wrapping from the positivity facet
/// `p(0, 0 | 0, 0) >= 0`, whose tight vertices are the behaviours that put probability zero there.
pub fn gift_wrap(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Vec<Vec<i128>> {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let (coordinates, dim) = affine_coordinates(&vertices);
    let d = dim + 1; // homogenised
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();

    let fibres_b = outcomes_b.pow(settings_b as u32);
    let tight_seed: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();
    let seed_rows: Vec<Vec<Frac>> = tight_seed.iter().map(|i| rows[*i].clone()).collect();
    let seed_nullity = null_basis(&seed_rows, d);
    assert!(
        seed_nullity.len() == 1,
        "the positivity tight set should leave a 1-dimensional null space, got {}",
        seed_nullity.len()
    );
    let mut seed = primitive(&seed_nullity[0]);
    // orient: a facet ray is non-negative on every row
    if rows
        .iter()
        .any(|row| dot(row, &to_frac(&seed)).numerator() < 0)
    {
        seed = seed.iter().map(|x| -x).collect();
    }

    let mut seen: HashSet<Vec<i128>> = HashSet::new();
    let mut queue: VecDeque<Vec<i128>> = VecDeque::new();
    let mut out: Vec<Vec<i128>> = Vec::new();
    seen.insert(seed.clone());
    queue.push_back(seed);
    while let Some(ray) = queue.pop_front() {
        out.push(ray.clone());
        let y = to_frac(&ray);
        let tight = tight_of(&y, &rows);
        for ridge in ridges(&tight, &vertices) {
            let next = neighbour(&ridge, &rows, &ray, d);
            if seen.insert(next.clone()) {
                queue.push_back(next);
            }
        }
    }
    out
}

/// The orbit sizes of the classes the walk finds: the number of facets related to each representative.
pub fn class_walk_orbit_sizes(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Vec<usize> {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let (coordinates, _) = affine_coordinates(&vertices);
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let faces = gift_wrap_classes(settings_a, outcomes_a, settings_b, outcomes_b);
    let mut sizes: Vec<usize> = faces
        .iter()
        .map(|ray| orbit_of_mask(&tight_mask(ray, &coordinates), &generators, n).len())
        .collect();
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    sizes
}
/// The mask of a vertex set.
fn mask_of(indices: &[usize], n: usize) -> Vec<u64> {
    let mut mask = vec![0u64; n.div_ceil(64)];
    for &i in indices {
        mask[i / 64] |= 1u64 << (i % 64);
    }
    mask
}

/// Generators of the stabiliser of a vertex set, by Schreier's lemma over the orbit traversal.
///
/// The traversal walks the orbit of the set, carrying for each visited mask one group element that reaches it
/// (`g_m` with `g_m M = m`). For every visited mask and every generator `s`, `g_{s m}^{-1} s g_m` fixes `M`;
/// those elements generate the stabiliser. `None` when the orbit is larger than `limit`, so that a big class
/// skips the deduction instead of paying for it.
fn mask_hash_words(mask: &[u64]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &w in mask {
        h ^= w;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn apply_perm_to_mask(mask: &[u64], perm: &[usize], n: usize, out: &mut [u64]) {
    for x in out.iter_mut() {
        *x = 0;
    }
    for i in 0..n {
        if (mask[i / 64] >> (i % 64)) & 1 == 1 {
            let image = perm[i];
            out[image / 64] |= 1u64 << (image % 64);
        }
    }
}

/// Generators of the subgroup fixing `mask`, as Schreier generators of the orbit walk.
pub(crate) fn stabiliser_generators(
    mask: &[u64],
    generators: &[Vec<usize>],
    n: usize,
    limit: usize,
) -> Option<Vec<Vec<usize>>> {
    let words = (n + 63) / 64;
    let mut masks: Vec<u64> = vec![0u64; words];
    masks[..words].copy_from_slice(&mask[..words]);
    let mut perms: Vec<usize> = (0..n).collect();
    let mut count = 1usize;
    const TABLE: usize = 1 << 20;
    let mut table = vec![0u32; TABLE];
    let mut slot = (mask_hash_words(&masks[0..words]) as usize) & (TABLE - 1);
    table[slot] = 1;
    let mut image = vec![0u64; words];
    let mut head = 0usize;
    while head < count {
        if count > limit {
            return None;
        }
        let mbase = head * words;
        let pbase = head * n;
        for s in generators {
            apply_perm_to_mask(&masks[mbase..mbase + words], s, n, &mut image);
            let mut slot = (mask_hash_words(&image) as usize) & (TABLE - 1);
            let mut probes = 0usize;
            let found = loop {
                if probes >= TABLE {
                    return None;
                }
                let entry = table[slot];
                if entry == 0 {
                    break None;
                }
                let j = (entry - 1) as usize;
                if masks[j * words..(j + 1) * words] == image[..] {
                    break Some(j);
                }
                slot = (slot + 1) & (TABLE - 1);
                probes += 1;
            };
            if found.is_none() {
                let idx = count;
                if idx >= (u32::MAX as usize) {
                    return None;
                }
                masks.extend_from_slice(&image);
                for i in 0..n {
                    perms.push(s[perms[pbase + i]]);
                }
                table[slot] = (idx + 1) as u32;
                count += 1;
            }
        }
        head += 1;
    }

    let mut inverse = vec![0usize; count * n];
    for j in 0..count {
        for i in 0..n {
            inverse[j * n + perms[j * n + i]] = i;
        }
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut seen: HashSet<Vec<usize>> = HashSet::new();
    let mut hbuf = vec![0usize; n];
    for i in 0..count {
        for s in generators {
            apply_perm_to_mask(&masks[i * words..(i + 1) * words], s, n, &mut image);
            let mut slot = (mask_hash_words(&image) as usize) & (TABLE - 1);
            let j = loop {
                let entry = table[slot];
                let j = (entry - 1) as usize;
                if masks[j * words..(j + 1) * words] == image[..] {
                    break j;
                }
                slot = (slot + 1) & (TABLE - 1);
            };
            for k in 0..n {
                hbuf[k] = inverse[j * n + s[perms[i * n + k]]];
            }
            if hbuf.iter().enumerate().any(|(k, &v)| k != v) {
                let h = hbuf.clone();
                if seen.insert(h.clone()) {
                    out.push(h);
                }
            }
        }
    }
    Some(out)
}

/// One ridge per orbit of the ridges under the facet's stabiliser.
///
/// A stabiliser element carries the facet to itself, so it carries a ridge to a ridge and the facet across a
/// ridge to the facet across the image: ridges in one orbit have neighbours in one class. One swing per orbit.
fn ridge_orbits(ridges: Vec<Vec<usize>>, stabilisers: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let image = |r: &[usize], g: &[usize]| -> Vec<usize> {
        let mut v: Vec<usize> = r.iter().map(|&i| g[i]).collect();
        v.sort_unstable();
        v
    };
    let mut remaining: HashSet<Vec<usize>> = ridges
        .into_iter()
        .map(|mut r| {
            r.sort_unstable();
            r
        })
        .collect();
    let mut reps: Vec<Vec<usize>> = Vec::new();
    while let Some(start) = remaining.iter().next().cloned() {
        remaining.remove(&start);
        reps.push(start.clone());
        let mut stack = vec![start];
        while let Some(current) = stack.pop() {
            for g in stabilisers {
                let next = image(&current, g);
                if remaining.remove(&next) {
                    stack.push(next);
                }
            }
        }
    }
    reps
}

/// The facet classes of `conv(points)` under the group generated by `generators` (permutations of the point
/// indices), starting from the facet whose tight vertices are `seed_tight`.
///
/// This is the same class walk as [`gift_wrap_classes`], on a polytope given as a vertex list instead of as a
/// Bell scenario. The ridges are enumerated by the double description on the facet's own vertices: at the
/// rungs measured one ridge's facets take 20-30 ms, which is what lets the parent level walk over classes.
fn facet_classes_of(
    points: &[Vec<i128>],
    generators: &[Vec<usize>],
    seed_tight: &[usize],
) -> Vec<Vec<usize>> {
    let n = points.len();
    let (coordinates, dim) = affine_coordinates(points);
    let d = dim + 1;
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    // Canonical form under the group, cached for every member of every orbit already enumerated: the walk asks
    // for the canonical form of a neighbour's mask far more often than once per orbit.
    let mut cache: HashMap<Vec<u64>, Vec<u64>> = HashMap::new();
    let class_of = |ray: &[i128], cache: &mut HashMap<Vec<u64>, Vec<u64>>| -> Vec<u64> {
        let mask = tight_mask(ray, &coordinates);
        if let Some(hit) = cache.get(&mask) {
            return hit.clone();
        }
        let orbit = orbit_of_mask(&mask, generators, n);
        let canonical = orbit[0].clone();
        for member in orbit {
            cache.insert(member, canonical.clone());
        }
        canonical
    };
    let seed_rows: Vec<Vec<Frac>> = seed_tight.iter().map(|i| rows[*i].clone()).collect();
    let seed_nullity = null_basis(&seed_rows, d);
    assert!(
        seed_nullity.len() == 1,
        "a seed facet should leave a 1-dimensional null space, got {}",
        seed_nullity.len()
    );
    let mut seed = primitive(&seed_nullity[0]);
    if rows
        .iter()
        .any(|row| dot(row, &to_frac(&seed)).numerator() < 0)
    {
        seed = seed.iter().map(|x| -x).collect();
    }
    let mut seen: HashSet<Vec<u64>> = HashSet::new();
    let mut queue: VecDeque<Vec<i128>> = VecDeque::new();
    let mut out: Vec<Vec<usize>> = Vec::new();
    seen.insert(class_of(&seed, &mut cache));
    queue.push_back(seed);
    while let Some(ray) = queue.pop_front() {
        let y = to_frac(&ray);
        let tight = tight_of(&y, &rows);
        out.push(tight.clone());
        let all_ridges = ridges(&tight, points);
        let swings = match stabiliser_generators(&mask_of(&tight, n), generators, n, 4000) {
            Some(stab) => ridge_orbits(all_ridges, &stab),
            None => all_ridges,
        };
        for ridge in swings {
            let next = neighbour(&ridge, &rows, &ray, d);
            let key = class_of(&next, &mut cache);
            if seen.insert(key) {
                queue.push_back(next);
            }
        }
    }
    out
}

/// The seed facet's ridges by the level-1 class walk: the facet's own polytope `conv(tight)`, its stabiliser
/// `K = stab_G(F)` (Schreier generators from the mask orbit), and one adjacent positivity facet as the seed
/// ridge. `None` when the stabiliser orbit exceeds the cap or when no positivity facet is adjacent.
fn ridges_by_walk(
    vertices: &[Vec<i128>],
    tight: &[usize],
    generators: &[Vec<usize>],
    n: usize,
) -> Option<Vec<Vec<usize>>> {
    let stab = stabiliser_generators(&mask_of(tight, n), generators, n, 4000)?;
    let mut pos = vec![usize::MAX; n];
    for (local, &global) in tight.iter().enumerate() {
        pos[global] = local;
    }
    let mut k_local: Vec<Vec<usize>> = Vec::new();
    for g in &stab {
        let h: Vec<usize> = tight.iter().map(|&v| pos[g[v]]).collect();
        if !k_local.contains(&h) {
            k_local.push(h);
        }
    }
    if std::env::var("PIVOT_TRACE").is_ok() {
        println!("level-1: |K generators| = {}", k_local.len());
    }
    let points: Vec<Vec<i128>> = tight.iter().map(|&v| vertices[v].clone()).collect();
    let search_start = std::time::Instant::now();
    let (_, dim_q) = affine_coordinates(&points);
    let mut seed_local: Option<Vec<usize>> = None;
    let mut tried = 0usize;
    for c in 0..points[0].len() {
        let sub: Vec<usize> = (0..points.len()).filter(|&i| points[i][c] == 0).collect();
        if sub.len() < 2 {
            continue;
        }
        let sub_points: Vec<Vec<i128>> = sub.iter().map(|&i| points[i].clone()).collect();
        let (_, d_sub) = affine_coordinates(&sub_points);
        tried += 1;
        if d_sub + 1 == dim_q {
            seed_local = Some(sub);
            break;
        }
    }
    if std::env::var("PIVOT_TRACE").is_ok() {
        println!(
            "level-1 seed: {tried} cells tried in {:.2}s (dim Q {dim_q})",
            search_start.elapsed().as_secs_f64()
        );
    }
    let seed_local = seed_local?;
    let classes = facet_classes_of(&points, &k_local, &seed_local);
    Some(
        classes
            .into_iter()
            .map(|loc| loc.iter().map(|&i| tight[i]).collect())
            .collect(),
    )
}

/// The facets **up to symmetry**: walk class representatives only.
///
/// Every facet is a swing away -- but the swings out of one facet are permuted by the stabiliser of that facet,
/// and the facets of a class are images of one another, so the ridges of a representative reach every class that
/// any facet of the class can reach. Walking representatives does `#classes` facets with `#ridges` swings each
/// instead of `#facets`.
pub fn gift_wrap_classes(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Vec<Vec<i128>> {
    let seed = positivity_seed(settings_a, outcomes_a, settings_b, outcomes_b);
    class_walk_from(settings_a, outcomes_a, settings_b, outcomes_b, seed)
}

/// The ray of the positivity facet: zero on the behaviours where somebody answers `(0, 0)` to `(0, 0)` and
/// non-negative on the rest.
pub(crate) fn positivity_seed(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Vec<i128> {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let (coordinates, dim) = affine_coordinates(&vertices);
    let d = dim + 1;
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let tight_seed: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();
    let seed_rows: Vec<Vec<Frac>> = tight_seed.iter().map(|i| rows[*i].clone()).collect();
    let seed_nullity = null_basis(&seed_rows, d);
    assert!(
        seed_nullity.len() == 1,
        "the positivity tight set should leave a 1-dimensional null space, got {}",
        seed_nullity.len()
    );
    let mut seed = primitive(&seed_nullity[0]);
    if rows
        .iter()
        .any(|row| dot(row, &to_frac(&seed)).numerator() < 0)
    {
        seed = seed.iter().map(|x| -x).collect();
    }
    seed
}

/// The canonical form of a vertex mask under the scenario's group, by walking the orbit.
pub fn canonical_mask_by_orbit(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    mask: &[u64],
) -> Vec<u64> {
    let n = behaviours(settings_a, outcomes_a, settings_b, outcomes_b).len();
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    orbit_of_mask(mask, &generators, n)[0].clone()
}

/// The canonical form of a vertex mask under the scenario's group, computed on the Alice-by-Bob grid;
/// `None` when the scenario is not one the direct form handles.
pub fn canonical_mask_by_grid(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    mask: &[u64],
) -> Option<Vec<u64>> {
    let group = grid_group(settings_a, outcomes_a, settings_b, outcomes_b)?;
    Some(canonical_mask_grid_slice(mask, &group))
}

/// The canonical form by whichever route is cheaper: the orbit walk while it stays under 20,000 elements,
/// the grid group beyond that.
pub fn canonical_mask_hybrid(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    mask: &[u64],
) -> Vec<u64> {
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let group = grid_group(settings_a, outcomes_a, settings_b, outcomes_b);
    canonical_mask_slice(mask, &generators, group.as_ref(), 20_000)
}

/// Precomputed canonicaliser for one scenario: the generator list and grid group are built once
/// and reused for every mask (the free `canonical_mask_hybrid` rebuilt both on every call).
pub struct Canonicaliser {
    generators: Vec<Vec<usize>>,
    group: Option<GridGroup>,
}

impl Canonicaliser {
    pub fn new(settings_a: usize, outcomes_a: usize, settings_b: usize, outcomes_b: usize) -> Self {
        Self {
            generators: vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b),
            group: grid_group(settings_a, outcomes_a, settings_b, outcomes_b),
        }
    }

    pub fn mask(&self, mask: &[u64]) -> Vec<u64> {
        canonical_mask_slice(mask, &self.generators, self.group.as_ref(), 20_000)
    }
}

/// A checkpoint of the class walk: the classes done, the rays still queued, and the canonical keys seen.
///
/// The walk's state between classes is only those three things — a double description's intermediates do not
/// outlive the class that made them — so a walk killed by a time cap or a reboot can continue from the last
/// class it finished. `PIVOT_CHECKPOINT=<path>` turns it on: the file is written after every class and read
/// back at the start if it exists.
fn save_checkpoint(
    path: &str,
    scenario: &str,
    out: &[Vec<i128>],
    queue: &VecDeque<Vec<i128>>,
    seen: &HashSet<Vec<u64>>,
) {
    let ray_line = |ray: &[i128]| {
        format!(
            "{}\n",
            ray.iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        )
    };
    let mut text = String::from("maph class walk checkpoint v1\n");
    text.push_str(&format!("scenario {scenario}\n"));
    text.push_str(&format!("out {}\n", out.len()));
    for ray in out {
        text.push_str(&ray_line(ray));
    }
    text.push_str(&format!("queue {}\n", queue.len()));
    for ray in queue {
        text.push_str(&ray_line(ray));
    }
    text.push_str(&format!("seen {}\n", seen.len()));
    for mask in seen {
        text.push_str(&format!(
            "{}\n",
            mask.iter()
                .map(|w| format!("{w:x}"))
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    let temporary = format!("{path}.tmp");
    if std::fs::write(&temporary, text).is_ok() {
        let _ = std::fs::rename(&temporary, path);
    }
}

fn load_checkpoint(
    path: &str,
    scenario: &str,
) -> Option<(Vec<Vec<i128>>, VecDeque<Vec<i128>>, HashSet<Vec<u64>>)> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut lines = text.lines();
    if !lines.next()?.starts_with("maph class walk checkpoint") {
        return None;
    }
    if lines.next()? != format!("scenario {scenario}") {
        // a checkpoint from another scenario is not this walk's state
        return None;
    }
    let mut out: Vec<Vec<i128>> = Vec::new();
    let mut queue: VecDeque<Vec<i128>> = VecDeque::new();
    let mut seen: HashSet<Vec<u64>> = HashSet::new();
    while let Some(line) = lines.next() {
        let mut parts = line.split_whitespace();
        let tag = parts.next()?.to_string();
        let count: usize = parts.next()?.parse().ok()?;
        for _ in 0..count {
            let row = lines.next()?;
            match tag.as_str() {
                "out" => out.push(
                    row.split_whitespace()
                        .map(|x| x.parse::<i128>().ok())
                        .collect::<Option<Vec<_>>>()?,
                ),
                "queue" => queue.push_back(
                    row.split_whitespace()
                        .map(|x| x.parse::<i128>().ok())
                        .collect::<Option<Vec<_>>>()?,
                ),
                "seen" => {
                    seen.insert(
                        row.split_whitespace()
                            .map(|x| u64::from_str_radix(x, 16).ok())
                            .collect::<Option<Vec<_>>>()?,
                    );
                }
                _ => return None,
            }
        }
    }
    Some((out, queue, seen))
}

pub fn class_walk_from(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    seed: Vec<i128>,
) -> Vec<Vec<i128>> {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let (coordinates, dim) = affine_coordinates(&vertices);
    let d = dim + 1;
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let group = grid_group(settings_a, outcomes_a, settings_b, outcomes_b);
    let class_of = |ray: &[i128]| -> Vec<u64> {
        let mask = tight_mask(ray, &coordinates);
        canonical_mask_slice(&mask, &generators, group.as_ref(), 20_000)
    };

    let mut seen: HashSet<Vec<u64>> = HashSet::new();
    let mut queue: VecDeque<Vec<i128>> = VecDeque::new();
    let mut out: Vec<Vec<i128>> = Vec::new();
    let mut total_ridges = 0usize;
    let mut total_swings = 0usize;
    let mut unresolved = 0usize;
    let traced = std::env::var("PIVOT_TRACE").is_ok();
    let started = std::time::Instant::now();
    // the scenario is in the file's name as well as in its header: two scenarios walked in one process must
    // not overwrite each other's state
    let checkpoint = std::env::var("PIVOT_CHECKPOINT")
        .ok()
        .map(|p| format!("{p}.{settings_a}{outcomes_a}{settings_b}{outcomes_b}"));
    let scenario_tag = format!("{settings_a} {outcomes_a} {settings_b} {outcomes_b}");
    if let Some(path) = &checkpoint {
        if let Some((done, waiting, keys)) = load_checkpoint(path, &scenario_tag) {
            out = done;
            queue = waiting;
            seen = keys;
            if traced {
                println!(
                    "checkpoint: resumed {} classes done, {} rays queued at {:.1}s",
                    out.len(),
                    queue.len(),
                    started.elapsed().as_secs_f64()
                );
            }
        }
    }
    if out.is_empty() {
        seen.insert(class_of(&seed));
        queue.push_back(seed);
    }
    let recurse = std::env::var("PIVOT_WALK").is_ok();
    while let Some(ray) = queue.pop_front() {
        let first = out.is_empty();
        out.push(ray.clone());
        let y = to_frac(&ray);
        let tight = tight_of(&y, &rows);
        if traced {
            println!(
                "class {}: start, {} tight vertices at {:.1}s",
                out.len(),
                tight.len(),
                started.elapsed().as_secs_f64()
            );
        }
        let ridge_start = std::time::Instant::now();
        let cap = std::env::var("PIVOT_CAP").ok().and_then(|v| v.parse().ok());
        let attempts = std::env::var("PIVOT_ATTEMPTS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1);
        // A class whose ridge list hits the cap is left unresolved and the walk goes on: the cap is a
        // budget on the double description, and a class abandoned by it is reported, not guessed at.
        let walk_long = |t: &[usize], v: &[Vec<i128>], c: Option<usize>, a: u64| {
            ridges_with_retry_in_group(t, v, c, a, &generators, n)
        };
        let got_ridges = if recurse && first {
            match ridges_by_walk(&vertices, &tight, &generators, n) {
                Some(list) => Some(list),
                None => walk_long(&tight, &vertices, cap, attempts),
            }
        } else {
            walk_long(&tight, &vertices, cap, attempts)
        };
        let Some(all_ridges) = got_ridges else {
            if traced {
                println!(
                    "class {}: ridge list abandoned at the cap at {:.1}s, unresolved",
                    out.len(),
                    started.elapsed().as_secs_f64()
                );
            }
            unresolved += 1;
            if let Some(path) = &checkpoint {
                save_checkpoint(path, &scenario_tag, &out, &queue, &seen);
            }
            continue;
        };
        let ridge_count = all_ridges.len();
        total_ridges += ridge_count;
        let swings = match stabiliser_generators(&mask_of(&tight, n), &generators, n, 4000) {
            Some(stab) => ridge_orbits(all_ridges, &stab),
            None => all_ridges,
        };
        if traced {
            let orbit = orbit_of_mask(&mask_of(&tight, n), &generators, n);
            println!(
                "class {}: orbit {}, {} tight vertices, {} ridges -> {} swings ({} s in ridges, {:.1}s total)",
                out.len(),
                orbit.len(),
                tight.len(),
                ridge_count,
                swings.len(),
                ridge_start.elapsed().as_secs_f64(),
                started.elapsed().as_secs_f64()
            );
        }
        total_swings += swings.len();
        let swing_total = swings.len();
        // the neighbours first (one CPU linear solve each), then every mask's canonical form in one batch:
        // through the Metal runner when one is named and the scenario is the target's square grid, otherwise
        // the CPU form per mask
        let nexts: Vec<Vec<i128>> = swings
            .iter()
            .map(|ridge| neighbour(ridge, &rows, &ray, d))
            .collect();
        let masks: Vec<Vec<u64>> = nexts
            .iter()
            .map(|next| tight_mask(next, &coordinates))
            .collect();
        let gpu = settings_a == 2
            && outcomes_a == 4
            && settings_b == 2
            && outcomes_b == 4
            && masks.iter().all(|mask| mask.len() == 4)
            && (std::env::var("METAL_GRID_RUNNER").is_ok()
                || std::env::var("METAL_GRID_DAEMON").is_ok());
        let keys: Vec<Vec<u64>> = if gpu {
            let packed: Vec<[u64; 4]> = masks
                .iter()
                .map(|mask| [mask[0], mask[1], mask[2], mask[3]])
                .collect();
            match crate::search::kernel::canonical_masks_metal(&packed) {
                Some(done) => done.into_iter().map(|words| words.to_vec()).collect(),
                None => masks
                    .iter()
                    .map(|mask| canonical_mask_slice(mask, &generators, group.as_ref(), 20_000))
                    .collect(),
            }
        } else {
            masks
                .iter()
                .map(|mask| canonical_mask_slice(mask, &generators, group.as_ref(), 20_000))
                .collect()
        };
        for (index, (next, key)) in nexts.into_iter().zip(keys).enumerate() {
            if seen.insert(key) {
                queue.push_back(next);
            }
            let swung = index + 1;
            if traced && (swung % 50 == 0 || swung == swing_total) {
                println!(
                    "class {}: swing {swung}/{swing_total} at {:.1}s",
                    out.len(),
                    started.elapsed().as_secs_f64()
                );
            }
        }
        if let Some(path) = &checkpoint {
            save_checkpoint(path, &scenario_tag, &out, &queue, &seen);
        }
    }
    if traced {
        println!(
            "({settings_a},{outcomes_a},{settings_b},{outcomes_b}): {} classes ({unresolved} unresolved at the cap), ridges {total_ridges}, swings {total_swings} in {:.1}s",
            out.len(),
            started.elapsed().as_secs_f64()
        );
    }
    out
}
/// The seed (positivity) facet's ridges through the capped retry: `(count, seconds)` or `None` if every
/// attempt was abandoned.
pub fn seed_ridge_retry(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    cap: usize,
    attempts: u64,
) -> Option<(usize, f64)> {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let tight: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let start = std::time::Instant::now();
    let ridges =
        ridges_with_retry_in_group(&tight, &vertices, Some(cap), attempts, &generators, n)?;
    Some((ridges.len(), start.elapsed().as_secs_f64()))
}

/// A capped sample of the seed facet's ridge double description: how many rays there were when the cap
/// stopped it, how many of them are facets of `conv(T)`, and the tight-set sizes of those.
pub fn seed_ridge_sample(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    cap: usize,
) -> (usize, usize, usize, Vec<usize>) {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let tight: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();
    let points: Vec<Vec<i128>> = tight.iter().map(|i| vertices[*i].clone()).collect();
    let (coordinates, _dim) = affine_coordinates(&points);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let dim = rows[0].len();
    let start = std::time::Instant::now();
    let (rays, _masks, done, exceeded) = crate::search::facets::sweep_state(&rows, usize::MAX, cap);
    let seconds = start.elapsed().as_secs_f64();
    let mut facets = 0usize;
    let mut sizes: Vec<usize> = Vec::new();
    for ray in &rays {
        let y = to_frac(ray);
        // a ray of the cone of the rows so far is only a facet once it is valid on *every* row
        let valid = rows.iter().all(|row| {
            let mut total = Frac::zero();
            for (x, c) in row.iter().zip(y.iter()) {
                total = total.add(&x.mul(c));
            }
            total.numerator() >= 0
        });
        if !valid {
            continue;
        }
        let tau = tight_of(&y, &rows);
        let sub: Vec<Vec<Frac>> = tau.iter().map(|j| rows[*j].clone()).collect();
        if rank(&sub) == dim - 1 {
            facets += 1;
            sizes.push(tau.len());
        }
    }
    sizes.sort_unstable();
    if std::env::var("PIVOT_TRACE").is_ok() {
        println!(
            "sample: {} rays after {} rows in {:.1}s (exceeded {exceeded}), {facets} of them facets, tight sizes {:?}..{:?}",
            rays.len(),
            done.len(),
            seconds,
            sizes.first(),
            sizes.last()
        );
    }
    (rays.len(), facets, done.len(), sizes)
}

/// The facets across the sampled ridges of the seed facet: how many rays the cap held, and the sorted
/// tight-set sizes of the facets those ridges lead to.
///
/// Every sampled ridge of the seed facet is shared with exactly one other facet of the Bell polytope; the
/// pivot [`neighbour`] gives that facet, and its tight set is the cone the class walk would have to double
/// describe next. A facet with a small tight set is the seed worth starting the walk from: at (2,3,2,4) the
/// seed itself has 132 tight vertices where the other classes have 53 to 84.
pub fn seed_ridge_neighbours(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    cap: usize,
) -> (usize, Vec<(usize, Vec<i128>)>) {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let tight: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();

    // the top-level coordinate system, the one the class walk pivots in
    let (coordinates, _) = affine_coordinates(&vertices);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let dim = rows[0].len();

    // the seed facet's ray: zero on its tight rows, non-negative on every row
    let tight_rows: Vec<Vec<Frac>> = tight.iter().map(|&i| rows[i].clone()).collect();
    let mut basis = null_basis(&tight_rows, dim);
    assert_eq!(basis.len(), 1, "the seed's tight rows should be a facet");
    let mut seed = basis.pop().unwrap();
    let sample_pos = rows
        .iter()
        .map(|row| dot(row, &seed))
        .find(|x| !x.is_zero())
        .expect("the seed ray is not zero on every row");
    if sample_pos.numerator() < 0 {
        seed = seed.iter().map(|x| x.neg()).collect();
    }
    assert!(
        rows.iter().all(|row| dot(row, &seed).numerator() >= 0),
        "the seed ray is not dual-feasible"
    );
    let seed_ray = primitive(&seed);

    // sample the seed facet's ridges: a capped double description of conv(T)
    let points: Vec<Vec<i128>> = tight.iter().map(|i| vertices[*i].clone()).collect();
    let (q_coordinates, _) = affine_coordinates(&points);
    let q_rows: Vec<Vec<Frac>> = q_coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let q_dim = q_rows[0].len();
    let (rays, _masks, _done, _exceeded) =
        crate::search::facets::sweep_state(&q_rows, usize::MAX, cap);
    let mut found: Vec<(usize, Vec<i128>)> = Vec::new();
    for ray in &rays {
        let y = to_frac(ray);
        if !q_rows.iter().all(|row| dot(row, &y).numerator() >= 0) {
            continue;
        }
        let tau = tight_of(&y, &q_rows);
        let sub: Vec<Vec<Frac>> = tau.iter().map(|j| q_rows[*j].clone()).collect();
        if rank(&sub) != q_dim - 1 {
            continue;
        }
        let ridge: Vec<usize> = tau.iter().map(|j| tight[*j]).collect();
        let next = neighbour(&ridge, &rows, &seed_ray, dim);
        let next_tight = tight_of(&to_frac(&next), &rows);
        found.push((next_tight.len(), next));
    }
    found.sort_by_key(|x| x.0);
    (rays.len(), found)
}

/// The class walk seeded from the smallest facet the sampled ridges lead to, rather than from the
/// positivity facet.
///
/// The walk's cost is the ridge double description of each class representative, and the positivity facet
/// is the biggest facet of the polytope: at (2,3,2,4) it has 132 tight vertices where the other eight
/// classes have 53 to 84.
pub fn class_walk_from_sampled_neighbour(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    cap: usize,
) -> Vec<Vec<i128>> {
    let (_, found) = seed_ridge_neighbours(settings_a, outcomes_a, settings_b, outcomes_b, cap);
    let seed = found
        .into_iter()
        .next()
        .map(|x| x.1)
        .expect("no sampled ridge led to a facet");
    class_walk_from(settings_a, outcomes_a, settings_b, outcomes_b, seed)
}

/// Probe: the ridges of the seed (positivity) facet, with its tight vertices shuffled by `shuffle` (0 = natural
/// order), returning the ridge count and the seconds spent in the ridge double description.
///
/// The ridge DD is the bottleneck the profile shows; the question this probe answers is whether its row order
/// is as lucky as the whole polytope's natural order (0.168 s vs 4.4-11.4 s shuffled at (2,3,2,3)).
pub fn seed_ridge_probe(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    shuffle: u64,
) -> (usize, f64) {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let mut tight: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();
    match shuffle {
        0 => {}
        1 => tight.reverse(),
        2 => tight.sort_by_key(|i| (vertices[*i].iter().filter(|x| **x != 0).count(), *i)),
        seed => {
            let mut state = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            for i in (1..tight.len()).rev() {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let j = (state >> 33) as usize % (i + 1);
                tight.swap(i, j);
            }
        }
    }
    let start = std::time::Instant::now();
    let r = ridges(&tight, &vertices);
    (r.len(), start.elapsed().as_secs_f64())
}
/// Structural probe of the seed facet: for each ridge, does it equal `T ∩ {p(x,y|a,b) = 0}` for one of the other
/// positivity cells? That is, how many of the seed facet's neighbours are the other 63 (or `sa·sb·oa·ob − 1`)
/// positivity facets, and how many are other facets?
pub fn seed_ridge_analysis(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> (usize, usize) {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let tight: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();
    let ridges = ridges(&tight, &vertices);
    let cell = |i: usize| -> usize {
        // which positivity cell is 1 in the behaviour i
        vertices[i]
            .iter()
            .position(|x| *x == 1)
            .unwrap_or(usize::MAX)
    };
    let mut positivity = 0usize;
    for ridge in &ridges {
        let mut hit = false;
        for (c, _) in vertices[0].iter().enumerate() {
            let t0: Vec<usize> = tight
                .iter()
                .copied()
                .filter(|i| vertices[*i][c] == 0)
                .collect();
            let mut r = ridge.clone();
            r.sort_unstable();
            let mut t = t0.clone();
            t.sort_unstable();
            if r == t {
                hit = true;
                break;
            }
        }
        if hit {
            positivity += 1;
        }
    }
    let _ = cell;
    (ridges.len(), positivity)
}
/// The orbit sizes of the seed facet's stabiliser `K = stab_G(F)` on the facet's tight vertices: how much of the
/// facet's own 240-vertex polytope the leftover symmetry still lumps together.
pub fn seed_stabiliser_orbits(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Vec<usize> {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let tight: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let mask = mask_of(&tight, n);
    let k = stabiliser_generators(&mask, &generators, n, 100000)
        .expect("seed stabiliser orbit too large");
    // orbits of K on the tight vertices
    let mut seen = vec![false; n];
    let mut sizes = Vec::new();
    for &start in &tight {
        if seen[start] {
            continue;
        }
        let mut stack = vec![start];
        seen[start] = true;
        let mut size = 0usize;
        while let Some(v) = stack.pop() {
            size += 1;
            for g in &k {
                let w = g[v];
                if !seen[w] {
                    seen[w] = true;
                    stack.push(w);
                }
            }
        }
        sizes.push(size);
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    sizes
}
/// For the seed facet, the affine dimension of `T ∩ {p_c = 0}` for each other positivity cell `c`, against the
/// facet's own dimension: those equal to `dim Q - 1` are positivity ridges (a seed for a walk inside Q).
pub fn seed_positivity_ridge_dims(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> (usize, Vec<usize>) {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let tight: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();
    let points: Vec<Vec<i128>> = tight.iter().map(|i| vertices[*i].clone()).collect();
    let (_, dim) = affine_coordinates(&points);
    let mut dims = Vec::new();
    for c in 0..vertices[0].len() {
        let sub: Vec<Vec<i128>> = tight
            .iter()
            .copied()
            .filter(|i| vertices[*i][c] == 0)
            .map(|i| vertices[i].clone())
            .collect();
        if sub.len() < 2 {
            dims.push(0);
            continue;
        }
        let (_, d) = affine_coordinates(&sub);
        dims.push(d);
    }
    (dim, dims)
}
/// The sizes (number of tight vertices) of the seed facet's ridges: small figures, big cost of a per-ridge
/// double description.
pub fn seed_ridge_sizes(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Vec<usize> {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let tight: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();
    let mut sizes: Vec<usize> = ridges(&tight, &vertices).iter().map(|r| r.len()).collect();
    sizes.sort_unstable();
    sizes
}
/// The time to enumerate the facets of one ridge's own polytope (the step a level-1 walk would take per ridge),
/// plus the number of those sub-ridges.
pub fn seed_ridge_refine_probe(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> (usize, f64) {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let tight: Vec<usize> = (0..n)
        .filter(|i| {
            let fa = *i / fibres_b;
            let g = *i % fibres_b;
            !(fa % outcomes_a == 0 && g % outcomes_b == 0)
        })
        .collect();
    let rs = ridges(&tight, &vertices);
    let ridge = rs.first().expect("the seed has ridges").clone();
    let start = std::time::Instant::now();
    let sub = ridges(&ridge, &vertices);
    (sub.len(), start.elapsed().as_secs_f64())
}

/// Probe for the ridge-of-the-seed-facet route that never runs the seed's own double description: a ridge of the
/// positivity facet `F` is `T_F ∩ T_F'` for some facet `F'` adjacent to `F`, every facet is a `G`-image of a class
/// representative, and `K = stab_G(F)` moves `F` along its own ridges — so sweeping `K` over the list of class
/// masks finds every ridge, with the adjacent facet's class already known. This reports how big that sweep is
/// (|K|, pairs, popcount survivor counts, distinct candidates) without computing a rank yet.
pub fn seed_ridge_scan_report(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    class_masks: &[Vec<u64>],
) -> String {
    use std::collections::{HashMap, HashSet};
    use std::time::Instant;
    let t0 = Instant::now();
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let (coordinates, dim) = affine_coordinates(&vertices);
    let seed = positivity_seed(settings_a, outcomes_a, settings_b, outcomes_b);
    let seed_mask = tight_mask(&seed, &coordinates);
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let k_gens =
        stabiliser_generators(&seed_mask, &generators, n, 100_000).expect("seed stabiliser");
    let mut out = String::new();
    out.push_str(&format!(
        "scenario ({settings_a},{outcomes_a},{settings_b},{outcomes_b}) n {n} dim {dim} words {} seed_tight {}\n",
        seed_mask.len(),
        seed_mask.iter().map(|w| w.count_ones() as usize).sum::<usize>(),
    ));
    out.push_str(&format!(
        "K generators {}  t {:.3}s\n",
        k_gens.len(),
        t0.elapsed().as_secs_f64()
    ));
    // closure: K's elements by BFS over the generators, stored as u16 vertex images
    let t1 = Instant::now();
    let id: Vec<u16> = (0..n as u16).collect();
    let mut index: HashMap<Vec<u16>, usize> = HashMap::new();
    index.insert(id.clone(), 0);
    let mut elems: Vec<Vec<u16>> = vec![id];
    let mut cursor = 0;
    while cursor < elems.len() {
        let e = elems[cursor].clone();
        for g in &k_gens {
            let c: Vec<u16> = (0..n).map(|i| g[e[i] as usize] as u16).collect();
            if !index.contains_key(&c) {
                index.insert(c.clone(), elems.len());
                elems.push(c);
            }
        }
        cursor += 1;
    }
    out.push_str(&format!(
        "K elements {}  memory {:.1} MB  t {:.3}s\n",
        elems.len(),
        (elems.len() * n * 2) as f64 / 1e6,
        t1.elapsed().as_secs_f64()
    ));
    let t2 = Instant::now();
    let words = seed_mask.len();
    let mut hist: HashMap<usize, usize> = HashMap::new();
    let mut survivors = 0usize;
    let mut distinct: HashSet<Vec<u64>> = HashSet::new();
    let mut per_class: Vec<usize> = vec![0; class_masks.len()];
    let threshold = dim - 1; // a codim-2 face needs at least dim-1 independent rows... popcount must reach it
    for (ci, m) in class_masks.iter().enumerate() {
        let mut bits: Vec<usize> = Vec::new();
        for (w, word) in m.iter().enumerate() {
            let mut word = *word;
            while word != 0 {
                bits.push(w * 64 + word.trailing_zeros() as usize);
                word &= word - 1;
            }
        }
        for e in &elems {
            let mut inter = [0u64; 4];
            for &b in &bits {
                let image = e[b] as usize;
                if (seed_mask[image / 64] >> (image % 64)) & 1 == 1 {
                    inter[image / 64] |= 1u64 << (image % 64);
                }
            }
            let c = inter[..words]
                .iter()
                .map(|w| w.count_ones() as usize)
                .sum::<usize>();
            *hist.entry(c).or_insert(0) += 1;
            if c >= threshold {
                survivors += 1;
                per_class[ci] += 1;
                distinct.insert(inter[..words].to_vec());
            }
        }
    }
    let mut top: Vec<(usize, usize)> = hist.into_iter().collect();
    top.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    out.push_str(&format!(
        "pairs {}  t {:.3}s  threshold popcount >= {}\n",
        elems.len() * class_masks.len(),
        t2.elapsed().as_secs_f64(),
        threshold
    ));
    out.push_str(&format!(
        "popcount top {}  survivors {}  distinct candidate masks {}  per-class survivors {:?}\n",
        top.iter()
            .take(8)
            .map(|(c, n)| format!("{c}:{n}"))
            .collect::<Vec<_>>()
            .join(" "),
        survivors,
        distinct.len(),
        per_class
    ));
    out.push_str(&format!("total t {:.3}s\n", t0.elapsed().as_secs_f64()));
    out
}

/// The tight masks of the class representatives from `gift_wrap_classes` — the class list the K-sweep scans over.
pub fn class_masks_for(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Vec<Vec<u64>> {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, _) = affine_coordinates(&vertices);
    gift_wrap_classes(settings_a, outcomes_a, settings_b, outcomes_b)
        .iter()
        .map(|ray| tight_mask(ray, &coordinates))
        .collect()
}

/// The K-sweep at full size: every facet of the polytope is `t(k(class))` with `t` a representative of `G/K` and
/// `k` in `K`; since `|G/K|` is the seed's facet orbit (64 at the target), the pairs are `64 · |K| · classes`.
/// A ridge of the seed is an intersection of the seed mask with a facet mask, so the scan measures how many pairs
/// there are, what the popcount distribution looks like, and how many distinct candidate masks survive.
pub fn seed_ridge_scan_report_g(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    class_masks: &[Vec<u64>],
) -> String {
    use std::collections::{HashMap, HashSet};
    use std::time::Instant;
    let t0 = Instant::now();
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let (coordinates, dim) = affine_coordinates(&vertices);
    let seed = positivity_seed(settings_a, outcomes_a, settings_b, outcomes_b);
    let seed_mask = tight_mask(&seed, &coordinates);
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let words = seed_mask.len();
    let permute = |mask: &[u64], g: &[usize]| -> Vec<u64> {
        let mut out = vec![0u64; words];
        for (w, word) in mask.iter().enumerate() {
            let mut word = *word;
            while word != 0 {
                let b = w * 64 + word.trailing_zeros() as usize;
                word &= word - 1;
                let image = g[b];
                out[image / 64] |= 1u64 << (image % 64);
            }
        }
        out
    };
    let compose = |p: &[usize], q: &[usize]| -> Vec<usize> { (0..n).map(|i| p[q[i]]).collect() };
    let inverse = |p: &[usize]| -> Vec<usize> {
        let mut out = vec![0usize; n];
        for (i, &v) in p.iter().enumerate() {
            out[v] = i;
        }
        out
    };
    // K generators from Schreier, then K by closure
    let k_gens =
        stabiliser_generators(&seed_mask, &generators, n, 100_000).expect("seed stabiliser");
    let id: Vec<u16> = (0..n as u16).collect();
    let mut index: HashMap<Vec<u16>, usize> = HashMap::new();
    index.insert(id.clone(), 0);
    let mut elems: Vec<Vec<u16>> = vec![id];
    let mut cursor = 0;
    while cursor < elems.len() {
        let e = elems[cursor].clone();
        for g in &k_gens {
            let c: Vec<u16> = (0..n).map(|i| g[e[i] as usize] as u16).collect();
            if !index.contains_key(&c) {
                index.insert(c.clone(), elems.len());
                elems.push(c);
            }
        }
        cursor += 1;
    }
    // coset representatives of K in G by BFS over the orbit of the seed mask, carrying the permutation that
    // reaches each image
    let mut orbit_index: HashMap<Vec<u64>, usize> = HashMap::new();
    let mut orbit_masks: Vec<Vec<u64>> = vec![seed_mask.clone()];
    let mut orbit_perms: Vec<Vec<usize>> = vec![(0..n).collect()];
    orbit_index.insert(seed_mask.clone(), 0);
    let mut cursor = 0;
    while cursor < orbit_masks.len() {
        let m = orbit_masks[cursor].clone();
        let p = orbit_perms[cursor].clone();
        for s in &generators {
            // s acts on the left: (s·m) is permute(m, s^{-1})? keep convention: apply s forward to indices
            let m2 = permute(&m, s);
            if !orbit_index.contains_key(&m2) {
                let p2 = compose(s, &p);
                orbit_index.insert(m2.clone(), orbit_masks.len());
                orbit_masks.push(m2);
                orbit_perms.push(p2);
            }
        }
        cursor += 1;
    }
    let cosets = orbit_masks.len();
    let mut out = String::new();
    out.push_str(&format!(
        "scenario ({settings_a},{outcomes_a},{settings_b},{outcomes_b}) n {n} dim {dim} words {words} seed_tight {}\n",
        seed_mask.iter().map(|w| w.count_ones() as usize).sum::<usize>()
    ));
    out.push_str(&format!(
        "K elements {}  |G/K| (seed orbit) {}  classes {}  pairs {}  t {:.2}s\n",
        elems.len(),
        cosets,
        class_masks.len(),
        elems.len() * cosets * class_masks.len(),
        t0.elapsed().as_secs_f64()
    ));
    // precompute k(class_j) for all k and j: |K| * classes masks
    let t1 = Instant::now();
    let mut table: Vec<Vec<Vec<u64>>> = Vec::with_capacity(elems.len());
    for e in &elems {
        let e32: Vec<usize> = e.iter().map(|&x| x as usize).collect();
        let row: Vec<Vec<u64>> = class_masks.iter().map(|m| permute(m, &e32)).collect();
        table.push(row);
    }
    out.push_str(&format!(
        "table |K|*classes masks {}  memory {:.1} MB  t {:.2}s\n",
        elems.len() * class_masks.len(),
        (elems.len() * class_masks.len() * words * 8) as f64 / 1e6,
        t1.elapsed().as_secs_f64()
    ));
    // scan: for each coset rep t and each seed-image s' = t^{-1}(seed), intersect k(class) with s', then map back
    let t2 = Instant::now();
    let threshold = dim - 1; // a codim-2 face needs at least dim-1 vertices in its tight set
    let mut hist: HashMap<usize, usize> = HashMap::new();
    let mut survivors = 0usize;
    let mut distinct: HashSet<Vec<u64>> = HashSet::new();
    let mut bucket: HashMap<usize, usize> = HashMap::new();
    let mut capped = false;
    let cap = 4_000_000usize;
    for t in 0..cosets {
        // t^{-1}
        let tinv = inverse(&orbit_perms[t]);
        // image masks s' = t(seed) wait: facets t(k(class)); intersection with seed = (t(k(class))) ∩ seed.
        // pull back by t^{-1}: k(class) ∩ t^{-1}(seed). So use s' = permute(seed_mask, tinv)
        let s_ = permute(&seed_mask, &tinv);
        for row in &table {
            for m in row {
                let mut c = 0usize;
                for w in 0..words {
                    c += (m[w] & s_[w]).count_ones() as usize;
                }
                *hist.entry(c).or_insert(0) += 1;
                *bucket.entry(c.min(240)).or_insert(0) += 1;
                if c >= threshold {
                    survivors += 1;
                    let mut inter = vec![0u64; words];
                    for w in 0..words {
                        inter[w] = m[w] & s_[w];
                    }
                    let back = permute(&inter, &orbit_perms[t]);
                    if distinct.len() < cap {
                        distinct.insert(back);
                    } else {
                        capped = true;
                    }
                }
            }
        }
    }
    let mut top: Vec<(usize, usize)> = hist.into_iter().collect();
    top.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    out.push_str(&format!(
        "scan pairs {}  t {:.2}s  threshold popcount >= {}\n",
        elems.len() * cosets * class_masks.len(),
        t2.elapsed().as_secs_f64(),
        threshold
    ));
    out.push_str(&format!(
        "popcount top {}  survivors {}  distinct candidate masks {}{}\n",
        top.iter()
            .take(10)
            .map(|(c, cnt)| format!("{c}:{cnt}"))
            .collect::<Vec<_>>()
            .join(" "),
        survivors,
        distinct.len(),
        if capped { " (CAPPED)" } else { "" }
    ));
    out.push_str(&format!("total t {:.2}s\n", t0.elapsed().as_secs_f64()));
    out
}

/// The same sweep, but with the rank of every distinct intersection mask: is "common tight set spans codim 2"
/// (rank `dim - 1` homogenised) a sharp filter, or do almost all the 90M pairs give ridges?
pub fn seed_ridge_rank_histogram(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    class_masks: &[Vec<u64>],
) -> String {
    use std::collections::HashMap;
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let (coordinates, dim) = affine_coordinates(&vertices);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let seed = positivity_seed(settings_a, outcomes_a, settings_b, outcomes_b);
    let seed_mask = tight_mask(&seed, &coordinates);
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let words = seed_mask.len();
    let permute = |mask: &[u64], g: &[usize]| -> Vec<u64> {
        let mut out = vec![0u64; words];
        for (w, word) in mask.iter().enumerate() {
            let mut word = *word;
            while word != 0 {
                let b = w * 64 + word.trailing_zeros() as usize;
                word &= word - 1;
                let image = g[b];
                out[image / 64] |= 1u64 << (image % 64);
            }
        }
        out
    };
    let compose = |p: &[usize], q: &[usize]| -> Vec<usize> { (0..n).map(|i| p[q[i]]).collect() };
    let inverse = |p: &[usize]| -> Vec<usize> {
        let mut out = vec![0usize; n];
        for (i, &v) in p.iter().enumerate() {
            out[v] = i;
        }
        out
    };
    let k_gens =
        stabiliser_generators(&seed_mask, &generators, n, 100_000).expect("seed stabiliser");
    let id: Vec<u16> = (0..n as u16).collect();
    let mut index: HashMap<Vec<u16>, usize> = HashMap::new();
    index.insert(id.clone(), 0);
    let mut elems: Vec<Vec<u16>> = vec![id];
    let mut cursor = 0;
    while cursor < elems.len() {
        let e = elems[cursor].clone();
        for g in &k_gens {
            let c: Vec<u16> = (0..n).map(|i| g[e[i] as usize] as u16).collect();
            if !index.contains_key(&c) {
                index.insert(c.clone(), elems.len());
                elems.push(c);
            }
        }
        cursor += 1;
    }
    let mut orbit_index: HashMap<Vec<u64>, usize> = HashMap::new();
    let mut orbit_masks: Vec<Vec<u64>> = vec![seed_mask.clone()];
    let mut orbit_perms: Vec<Vec<usize>> = vec![(0..n).collect()];
    orbit_index.insert(seed_mask.clone(), 0);
    let mut cursor = 0;
    while cursor < orbit_masks.len() {
        let m = orbit_masks[cursor].clone();
        let p = orbit_perms[cursor].clone();
        for s in &generators {
            let m2 = permute(&m, s);
            if !orbit_index.contains_key(&m2) {
                let p2 = compose(s, &p);
                orbit_index.insert(m2.clone(), orbit_masks.len());
                orbit_masks.push(m2);
                orbit_perms.push(p2);
            }
        }
        cursor += 1;
    }
    let cosets = orbit_masks.len();
    let mut distinct: std::collections::HashSet<Vec<u64>> = std::collections::HashSet::new();
    for e in &elems {
        let e32: Vec<usize> = e.iter().map(|&x| x as usize).collect();
        for m in class_masks {
            let km = permute(m, &e32);
            for t in 0..cosets {
                let tinv = inverse(&orbit_perms[t]);
                let s_ = permute(&seed_mask, &tinv);
                let inter: Vec<u64> = (0..words).map(|w| km[w] & s_[w]).collect();
                distinct.insert(inter);
            }
        }
    }
    let mut hist: HashMap<usize, usize> = HashMap::new();
    let mut ridge_like = 0usize;
    for m in &distinct {
        let mut idx = Vec::new();
        for (w, word) in m.iter().enumerate() {
            let mut word = *word;
            while word != 0 {
                idx.push(w * 64 + word.trailing_zeros() as usize);
                word &= word - 1;
            }
        }
        let sub: Vec<Vec<Frac>> = idx.iter().map(|&i| rows[i].clone()).collect();
        let r = crate::search::facets::rank(&sub);
        *hist.entry(r).or_insert(0) += 1;
        if r == dim - 1 {
            ridge_like += 1;
        }
    }
    format!(
        "distinct {}  rank histogram {:?}  rank==dim-1 ({}) count {}\n",
        distinct.len(),
        {
            let mut v: Vec<(usize, usize)> = hist.into_iter().collect();
            v.sort_unstable();
            v
        },
        dim - 1,
        ridge_like
    )
}

/// Is the family of face masks a *shifted family* (a combinatorial compression)? Under the natural vertex order,
/// a family is shifted when replacing any `i` in a subset by any missing `j > i` keeps the subset in the family
/// (Kruskal–Katona style). Tested on the distinct seed-intersection masks on the small rungs.
pub fn shifted_family_test(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    class_masks: &[Vec<u64>],
) -> String {
    use std::collections::{HashMap, HashSet};
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let (coordinates, dim) = affine_coordinates(&vertices);
    let seed = positivity_seed(settings_a, outcomes_a, settings_b, outcomes_b);
    let seed_mask = tight_mask(&seed, &coordinates);
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let words = seed_mask.len();
    let permute = |mask: &[u64], g: &[usize]| -> Vec<u64> {
        let mut out = vec![0u64; words];
        for (w, word) in mask.iter().enumerate() {
            let mut word = *word;
            while word != 0 {
                let b = w * 64 + word.trailing_zeros() as usize;
                word &= word - 1;
                let image = g[b];
                out[image / 64] |= 1u64 << (image % 64);
            }
        }
        out
    };
    let compose = |p: &[usize], q: &[usize]| -> Vec<usize> { (0..n).map(|i| p[q[i]]).collect() };
    let inverse = |p: &[usize]| -> Vec<usize> {
        let mut out = vec![0usize; n];
        for (i, &v) in p.iter().enumerate() {
            out[v] = i;
        }
        out
    };
    let k_gens =
        stabiliser_generators(&seed_mask, &generators, n, 100_000).expect("seed stabiliser");
    let id: Vec<u16> = (0..n as u16).collect();
    let mut index: HashMap<Vec<u16>, usize> = HashMap::new();
    index.insert(id.clone(), 0);
    let mut elems: Vec<Vec<u16>> = vec![id];
    let mut cursor = 0;
    while cursor < elems.len() {
        let e = elems[cursor].clone();
        for g in &k_gens {
            let c: Vec<u16> = (0..n).map(|i| g[e[i] as usize] as u16).collect();
            if !index.contains_key(&c) {
                index.insert(c.clone(), elems.len());
                elems.push(c);
            }
        }
        cursor += 1;
    }
    let mut orbit_index: HashMap<Vec<u64>, usize> = HashMap::new();
    let mut orbit_masks: Vec<Vec<u64>> = vec![seed_mask.clone()];
    let mut orbit_perms: Vec<Vec<usize>> = vec![(0..n).collect()];
    orbit_index.insert(seed_mask.clone(), 0);
    let mut cursor = 0;
    while cursor < orbit_masks.len() {
        let m = orbit_masks[cursor].clone();
        let p = orbit_perms[cursor].clone();
        for s in &generators {
            let m2 = permute(&m, s);
            if !orbit_index.contains_key(&m2) {
                let p2 = compose(s, &p);
                orbit_index.insert(m2.clone(), orbit_masks.len());
                orbit_masks.push(m2);
                orbit_perms.push(p2);
            }
        }
        cursor += 1;
    }
    let cosets = orbit_masks.len();
    // distinct intersection masks of the seed with the (t,k)(class) facets, canonical: t(inter)
    let mut family: HashSet<Vec<u64>> = HashSet::new();
    for e in &elems {
        let e32: Vec<usize> = e.iter().map(|&x| x as usize).collect();
        for m in class_masks {
            let km = permute(m, &e32);
            for t in 0..cosets {
                let tinv = inverse(&orbit_perms[t]);
                let s_ = permute(&seed_mask, &tinv);
                let inter: Vec<u64> = (0..words).map(|w| km[w] & s_[w]).collect();
                family.insert(permute(&inter, &orbit_perms[t]));
            }
        }
    }
    // shifted family test
    let mut opps = 0usize;
    let mut hits = 0usize;
    let mut opps_next = 0usize;
    let mut hits_next = 0usize;
    for mask in &family {
        let mut set = Vec::new();
        for (w, word) in mask.iter().enumerate() {
            let mut word = *word;
            while word != 0 {
                set.push(w * 64 + word.trailing_zeros() as usize);
                word &= word - 1;
            }
        }
        let present = |v: usize| (mask[v / 64] >> (v % 64)) & 1 == 1;
        for &i in &set {
            for j in 0..n {
                if j <= i || present(j) {
                    continue;
                }
                let mut repl = mask.clone();
                repl[i / 64] &= !(1u64 << (i % 64));
                repl[j / 64] |= 1u64 << (j % 64);
                let inside = family.contains(&repl);
                opps += 1;
                if inside {
                    hits += 1;
                }
                if j == i + 1 {
                    opps_next += 1;
                    if inside {
                        hits_next += 1;
                    }
                }
            }
        }
    }
    format!(
        "family {} masks (dim {})  shifts by any j>i: {}/{} = {:.3}  by j=i+1: {}/{} = {:.3}\n",
        family.len(),
        dim,
        hits,
        opps,
        hits as f64 / opps.max(1) as f64,
        hits_next,
        opps_next,
        hits_next as f64 / opps_next.max(1) as f64
    )
}

/// The distinct intersection masks of the seed facet with every facet `(t,k)(class)` of the polytope on a small
/// rung. On (2,3,2,4) these are 19,128 masks — the whole facet list of that rung.
pub fn facet_mask_family(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    class_masks: &[Vec<u64>],
) -> Vec<Vec<u64>> {
    use std::collections::{HashMap, HashSet};
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let (coordinates, _) = affine_coordinates(&vertices);
    let seed = positivity_seed(settings_a, outcomes_a, settings_b, outcomes_b);
    let seed_mask = tight_mask(&seed, &coordinates);
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);
    let words = seed_mask.len();
    let permute = |mask: &[u64], g: &[usize]| -> Vec<u64> {
        let mut out = vec![0u64; words];
        for (w, word) in mask.iter().enumerate() {
            let mut word = *word;
            while word != 0 {
                let b = w * 64 + word.trailing_zeros() as usize;
                word &= word - 1;
                let image = g[b];
                out[image / 64] |= 1u64 << (image % 64);
            }
        }
        out
    };
    let compose = |p: &[usize], q: &[usize]| -> Vec<usize> { (0..n).map(|i| p[q[i]]).collect() };
    let inverse = |p: &[usize]| -> Vec<usize> {
        let mut out = vec![0usize; n];
        for (i, &v) in p.iter().enumerate() {
            out[v] = i;
        }
        out
    };
    let k_gens =
        stabiliser_generators(&seed_mask, &generators, n, 100_000).expect("seed stabiliser");
    let id: Vec<u16> = (0..n as u16).collect();
    let mut index: HashMap<Vec<u16>, usize> = HashMap::new();
    index.insert(id.clone(), 0);
    let mut elems: Vec<Vec<u16>> = vec![id];
    let mut cursor = 0;
    while cursor < elems.len() {
        let e = elems[cursor].clone();
        for g in &k_gens {
            let c: Vec<u16> = (0..n).map(|i| g[e[i] as usize] as u16).collect();
            if !index.contains_key(&c) {
                index.insert(c.clone(), elems.len());
                elems.push(c);
            }
        }
        cursor += 1;
    }
    let mut orbit_index: HashMap<Vec<u64>, usize> = HashMap::new();
    let mut orbit_masks: Vec<Vec<u64>> = vec![seed_mask.clone()];
    let mut orbit_perms: Vec<Vec<usize>> = vec![(0..n).collect()];
    orbit_index.insert(seed_mask.clone(), 0);
    let mut cursor = 0;
    while cursor < orbit_masks.len() {
        let m = orbit_masks[cursor].clone();
        let p = orbit_perms[cursor].clone();
        for s in &generators {
            let m2 = permute(&m, s);
            if !orbit_index.contains_key(&m2) {
                let p2 = compose(s, &p);
                orbit_index.insert(m2.clone(), orbit_masks.len());
                orbit_masks.push(m2);
                orbit_perms.push(p2);
            }
        }
        cursor += 1;
    }
    let cosets = orbit_masks.len();
    let mut family: HashSet<Vec<u64>> = HashSet::new();
    for e in &elems {
        let e32: Vec<usize> = e.iter().map(|&x| x as usize).collect();
        for m in class_masks {
            let km = permute(m, &e32);
            for t in 0..cosets {
                let tinv = inverse(&orbit_perms[t]);
                let s_ = permute(&seed_mask, &tinv);
                let inter: Vec<u64> = (0..words).map(|w| km[w] & s_[w]).collect();
                family.insert(permute(&inter, &orbit_perms[t]));
            }
        }
    }
    family.into_iter().collect()
}

/// Hilbert index of `(x, y)` in a `2^bits × 2^bits` grid (Wikipedia's `xy2d`).
///
/// The curve is the worm's scoop path: consecutive indices are 4-neighbours, and the top
/// base-4 digit of the index is the quadrant code `(3·rx) ^ ry` — one digit per level, each
/// level's copy turned a quarter turn, the same quarter turn that the square chart's rotor
/// and `tower::interleave`'s even/odd strides carry.
pub fn hilbert_index(x: u32, y: u32, bits: u32) -> u32 {
    let n = 1u32 << bits;
    let mut d = 0u32;
    let mut x = x;
    let mut y = y;
    let mut s = n >> 1;
    while s > 0 {
        let rx = u32::from((x & s) > 0);
        let ry = u32::from((y & s) > 0);
        d += s * s * ((3 * rx) ^ ry);
        if ry == 0 {
            if rx == 1 {
                x = n - 1 - x;
                y = n - 1 - y;
            }
            std::mem::swap(&mut x, &mut y);
        }
        s >>= 1;
    }
    d
}

/// How well does a vertex order compress the facet masks into bit-runs and dyadic intervals? For each order
/// (natural fa-major, setting-interleaved digits, Morton/Z-order of (fa,fb), Hilbert order of (fa,fb)) sum the
/// number of 1-runs and the number of dyadic intervals covering those runs, over all 19,128 masks.
pub fn order_compression_report(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    class_masks: &[Vec<u64>],
) -> String {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let n = vertices.len();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let family = facet_mask_family(settings_a, outcomes_a, settings_b, outcomes_b, class_masks);
    let digit =
        |v: usize, base: usize, k: usize| -> u32 { ((v / base.pow(k as u32)) % base) as u32 };
    let mut orders: Vec<(&str, Vec<usize>)> = Vec::new();
    let mut natural: Vec<usize> = (0..n).collect();
    orders.push(("natural (fa-major)", std::mem::take(&mut natural)));
    let mut setting: Vec<usize> = (0..n).collect();
    setting.sort_by_key(|&v| {
        let fa = v / fibres_b;
        let fb = v % fibres_b;
        let mut key: Vec<u32> = Vec::new();
        for k in 0..settings_a.max(settings_b) {
            if k < settings_a {
                key.push(digit(fa, outcomes_a, k));
            }
            if k < settings_b {
                key.push(digit(fb, outcomes_b, k));
            }
        }
        key
    });
    orders.push(("setting-interleaved", setting));
    let bits = 4u32;
    let morton_key = |v: usize| -> u32 {
        let fa = (v / fibres_b) as u32;
        let fb = (v % fibres_b) as u32;
        let mut key = 0u32;
        for k in 0..bits {
            key |= ((fa >> k) & 1) << (2 * k + 1);
            key |= ((fb >> k) & 1) << (2 * k);
        }
        key
    };
    let mut morton: Vec<usize> = (0..n).collect();
    morton.sort_by_key(|&v| morton_key(v));
    orders.push(("morton (Z-order)", morton));
    let mut hilbert: Vec<usize> = (0..n).collect();
    hilbert.sort_by_key(|&v| hilbert_index((v / fibres_b) as u32, (v % fibres_b) as u32, bits));
    orders.push(("hilbert", hilbert));
    let mut out = format!(
        "facet masks {}  n {}  (bits per axis {})\n",
        family.len(),
        n,
        bits
    );
    for (name, order) in &orders {
        let mut runs_sum = 0usize;
        let mut runs_max = 0usize;
        let mut dyadic_sum = 0usize;
        let mut dyadic_max = 0usize;
        for mask in &family {
            let bit = |v: usize| (mask[v / 64] >> (v % 64)) & 1 == 1;
            let mut runs = 0usize;
            let mut dyadic = 0usize;
            let mut k = 0usize;
            while k < n {
                if bit(order[k]) {
                    let start = k;
                    while k < n && bit(order[k]) {
                        k += 1;
                    }
                    runs += 1;
                    let mut x = start;
                    while x < k {
                        let mut len = 1usize;
                        while x % (len * 2) == 0 && x + len * 2 <= k {
                            len *= 2;
                        }
                        dyadic += 1;
                        x += len;
                    }
                } else {
                    k += 1;
                }
            }
            runs_sum += runs;
            runs_max = runs_max.max(runs);
            dyadic_sum += dyadic;
            dyadic_max = dyadic_max.max(dyadic);
        }
        out.push_str(&format!(
            "{name}: runs avg {:.1} max {runs_max}  dyadic avg {:.1} max {dyadic_max}\n",
            runs_sum as f64 / family.len() as f64,
            dyadic_sum as f64 / family.len() as f64
        ));
    }
    out
}

/// Ridge-adjacency of the positivity facet to a class, by the digit-block complement: the positivity facet's
/// tight set is every vertex except the block `{digit p_a = alpha} x {digit p_b = beta}` (16 vertices at the
/// target), so its common tight set with a facet `F` is `T_F \ B`; `F` is adjacent to the positivity facet
/// exactly when `rank(T_F \ B) = dim - 1`. Every G-image of the block is one of the `(sa*oa)*(sb*ob)` blocks, so
/// this tests `classes * blocks` pairs instead of the whole group. Rank is exact (`facets::rank`, Frac).
pub fn seed_block_ridge_hits(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    class_masks: &[Vec<u64>],
) -> Vec<(usize, [usize; 4])> {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, dim) = affine_coordinates(&vertices);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let mut hits = Vec::new();
    let digit = |v: usize, base: usize, k: usize| -> usize { (v / base.pow(k as u32)) % base };
    for (k, mask) in class_masks.iter().enumerate() {
        let mut set: Vec<usize> = Vec::new();
        for (w, word) in mask.iter().enumerate() {
            let mut word = *word;
            while word != 0 {
                set.push(w * 64 + word.trailing_zeros() as usize);
                word &= word - 1;
            }
        }
        for pa in 0..settings_a {
            for alpha in 0..outcomes_a {
                for pb in 0..settings_b {
                    for beta in 0..outcomes_b {
                        let remaining: Vec<usize> = set
                            .iter()
                            .copied()
                            .filter(|&v| {
                                let fa = v / fibres_b;
                                let fb = v % fibres_b;
                                !(digit(fa, outcomes_a, pa) == alpha
                                    && digit(fb, outcomes_b, pb) == beta)
                            })
                            .collect();
                        if remaining.len() < dim - 1 {
                            continue;
                        }
                        let sub: Vec<Vec<Frac>> =
                            remaining.iter().map(|&v| rows[v].clone()).collect();
                        if crate::search::facets::rank(&sub) == dim - 1 {
                            hits.push((k, [pa, alpha, pb, beta]));
                        }
                    }
                }
            }
        }
    }
    hits
}

/// The closure test the block witnesses enable: across each witness ridge of the positivity facet, compute the
/// other facet (`pivot::neighbour`) and canonicalise its tight mask; report which listed class it lands in, and
/// any facet whose class is not on the list (a facet the walk never found). `rays` and `masks` are the class
/// representatives (affine rays and their tight masks).
pub fn seed_across_classes(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    rays: &[Vec<i128>],
    masks: &[Vec<u64>],
) -> String {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, dim) = affine_coordinates(&vertices);
    let d = dim + 1;
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let keys: Vec<Vec<u64>> = rays
        .iter()
        .map(|ray| {
            canonical_mask_hybrid(
                settings_a,
                outcomes_a,
                settings_b,
                outcomes_b,
                &tight_mask(ray, &coordinates),
            )
        })
        .collect();
    let hits = seed_block_ridge_hits(settings_a, outcomes_a, settings_b, outcomes_b, masks);
    let digit = |v: usize, base: usize, k: usize| -> usize { (v / base.pow(k as u32)) % base };
    let mut unlisted = 0usize;
    let mut rows_out: Vec<String> = Vec::new();
    for (k, b) in &hits {
        let [pa, alpha, pb, beta] = *b;
        let mut ridge: Vec<usize> = Vec::new();
        for (w, word) in masks[*k].iter().enumerate() {
            let mut word = *word;
            while word != 0 {
                let v = w * 64 + word.trailing_zeros() as usize;
                word &= word - 1;
                let fa = v / fibres_b;
                let fb = v % fibres_b;
                if !(digit(fa, outcomes_a, pa) == alpha && digit(fb, outcomes_b, pb) == beta) {
                    ridge.push(v);
                }
            }
        }
        let other = neighbour(&ridge, &rows, &rays[*k], d);
        let key = canonical_mask_hybrid(
            settings_a,
            outcomes_a,
            settings_b,
            outcomes_b,
            &tight_mask(&other, &coordinates),
        );
        match keys.iter().position(|x| *x == key) {
            Some(j) => rows_out.push(format!("class {k} across -> class {j}")),
            None => {
                unlisted += 1;
                rows_out.push(format!(
                    "class {k} across -> UNLISTED (popcount {})",
                    key.iter().map(|w| w.count_ones() as usize).sum::<usize>()
                ));
            }
        }
    }
    format!(
        "witnesses {}  unlisted {}\n{}\n",
        hits.len(),
        unlisted,
        rows_out.join("\n")
    )
}
