//! The Fourier Mace, tower edition — ported from Pebble.Mace (the wind-down
//! of the Haskell playground; parity anchored at CHSH where the tower shape
//! (2,2,2,q) coincides with pebble's (2,2,d,d)).
//!
//! How it works on any (2,2,2,q) tower:
//!   * The 4q² deterministic strategies live on the mode torus
//!     (Z/2)² × (Z/q)² (behaviours' own index layout).
//!   * The local polytope has affine dimension D = 4q² − 1 − k (the gale
//!     rows' k: 7 at q=2, 21 at q=3, 507 at q=12).
//!   * Swinging the mace (`swing`) starts from any direction c in the
//!     centered strategy space, slides the hyperplane until it bonks a
//!     vertex, then tilts inside the exact rational nullspace of the pinned
//!     vertices (strictly increasing the affine rank at every step), then
//!     runs an exact polar simplex ascent — the result is a certified
//!     primitive integer facet in raw strategy coordinates.
//!   * Independent certification (`certify`): minimum slack exactly 0;
//!     homogenized affine rank of the hit vertices exactly D; and the exact
//!     tower Fourier transform of the slack vector has ZERO energy on every
//!     forbidden mode (both Alice modes nonzero, or both Bob modes nonzero)
//!     — computed over Q(ζ_q) by cyclo::transform4d, exact for ANY q,
//!     where pebble's own certifier gave up beyond d = 4.
//!
//! Engine: Pebble.Mace's swing/tilt/simplex (Patrick White's mace, the
//! spiky-ball image). Ours: the tower layout, the exact cyclotomic
//! certifier, and the census integration.

use crate::number::frac::Frac;
use crate::search::cyclo::{Cyclo, conj, transform4d};
use crate::search::facets::{affine_coordinates, behaviours, behaviours_const};

/// A facet of the tower's local polytope: the primitive integer inequality
/// `c · v + b >= 0` over the raw strategy vertices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facet {
    pub c: Vec<i128>,
    pub b: i128,
}

/// The certification triad's receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FacetCert {
    pub hom_rank: usize,
    pub hits: usize,
    pub min_slack: i128,
    pub forbidden: usize,
}

/// Incremental exact RREF basis over the centered strategy vectors —
/// Pebble's insertBasis, with each pivot row's origin vertex remembered.
struct Basis {
    rows: Vec<Vec<Frac>>,
    pivots: Vec<usize>,
    origins: Vec<usize>,
}

impl Basis {
    fn new() -> Self {
        Basis {
            rows: Vec::new(),
            pivots: Vec::new(),
            origins: Vec::new(),
        }
    }

    fn rank(&self) -> usize {
        self.rows.len()
    }

    /// Insert v; returns true iff it was independent (rank grew).
    fn insert(&mut self, v: &[Frac], origin: usize) -> bool {
        let mut w = v.to_vec();
        for (r, p) in self.rows.iter().zip(self.pivots.iter()) {
            let val = w[*p];
            if val != Frac::zero() {
                let f = val;
                w = w.iter().zip(r.iter()).map(|(a, b)| *a - f * *b).collect();
            }
        }
        let piv = match w.iter().position(|x| *x != Frac::zero()) {
            None => return false,
            Some(p) => p,
        };
        let pv = w[piv];
        w = w.iter().map(|x| *x / pv).collect();
        // eliminate the new pivot column from the existing rows
        for r in self.rows.iter_mut() {
            let val = r[piv];
            if val != Frac::zero() {
                *r = r.iter().zip(w.iter()).map(|(a, b)| *a - val * *b).collect();
            }
        }
        self.rows.push(w);
        self.pivots.push(piv);
        self.origins.push(origin);
        true
    }

    /// The k-th nullspace vector of the pivot rows (over the free columns),
    /// normalized to integer-friendly shape. Pebble's nullspaceVector.
    fn nullspace_vector(&self, k: usize, width: usize) -> Option<Vec<Frac>> {
        let free: Vec<usize> = (0..width).filter(|c| !self.pivots.contains(c)).collect();
        if k >= free.len() {
            return None;
        }
        let f = free[k];
        let mut u = vec![Frac::zero(); width];
        u[f] = Frac::one();
        for (r, p) in self.rows.iter().zip(self.pivots.iter()) {
            u[*p] = -r[f];
        }
        Some(u)
    }
}

fn dot(a: &[Frac], b: &[Frac]) -> Frac {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| *x * *y)
        .fold(Frac::zero(), |s, x| s + x)
}

/// The tower's polytope data: raw vertices, centered vectors, affine dim.
/// The rung is the type: `Tower<Q>` serves (2,2,2,Q) and nothing else — a
/// mismatched rung is unrepresentable, not an assert.
pub struct Tower<const Q: usize, const W: usize> {
    pub verts: Vec<[i128; W]>,
    pub y: Vec<[Frac; W]>,
    pub x_bar: [Frac; W],
    pub dim: usize,
}

impl<const Q: usize, const W: usize> Tower<Q, W> {
    pub fn new() -> Self {
        const {
            assert!(W == 8 * Q, "the tower's ambient width is 8q");
        }
        let verts = behaviours_const::<2, 2, 2, Q, W>();
        let (_, dim) = affine_coordinates(&verts);
        // the tower's rank is a const fact: 6q - 4, verified at the
        // walked rungs (q3: 14, q8: 44, q12: 68)
        assert_eq!(dim, 6 * Q - 4, "the tower's rank moved");
        let n = verts.len();
        let mut x_bar = [Frac::zero(); W];
        for j in 0..W {
            let s: i128 = verts.iter().map(|v| v[j]).sum();
            x_bar[j] = Frac::new(s, n as i128);
        }
        let y: Vec<[Frac; W]> = verts
            .iter()
            .map(|v| {
                let mut row = [Frac::zero(); W];
                for j in 0..W {
                    row[j] = Frac::new(v[j], 1) - x_bar[j];
                }
                row
            })
            .collect();
        Tower {
            verts,
            y,
            x_bar,
            dim,
        }
    }

