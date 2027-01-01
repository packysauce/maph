//! The tapeworm as GPU nodes: the T-function worm on a Gaussian word.
//!
//! A Gaussian integer `c = x + iy` of `k` bits per coordinate is a word of
//! the 2-adic square `Z[i]/2^k`. The worm that made the renormalization
//! commute — nonlinear, bijective, and descending the tower — is
//!
//! ```text
//!   T(c) = (1 + 2i)·c  ⊕  twist(c),    twist(c) = ((c & (c << 1)) << 1)
//! ```
//!
//! coordinate by coordinate, in the low `k` bits. Written the way the
//! walker reads: typed locals, free-function arithmetic, `&` as the mod-2^k
//! reduction, no method calls — so `maph metal` / `maph cuda` emit the same
//! integer body as MSL / CUDA C without rewriting.

use maph_macros::{cuda, metal};

/// One coordinate's triangular twist: `((c & (c << 1)) << 1)` in the low `k`
/// bits.
#[metal]
#[cuda]
pub const fn worm_twist(c: i64, k: u32) -> i64 {
    let m: i64 = (1i64 << k) - 1;
    ((c & (c << 1)) << 1) & m
}

/// The `x` coordinate of the worm `T(x + iy) = (1 + 2i)(x + iy) ⊕ twist`:
/// `(x − 2y) ⊕ ((x & (x << 1)) << 1)` in the low `k` bits.
#[metal]
#[cuda]
pub const fn worm_x(x: i64, y: i64, k: u32) -> i64 {
    let m: i64 = (1i64 << k) - 1;
    let linear: i64 = (x - 2 * y) & m;
    let twist: i64 = ((x & (x << 1)) << 1) & m;
    linear ^ twist
}

/// The `y` coordinate of the worm: `(2x + y) ⊕ ((y & (y << 1)) << 1)` in the
/// low `k` bits.
#[metal]
#[cuda]
pub const fn worm_y(x: i64, y: i64, k: u32) -> i64 {
    let m: i64 = (1i64 << k) - 1;
    let linear: i64 = (2 * x + y) & m;
    let twist: i64 = ((y & (y << 1)) << 1) & m;
    linear ^ twist
}

/// `5⁻¹ mod 2^k` by Newton doubling (`inv ← inv·(2 − 5·inv)`), integer ops
/// only.
#[metal]
#[cuda]
pub const fn inv5_mod(k: u32) -> i64 {
    let m: i64 = (1i64 << k) - 1;
    let mut inv: i64 = 1;
    let mut i: u32 = 0;
    while i < k {
        inv = (inv * (2 - 5 * inv)) & m;
        i = i + 1;
    }
    inv
}

/// The worm is triangular bit by bit, so its inverse is the fixed point
/// `c = α⁻¹·(w ⊕ twist(c))` (with `α⁻¹ = (1 − 2i)/5`): each pass resolves one
/// more low bit. `worm_inverse_x` is the `x` coordinate of that fixed point
/// after `k` passes.
#[metal]
#[cuda]
pub const fn worm_inverse_x(w: i64, v: i64, k: u32) -> i64 {
    let m: i64 = (1i64 << k) - 1;
    let inv: i64 = inv5_mod(k);
    let mut x: i64 = 0;
    let mut y: i64 = 0;
    let mut i: u32 = 0;
    while i < k {
        let u: i64 = w ^ (((x & (x << 1)) << 1) & m);
        let z: i64 = v ^ (((y & (y << 1)) << 1) & m);
        x = ((u + 2 * z) * inv) & m;
        y = ((z - 2 * u) * inv) & m;
        i = i + 1;
    }
    x
}

/// The `y` coordinate of the worm's inverse fixed point.
#[metal]
#[cuda]
pub const fn worm_inverse_y(w: i64, v: i64, k: u32) -> i64 {
    let m: i64 = (1i64 << k) - 1;
    let inv: i64 = inv5_mod(k);
    let mut x: i64 = 0;
    let mut y: i64 = 0;
    let mut i: u32 = 0;
    while i < k {
        let u: i64 = w ^ (((x & (x << 1)) << 1) & m);
        let z: i64 = v ^ (((y & (y << 1)) << 1) & m);
        x = ((u + 2 * z) * inv) & m;
        y = ((z - 2 * u) * inv) & m;
        i = i + 1;
    }
    y
}
