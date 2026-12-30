//! The SU(2) link field on the square torus: the binary tetrahedral group.
//!
//! The 2-Sylow's own torus — the square 2-grid chart the workbench already
//! maps — with links in the 24-element binary tetrahedral group `2T`, the
//! quaternion analogue of the 27 monomials of `su3`: all unit quaternions
//! of the Hurwitz form, the eight units `±1, ±i, ±j, ±k` (the quaternion
//! group Q8 = the 2-Sylow, order `2³`) and the sixteen halves
//! `(±1 ± i ± j ± k)/2`. `2T = Q8 ⋊ Z/3`.
//!
//! A unit is stored as `[a, b, c, d]` (each in `-2..=2`) meaning the
//! quaternion `(a + b i + c j + d k)/2` with `a² + b² + c² + d² = 4`, so
//! the quaternion product is exact integer arithmetic: multiply the two
//! quadruples as quaternions and halve.
//!
//! - Plaquettes are the unit squares: `one(x,y) · two(x+1,y) ·
//!   one(x,y+1)^{-1} · two(x,y)^{-1}`. The fundamental trace is
//!   `tr H = 2 Re H = a` (an integer), and the plaquette action is
//!   `2 − tr = 2 − a` in `0..=4` (`lattice_qcd`'s `6 − 2 Re tr` scale for
//!   the 27-group has the same shape; the identity is 0 and the centre
//!   element `−1` is the maximum 4).
//! - Gauge group at a site: any of the 24 units;
//!   `U_mu(x) -> G(x) U_mu(x) G(x+mu)^{-1}`; the action is invariant.
//! - `relax_sweep`: the greedy 24-state move (multiply a link on the left
//!   by whichever unit most lowers the two plaquettes sharing it).
//! - `LinkLattice` (see `thermal`) gives it the exact integer Metropolis
//!   sweep: the 24-state link field with a frozen Boltzmann table
//!   fluctuates reproducibly.
//!
//! Search terms: SU(2) lattice, su2 torus, quaternions, binary tetrahedral
//! group, Hurwitz units, Q8, 2-Sylow links, plaquette, Wilson action,
//! gauge transform, Metropolis.

// the no_std build has no prelude Vec/vec!; those come from alloc
#[cfg(not(feature = "std"))]
use alloc::vec;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use super::thermal::LinkLattice;
use super::triangular::Triangular;

/// A unit of the binary tetrahedral group `2T ⊂ SU(2)`: the quaternion
/// `(a + b i + c j + d k)/2` with `a² + b² + c² + d² = 4` and `a..d` even
/// or odd all together. The eight `±1, ±i, ±j, ±k` have one entry `±2`;
/// the sixteen halves have all four entries `±1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hurwitz {
    pub v: [i8; 4],
}

/// The identity quaternion `1` = `[2, 0, 0, 0]`.
pub const IDENTITY: Hurwitz = Hurwitz { v: [2, 0, 0, 0] };

/// The quaternion product, exact in integer arithmetic: multiply the
/// quadruples as quaternions and halve (the result is again in the group).
pub const fn mul(a: &Hurwitz, b: &Hurwitz) -> Hurwitz {
    let (a0, a1, a2, a3) = (a.v[0] as i32, a.v[1] as i32, a.v[2] as i32, a.v[3] as i32);
    let (b0, b1, b2, b3) = (b.v[0] as i32, b.v[1] as i32, b.v[2] as i32, b.v[3] as i32);
    let r0 = (a0 * b0 - a1 * b1 - a2 * b2 - a3 * b3) / 2;
    let r1 = (a0 * b1 + a1 * b0 + a2 * b3 - a3 * b2) / 2;
    let r2 = (a0 * b2 - a1 * b3 + a2 * b0 + a3 * b1) / 2;
    let r3 = (a0 * b3 + a1 * b2 - a2 * b1 + a3 * b0) / 2;
    Hurwitz {
        v: [r0 as i8, r1 as i8, r2 as i8, r3 as i8],
    }
}