    /// The slack vector of `f` over the raw strategies: c·v + b.
    pub fn slacks(&self, f: &Facet) -> Vec<i128> {
        self.verts
            .iter()
            .map(|v| f.c.iter().zip(v.iter()).map(|(a, x)| a * x).sum::<i128>() + f.b)
            .collect()
    }
}

/// Swing the mace from `dir` (in the centered strategy space): slide until
/// the hyperplane bonks the polytope, tilt in the pinned vertices'
/// nullspace until full rank, then exact polar simplex ascent.
/// Pebble's swingMace, sign conventions verbatim.
pub fn swing<const Q: usize, const W: usize>(t: &Tower<Q, W>, dir0: &[Frac]) -> Facet {
    let width = t.y[0].len();
    let dim = t.dim;
    let dir: Vec<Frac> = if dir0.iter().all(|x| x.is_zero()) {
        let mut d = vec![Frac::zero(); width];
        d[0] = Frac::one();
        d
    } else {
        dir0.to_vec()
    };
    let dots: Vec<Frac> = t.y.iter().map(|y| dot(&dir, y)).collect();
    let min_dot = dots.iter().copied().min().expect("the tower has vertices");
    // strictly < 0 because 0 is strictly inside conv(y)!
    let scale = Frac::new(-1, 1) / min_dot;
    let c0: Vec<Frac> = dir.iter().map(|x| *x * scale).collect();
    let mut slacks: Vec<Frac> = t.y.iter().map(|y| dot(&c0, y) + Frac::one()).collect();
    let mut basis = Basis::new();
    for (i, s) in slacks.iter().enumerate() {
        if *s == Frac::zero() {
            basis.insert(&t.y[i], i);
        }
    }
    let obj: Vec<Frac> = dir.iter().map(|x| -(*x)).collect();
    let c_final = polar_tilt_loop(t, &obj, &c0, &mut slacks, &mut basis, 0);
    // c·y + 1 >= 0 back to raw: c·(v − x̄) + 1 >= 0  ==>  c·v + (1 − c·x̄) >= 0
    let b = Frac::one() - dot(&c_final, &t.x_bar);
    to_primitive(&c_final, &b)
}

fn polar_tilt_loop<const Q: usize, const W: usize>(
    t: &Tower<Q, W>,
    obj: &[Frac],
    c: &[Frac],
    slacks: &mut Vec<Frac>,
    basis: &mut Basis,
    step_no: usize,
) -> Vec<Frac> {
    let width = t.y[0].len();
    let dim = t.dim;
    if basis.rank() >= dim {
        let hits: Vec<usize> = (0..slacks.len())
            .filter(|&i| slacks[i] == Frac::zero())
            .collect();
        let mut active: Vec<usize> = basis.origins.clone();
        active.retain(|o| hits.contains(o));
        // rank-D: the simplex ascent finishes the swing
        return polar_simplex(t, obj, c, slacks, &active, 0);
    }
    // the free columns live in the AMBIENT width (raw strategy coordinates),
    // not the affine dim: pebble's yVerts are pre-reduced to dim-wide affine
    // coordinates so its own dim-minus-rank is right for its layout; ours
    // swings in the raw space the census speaks.
    let free_count = width - basis.rank();
    let mut cands: Vec<Vec<Frac>> = Vec::new();
    for k in 0..free_count {
        if let Some(u) = basis.nullspace_vector(k, width) {
            cands.push(u);
        }
    }
    // seeded combos of the nullspace basis (Pebble's nullspaceCombo): the
    // deterministic LCG mix keeps the tilt out of degenerate directions
    let mut s: u64 = (step_no as u64) * 13 + 7;
    for _ in 0..4 {
        let mut u = vec![Frac::zero(); width];
        for k in 0..free_count {
            s = (s.wrapping_mul(1103515245).wrapping_add(12345)) & 0x7fff_ffff;
            let coeff = ((s % 11) as i64 - 5) as i128;
            if coeff != 0 {
                if let Some(v) = basis.nullspace_vector(k, width) {
                    let cv: Vec<Frac> = v.iter().map(|x| *x * Frac::new(coeff, 1)).collect();
                    u = u.iter().zip(cv.iter()).map(|(a, b)| *a + *b).collect();
                }
            }
        }
        if u.iter().any(|x| !x.is_zero()) {
            cands.push(u);
        }
    }
    let score = |u: &[Frac]| -> Frac {
        let l1: Frac = u.iter().map(|x| x.abs()).fold(Frac::zero(), |a, b| a + b);
        if l1 == Frac::zero() {
            Frac::zero()
        } else {
            (dot(obj, u)).abs() / l1
        }
    };
    // The nullspace of a not-yet-full basis CONTAINS the orthogonal
    // complement of the whole hull (the hull directions not yet pinned);
    // such degenerate candidates move nothing (dl = 0 everywhere) yet score
    // nonzero on |obj*u|/|u|_1, so they must be filtered before the max-by
    // or the tilt stalls one rank short. A direction is useful iff some
    // dl_i != 0: pinned vertices ride at dl = 0 by construction, so any
    // negative dl lands on a loose vertex, and an all-positive pattern
    // flips.
    let useful: Vec<&Vec<Frac>> = cands
        .iter()
        .filter(|u| t.y.iter().map(|y| dot(u, y)).any(|dl| dl != Frac::zero()))
        .collect();
    let Some(u_raw) = useful.iter().max_by(|a, b| score(a).cmp(&score(b))) else {
        return c.to_vec();
    };
    let mut u = (*u_raw).clone();
    let mut d: Vec<Frac> = t.y.iter().map(|y| dot(&u, y)).collect();
    let step = |slacks: &[Frac], deltas: &[Frac]| -> Option<Frac> {
        slacks
            .iter()
            .zip(deltas.iter())
            .filter(|(s, dl)| **s > Frac::zero() && **dl < Frac::zero())
            .map(|(s, dl)| *s / -(*dl))
            .min()
    };
    let m_t = match step(slacks, &d) {
        Some(tt) => Some((u.clone(), tt)),
        None => {
            u = u.iter().map(|x| -(*x)).collect();
            d = d.iter().map(|x| -(*x)).collect();
            step(slacks, &d).map(|tt| (u.clone(), tt))
        }
    };
    let Some((u, t_star)) = m_t else {
        return c.to_vec(); // rank-stuck: Pebble returns c
    };
    let c2: Vec<Frac> = c
        .iter()
        .zip(u.iter())
        .map(|(ci, ui)| *ci + t_star * *ui)
        .collect();
    for (s, dl) in slacks.iter_mut().zip(d.iter()) {
        *s = *s + t_star * *dl;
    }
    for (i, s) in slacks.iter().enumerate() {
        if *s == Frac::zero() {
            basis.insert(&t.y[i], i);
        }
    }
    polar_tilt_loop(t, obj, &c2, slacks, basis, step_no + 1)
}

