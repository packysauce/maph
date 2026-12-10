//! The 1x1 periodic lattice: the smallest lattice QCD with a plaquette.
//!
//! One site, two links `U_x`, `U_y`, one plaquette `P = U_x U_y U_x^-1 U_y^-1`. The link group is the finite SU(3)
//! subgroup of order 27, so the partition function is a finite sum over 729 configurations and the Boltzmann weight is
//! a polynomial in `q = e^(-beta/6)`. Nothing is sampled and no float appears.
//!
//! The lattice 1-skeleton is a graph with one vertex and two edges, so `loops(1, 2) = 2`: the two non-contractible
//! loops of the torus. The plaquette is the face holonomy on that skeleton. The matrix layer supplies the link
//! permutation matrices and the quark determinant; the determinant is derived, not a knob.

use crate::matrix::{Matrix, determinant, determinant_bareiss};
use crate::su3::{Monomial, TheMonomialGroupCloses};
use maph_macros::maph;

/// One site, two links on the 1x1 periodic lattice.
#[derive(Clone, Copy)]
pub struct OnePlaquette {
    /// The link in the x direction.
    pub x: Monomial,
    /// The link in the y direction.
    pub y: Monomial,
}

/// Twice the real part of the trace, in integers: a fixed point with phase `k` contributes `2` at `k = 0` and `-1`
/// for the two nontrivial cube roots.
///
/// This is `6 * (1/3) Re tr` as well, which is why the plaquette loop's numerator is this function and not a
/// division: the three cube roots have real parts `1, -1/2, -1/2`, so six thirds is `2, -1, -1`.
pub const fn real_trace_times_two(element: &Monomial) -> i64 {
    let mut total = 0i64;
    let mut index = 0usize;
    while index < 3 {
        if element.perm[index] == index {
            total += if element.shift[index] == 0 { 2 } else { -1 };
        }
        index += 1;
    }
    total
}

/// The plaquette: `U_x U_y U_x^-1 U_y^-1`.
const fn plaquette(lattice: &OnePlaquette) -> Monomial {
    let x_inverse = lattice.x.inverse();
    let y_inverse = lattice.y.inverse();
    lattice.x.mul(&lattice.y).mul(&x_inverse).mul(&y_inverse)
}

/// The action in sixths of a **single** plaquette element: `6 S = 6 - 2 Re tr P`, an integer from 0 to 9.
///
/// The plaquette is a group element like any other, so this is the action of *that element*; the lattice version
/// below is the same function applied to the commutator of the two links.
pub const fn action_of(element: &Monomial) -> usize {
    let value = 6 - real_trace_times_two(element);
    assert!(value >= 0 && value <= 9, "the action left the 1x1 window");
    value as usize
}

/// The action in sixths: `6 S = 6 - 2 Re tr P`, an integer from 0 to 9.
const fn action_sixths(lattice: &OnePlaquette) -> usize {
    action_of(&plaquette(lattice))
}

/// A gauge transformation at the single site: `U_mu -> G U_mu G^-1`.
const fn gauge_transform(lattice: &OnePlaquette, gauge: &Monomial) -> OnePlaquette {
    let gauge_inverse = gauge.inverse();
    OnePlaquette {
        x: gauge.mul(&lattice.x).mul(&gauge_inverse),
        y: gauge.mul(&lattice.y).mul(&gauge_inverse),
    }
}

/// The 1x1 partition function as a coefficient list: `counts[n]` is the number of link pairs with `6 S = n`.
///
/// This is `Z(q) = sum counts[n] q^n` with `q = e^(-beta/6)`; a finite polynomial, not a Monte Carlo estimate.
pub const fn partition_counts() -> [usize; 10] {
    let elements = TheMonomialGroupCloses::elements();
    let mut counts = [0usize; 10];
    let mut x = 0usize;
    while x < elements.len() {
        let mut y = 0usize;
        while y < elements.len() {
            let lattice = OnePlaquette {
                x: elements[x],
                y: elements[y],
            };
            counts[action_sixths(&lattice)] += 1;
            y += 1;
        }
        x += 1;
    }
    counts
}

/// The identity configuration.
const fn identity_lattice() -> OnePlaquette {
    OnePlaquette {
        x: Monomial::identity(),
        y: Monomial::identity(),
    }
}