/// The conjugate (and, for a unit, the inverse): negate the imaginary part.
pub const fn conj(a: &Hurwitz) -> Hurwitz {
    Hurwitz {
        v: [a.v[0], -a.v[1], -a.v[2], -a.v[3]],
    }
}

/// The fundamental trace `tr = 2 Re = a` (an integer in `-2..=2`).
pub const fn trace(a: &Hurwitz) -> i32 {
    a.v[0] as i32
}

/// The plaquette action `2 − tr ∈ 0..=4`: 0 for the identity, 4 for the
/// centre element `−1`.
pub const fn action_of(a: &Hurwitz) -> i32 {
    2 - trace(a)
}

/// All 24 units of `2T`: the 8 axis units then the 16 halves.
pub const fn elements() -> [Hurwitz; 24] {
    let mut out = [IDENTITY; 24];
    let mut k = 0usize;
    let mut axis = 0usize;
    while axis < 4 {
        let mut s = 0usize;
        while s < 2 {
            let sign: i8 = if s == 0 { 1 } else { -1 };
            let mut v = [0i8; 4];
            v[axis] = 2 * sign;
            out[k] = Hurwitz { v };
            k += 1;
            s += 1;
        }
        axis += 1;
    }
    let mut mask = 0usize;
    while mask < 16 {
        let mut v = [0i8; 4];
        let mut b = 0usize;
        while b < 4 {
            v[b] = if (mask >> b) & 1 == 1 { 1 } else { -1 };
            b += 1;
        }
        out[k] = Hurwitz { v };
        k += 1;
        mask += 1;
    }
    out
}

/// The 24 units, materialised once.
pub const UNITS: [Hurwitz; 24] = elements();

/// The Z/3 generator of `2T = Q8 ⋊ Z/3`: the order-3 unit
/// `ω = (−1 + i + j + k)/2` (the quaternion analogue of `su3`'s clock).
pub const OMEGA: Hurwitz = Hurwitz { v: [-1, 1, 1, 1] };

/// `ω^{-1} = ω²`, the conjugate of `OMEGA`.
pub const OMEGA_INV: Hurwitz = conj(&OMEGA);

/// Is this unit in the quaternion group `Q8` (one of the 8 axis units)?
pub const fn is_q8(u: &Hurwitz) -> bool {
    let mut nonzero = 0u8;
    if u.v[0] != 0 {
        nonzero += 1;
    }
    if u.v[1] != 0 {
        nonzero += 1;
    }
    if u.v[2] != 0 {
        nonzero += 1;
    }
    if u.v[3] != 0 {
        nonzero += 1;
    }
    nonzero == 1
}

/// The `Z/3` coset `k` in `u = ω^k · q`, `q ∈ Q8` (the three cosets of the
/// Sylow-2 `Q8` in `2T`).
pub const fn coset(u: &Hurwitz) -> u8 {
    if is_q8(u) {
        0
    } else if is_q8(&mul(&OMEGA_INV, u)) {
        1
    } else {
        2
    }
}

/// The `Q8` part `q` of `u = ω^k · q`.
pub const fn q8_part(u: &Hurwitz) -> Hurwitz {
    let k = coset(u);
    if k == 0 {
        *u
    } else if k == 1 {
        mul(&OMEGA_INV, u)
    } else {
        let w2 = mul(&OMEGA_INV, &OMEGA_INV);
        mul(&w2, u)
    }
}

/// The three bitplanes of the `Q8` part — the `2³`: `[sign, axis_lo,
/// axis_hi]`, where the axis is `0..=3` for `{1, i, j, k}` and the sign
/// is 1 for the negated unit. Read as cyan, magenta and yellow ink.
pub const fn q8_bits(u: &Hurwitz) -> [u8; 3] {
    let q = q8_part(u);
    let mut axis = 0u8;
    let mut sign = 0u8;
    let mut i = 0usize;
    while i < 4 {
        if q.v[i] != 0 {
            axis = i as u8;
            sign = if q.v[i] < 0 { 1 } else { 0 };
        }
        i += 1;
    }
    [sign, axis & 1, (axis >> 1) & 1]
}