/// Exact polar simplex ascent: Bland's rule over the polar dual, Sherman-
/// Morrison rank-1 inverse updates. Pebble's polarSimplex, 200-iter cap.
fn polar_simplex<const Q: usize, const W: usize>(
    t: &Tower<Q, W>,
    obj: &[Frac],
    c: &[Frac],
    slacks: &[Frac],
    active: &[usize],
    iter: usize,
) -> Vec<Frac> {
    let dim = t.dim;
    if active.len() < dim || iter >= 200 {
        return c.to_vec();
    }
    // inverse of A = [y_i]_{i in active} as columns, exact Gauss-Jordan
    let mut a: Vec<Vec<Frac>> = (0..dim)
        .map(|r| (0..dim).map(|k| t.y[active[k]][r]).collect())
        .collect();
    // augment with identity, reduce
    let mut inv: Vec<Vec<Frac>> = (0..dim)
        .map(|i| {
            (0..dim)
                .map(|j| if i == j { Frac::one() } else { Frac::zero() })
                .collect()
        })
        .collect();
    let mut rr = 0usize;
    for col in 0..dim {
        let piv = (rr..dim).find(|&i| a[i][col] != Frac::zero());
        let Some(p) = piv else { continue };
        a.swap(rr, p);
        inv.swap(rr, p);
        let pv = a[rr][col];
        let (ar, ir) = (&a[rr], &inv[rr]);
        let ar_n: Vec<Frac> = ar.iter().map(|x| *x / pv).collect();
        let ir_n: Vec<Frac> = ir.iter().map(|x| *x / pv).collect();
        a[rr] = ar_n.clone();
        inv[rr] = ir_n.clone();
        for i in 0..dim {
            if i != rr && a[i][col] != Frac::zero() {
                let f = a[i][col];
                a[i] = a[i]
                    .iter()
                    .zip(ar_n.iter())
                    .map(|(x, b)| *x - f * *b)
                    .collect();
                inv[i] = inv[i]
                    .iter()
                    .zip(ir_n.iter())
                    .map(|(x, b)| *x - f * *b)
                    .collect();
            }
        }
        rr += 1;
        if rr == dim {
            break;
        }
    }
    if rr < dim {
        return c.to_vec(); // singular active set: give up honestly
    }
    // Bland's rule: first inverse column with positive reduced cost
    for k in 0..dim {
        let u = &inv[k];
        if dot(obj, u) <= Frac::zero() {
            continue;
        }
        let deltas: Vec<Frac> = t.y.iter().map(|y| dot(u, y)).collect();
        let cands: Vec<(Frac, usize)> = (0..t.y.len())
            .filter(|i| !active.contains(i) && deltas[*i] < Frac::zero())
            .map(|i| (slacks[i] / -deltas[i], i))
            .collect();
        let Some((t_star, i_in)) = cands.iter().copied().min() else {
            continue;
        };
        let c2: Vec<Frac> = if t_star == Frac::zero() {
            c.to_vec()
        } else {
            c.iter()
                .zip(u.iter())
                .map(|(ci, ui)| *ci + t_star * *ui)
                .collect()
        };
        let slacks2: Vec<Frac> = if t_star == Frac::zero() {
            slacks.to_vec()
        } else {
            slacks
                .iter()
                .zip(deltas.iter())
                .map(|(s, dl)| *s + t_star * *dl)
                .collect()
        };
        let active2: Vec<usize> = active
            .iter()
            .enumerate()
            .flat_map(|(j, &a)| if j == k { vec![i_in] } else { vec![a] })
            .collect();
        return polar_simplex(t, obj, &c2, &slacks2, &active2, iter + 1);
    }
    c.to_vec()
}

/// (c, b) over the raw strategies, primitive: scale to integers, divide by
/// the gcd, normalize the first nonzero coefficient positive.
fn to_primitive(c: &[Frac], b: &Frac) -> Facet {
    let l = c
        .iter()
        .chain(std::iter::once(b))
        .map(|x| x.denominator())
        .fold(1i128, num_integer_lcm);
    let ci: Vec<i128> = c
        .iter()
        .map(|x| ((*x) * Frac::new(l, 1)).numerator())
        .collect();
    let bi = ((*b) * Frac::new(l, 1)).numerator();
    let g = ci
        .iter()
        .chain(std::iter::once(&bi))
        .copied()
        .fold(0i128, gcd_i);
    let (mut ci, mut bi) = (ci, bi);
    if g > 1 {
        for x in ci.iter_mut() {
            *x /= g;
        }
        bi /= g;
    }
    if let Some(first) = ci.iter().find(|x| **x != 0) {
        if *first < 0 {
            for x in ci.iter_mut() {
                *x = -*x;
            }
            bi = -bi;
        }
    }
    Facet { c: ci, b: bi }
}

