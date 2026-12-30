//! The colour link field on the triangular torus.
//!
//! The non-abelian completion of the 3-colouring. Each of the triangular
//! lattice's three bond families — `one` along `a1 = (1, 0)`, `two` along
//! `a2 = (0, 1)`, `three` along `a2 - a1 = (-1, 1)` — carries a
//! [`Monomial`], the 27-element monomial `SU(3)` subgroup of `su3`
//! (permutation × phase trit). The link variable is the colour gauge
//! field; its perturbative excitations around the vacuum are the
//! gluon-like modes, and the centre (the clock element) is the Z/3
//! colour charge the 3-colouring already labels.
//!
//! - Plaquettes are the **triangles**: the upward triangle at `(x, y)`
//!   has holonomy `one(x,y) · three(x+1,y) · two(x,y)^{-1}`, the
//!   downward one `one(x,y) · two(x+1,y-1)^{-1} · three(x+1,y-1)`. The
//!   action is `lattice_qcd::action_of` applied to every holonomy
//!   (`6S = 6 - 2 Re tr H`, an integer in `0..=9` per triangle), summed
//!   over all `2 N²` triangles.
//! - Gauge group at a site: any `Monomial`; the link transforms
//!   `U -> G(x) U G(x+mu)^{-1}` and the action is invariant.
//! - The flat sector: the link `clock^{Δc}` of the 3-colouring is pure
//!   gauge (`G = clock^{-c}`), action zero, with the two torus Wilson
//!   loops equal to `clock^{twist}` and `clock^{-twist}` — a Z/3 centre
//!   flux when `3 ∤ N` (the colour slip).
//! - `relax_sweep` is the greedy 27-state move: multiply a link on the
//!   left by whichever Monomial most lowers the two triangles sharing it
//!   (the non-abelian mirror of `pipeline::link::relax_sweep`).
//!
//! Search terms: colour links, color lattice, triangular lattice QCD,
//! Monomial link, triangle plaquette, Wilson action, gauge transform,
//! centre flux, 27-group, gluon.

// the no_std build has no prelude Vec/vec!; those come from alloc
#[cfg(not(feature = "std"))]
use alloc::vec;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use super::lattice_qcd::action_of;
use super::su3::{Monomial, TheMonomialGroupCloses};
use super::thermal::LinkLattice;
use super::triangular::Triangular;

fn at<const N: usize>(x: usize, y: usize) -> usize {
    (y % N) * N + (x % N)
}

/// The colour link field: three `Monomial` per site, one per bond family,
/// the link stored at its source site (row-major `y * N + x`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorLinks<const N: usize> {
    /// The link along `a1 = (1, 0)`: `(x, y) -> (x + 1, y)`.
    pub one: Vec<Monomial>,
    /// The link along `a2 = (0, 1)`: `(x, y) -> (x, y + 1)`.
    pub two: Vec<Monomial>,
    /// The link along `a2 - a1 = (-1, 1)`: `(x, y) -> (x - 1, y + 1)`.
    pub three: Vec<Monomial>,
}

impl<const N: usize> ColorLinks<N> {
    /// The vacuum: every link the identity. Action zero.
    pub fn vacuum() -> Self {
        let id = Monomial::identity();
        let n = N * N;
        ColorLinks {
            one: vec![id; n],
            two: vec![id; n],
            three: vec![id; n],
        }
    }

    /// The abelian flat sector from the 3-colouring: `one = three = clock`
    /// (the colour gains +1 along `a1` and along `a2 - a1`), `two =
    /// clock²` (it loses 1 along `a2`). Contractible triangles have
    /// identity holonomy; the torus winding loops carry `clock^{twist}`.
    pub fn flat_colouring() -> Self {
        let clock = Monomial::clock();
        let clock2 = clock.mul(&clock);
        let n = N * N;
        ColorLinks {
            one: vec![clock; n],
            two: vec![clock2; n],
            three: vec![clock; n],
        }
    }

