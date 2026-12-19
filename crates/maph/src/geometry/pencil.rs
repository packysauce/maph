//! The pencil through the diagonal: hyperplanes containing `1`, all meeting at one point (the eraser).
//!
//! Searches: pencil, hyperplanes through the diagonal, orthogonal complement of 1, side of a plane,
//! crowding, lunes, unit circle section, orthogonal to (1,1,1), apple slicer.
//!
//! A plane of the pencil contains the axis `1 = (1, 1, 1)` and passes through the eraser point `p`, so its
//! normal `n` is **perpendicular to 1** (`n·1 = 0`) and the plane is `{x : n·(x − p) = 0}`. All planes of the
//! pencil share the axis and the point: in three dimensions the pencil's planes meet the unit circle of
//! `1^⊥` in pairs of opposite points, so `K` planes cut the circle in `2K` points — and however large `K` is,
//! a **lune** (an arc between two consecutive cuts) is always left open. The limit `K → ∞` is the whole
//! circle: that is the "fusing back into the unit circle".
//!
//! What the sign of `n·(x − p)` says is which side of the plane `x` lies — the same `Side` vocabulary as
//! `planes.rs`, with the pencil's plane given by its normal in `1^⊥`.

use maph_macros::maph;

/// The diagonal axis `1`, at a stated dimension.
pub const fn ones<const N: usize>() -> [i64; N] {
    [1; N]
}

/// The dot product of two vectors of the same dimension.
pub const fn dot<const N: usize>(a: [i64; N], b: [i64; N]) -> i64 {
    let mut total = 0i64;
    let mut i = 0usize;
    while i < N {
        total += a[i] * b[i];
        i += 1;
    }
    total
}

/// Is `normal` perpendicular to the diagonal axis? (`n·1 = 0` — a plane with this normal contains the axis.)
pub const fn perpendicular_to_one<const N: usize>(normal: [i64; N]) -> bool {
    let mut sum = 0i64;
    let mut i = 0usize;
    while i < N {
        sum += normal[i];
        i += 1;
    }
    sum == 0
}

/// Which side of the plane `{x : n·(x − p) = 0}` the point `x` lies on: the sign of `n·(x − p)`.
pub const fn side<const N: usize>(normal: [i64; N], eraser: [i64; N], x: [i64; N]) -> i64 {
    let mut total = 0i64;
    let mut i = 0usize;
    while i < N {
        total += normal[i] * (x[i] - eraser[i]);
        i += 1;
    }
    if total > 0 {
        1
    } else if total < 0 {
        -1
    } else {
        0
    }
}

/// The claim that a finite pencil always leaves a lune open: for the `K` planes with the given normals
/// (all perpendicular to `1`, all through the eraser) there is an integer point on the circle of `1^⊥`
/// that lies on none of them.
///
/// The sweep is over a small box of integer points in `1^⊥`: a witness is found by nothing more than that
/// no point has `n·x = 0` for every normal at once.
#[maph(subject = crate::subject::Geometry)]
pub struct TheCrowdedPencilLeavesALune<const K: usize>;

/// The normals of the worked pencil: the pairs `(1, -1, 0)`, `(0, 1, -1)`, `(1, 0, -1)` are perpendicular to
/// `1 = (1, 1, 1)` — three planes through the diagonal.
pub const PENCIL_NORMALS: [[i64; 3]; 3] = [[1, -1, 0], [0, 1, -1], [1, 0, -1]];

impl<const K: usize> TheCrowdedPencilLeavesALune<K> {
    /// Is there an integer point in `1^⊥` (within a box of radius 6) that lies on none of the `K` planes of
    /// [`PENCIL_NORMALS`]? The planes all pass through the origin (the eraser at `0`).
    pub const fn holds() -> bool {
        let mut x0 = -6i64;
        while x0 <= 6 {
            let mut x1 = -6i64;
            while x1 <= 6 {
                let x = [x0, x1, -x0 - x1]; // x0 + x1 + x2 = 0: the point is in 1^⊥
                let mut on_a_plane = false;
                let mut k = 0usize;
                while k < K {
                    if side(PENCIL_NORMALS[k], [0, 0, 0], x) == 0 {
                        on_a_plane = true;
                    }
                    k += 1;
                }
                if !on_a_plane {
                    return true;
                }
                x1 += 1;
            }
            x0 += 1;
        }
        false
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::holds(),
            "a finite pencil covered the whole circle: no lune was left open"
        );
        TheCrowdedPencilLeavesALune
    }
}

/// The claim that the normals of [`PENCIL_NORMALS`] really are perpendicular to `1`: each plane of the pencil
/// contains the diagonal axis, so it meets the axis in a line (or contains it) and not a single point.
#[maph(subject = crate::subject::Geometry, const_check = true)]
pub struct EveryPencilNormalIsPerpendicularToOne;

impl EveryPencilNormalIsPerpendicularToOne {
    /// All three normals satisfy `n·1 = 0`.
    pub const fn holds() -> bool {
        let mut k = 0usize;
        while k < 3 {
            if !perpendicular_to_one(PENCIL_NORMALS[k]) {
                return false;
            }
            k += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::holds(), "a pencil normal was not perpendicular to 1");
        EveryPencilNormalIsPerpendicularToOne
    }
}