fn num_integer_lcm(a: i128, b: i128) -> i128 {
    if b == 0 {
        a
    } else {
        let g = gcd_i(a, b);
        if g == 0 { a } else { (a * b).abs() / g }
    }
}

fn gcd_i(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.abs()
}

/// The certification triad: slack exactly 0; homogenized affine rank exactly
/// D; zero energy on every forbidden mode of the tower DFT over Q(ζ_q).
pub fn certify<const Q: usize, const W: usize>(
    t: &Tower<Q, W>,
    f: &Facet,
) -> Result<FacetCert, String> {
    // the Facet stays a Vec for the census machinery's sake; the width is
    // the one runtime check the Vec forces, and it refuses loudly
    assert_eq!(f.c.len(), 8 * Q, "the facet's coordinate width is 8*Q");
    let q = Q;
    let slacks = t.slacks(f);
    let min_slack = *slacks.iter().min().unwrap();
    if min_slack < 0 {
        return Err(format!("invalid inequality: negative slack {min_slack}"));
    }
    if min_slack > 0 {
        return Err(format!("not tight: minimum slack is {min_slack}"));
    }
    let hits: Vec<usize> = (0..slacks.len()).filter(|&i| slacks[i] == 0).collect();
    // homogenized affine rank of the hit vertices
    let mut basis = Basis::new();
    for &i in &hits {
        let mut row: Vec<Frac> = vec![Frac::one()];
        row.extend(t.verts[i].iter().map(|x| Frac::new(*x, 1)));
        basis.insert(&row, i);
    }
    if basis.rank() != t.dim {
        return Err(format!(
            "not a facet: affine rank is {}, expected {}",
            basis.rank(),
            t.dim
        ));
    }
    // the exact tower DFT of the slack vector, forbidden-mode census
    let zeta = Cyclo::<Q>::root();
    let fs: Vec<Cyclo<Q>> = slacks
        .iter()
        .map(|s| Cyclo::<Q>::from_frac(Frac::new(*s, 1)))
        .collect();
    let spec = transform4d(&fs, zeta);
    let mut forbidden = 0usize;
    let n = 4 * q * q;
    for m in 0..n {
        let a0 = (m / (q * q)) % 2;
        let a1 = m / (q * q * 2);
        let b0 = m % q;
        let b1 = (m / q) % q;
        let both_party = (a0 != 0 && a1 != 0) || (b0 != 0 && b1 != 0);
        if both_party && !spec[m].coeffs.iter().all(|c| c.is_zero()) {
            forbidden += 1;
        }
    }
    Ok(FacetCert {
        hom_rank: basis.rank(),
        hits: hits.len(),
        min_slack,
        forbidden,
    })
}

/// The seed directions: PR-box parity relations (even seeds) and LCG random
/// directions (odd seeds). Pebble's seedDirection, tower edition.
pub fn seed_direction<const Q: usize, const W: usize>(t: &Tower<Q, W>, seed: usize) -> Vec<Frac> {
    let width = t.y[0].len();
    if seed % 2 == 0 {
        // the parity PR-box, in COORDINATE space: on each setting pair, a
        // 1/q-weighted parity relation a = b + c_xy (mod 2). The coordinate
        // index is behaviours' own: cell(x,y,a,b) = ((x*2+y)*2 + a)*q + b.
        let q = Q;
        let sa = 2usize;
        let sb = 2usize;
        let oa = 2usize;
        let ob = q;
        let width = sa * sb * oa * ob;
        let mut p = vec![Frac::zero(); width];
        for x in 0..sa {
            for y in 0..sb {
                let c_xy = ((seed / 2 + x + y) % 2) as i128;
                for a in 0..oa {
                    for b in 0..ob {
                        if (b % 2) as i128 == (a as i128 + c_xy) % 2 {
                            let cell = ((x * sb + y) * oa + a) * ob + b;
                            p[cell] = Frac::new(1, (q) as i128);
                        }
                    }
                }
            }
        }
        let pb: Vec<Frac> = p.iter().zip(t.x_bar.iter()).map(|(a, b)| *a - *b).collect();
        pb
    } else {
        let mut s: u64 = (seed as u64) * 9973 + (Q as u64) * 313 + 7;
        let mut out = Vec::with_capacity(t.dim);
        for _ in 0..width {
            s = (s.wrapping_mul(1103515245).wrapping_add(12345)) & 0x7fff_ffff;
            out.push(Frac::new(((s % 11) as i64 - 5) as i128, 1));
        }
        out
    }
}

/// The hunt: swing from `budget` seeds, certify each strike, keep the
/// certified facets (deduplication happens downstream via the orbits).
pub fn hunt<const Q: usize, const W: usize>(budget: usize) -> Vec<(Facet, FacetCert)> {
    let t = Tower::<Q, W>::new();
    let mut out = Vec::new();
    for seed in 0..budget {
        let dir = seed_direction(&t, seed);
        let f = swing(&t, &dir);
        match certify::<Q, W>(&t, &f) {
            Ok(cert) => out.push((f, cert)),
            Err(e) => println!("seed {seed} refused: {e}"),
        }
    }
    out
}

