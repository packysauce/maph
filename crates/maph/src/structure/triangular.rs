//! The triangular lattice (the hex grid) on a torus: coil, colour, turn.
//!
//! The triangular lattice is the square lattice plus one diagonal per
//! cell, and that diagonal is a closed helical winding around the torus:
//! the coil. Two charts of the same `N x N` torus live here:
//!
//! - `Triangular<N>` — axial coordinates (`a1 = (1, 0)`, `a2 = (0, 1)`
//!   at 60°): the six directions in 60° order, the 60° turn (which
//!   cycles the directions and negates the colour), the 120° turn
//!   (which fixes the 3-colouring), and the winding order of a coil
//!   direction in `(Z/N)²`.
//! - `Coil<N, P, Q>` — the square `N x N` torus (the existing 2-grid
//!   chart, the one the playground already maps onto the donut) with
//!   one extra bond family `(x, y) <-> (x + P, y + Q)`: the magnet-coil
//!   winding. `(P, Q) = (1, 1)` is the triangular lattice in the square
//!   chart; `triangular()` is true exactly when `|P| = |Q| = 1`, and
//!   `has_triangles()` has the same answer by a brute-force check.
//!
//! The 3-colouring is `(x - y) mod 3` in axial coordinates and
//! `x + y mod 3` on the `(1, 1)` coil; every triangle carries all three
//! colours. It descends to the torus iff 3 divides `N`; otherwise it
//! picks up a `Z/3` holonomy: going once round `+x` shifts the colour
//! by `twist()` (a colour slip — 256 = 3·85 + 1, so the 256 torus has
//! `twist() = 1`).
//!
//! Search terms: triangular lattice, hexagonal grid, hex grid, honeycomb,
//! A2, Eisenstein, 3-colouring, three-colouring, trit, colour, coil,
//! winding, magnet coil, torus.

use super::chart::Chart;

/// The six neighbour offsets of the triangular lattice in axial
/// coordinates, in 60° order: direction `d` is at 60°·d. The two
/// lattice vectors are `a1 = (1, 0)` and `a2 = (0, 1)` at 60°; the
/// third direction is `a2 - a1 = (-1, 1)`.
pub const NEIGHBOURS: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

/// The mod-3 residue in `{0, 1, 2}`.
pub const fn mod3(v: i32) -> u8 {
    let r = v % 3;
    if r < 0 { (r + 3) as u8 } else { r as u8 }
}

/// The proper 3-colouring of the triangular lattice: `(x - y) mod 3`.
/// Every neighbour direction changes the colour by ±1 mod 3, so every
/// triangle carries all three colours.
pub const fn colour(x: i32, y: i32) -> u8 {
    mod3(x - y)
}

/// The 60° turn about the origin: `a1 -> a2`, `a2 -> a2 - a1`. It adds
/// one to the direction index and negates the colour.
pub const fn turn(x: i32, y: i32) -> (i32, i32) {
    (-y, x + y)
}

/// The 120° turn: the square of `turn`. It preserves the colour and is
/// the trit action cycling the three colour classes.
pub const fn turn_third(x: i32, y: i32) -> (i32, i32) {
    (-x - y, x)
}

const fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

const fn lcm(a: usize, b: usize) -> usize {
    a / gcd(a, b) * b
}

const fn abs_i32(v: i32) -> usize {
    (if v < 0 { -v } else { v }) as usize
}

/// The triangular torus of side `N`: the triangular lattice modulo the
/// period lattice `N·a1, N·a2` (a 60° rhombus). The 60° turn is an
/// automorphism for every `N`; the 3-colouring descends iff `3 | N`.
pub struct Triangular<const N: usize>;

impl<const N: usize> Triangular<N> {
    /// Reduce a lattice coordinate into `0..N`.
    pub const fn wrap(v: i32) -> usize {
        let n = N as i32;
        let r = v % n;
        (if r < 0 { r + n } else { r }) as usize
    }

    /// The neighbour of `(x, y)` in direction `dir` (0..6), wrapped.
    pub const fn neighbour(x: usize, y: usize, dir: usize) -> (usize, usize) {
        let (dx, dy) = NEIGHBOURS[dir % 6];
        (Self::wrap(x as i32 + dx), Self::wrap(y as i32 + dy))
    }

    /// The colour of a vertex, read on its representative.
    pub const fn colour_at(x: usize, y: usize) -> u8 {
        colour(x as i32, y as i32)
    }

    /// Whether the 3-colouring descends to the torus: `3 | N`.
    pub const fn colour_closes() -> bool {
        N % 3 == 0
    }

    /// The `Z/3` colour holonomy when 3 does not divide `N`: going once
    /// round `+x` adds this to the colour, once round `+y` subtracts it.
    pub const fn twist() -> u8 {
        (N % 3) as u8
    }

    /// The 60° turn about the origin, wrapped.
    pub const fn turn_at(x: usize, y: usize) -> (usize, usize) {
        let (tx, ty) = turn(x as i32, y as i32);
        (Self::wrap(tx), Self::wrap(ty))
    }

    /// The 120° turn about the origin, wrapped (colour-preserving).
    pub const fn turn_third_at(x: usize, y: usize) -> (usize, usize) {
        let (tx, ty) = turn_third(x as i32, y as i32);
        (Self::wrap(tx), Self::wrap(ty))
    }

    /// The order of the winding vector `(p, q)` in `(Z/N)²`: how many
    /// steps the coil direction takes to close.
    pub const fn coil_order(p: i32, q: i32) -> usize {
        lcm(axis_order::<N>(p), axis_order::<N>(q))
    }

    /// One step along the winding direction `(p, q)`, wrapped.
    pub const fn coil_step(x: usize, y: usize, p: i32, q: i32) -> (usize, usize) {
        (Self::wrap(x as i32 + p), Self::wrap(y as i32 + q))
    }