fn at<const N: usize>(x: usize, y: usize) -> usize {
    (y % N) * N + (x % N)
}

/// The SU(2) link field on the square `N x N` torus: two units per site,
/// one along x (`one`), one along y (`two`), stored at the source site in
/// row-major order `y * N + x`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Su2Links<const N: usize> {
    pub one: Vec<Hurwitz>,
    pub two: Vec<Hurwitz>,
}

impl<const N: usize> Su2Links<N> {
    /// The vacuum: every link the identity. Action zero.
    pub fn vacuum() -> Self {
        let n = N * N;
        Su2Links {
            one: vec![IDENTITY; n],
            two: vec![IDENTITY; n],
        }
    }

    /// The link at `(x, y)` in direction `dir` (0: x, 1: y).
    pub fn link(&self, dir: usize, x: usize, y: usize) -> Hurwitz {
        let i = at::<N>(x, y);
        if dir % 2 == 0 {
            self.one[i]
        } else {
            self.two[i]
        }
    }

    /// A mutable reference to the same link.
    pub fn link_mut(&mut self, dir: usize, x: usize, y: usize) -> &mut Hurwitz {
        let i = at::<N>(x, y);
        if dir % 2 == 0 {
            &mut self.one[i]
        } else {
            &mut self.two[i]
        }
    }
}

/// The plaquette holonomy at `(x, y)`: `one(x,y) · two(x+1,y) ·
/// one(x,y+1)^{-1} · two(x,y)^{-1}`.
pub fn plaquette<const N: usize>(l: &Su2Links<N>, x: usize, y: usize) -> Hurwitz {
    let x1 = Triangular::<N>::wrap(x as i32 + 1);
    let y1 = Triangular::<N>::wrap(y as i32 + 1);
    mul(
        &mul(
            &mul(&l.link(0, x, y), &l.link(1, x1, y)),
            &conj(&l.link(0, x, y1)),
        ),
        &conj(&l.link(1, x, y)),
    )
}

/// The Wilson action: the sum of `2 − tr` over all `N²` plaquettes.
pub fn action<const N: usize>(l: &Su2Links<N>) -> i64 {
    let mut total = 0i64;
    for y in 0..N {
        for x in 0..N {
            total += action_of(&plaquette(l, x, y)) as i64;
        }
    }
    total
}

/// The gauge transformation at every site: `U_mu(x) -> G(x) U_mu(x)
/// G(x + mu)^{-1}`, `g` indexed like a site (`y * N + x`).
pub fn gauge_transform<const N: usize>(l: &mut Su2Links<N>, g: &[Hurwitz]) {
    assert_eq!(g.len(), N * N, "one unit per site");
    for y in 0..N {
        for x in 0..N {
            let site = g[y * N + x];
            for dir in 0..2usize {
                let (nx, ny) = Triangular::<N>::neighbour(x, y, dir);
                let target = g[ny * N + nx];
                let dressed = mul(&mul(&site, &l.link(dir, x, y)), &conj(&target));
                *l.link_mut(dir, x, y) = dressed;
            }
        }
    }
}

/// The Wilson loop that winds once around the torus: `axis = 0` is the
/// product of the `one` links along row 0, `axis = 1` the product of the
/// `two` links along column 0.
pub fn winding_loop<const N: usize>(l: &Su2Links<N>, axis: usize) -> Hurwitz {
    let mut product = IDENTITY;
    for k in 0..N {
        let link = if axis == 0 {
            l.link(0, k, 0)
        } else {
            l.link(1, 0, k)
        };
        product = mul(&product, &link);
    }
    product
}