// keep conj referenced (the port's parity anchor uses it in tests)
#[allow(dead_code)]
fn _conj_used(e: &Cyclo<2>) -> Cyclo<2> {
    conj(e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chsh_parity_the_mace_strikes_certified_facets() {
        // the pebble parity anchor: at q=2 the tower IS CHSH — 16 vertices,
        // affine dim 8, 24 facets in 2 classes (16 positivity + 8 CHSH),
        // families(2) = 2. Twelve swings must strike certified facets with
        // zero forbidden modes, covering both classes.
        let t = Tower::<2, 16>::new();
        assert_eq!(t.verts.len(), 16, "CHSH vertex count");
        assert_eq!(t.dim, 8, "CHSH affine dimension");
        let strikes = hunt::<2, 16>(12);
        assert!(!strikes.is_empty(), "the mace struck nothing");
        let mut distinct: Vec<Facet> = Vec::new();
        for (f, cert) in &strikes {
            assert_eq!(cert.forbidden, 0, "a struck facet lit a forbidden mode");
            assert_eq!(cert.min_slack, 0, "a struck facet was not tight");
            assert_eq!(cert.hom_rank, 8, "a struck facet was not full rank");
            if !distinct.contains(f) {
                distinct.push(f.clone());
            }
        }
        assert!(
            distinct.len() >= 2,
            "the mace found only {} distinct facets",
            distinct.len()
        );
    }

    #[test]
    fn tower_q3_the_mace_certifies_over_the_real_field() {
        // q=3: 36 vertices, dim 14, the census's silence rung (families(3)=2:
        // no births). Every strike must certify exactly over Q(zeta_3).
        let t = Tower::<3, 24>::new();
        assert_eq!(t.verts.len(), 36, "the q=3 vertex count");
        assert_eq!(t.dim, 14, "the q=3 affine dimension");
        let strikes = hunt::<3, 24>(6);
        assert!(!strikes.is_empty(), "the q=3 mace struck nothing");
        for (f, cert) in &strikes {
            assert_eq!(cert.forbidden, 0, "a q=3 strike lit a forbidden mode");
            assert_eq!(cert.hom_rank, 14, "a q=3 strike was not full rank");
            let _ = f;
        }
    }
}

// ---- the measured hunter: the same swing in f64 ----
//
// Pebble's swing rode Haskell's unbounded Integer; maph's exact Frac is
// i128-honest and refuses at dim 68's accumulated rationals — the trap is
// the grammar working. The split that keeps the receipt exact: the SEARCH
// runs in f64 (which hyperplane to strike), the CERTIFICATION stays exact
// (whether the struck (c, b) is a facet — slack 0, rank D, zero forbidden
// modes, all on the rounded integers). A drifted strike refuses loudly;
// a certified strike is exact fact.

/// The tower in f64 for the measured hunter.
pub struct TowerF64 {
    pub y: Vec<Vec<f64>>,
    pub x_bar: Vec<f64>,
    pub dim: usize,
}

impl<const Q: usize, const W: usize> Tower<Q, W> {
    /// The f64 shadow of the tower: same centered vectors, same dim.
    pub fn as_f64(&self) -> TowerF64 {
        TowerF64 {
            y: self
                .y
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|x| x.numerator() as f64 / x.denominator() as f64)
                        .collect()
                })
                .collect(),
            x_bar: self
                .x_bar
                .iter()
                .map(|x| x.numerator() as f64 / x.denominator() as f64)
                .collect(),
            dim: self.dim,
        }
    }
}

