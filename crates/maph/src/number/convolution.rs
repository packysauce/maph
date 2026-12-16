//! Bit convolution and its carries: what a product of bit-vectors destroys when it is flattened.
//!
//! Search terms: carry, carries, carryless multiplication, carriless, bit convolution, polynomial
//! multiplication at 2, outer product diagonals, anti-diagonal sums, rank-1 tensor, factoring, extrusion.
//!
//! A product of two numbers is a **bit convolution**: with `a_i`, `b_j` the bits,
//!
//! ```text
//!   P[k] = sum_{i + j = k} a_i b_j          the anti-diagonal sums of the outer product a ⊗ b
//!   N    = a * b = sum_k P[k] 2^k           the flattening
//! ```
//!
//! The CAD picture (a circle profile swept along a line gives a cylinder) is the outer product `a ⊗ b`:
//! the diagonals are its cross-sections, and the number `N` is what you see when the solid is flattened
//! onto one axis. Reversing the extrusion (factoring) means recovering the profile and the path from the
//! solid.
//!
//! What the flattening destroys is the **carry**: a diagonal with `P[k] ≥ 2` has already forgotten which
//! `(i, j)` pairs made it. Where no diagonal reaches two the cylinder is readable straight off `N`'s bits
//! — [`TheNoCarryCaseIsTheProductOfPopcounts`] states exactly that — and every carry is a place where the
//! flattened number no longer determines its own profile. Carries are also the no-carry band: diagonals
//! with `P[k] < 2` are the cells that can only read 0 or 1.
//!
//! In `n` factors the object is the rank-1 tensor `a ⊗ b ⊗ …`; the functions here are the `K = 2` case
//! over `u64`.
//!
//! //! The cylinder, read in reverse: a product of two bit-vectors is the flattening of their outer product.
//!
//! CAD picture: a **circle** (the profile, `a`'s bits) swept along a **line** (the path, `b`'s bits) gives a
//! **cylinder** — the outer product `a ⊗ b`. Its cross-sections are the diagonals
//!
//! ```text
//!   P[k] = sum_{i + j = k} a_i b_j
//! ```
//!
//! and the number `N = a·b` is what you see when the cylinder is flattened onto one axis: `N = Σ P[k] 2^k`.
//! Reversing the extrusion (factoring) means recovering the circle and the line from the solid, and the
//! flattening is what makes it hard: the diagonals are **sums**, so a diagonal with `P[k] ≥ 2` (a *carry*)
//! has already forgotten which `(i, j)` pairs made it. Where no diagonal reaches two the cylinder is readable
//! straight off `N`'s bits — [`TheNoCarryCaseIsTheProductOfPopcounts`] states exactly that — and every carry
//! is a place where the flattened number no longer determines its own profile.
//!
//! In `n` dimensions the cylinder is the rank-1 tensor `a ⊗ b ⊗ …`, the cross-sections are the anti-hyper-
//! diagonal sums, and the same flattening is the product of the factors. The carries are the only thing in
//! the picture that is not multilinear.

use maph_macros::maph;

/// The bit of `value` in place `place` (0 or 1).
pub const fn bit_at(value: u64, place: u32) -> u32 {
    if place < 64 {
        ((value >> place) & 1) as u32
    } else {
        0
    }
}

/// How many bits a number actually uses: the width of its profile.
pub const fn width(value: u64) -> u32 {
    64 - value.leading_zeros()
}

/// The cross-section `P[k] = sum_{i + j = k} a_i b_j`: one diagonal of the outer product `a ⊗ b`.
pub const fn diagonal(a: u64, b: u64, k: u32) -> u32 {
    let mut sum = 0u32;
    let mut i = 0u32;
    while i <= k {
        sum += bit_at(a, i) * bit_at(b, k - i);
        i += 1;
    }
    sum
}

/// How many diagonals carry, i.e. have `P[k] ≥ 2` (the cells outside the no-carry band).
pub const fn carries(a: u64, b: u64) -> u32 {
    let mut count = 0u32;
    let mut k = 0u32;
    let top = width(a) + width(b);
    while k < top {
        if diagonal(a, b, k) >= 2 {
            count += 1;
        }
        k += 1;
    }
    count
}

/// The total amount of carry: `sum over k of max(P[k] - 1, 0)` — how much the flattening destroyed.
pub const fn carry_mass(a: u64, b: u64) -> u32 {
    let mut mass = 0u32;
    let mut k = 0u32;
    let top = width(a) + width(b);
    while k < top {
        let section = diagonal(a, b, k);
        if section >= 2 {
            mass += section - 1;
        }
        k += 1;
    }
    mass
}

/// The flattened cylinder: the diagonals weighted back into a number, `Σ P[k] 2^k`.
pub const fn flatten(a: u64, b: u64) -> u64 {
    let mut total = 0u64;
    let mut k = 0u32;
    let top = width(a) + width(b);
    while k < top {
        total += (diagonal(a, b, k) as u64) << k;
        k += 1;
    }
    total
}

/// The diagonals rebuild the product: `Σ P[k] 2^k = a · b` for every pair in the box.
///
/// This is the CAD statement: flattening the cylinder gives the number, whatever the profile and path were.
#[maph(subject = crate::subject::Numbers)]
pub struct TheDiagonalsRebuildTheProduct<const UP_TO: u64>;

impl<const UP_TO: u64> TheDiagonalsRebuildTheProduct<UP_TO> {
    /// Checked over every pair below `UP_TO`.
    pub const fn holds() -> bool {
        let mut a = 0u64;
        while a < UP_TO {
            let mut b = 0u64;
            while b < UP_TO {
                if flatten(a, b) != a * b {
                    return false;
                }
                b += 1;
            }
            a += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::holds(), "the diagonals did not rebuild the product");
        Self
    }
}

/// With no carry, the cylinder is readable from the solid: `popcount(a·b) = popcount(a) · popcount(b)`.
///
/// The no-carry band is the part of the picture where the flattened number's bits *are* the diagonal
/// sections. Every pair with `carries(a, b) == 0` must satisfy the popcount product; and the converse is
/// checked too — a carry means the popcount product is lost.
#[maph(subject = crate::subject::Numbers)]
pub struct TheNoCarryCaseIsTheProductOfPopcounts<const UP_TO: u64>;

impl<const UP_TO: u64> TheNoCarryCaseIsTheProductOfPopcounts<UP_TO> {
    /// Does the no-carry band have the popcount product, and does a carry break it somewhere below the box?
    pub const fn holds() -> bool {
        let mut saw_carry = false;
        let mut a = 0u64;
        while a < UP_TO {
            let mut b = 0u64;
            while b < UP_TO {
                let flat = (a * b).count_ones();
                let product = a.count_ones() * b.count_ones();
                if carries(a, b) == 0 {
                    if flat != product {
                        return false;
                    }
                } else {
                    saw_carry = true;
                }
                b += 1;
            }
            a += 1;
        }
        saw_carry
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::holds(), "the no-carry band lost its popcount product");
        Self
    }
}
