//! Signed distance fields, and the exact part of them.
//!
//! An SDF is an implicit function `f: R^2 -> R` whose zero set is the shape and whose value is the distance to it.
//! The construction is the one every implementation uses: combine primitives with `min` for union and `max` for
//! intersection, and let the zero set carry the geometry. Two things in that sentence are worth separating, because
//! only one of them survives without an argument:
//!
//! ```text
//!   the SETS are right     { min(a, b) <= t }  =  { a <= t } U { b <= t }        always
//!   the METRIC is right    min(d_A, d_B)       =  the distance to  A U B          for exact inputs
//!                          max(d_A, d_B)       is only  a LOWER BOUND            not the distance
//! ```
//!
//! `min` of two distances is the distance to the union, exactly, because the nearest point of a union is the nearest
//! point of whichever part is nearer. `max` is not, and the failure is not exotic -- it happens at the seam where the
//! two parts meet, and [`the_minimum_is_the_distance_and_the_maximum_is_only_a_bound`] exhibits it with every number
//! an integer.
//!
//! # Why this is here rather than in the shader
//!
//! A raymarcher steps by `f(p)` and relies on `f` never overestimating, so a wrong `max` makes the march walk
//! *through* a surface. The bound is the correctness condition, so it belongs where a bound can fail a build.
//!
//! # The two planar rings
//!
//! The distance to a lattice is an SDF, and its zero set is the Voronoi cell. Only two rings of integers project to a
//! plane -- `Z[i]` and `Z[zeta_3]` -- and in exactly those the ordinary size and the algebraic norm agree. That is
//! [`the_size_is_the_norm_exactly_where_a_plane_exists`], and the witness at `Z[zeta_8]` is what stops it being read
//! as a general fact.

use crate::error::isqrt;
use crate::gauss::{Elem, Root};
use crate::subject::{Algebra, NumberTheory};
use maph_macros::maph;

/// The exact distance between two integer points, when the squared distance is a perfect square.
///
/// `None` when it is not: `isqrt` truncates, and a truncated distance is the kind of wrong answer that looks right.
const fn distance(ax: i64, ay: i64, bx: i64, by: i64) -> Option<i64> {
    let dx = ax - bx;
    let dy = ay - by;
    let squared = (dx * dx + dy * dy) as usize;
    let root = isqrt(squared) as i64;
    if root * root == squared as i64 {
        Some(root)
    } else {
        None
    }
}

/// The union's distance is the smaller one; the intersection's is **not** the larger.
///
/// Two discs of radius three, centred at `(-3, 0)` and `(3, 0)`. Their centres are six apart and the radii sum to
/// six, so they touch at exactly one point — the origin — and the intersection is that single point.
///
/// The probe is `(0, 4)`, chosen so every distance is an integer: it is five from either centre, and four from the
/// origin.
///
/// ```text
///   d_left  = 5 - 3 = 2        d_right = 5 - 3 = 2
///   union          min = 2     and the distance to the union really is 2
///   intersection   max = 2     and the distance to the intersection is 4, so this is a strict lower bound
/// ```
///
/// The two answers agreeing by accident would prove nothing, which is why the third line is the claim.
#[maph(subject = Algebra)]
fn the_minimum_is_the_distance_and_the_maximum_is_only_a_bound() {
    let (radius, centre) = (3i64, 3i64);
    let (probe_x, probe_y) = (0i64, 4i64);

    let to_left = match distance(probe_x, probe_y, -centre, 0) {
        Some(value) => value - radius,
        None => panic!("the probe was not an integer distance from the left centre"),
    };
    let to_right = match distance(probe_x, probe_y, centre, 0) {
        Some(value) => value - radius,
        None => panic!("the probe was not an integer distance from the right centre"),
    };
    let to_origin = match distance(probe_x, probe_y, 0, 0) {
        Some(value) => value,
        None => panic!("the probe was not an integer distance from the origin"),
    };

    // the inputs are what the claim says they are
    assert!(
        to_left == 2 && to_right == 2 && to_origin == 4,
        "the probe was not the geometry this claim is about"
    );

    // the union: the smaller field is the distance, and here it lands on the nearer disc
    let nearer = if to_left < to_right {
        to_left
    } else {
        to_right
    };
    assert!(
        nearer == 2,
        "the union's field was not the distance to the union"
    );

    // the intersection: the larger field is a lower bound, strictly, and the gap is the whole point
    let farther = if to_left > to_right {
        to_left
    } else {
        to_right
    };
    assert!(
        farther == 2 && farther < to_origin,
        "the intersection's field overestimated, so this witness says nothing"
    );
}

/// `|x|^2`, refusing a size that is not whole.
const fn size_of<const Q: usize>(x: &Elem<Root<Q>>) -> i64 {
    match x.squared_modulus() {
        Some(value) => value,
        None => panic!("the size was not a whole number, so this claim is about the wrong element"),
    }
}

/// `N(x)`, refusing a norm that is not whole. An algebraic integer's norm always is, so a `None` is a bug.
const fn norm_of<const Q: usize>(x: &Elem<Root<Q>>) -> i64 {
    match x.norm().as_rational() {
        Some(value) => value,
        None => {
            panic!("the norm was not a whole number, which cannot happen for an algebraic integer")
        }
    }
}

/// The ordinary size and the algebraic norm agree in exactly the rings that project to a plane.
///
/// `|x|^2` is `squared_modulus` and `N(x)` is `norm`. They are the same number for `Z[i]` and `Z[zeta_3]`, because
/// the embedding into `C` is by all of the complex places and the Galois group is `{1, conjugate}` there.
///
/// At `Z[zeta_8]` they part: `|1 + i|^2 = 2` and `N(1 + i) = 4`. **Both are whole numbers**, so this is not the
/// `Option` refusing -- the size is a real quantity and it is simply not the norm. That is the line the earlier
/// `squared_modulus` doc was reaching for, and it is the same line `phi(q) = 2` draws: `q` in `{3, 4, 6}`.
#[maph(subject = NumberTheory)]
fn the_size_is_the_norm_exactly_where_a_plane_exists() {
    // Z[i]: the Gaussian integers, where the plane is the ring itself
    let gaussian = Elem::<Root<4>>::root(1).add(&Elem::<Root<4>>::one().scale(2));
    assert!(
        size_of(&gaussian) == norm_of(&gaussian),
        "the size and the norm disagreed on the Gaussian integers"
    );

    // Z[zeta_3]: the Eisenstein integers, the other planar ring, on a triangular lattice
    let eisenstein = Elem::<Root<3>>::root(1)
        .scale(2)
        .add(&Elem::<Root<3>>::one());
    assert!(
        size_of(&eisenstein) == norm_of(&eisenstein),
        "the size and the norm disagreed on the Eisenstein integers"
    );

    // Z[zeta_8]: the first ring with no plane, and the two quantities are whole and different
    let eighth = Elem::<Root<8>>::root(2).add(&Elem::<Root<8>>::one());
    assert!(size_of(&eighth) == 2, "the size of 1 + i was not two");
    assert!(norm_of(&eighth) == 4, "the norm of 1 + i was not four");
    assert!(
        size_of(&eighth) != norm_of(&eighth),
        "the size and the norm agreed above the plane, so the boundary is wrong"
    );
}