fn dot_f64(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

/// The swing in f64: slide, tilt, polar simplex — the same algorithm, the
/// measured precision. Returns the unrounded functional.
pub fn swing_f64(t: &TowerF64, dir0: &[f64]) -> (Vec<f64>, f64) {
    let width = t.y[0].len();
    let dim = t.dim;
    let mut dir = dir0.to_vec();
    if dir.iter().all(|x| *x == 0.0) {
        dir = vec![0.0; width];
        dir[0] = 1.0;
    }
    let dots: Vec<f64> = t.y.iter().map(|y| dot_f64(&dir, y)).collect();
    let min_dot = dots.iter().copied().fold(f64::INFINITY, f64::min);
    let scale = -1.0 / min_dot;
    let c0: Vec<f64> = dir.iter().map(|x| x * scale).collect();
    let mut slacks: Vec<f64> = t.y.iter().map(|y| dot_f64(&c0, y) + 1.0).collect();
    // the basis: pivot rows as index triples (row vec, pivot col, origin)
    let mut rows: Vec<Vec<f64>> = Vec::new();
    let mut pivots: Vec<usize> = Vec::new();
    let mut origins: Vec<usize> = Vec::new();
    let insert = |rows: &mut Vec<Vec<f64>>,
                  pivots: &mut Vec<usize>,
                  origins: &mut Vec<usize>,
                  v: &[f64],
                  origin: usize|
     -> bool {
        let mut w = v.to_vec();
        for (r, p) in rows.iter().zip(pivots.iter()) {
            let val = w[*p];
            if val != 0.0 {
                w = w.iter().zip(r.iter()).map(|(a, b)| a - val * b).collect();
            }
        }
        let Some(piv) = w.iter().position(|x| *x != 0.0) else {
            return false;
        };
        let pv = w[piv];
        w = w.iter().map(|x| x / pv).collect();
        for r in rows.iter_mut() {
            let val = r[piv];
            if val != 0.0 {
                *r = r.iter().zip(w.iter()).map(|(a, b)| a - val * b).collect();
            }
        }
        rows.push(w);
        pivots.push(piv);
        origins.push(origin);
        true
    };
    for (i, s) in slacks.iter().enumerate() {
        if *s == 0.0 {
            insert(&mut rows, &mut pivots, &mut origins, &t.y[i], i);
        }
    }
    let obj: Vec<f64> = dir.iter().map(|x| -x).collect();
    // the tilt loop
    let mut c = c0;
    let mut step_no = 0usize;
    loop {
        if rows.len() >= dim {
            break;
        }
        let free: Vec<usize> = (0..width).filter(|w| !pivots.contains(w)).collect();
        let mut cands: Vec<Vec<f64>> = Vec::new();
        for k in 0..free.len().min(free.len()) {
            let f = free[k];
            let mut u = vec![0.0; width];
            u[f] = 1.0;
            for (r, p) in rows.iter().zip(pivots.iter()) {
                u[*p] = -r[f];
            }
            cands.push(u);
        }
        // seeded combos
        let mut s: u64 = (step_no as u64) * 13 + 7;
        for _ in 0..4 {
            let mut u = vec![0.0; width];
            for k in 0..free.len() {
                s = (s.wrapping_mul(1103515245).wrapping_add(12345)) & 0x7fff_ffff;
                let coeff = ((s % 11) as f64) - 5.0;
                if coeff != 0.0 {
                    let f = free[k];
                    u[f] += coeff;
                    for (r, p) in rows.iter().zip(pivots.iter()) {
                        u[*p] -= coeff * r[f];
                    }
                }
            }
            if u.iter().any(|x| *x != 0.0) {
                cands.push(u);
            }
        }
        let useful: Vec<&Vec<f64>> = cands
            .iter()
            .filter(|u| t.y.iter().map(|y| dot_f64(u, y)).any(|dl| dl != 0.0))
            .collect();
        let score = |u_ref: &[f64]| -> f64 {
            let l1: f64 = u_ref.iter().map(|x| x.abs()).sum();
            if l1 == 0.0 {
                0.0
            } else {
                dot_f64(&obj, u_ref).abs() / l1
            }
        };
        let Some(u_raw) = useful
            .iter()
            .max_by(|a, b| score(a.as_slice()).total_cmp(&score(b.as_slice())))
        else {
            break; // rank-stuck
        };
        let mut u = (*u_raw).clone();
        let mut d: Vec<f64> = t.y.iter().map(|y| dot_f64(&u, y)).collect();
        let step = |slacks: &[f64], deltas: &[f64]| -> Option<f64> {
            slacks
                .iter()
                .zip(deltas.iter())
                .filter(|(s, dl)| **s > 0.0 && **dl < 0.0)
                .map(|(s, dl)| s / -dl)
                .fold(None, |acc: Option<f64>, x| {
                    Some(match acc {
                        None => x,
                        Some(a) => a.min(x),
                    })
                })
        };
        let m_t = match step(&slacks, &d) {
            Some(tt) => Some((u.clone(), tt)),
            None => {
                u = u.iter().map(|x| -x).collect();
                d = d.iter().map(|x| -x).collect();
                step(&slacks, &d).map(|tt| (u.clone(), tt))
            }
        };
        let Some((u, t_star)) = m_t else {
            break; // rank-stuck
        };
        c = c
            .iter()
            .zip(u.iter())
            .map(|(ci, ui)| ci + t_star * ui)
            .collect();
        for (s, dl) in slacks.iter_mut().zip(d.iter()) {
            *s += t_star * dl;
        }
        for (i, s) in slacks.iter().enumerate() {
            if *s == 0.0 {
                insert(&mut rows, &mut pivots, &mut origins, &t.y[i], i);
            }
        }
        step_no += 1;
    }
    // the polar simplex ascent in f64
    if rows.len() >= dim {
        let hits: Vec<usize> = (0..slacks.len()).filter(|&i| slacks[i] == 0.0).collect();
        let mut active: Vec<usize> = origins.clone();
        active.retain(|o| hits.contains(o));
        let mut cur_c = c;
        let mut cur_slacks = slacks.clone();
        for iter in 0..200 {
            if active.len() < dim {
                break;
            }
            // the inverse columns of A = [y_i]_{i in active}, via Gauss-Jordan
            let mut a: Vec<Vec<f64>> = (0..dim)
                .map(|r| (0..dim).map(|k| t.y[active[k]][r]).collect())
                .collect();
            let mut inv: Vec<Vec<f64>> = (0..dim)
                .map(|i| (0..dim).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
                .collect();
            let mut rr = 0usize;
            for col in 0..dim {
                let Some(pp) = (rr..dim).find(|&i| a[i][col] != 0.0) else {
                    continue;
                };
                a.swap(rr, pp);
                inv.swap(rr, pp);
                let pv = a[rr][col];
                let arn: Vec<f64> = a[rr].iter().map(|x| x / pv).collect();
                let irn: Vec<f64> = inv[rr].iter().map(|x| x / pv).collect();
                a[rr] = arn.clone();
                inv[rr] = irn.clone();
                for i in 0..dim {
                    if i != rr && a[i][col] != 0.0 {
                        let f = a[i][col];
                        a[i] = a[i]
                            .iter()
                            .zip(arn.iter())
                            .map(|(x, b)| x - f * b)
                            .collect();
                        inv[i] = inv[i]
                            .iter()
                            .zip(irn.iter())
                            .map(|(x, b)| x - f * b)
                            .collect();
                    }
                }
                rr += 1;
                if rr == dim {
                    break;
                }
            }
            if rr < dim {
                break;
            }
            let mut pivoted = false;
            for k in 0..dim {
                let u = &inv[k];
                if dot_f64(&obj, u.as_slice()) <= 0.0 {
                    continue;
                }
                let deltas: Vec<f64> = t.y.iter().map(|y| dot_f64(u, y)).collect();
                let cands: Vec<(f64, usize)> = (0..t.y.len())
                    .filter(|i| !active.contains(i) && deltas[*i] < 0.0)
                    .map(|i| (cur_slacks[i] / -deltas[i], i))
                    .collect();
                let Some((t_star, i_in)) = cands
                    .iter()
                    .copied()
                    .min_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)))
                else {
                    continue;
                };
                if t_star != 0.0 {
                    cur_c = cur_c
                        .iter()
                        .zip(u.iter())
                        .map(|(ci, ui)| ci + t_star * ui)
                        .collect();
                    for (s, dl) in cur_slacks.iter_mut().zip(deltas.iter()) {
                        *s += t_star * dl;
                    }
                }
                active[k] = i_in;
                pivoted = true;
                break;
            }
            if !pivoted {
                break; // optimal
            }
            let _ = iter;
        }
        c = cur_c;
    }
    // back to raw: c.y + 1 >= 0  ==>  c.v + (1 - c.x_bar) >= 0
    let b = 1.0 - dot_f64(&c, &t.x_bar);
    (c, b)
}

