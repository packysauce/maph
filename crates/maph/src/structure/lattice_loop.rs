//! The Wilson loop walk on a two-link torus lattice: one implementation for
//! every link field.
//!
//! Every gauge lattice in the crate is laid out the same way: two link
//! families per site on a torus of side [`LoopLinks::SIDE`], direction 0
//! the `+x` link (`right` / `one`, `(x, y) -> (x+1, y)`) and direction 1
//! the `+y` link (`up` / `two`, `(x, y) -> (x, y+1)`). The `w` by `h`
//! Wilson loop is the walk: `w` steps along direction 0, `h` along
//! direction 1, `w` back along direction 0 and `h` back along direction
//! 1 — forward on the bottom and right side, by the inverse on the top
//! and left side. On an abelian phase (U(1): `u16`, `wrapping_add` /
//! `wrapping_sub`) that is the loop's total phase; on a group (`Hurwitz`
//! for SU(2), `Monomial` for the 27-group) it is the holonomy.
//!
//! `winding_walk` is the same walk that never closes: the non-contractible
//! torus loop, `SIDE` links straight along direction `axis` from the row
//! or column through the origin.
//!
//! The trait is implemented next to each type — `Su2Links`, `ColorLinks`,
//! `pipeline::link::Links` — and the walk and its direction bookkeeping
//! live here only.
//!
//! Search terms: Wilson loop, rectangle loop, winding loop, loop walk,
//! holonomy, Polyakov loop, determinant loop.

/// A two-link torus link field. `dir = 0` is the `+x` link and `dir = 1`
/// the `+y` link; `forward` appends a link (a product or a sum),
/// `backward` appends the link's inverse (walking against its arrow).
pub trait LoopLinks {
    /// The loop element: a phase (`u16`), or a group element.
    type Link: Copy;
    /// The side of the square torus.
    const SIDE: usize;
    /// The link at `(x, y)` in direction `dir` (0: `+x`, 1: `+y`).
    fn link_at(&self, dir: usize, x: usize, y: usize) -> Self::Link;
    /// The empty walk.
    fn identity() -> Self::Link;
    /// Append `link` to the accumulated walk.
    fn forward(acc: Self::Link, link: Self::Link) -> Self::Link;
    /// Append `link` inverse to the accumulated walk.
    fn backward(acc: Self::Link, link: Self::Link) -> Self::Link;
}

/// The Wilson loop of the `w` by `h` rectangle whose lower-left corner is
/// `(x0, y0)`: right along the bottom, up the right side, back along the
/// top, down the left side, as one accumulated element.
pub fn loop_walk<L: LoopLinks + ?Sized>(
    l: &L,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
) -> L::Link {
    let n = L::SIDE;
    let mut acc = L::identity();
    let mut x = x0 % n;
    let y0 = y0 % n;
    for _ in 0..w {
        acc = L::forward(acc, l.link_at(0, x, y0));
        x = (x + 1) % n;
    }
    let mut y = y0;
    for _ in 0..h {
        acc = L::forward(acc, l.link_at(1, x, y));
        y = (y + 1) % n;
    }
    for _ in 0..w {
        x = (x + n - 1) % n;
        acc = L::backward(acc, l.link_at(0, x, y));
    }
    for _ in 0..h {
        y = (y + n - 1) % n;
        acc = L::backward(acc, l.link_at(1, x, y));
    }
    acc
}

/// The non-contractible torus loop: `SIDE` links straight along direction
/// `axis` from the row or column through the origin (`axis = 0`: the `+x`
/// loop along row 0; `axis = 1`: the `+y` loop along column 0).
pub fn winding_walk<L: LoopLinks + ?Sized>(l: &L, axis: usize) -> L::Link {
    let mut acc = L::identity();
    for k in 0..L::SIDE {
        let link = if axis == 0 {
            l.link_at(0, k, 0)
        } else {
            l.link_at(1, 0, k)
        };
        acc = L::forward(acc, link);
    }
    acc
}