fn adjoint_sum<const N: usize>(l: &Su2Links<N>, a: (usize, usize), b: (usize, usize)) -> i32 {
    action_of(&plaquette(l, a.0, a.1)) + action_of(&plaquette(l, b.0, b.1))
}

/// The two plaquettes sharing link `(dir, x, y)`:
/// `one(x,y)` sits in the plaquettes at `(x,y)` and `(x,y-1)`;
/// `two(x,y)` sits in `(x,y)` and `(x-1,y)`.
fn touching<const N: usize>(dir: usize, x: usize, y: usize) -> ((usize, usize), (usize, usize)) {
    let xm = Triangular::<N>::wrap(x as i32 - 1);
    let ym = Triangular::<N>::wrap(y as i32 - 1);
    match dir % 2 {
        0 => ((x, y), (x, ym)),
        _ => ((x, y), (xm, y)),
    }
}

/// One greedy sweep of the SU(2) links: for every link in turn, try all
/// 24 left-multipliers `g · U` and keep the one that most lowers the
/// action of the two plaquettes sharing the link. Returns how many links
/// changed.
pub fn relax_sweep<const N: usize>(l: &mut Su2Links<N>) -> u64 {
    let mut moved = 0u64;
    for y in 0..N {
        for x in 0..N {
            for dir in 0..2usize {
                let (a, b) = touching::<N>(dir, x, y);
                let before = adjoint_sum(l, a, b);
                let original = l.link(dir, x, y);
                let mut best = original;
                let mut best_action = before;
                for &el in UNITS.iter() {
                    let candidate = mul(&el, &original);
                    *l.link_mut(dir, x, y) = candidate;
                    let after = adjoint_sum(l, a, b);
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

impl<const N: usize> LinkLattice for Su2Links<N> {
    type Link = Hurwitz;
    const ELEMENTS: &'static [Hurwitz] = &UNITS;

    fn len(&self) -> usize {
        2 * N * N
    }

    fn link(&self, i: usize) -> Hurwitz {
        if i < N * N {
            self.one[i]
        } else {
            self.two[i - N * N]
        }
    }

    fn set(&mut self, i: usize, value: Hurwitz) {
        if i < N * N {
            self.one[i] = value;
        } else {
            self.two[i - N * N] = value;
        }
    }

    fn left_mul(a: Hurwitz, g: Hurwitz) -> Hurwitz {
        mul(&g, &a)
    }

    fn local_action(&self, i: usize) -> i32 {
        let (dir, site) = if i < N * N { (0, i) } else { (1, i - N * N) };
        let (x, y) = (site % N, site / N);
        let (a, b) = touching::<N>(dir, x, y);
        adjoint_sum(self, a, b)
    }
}

/// The Wilson loop of the `w` by `h` rectangle whose lower-left corner is
/// `(x0, y0)`: `w` steps along `+x`, `h` along `+y`, `w` back along `-x`,
/// `h` back along `-y`, as one group element. Its trace `trace` is the
/// gauge-invariant observable; `h = 0` is a spatial line, `w, h` both
/// nonzero a loop.
pub fn wilson_loop<const N: usize>(
    l: &Su2Links<N>,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
) -> Hurwitz {
    let mut u = IDENTITY;
    let mut x = x0 % N;
    let mut y = y0 % N;
    for _ in 0..w {
        u = mul(&u, &l.link(0, x, y));
        x = (x + 1) % N;
    }
    for _ in 0..h {
        u = mul(&u, &l.link(1, x, y));
        y = (y + 1) % N;
    }
    for _ in 0..w {
        x = (x + N - 1) % N;
        u = mul(&u, &conj(&l.link(0, x, y)));
    }
    for _ in 0..h {
        y = (y + N - 1) % N;
        u = mul(&u, &conj(&l.link(1, x, y)));
    }
    u
}