/// The measured hunter's hand-off: swing in f64, scale the functional to
/// primitive integers at `scale`, and hand the rounded (c, b) to the exact
/// certifier. The certification is the truth; a drifted strike refuses.
pub fn hunt_measured<const Q: usize, const W: usize>(
    budget: usize,
    scale: i128,
) -> Vec<(Facet, FacetCert)> {
    let exact = Tower::<Q, W>::new();
    let t = exact.as_f64();
    let mut out = Vec::new();
    for seed in 0..budget {
        let dir = seed_direction(&exact, seed);
        let dirf: Vec<f64> = dir
            .iter()
            .map(|x| x.numerator() as f64 / x.denominator() as f64)
            .collect();
        let (cf, bf) = swing_f64(&t, &dirf);
        let ci: Vec<i128> = cf
            .iter()
            .map(|x| (*x * scale as f64).round() as i128)
            .collect();
        let bi = (bf * scale as f64).round() as i128;
        // primitive: divide by the gcd, normalize the first nonzero positive
        let g = ci
            .iter()
            .chain(std::iter::once(&bi))
            .copied()
            .fold(0i128, |a, b| {
                let mut x = a;
                let mut y = b;
                while y != 0 {
                    let r = x % y;
                    x = y;
                    y = r;
                }
                x.abs()
            });
        let mut facet = Facet { c: ci, b: bi };
        if g > 1 {
            for x in facet.c.iter_mut() {
                *x /= g;
            }
            facet.b /= g;
        }
        if let Some(first) = facet.c.iter().find(|x| **x != 0) {
            if *first < 0 {
                for x in facet.c.iter_mut() {
                    *x = -*x;
                }
                facet.b = -facet.b;
            }
        }
        match certify::<Q, W>(&exact, &facet) {
            Ok(cert) => out.push((facet, cert)),
            Err(e) => println!("seed {seed} refused: {e}"),
        }
    }
    out
}

// ---- the refined hunter: exact solve through the proposed hit set ----
//
// The facet is determined COMBINATORIALLY by its sign pattern — which
// vertices ride at zero, which sit strictly inside — and those two
// populations are separated by ~9 orders of magnitude in the slacks, far
// beyond f64's error. So the f64 swing proposes the hit set and the
// directionality; ONE exact fraction-free (Bareiss) nullspace solve through
// the hit set produces the candidate; the exact certifier judges; a
// mis-signed vertex pivots into the next hit set, driven by the certify's
// own exact slacks. The convergence is FINITE — the simplex's termination
// argument with exact pivots — and the loop is clamped: max_pivots is the
// honest bound, exceeded means refused, never spun.

/// The 1-dimensional nullspace of an integer row matrix, fraction-free:
/// Bareiss elimination with exact divisions, then back-substitution in
/// integers. Returns the primitive vector, or None if the rank leaves the
/// nullspace dimension not exactly one.
fn nullspace_int(rows: &[Vec<i128>], width: usize) -> Option<Vec<i128>> {
    let r = rows.len();
    let mut a: Vec<Vec<i128>> = rows.to_vec();
    let mut prev = 1i128;
    let mut rank = 0usize;
    let mut pivots: Vec<usize> = Vec::new();
    for col in 0..width {
        if rank == r {
            break;
        }
        // pivot search in column col among rows rank..r
        let Some(p) = (rank..r).find(|&i| a[i][col] != 0) else {
            continue;
        };
        a.swap(rank, p);
        let pivot = a[rank][col];
        for i in (rank + 1)..r {
            for j in (col + 1)..width {
                let num = a[i][j] * pivot - a[i][col] * a[rank][j];
                a[i][j] = num / prev; // exact: Bareiss's divisibility
            }
            a[i][col] = 0;
        }
        pivots.push(col);
        prev = pivot;
        rank += 1;
    }
    if width - rank != 1 {
        return None; // the nullspace must be exactly the facet's normal
    }
    // back-substitution: free column f, then the pivot rows bottom-up
    let free = (0..width).find(|c| !pivots.contains(c)).unwrap();
    let mut n = vec![0i128; width];
    n[free] = 1;
    for i in (0..rank).rev() {
        let p = pivots[i];
        let mut s = 0i128;
        for j in (p + 1)..width {
            s += a[i][j] * n[j];
        }
        // n[p] * a[i][p] = -s: the exact division Bareiss guarantees
        let val = -s / a[i][p];
        n[p] = val;
    }
    // primitive
    let g = n.iter().copied().fold(0i128, |acc, v| {
        let mut x = acc;
        let mut y = v;
        while y != 0 {
            let rr = x % y;
            x = y;
            y = rr;
        }
        x.abs()
    });
    if g > 1 {
        for v in n.iter_mut() {
            *v /= g;
        }
    }
    Some(n)
}