/// The colour-permutation quark matrix `[[m I, U_x], [U_y, m I]]`, 6x6 in integers.
pub const fn quark_matrix(x: &Monomial, y: &Monomial, mass: i64) -> Matrix<6> {
    let x_matrix = x.permutation_matrix();
    let y_matrix = y.permutation_matrix();
    let mut matrix = [[0i64; 6]; 6];
    let mut index = 0usize;
    while index < 3 {
        matrix[index][index] = mass;
        matrix[index + 3][index + 3] = mass;
        let mut column = 0usize;
        while column < 3 {
            matrix[index][column + 3] = x_matrix[index][column];
            matrix[index + 3][column] = y_matrix[index][column];
            column += 1;
        }
        index += 1;
    }
    matrix
}

/// The quark determinant, by Bareiss on the 6x6 colour-permutation matrix.
pub const fn quark_determinant(x: &Monomial, y: &Monomial, mass: i64) -> i64 {
    determinant_bareiss(&quark_matrix(x, y, mass))
}

/// The partition function is a finite polynomial with 729 terms.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_one_plaquette_partition_function_counts_729() {
    let counts = partition_counts();
    let mut total = 0usize;
    let mut index = 0usize;
    while index < counts.len() {
        total += counts[index];
        index += 1;
    }
    assert!(
        total == 729,
        "the 1x1 partition function lost configurations"
    );
    assert!(counts[0] >= 1, "the identity configuration disappeared");
}

/// The plaquette action is invariant under a gauge transformation at the single site.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_plaquette_is_gauge_invariant() {
    let links = [
        identity_lattice(),
        OnePlaquette {
            x: Monomial::clock(),
            y: Monomial::shift(),
        },
        OnePlaquette {
            x: Monomial::shift(),
            y: Monomial::clock(),
        },
        OnePlaquette {
            x: Monomial::clock(),
            y: Monomial::clock(),
        },
        OnePlaquette {
            x: Monomial::shift(),
            y: Monomial::shift(),
        },
    ];
    let gauges = TheMonomialGroupCloses::elements();
    let mut link_index = 0usize;
    while link_index < links.len() {
        let before = action_sixths(&links[link_index]);
        let mut gauge_index = 0usize;
        while gauge_index < gauges.len() {
            let after = action_sixths(&gauge_transform(&links[link_index], &gauges[gauge_index]));
            assert!(
                before == after,
                "the gauge transformation changed the action"
            );
            gauge_index += 1;
        }
        link_index += 1;
    }
}

/// The lattice 1-skeleton has `E - V + 1 = 2` independent loops.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_torus_skeleton_has_two_loops() {
    assert!(
        crate::pipeline::graph::loops(1, 2) == 2,
        "the 1x1 torus lost a non-contractible loop"
    );
}

/// Every link's permutation matrix has the determinant the monomial claims, and every element is in SU(3).
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_link_permutations_have_determinant_one() {
    let elements = TheMonomialGroupCloses::elements();
    let mut index = 0usize;
    while index < elements.len() {
        let (integer, phase) = elements[index].determinant();
        assert!(
            integer == determinant(&elements[index].permutation_matrix()),
            "the permutation matrix and the monomial determinant disagreed"
        );
        assert!(integer == 1 && phase == 0, "a link left SU(3)");
        index += 1;
    }
}

/// The quark determinant is derived from the link matrix; the identity configuration gives `27`.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_quark_determinant_is_derived() {
    let identity = Monomial::identity();
    let identity_determinant = quark_determinant(&identity, &identity, 2);
    assert!(
        identity_determinant == 27,
        "the identity quark determinant moved"
    );
    let other = quark_determinant(&Monomial::clock(), &Monomial::shift(), 2);
    assert!(
        other != identity_determinant,
        "the determinant did not depend on the links"
    );
}

/// The lattice uses the toy universe's derived determinant as its mass scale.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_lattice_uses_the_universe_coupling() {
    let universe = crate::couplings::Universe::<8>::standard();
    let beta = universe.determinant();
    assert!(beta == 42, "the toy universe determinant moved");
    let mass = beta / 21;
    assert!(mass == 2, "the derived mass was not two");
    let determinant = quark_determinant(&Monomial::identity(), &Monomial::identity(), mass);
    assert!(determinant == 27, "the derived quark determinant moved");
}