    /// The link at `(x, y)` in direction `dir` (0: a1, 1: a2, 2: a2 − a1).
    pub fn link(&self, dir: usize, x: usize, y: usize) -> Monomial {
        let i = at::<N>(x, y);
        match dir % 3 {
            0 => self.one[i],
            1 => self.two[i],
            _ => self.three[i],
        }
    }

    /// A mutable reference to the same link, for the sweep.
    pub fn link_mut(&mut self, dir: usize, x: usize, y: usize) -> &mut Monomial {
        let i = at::<N>(x, y);
        match dir % 3 {
            0 => &mut self.one[i],
            1 => &mut self.two[i],
            _ => &mut self.three[i],
        }
    }
}

/// The holonomy around the upward triangle at `(x, y)` — the vertices
/// `(x, y)`, `(x + 1, y)`, `(x, y + 1)` — the product
/// `one(x, y) · three(x + 1, y) · two(x, y)^{-1}`.
pub fn holonomy_up<const N: usize>(l: &ColorLinks<N>, x: usize, y: usize) -> Monomial {
    let x1 = Triangular::<N>::wrap(x as i32 + 1);
    l.link(0, x, y)
        .mul(&l.link(2, x1, y))
        .mul(&l.link(1, x, y).inverse())
}

/// The holonomy around the downward triangle at `(x, y)` — the vertices
/// `(x, y)`, `(x + 1, y)`, `(x + 1, y - 1)` — the product
/// `one(x, y) · two(x + 1, y - 1)^{-1} · three(x + 1, y - 1)`.
pub fn holonomy_down<const N: usize>(l: &ColorLinks<N>, x: usize, y: usize) -> Monomial {
    let x1 = Triangular::<N>::wrap(x as i32 + 1);
    let ym = Triangular::<N>::wrap(y as i32 - 1);
    l.link(0, x, y)
        .mul(&l.link(1, x1, ym).inverse())
        .mul(&l.link(2, x1, ym))
}

/// The colour action in sixths: `6 S = Σ (6 - 2 Re tr H)` over all `2 N²`
/// triangles, each term `lattice_qcd::action_of` (an integer in `0..=9`).
pub fn action<const N: usize>(l: &ColorLinks<N>) -> i64 {
    let mut total = 0i64;
    for y in 0..N {
        for x in 0..N {
            total += action_of(&holonomy_up(l, x, y)) as i64;
            total += action_of(&holonomy_down(l, x, y)) as i64;
        }
    }
    total
}

/// The gauge transformation at every site: `U_mu(x) -> G(x) U_mu(x)
/// G(x + mu)^{-1}`, `g` indexed like a site (`y * N + x`). The action is
/// invariant; the vacuum dressed by `G = clock^{-c}` is the flat colouring.
pub fn gauge_transform<const N: usize>(l: &mut ColorLinks<N>, g: &[Monomial]) {
    assert_eq!(g.len(), N * N, "one Monomial per site");
    for y in 0..N {
        for x in 0..N {
            let site = g[y * N + x];
            for dir in 0..3usize {
                let (nx, ny) = Triangular::<N>::neighbour(x, y, dir);
                let dressed = site.mul(&l.link(dir, x, y)).mul(&g[ny * N + nx].inverse());
                *l.link_mut(dir, x, y) = dressed;
            }
        }
    }
}

/// The Wilson loop that winds once around the torus: `axis = 0` is the
/// product of the `one` links along row 0 (the `a1` wrap), `axis = 1` the
/// product of the `two` links along column 0 (the `a2` wrap).
pub fn winding_loop<const N: usize>(l: &ColorLinks<N>, axis: usize) -> Monomial {
    let mut product = Monomial::identity();
    for k in 0..N {
        let link = if axis == 0 {
            l.link(0, k, 0)
        } else {
            l.link(1, 0, k)
        };
        product = product.mul(&link);
    }
    product
}