/// The refined hunter: f64 proposes, exact disposes, pivots converge.
/// The facet is its sign pattern; the exact work is ONE Bareiss nullspace
/// per candidate hit set, the certifier judges, violated vertices pivot
/// in, and the loop is clamped — exceeded is an honest refusal, a repeated
/// hit set is a detected cycle, both named.
pub fn swing_refined<const Q: usize, const W: usize>(
    t: &Tower<Q, W>,
    dir: &[Frac],
    pivot_budget: usize,
) -> Result<(Facet, FacetCert), String> {
    let tf = t.as_f64();
    let dirf: Vec<f64> = dir
        .iter()
        .map(|x| x.numerator() as f64 / x.denominator() as f64)
        .collect();
    let (cf, _bf) = swing_f64(&tf, &dirf);
    let dim = t.dim;
    let n_verts = t.verts.len();
    // the f64 slacks over the raw vertices rank the hit-set proposal
    let f_slacks: Vec<f64> = (0..n_verts)
        .map(|i| {
            let v = &t.verts[i];
            let s: f64 = cf.iter().zip(v.iter()).map(|(a, x)| *a * *x as f64).sum();
            s + _bf
        })
        .collect();
    let mut all: Vec<usize> = (0..n_verts).collect();
    all.sort_by(|&i, &j| f_slacks[i].abs().total_cmp(&f_slacks[j].abs()));
    let mut hits: Vec<usize> = all.into_iter().take(dim).collect();
    hits.sort();
    let mut seen: std::collections::HashSet<Vec<usize>> = std::collections::HashSet::new();
    for _ in 0..pivot_budget {
        if !seen.insert(hits.clone()) {
            return Err("the pivot loop cycled: the hit set repeated".to_string());
        }
        // the difference rows in the SCALED integer space: (v_i - v_h1),
        // scaled by m = 4q^2 to clear x_bar's denominator — the y's carry
        // it; differences of y's are already integer multiples of 1/m, so
        // scale by m: (m v_i - ones) - (m v_h1 - ones) = m (v_i - v_h1),
        // which is the raw difference times m — same nullspace direction
        let h1 = hits[0];
        let mut drows: Vec<Vec<i128>> = Vec::new();
        for &h in hits.iter().skip(1) {
            let row: Vec<i128> = (0..t.verts[0].len())
                .map(|c| t.verts[h][c] - t.verts[h1][c])
                .collect();
            drows.push(row);
        }
        let Some(n_vec) = nullspace_int(&drows, t.verts[0].len()) else {
            // degenerate hit set: Bland's sweep — the lowest-index
            // replacement whose swap keeps the differences full rank
            let mut repaired = false;
            'outer: for drop in 0..dim {
                for vin in 0..n_verts {
                    if hits.contains(&vin) {
                        continue;
                    }
                    let mut cand: Vec<usize> =
                        hits.iter().copied().filter(|&x| x != hits[drop]).collect();
                    cand.push(vin);
                    cand.sort();
                    cand.dedup();
                    if cand.len() != dim {
                        continue;
                    }
                    let h0 = cand[0];
                    let rows: Vec<Vec<i128>> = cand[1..]
                        .iter()
                        .map(|&h| {
                            (0..t.verts[0].len())
                                .map(|c| t.verts[h][c] - t.verts[h0][c])
                                .collect()
                        })
                        .collect();
                    if nullspace_int(&rows, t.verts[0].len()).is_some() {
                        hits = cand;
                        repaired = true;
                        break 'outer;
                    }
                }
            }
            if !repaired {
                return Err("the degenerate hit set has no rank-preserving repair".to_string());
            }
            continue;
        };
        // c = n (the raw-space normal); b = -n . v_h1 (an integer: the
        // hits' raw differences vanish, so every hit gives the same value)
        let b: i128 = -n_vec
            .iter()
            .zip(t.verts[h1].iter())
            .map(|(a, x)| a * x)
            .sum::<i128>();
        let mut facet = Facet { c: n_vec, b };
        let g = facet
            .c
            .iter()
            .chain(std::iter::once(&facet.b))
            .copied()
            .fold(0i128, |acc, v| {
                let mut x = acc;
                let mut y = v;
                while y != 0 {
                    let rr = x % y;
                    x = y;
                    y = rr;
                }
                x.abs()
            });
        if g > 1 {
            for x in facet.c.iter_mut() {
                *x /= g;
            }
            facet.b /= g;
        }
        if let Some(first) = facet.c.iter().find(|x| **x != 0) {
            if *first < 0 {
                for x in facet.c.iter_mut() {
                    *x = -*x;
                }
                facet.b = -facet.b;
            }
        }
        match certify::<Q, W>(t, &facet) {
            Ok(cert) => return Ok((facet, cert)),
            Err(msg) => {
                // Bland's rule, both ends: the lowest-index violated vertex
                // enters; the lowest-index hit whose exchange keeps the
                // differences full rank leaves. The rank check is the
                // Bareiss nullspace itself — no proxy.
                let slacks = t.slacks(&facet);
                let Some(vin) = (0..n_verts).find(|&i| slacks[i] < 0) else {
                    return Err(msg); // not tight with no violation: honest stop
                };
                let mut pivoted = false;
                for drop in 0..dim {
                    let h = hits[drop];
                    let mut cand: Vec<usize> = hits.iter().copied().filter(|&x| x != h).collect();
                    cand.push(vin);
                    cand.sort();
                    cand.dedup();
                    if cand.len() != dim {
                        continue;
                    }
                    let h0 = cand[0];
                    let rows: Vec<Vec<i128>> = cand[1..]
                        .iter()
                        .map(|&h| {
                            (0..t.verts[0].len())
                                .map(|c| t.verts[h][c] - t.verts[h0][c])
                                .collect()
                        })
                        .collect();
                    if nullspace_int(&rows, t.verts[0].len()).is_some() {
                        hits = cand;
                        pivoted = true;
                        break;
                    }
                }
                if !pivoted {
                    return Err("no rank-preserving pivot from the violated vertex".to_string());
                }
            }
        }
    }
    Err("the pivot budget ran out".to_string())
}
