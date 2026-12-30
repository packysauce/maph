//! A chart of the `N x N` torus: sites, the neighbour stencil, the
//! 3-colouring, and the one interleaved word that names a site.
//!
//! The crate has two charts of the same torus, and the planar complex
//! rings of both:
//!
//! - the **square** chart: four directions `+x, +y, -x, -y`; the rotor is
//!   the quarter turn (Gaussian, `Z[i]`), and the chart's 3-colouring is
//!   `(x + y) mod 3`. Carried by the link fields of the 2-grid
//!   (`pipeline::link::Links`, `structure::su2_lattice::Su2Links`).
//! - the **hex** chart: six directions in 60° order; the rotor is the
//!   sixtieth turn (Eisenstein, `Z[ω]`), the 3-colouring is the proper
//!   one (every triangle carries all three colours), and the colour
//!   descends iff `3 | N`, else it picks up a `Z/3` twist. Carried by
//!   `structure::triangular::{Triangular, Coil}` and
//!   `structure::color_lattice::ColorLinks`.
//!
//! `Triangular::<N>` and `Coil::<N, 1, 1>` are the same graph in the two
//! charts: `Chart::to_square` is the relabelling `(x, y) -> (x, -y)`
//! (`Triangular::coil_chart`), and the 3-colourings agree under it.
//!
//! # One word for a site
//!
//! Every chart names a site by the same pair `(x, y)` and so by the same
//! **interleaved word** [`Chart::word`] — `x` in the even bits (the real
//! stride), `y` in the odd bits (the imaginary stride), `tower::interleave`
//! — and by the same whole number [`Chart::at`] (`y * SIDE + x`, the
//! `address` module's convention). The worlds are the same: only the
//! neighbour stencil and the colouring are the chart's own. `Chart::step`
//! takes one neighbour step without leaving the word domain.
//!
//! Search terms: chart, atlas, square grid, hex grid, triangular,
//! torus, site, stencil, neighbour, colouring, Morton, interleave,
//! word, stride, complex ring.

use crate::tower::{coefficient_of, exponent_of, interleave};

use super::triangular::mod3;

/// The square chart's directions in `dir` order: `+x, +y, -x, -y`.
pub const SQUARE_DIRECTIONS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// The square chart's 3-colouring: `(x + y) mod 3`. Every step of the
/// square chart — and every step of the `(1, 1)` coil — changes the
/// colour by ±1, and it is the `Coil<N, 1, 1>` colouring in the same
/// coordinates.
pub const fn square_colour(x: i32, y: i32) -> u8 {
    mod3(x + y)
}

/// A chart of the `N x N` torus: sites named by an interleaved word,
/// with a neighbour stencil and a 3-colouring. Not to be confused with
/// [`crate::search::chart::Chart`], the p-adic chart of a group action.
pub trait Chart {
    /// The side of the torus.
    const SIDE: usize;

    /// How many neighbour directions a site has: 4 on the square chart,
    /// 6 on the hex chart.
    const DIRECTIONS: usize;

    /// Reduce a lattice coordinate into `0..SIDE`.
    fn wrap(v: i32) -> usize;

    /// The neighbour of `(x, y)` in direction `dir`, wrapped.
    fn neighbour(x: usize, y: usize, dir: usize) -> (usize, usize);

    /// Whether the chart carries a proper 3-colouring (fails only for a
    /// coil winding that is `(0, 0) mod 3`).
    fn colourable() -> bool {
        true
    }

    /// The colour at a site.
    fn colour_at(x: usize, y: usize) -> u8;

    /// Whether the colouring descends to the torus: `3 | SIDE`.
    fn colour_closes() -> bool {
        Self::SIDE % 3 == 0
    }

    /// The `Z/3` colour holonomy when `3` does not divide `SIDE`.
    fn twist() -> u8 {
        (Self::SIDE % 3) as u8
    }

    /// The site's coordinates on the square chart: the second leg. The
    /// identity except on the axial hex chart, where it is the relabelling
    /// `Triangular::coil_chart` `(x, y) -> (x, -y)`.
    fn to_square(x: usize, y: usize) -> (usize, usize) {
        (x, y)
    }

    /// The whole number of a site, `y * SIDE + x` (the `address`
    /// module's convention: one integer, comparable in a `const fn`).
    fn at(x: usize, y: usize) -> usize {
        y * Self::SIDE + x
    }

    /// The site a whole number names.
    fn unat(at: usize) -> (usize, usize) {
        (at % Self::SIDE, at / Self::SIDE)
    }

    /// The interleaved (Morton) word of a site: `x` in the even bits (the
    /// real stride), `y` in the odd bits (the imaginary stride).
    ///
    /// The same pair has the same word in every chart: the word is the
    /// site of the torus, not the chart.
    fn word(x: usize, y: usize) -> u64 {
        interleave(x as u32, y as u32)
    }

    /// The site a word names, wrapped into `0..SIDE`.
    fn site(word: u64) -> (usize, usize) {
        (
            coefficient_of(word) as usize % Self::SIDE,
            exponent_of(word) as usize % Self::SIDE,
        )
    }

    /// One neighbour step in the word domain: the word of the neighbour
    /// of the word's site in direction `dir`.
    fn step(word: u64, dir: usize) -> u64 {
        let (x, y) = Self::site(word);
        let (nx, ny) = Self::neighbour(x, y, dir);
        Self::word(nx, ny)
    }
}