fn triangle_sum<const N: usize>(
    l: &ColorLinks<N>,
    up: (usize, usize),
    down: (usize, usize),
) -> i64 {
    action_of(&holonomy_up(l, up.0, up.1)) as i64
        + action_of(&holonomy_down(l, down.0, down.1)) as i64
}

/// One greedy sweep of the colour links: for every link in turn, try all
/// 27 left-multipliers `g · U` and keep the one that most lowers the
/// action of the two triangles that share the link. Returns the number of
/// links that changed.
pub fn relax_sweep<const N: usize>(l: &mut ColorLinks<N>) -> u64 {
    let elements = TheMonomialGroupCloses::elements();
    let mut moved = 0u64;
    for y in 0..N {
        for x in 0..N {
            let xm = Triangular::<N>::wrap(x as i32 - 1);
            let yr = Triangular::<N>::wrap(y as i32 + 1);
            for dir in 0..3usize {
                // the two triangles that share this link
                let (up, down) = match dir {
                    0 => ((x, y), (x, y)),
                    1 => ((x, y), (xm, yr)),
                    _ => ((xm, y), (xm, yr)),
                };
                let before = triangle_sum(l, up, down);
                let original = l.link(dir, x, y);
                let mut best = original;
                let mut best_action = before;
                for &el in elements.iter() {
                    let candidate = el.mul(&original);
                    *l.link_mut(dir, x, y) = candidate;
                    let after = triangle_sum(l, up, down);
                    if after < best_action {
                        best_action = after;
                        best = candidate;
                    }
                }
                *l.link_mut(dir, x, y) = best;
                if best_action < before {
                    moved += 1;
                }
            }
        }
    }
    moved
}

impl<const N: usize> LinkLattice for ColorLinks<N> {
    type Link = Monomial;
    const ELEMENTS: &'static [Monomial] = &TheMonomialGroupCloses::elements();

    fn len(&self) -> usize {
        3 * N * N
    }

    fn link(&self, i: usize) -> Monomial {
        let (dir, site) = (i / (N * N), i % (N * N));
        ColorLinks::<N>::link(self, dir, site % N, site / N)
    }

    fn set(&mut self, i: usize, value: Monomial) {
        let (dir, site) = (i / (N * N), i % (N * N));
        *self.link_mut(dir, site % N, site / N) = value;
    }

    fn left_mul(a: Monomial, g: Monomial) -> Monomial {
        g.mul(&a)
    }

    fn local_action(&self, i: usize) -> i32 {
        let (dir, site) = (i / (N * N), i % (N * N));
        let (x, y) = (site % N, site / N);
        let xm = Triangular::<N>::wrap(x as i32 - 1);
        let yr = Triangular::<N>::wrap(y as i32 + 1);
        let (up, down) = match dir {
            0 => ((x, y), (x, y)),
            1 => ((x, y), (xm, yr)),
            _ => ((xm, y), (xm, yr)),
        };
        triangle_sum(self, up, down) as i32
    }
}

/// The Wilson loop of the `w` by `h` parallelogram whose corner is
/// `(x0, y0)`: `w` steps along `a1`, `h` along `a2`, `w` back along
/// `-a1`, `h` back along `-a2`, as one group element. Its
/// `lattice_qcd::real_trace_times_two` is the gauge-invariant observable.
pub fn wilson_loop<const N: usize>(
    l: &ColorLinks<N>,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
) -> Monomial {
    let mut u = Monomial::identity();
    let (mut x, mut y) = (x0 % N, y0 % N);
    for _ in 0..w {
        u = u.mul(&l.link(0, x, y));
        x = (x + 1) % N;
    }
    for _ in 0..h {
        u = u.mul(&l.link(1, x, y));
        y = (y + 1) % N;
    }
    for _ in 0..w {
        x = (x + N - 1) % N;
        u = u.mul(&l.link(0, x, y).inverse());
    }
    for _ in 0..h {
        y = (y + N - 1) % N;
        u = u.mul(&l.link(1, x, y).inverse());
    }
    u
}