    /// The axial vertex as a square-chart vertex carrying the `(1, 1)`
    /// coil: `(x, -y)`. Under this relabelling the axial directions
    /// `(1, 0), (0, 1), (-1, 1)` become `(1, 0), (0, -1), (-1, -1)` —
    /// the square 2-grid plus its diagonal coil.
    pub const fn coil_chart(x: usize, y: usize) -> (usize, usize) {
        (x % N, Self::wrap(-(y as i32)))
    }
}

const fn axis_order<const N: usize>(p: i32) -> usize {
    let r = p % N as i32;
    if r == 0 { 1 } else { N / gcd(N, abs_i32(r)) }
}

/// The square `N x N` torus (the 2-grid chart) with one extra bond
/// family at winding `(P, Q)`: each vertex is joined to `(x + P, y + Q)`
/// and back. This is the magnet coil. With `|P| = |Q| = 1` it is the
/// triangular lattice in the square chart: every cell gains the same
/// diagonal, and `x + y mod 3` (`P = Q`) or `x - y mod 3` (`P = -Q`)
/// is the proper 3-colouring.
pub struct Coil<const N: usize, const P: i32, const Q: i32>;

impl<const N: usize, const P: i32, const Q: i32> Coil<N, P, Q> {
    /// Reduce a coordinate into `0..N`.
    pub const fn wrap(v: i32) -> usize {
        Triangular::<N>::wrap(v)
    }

    /// The six neighbours: `+x, +y, +coil, -x, -y, -coil`.
    pub const fn neighbour(x: usize, y: usize, dir: usize) -> (usize, usize) {
        let (dx, dy) = match dir % 6 {
            0 => (1, 0),
            1 => (0, 1),
            2 => (P, Q),
            3 => (-1, 0),
            4 => (0, -1),
            _ => (-P, -Q),
        };
        (Self::wrap(x as i32 + dx), Self::wrap(y as i32 + dy))
    }

    /// Is this coil the triangular lattice? Exactly `|P| = |Q| = 1`.
    pub const fn triangular() -> bool {
        (P == 1 || P == -1) && (Q == 1 || Q == -1)
    }

    /// Does the graph contain a triangle? True for the triangular coil
    /// and false for every longer winding, checked by brute force over
    /// the six neighbours of the origin.
    pub const fn has_triangles() -> bool {
        let mut i = 0;
        while i < 6 {
            let a = Self::neighbour(0, 0, i);
            let mut j = 0;
            while j < 6 {
                if j != i {
                    let b = Self::neighbour(0, 0, j);
                    let mut k = 0;
                    while k < 6 {
                        let n = Self::neighbour(a.0, a.1, k);
                        if n.0 == b.0 && n.1 == b.1 {
                            return true;
                        }
                        k += 1;
                    }
                }
                j += 1;
            }
            i += 1;
        }
        false
    }

    /// Whether a proper 3-colouring exists for this coil: fails only
    /// when both winding numbers are `0 mod 3`.
    pub const fn colourable() -> bool {
        !(P % 3 == 0 && Q % 3 == 0)
    }

    /// The proper 3-colouring: `(a x + b y) mod 3` with `a, b` in
    /// `{1, 2}` chosen so that the two axes and the coil each change
    /// colour. Meaningless when `!colourable()`.
    pub const fn colour_at(x: usize, y: usize) -> u8 {
        let b: i32 = if (P + Q) % 3 != 0 { 1 } else { 2 };
        mod3(x as i32 + b * y as i32)
    }

    /// Whether the colouring closes on the `N x N` torus: `3 | N`.
    pub const fn colour_closes() -> bool {
        N % 3 == 0
    }

    /// The `Z/3` colour holonomy when 3 does not divide `N`.
    pub const fn twist() -> u8 {
        (N % 3) as u8
    }

    /// How many coil bonds make one closed circuit through the torus.
    pub const fn coil_order() -> usize {
        Triangular::<N>::coil_order(P, Q)
    }
}

/// The axial hex chart as a [`Chart`].
impl<const N: usize> Chart for Triangular<N> {
    const SIDE: usize = N;
    const DIRECTIONS: usize = 6;

    fn wrap(v: i32) -> usize {
        Triangular::<N>::wrap(v)
    }

    fn neighbour(x: usize, y: usize, dir: usize) -> (usize, usize) {
        Triangular::<N>::neighbour(x, y, dir)
    }

    fn colour_at(x: usize, y: usize) -> u8 {
        Triangular::<N>::colour_at(x, y)
    }

    fn colour_closes() -> bool {
        Triangular::<N>::colour_closes()
    }

    fn twist() -> u8 {
        Triangular::<N>::twist()
    }

    fn to_square(x: usize, y: usize) -> (usize, usize) {
        Triangular::<N>::coil_chart(x, y)
    }
}

/// The coil on the square chart as a [`Chart`].
impl<const N: usize, const P: i32, const Q: i32> Chart for Coil<N, P, Q> {
    const SIDE: usize = N;
    const DIRECTIONS: usize = 6;

    fn wrap(v: i32) -> usize {
        Coil::<N, P, Q>::wrap(v)
    }

    fn neighbour(x: usize, y: usize, dir: usize) -> (usize, usize) {
        Coil::<N, P, Q>::neighbour(x, y, dir)
    }

    fn colourable() -> bool {
        Coil::<N, P, Q>::colourable()
    }

    fn colour_at(x: usize, y: usize) -> u8 {
        Coil::<N, P, Q>::colour_at(x, y)
    }

    fn colour_closes() -> bool {
        Coil::<N, P, Q>::colour_closes()
    }

    fn twist() -> u8 {
        Coil::<N, P, Q>::twist()
    }
}
