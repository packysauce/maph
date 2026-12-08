//! The first two sectors: the `U(1)` phase (the number primitive) and `SU(2)` as unit quaternions.
//!
//! # U(1): the number primitive
//!
//! A unit complex number is a scalar plus a pseudoscalar. Its real and imaginary projections are cosine and sine, so
//! `u1_vertex` is the phase node: a turn in, the two coordinates out. The determinant of the rotation is
//! `c^2 + s^2`, derived from the coordinates; it is one on the exact quarter turns and symbolic elsewhere.
//!
//! # SU(2): the quaternion sector
//!
//! A quaternion is the even subalgebra of the 3D geometric algebra. A unit quaternion `q` is a gauge
//! transformation, and the action on a state `v` is
//!
//! ```text
//!   v  ->  q v q^-1  =  q v conjugate(q)      (when |q|^2 = 1)
//! ```
//!
//! The invariant is the norm: `|q v q^-1|^2 = |q|^2 |v|^2 |q^-1|^2 = |v|^2`. That is the conservation law
//! the gauge symmetry gives, and it is exact arithmetic in quaternion components. The determinant of the
//! transformation is `|q|^2 = 1`; it is derived, not a knob.

use core::marker::PhantomData;

use crate::defined::Defined;
use crate::exp::ExponentialAt;
use crate::quaternion::{Component, Flip, Magnitude, Quaternion};
use crate::ratio::Ratio;
use crate::turn::{cosine, sine, CosineAt, SineAt};
use maph_macros::maph;

/// The half-integer unit quaternion `(1 + i + j + k)/2`.
pub const fn half() -> Quaternion {
    let half = Magnitude::new(1, 2);
    let part = Component::new(half, Flip::Plain);
    Quaternion::new(part, part, part, part)
}

/// Conjugation by a unit quaternion: `q v conjugate(q)`.
pub const fn act(gauge: &Quaternion, state: &Quaternion) -> Quaternion {
    gauge.mul(state).mul(&gauge.conj())
}

/// The `U(1)` vertex: a turn in, the phase's two coordinates out.
///
/// `U(1)` is the number primitive of the analogy: a unit complex number is a scalar plus a pseudoscalar, and its real
/// and imaginary projections are cosine and sine. The vertex's determinant is `c^2 + s^2`, derived from those two
/// coordinates; it is one exactly at the quarter turns.
///
/// ```
/// use maph::ratio::Ratio;
/// use maph::structure::gauge::{U1VertexAt, u1_vertex};
///
/// let _ = u1_vertex::<1, 4>(Ratio::new());
/// assert_eq!(U1VertexAt::<1, 4>::determinant(), Some(1));
/// // a sixth of a turn has no exact pair, so the determinant is symbolic
/// assert_eq!(U1VertexAt::<1, 6>::determinant(), None);
/// ```
#[maph(
    subject = crate::subject::Algebra,
    tex = "U(1)",
    definition = r"U(1) = \{e^{i\theta}\}",
    rule(
        "c^2 + s^2 = 1",
        "the phase has unit modulus; the rotation's determinant is one",
        "the_quarter_turns_are_exact"
    )
)]
pub const fn u1_vertex<const N: usize, const D: usize>(turn: Ratio<N, D>) -> U1VertexAt<N, D>
where
    ExponentialAt<N, D>: Defined,
{
    let _ = turn;
    let _ = sine(Ratio::<N, D>::new());
    let _ = cosine(Ratio::<N, D>::new());
    U1VertexAt(PhantomData)
}

impl<const N: usize, const D: usize> U1VertexAt<N, D>
where
    ExponentialAt<N, D>: Defined,
{
    /// The real coordinate: cosine.
    pub const fn real() -> Option<i64> {
        CosineAt::<N, D>::exact()
    }

    /// The imaginary coordinate: sine.
    pub const fn imaginary() -> Option<i64> {
        SineAt::<N, D>::exact()
    }

    /// The determinant of the rotation: `c^2 + s^2`, when both coordinates are exact.
    pub const fn determinant() -> Option<i64> {
        match (Self::real(), Self::imaginary()) {
            (Some(real), Some(imaginary)) => Some(real * real + imaginary * imaginary),
            _ => None,
        }
    }
}

/// A finite window of the `SU(2)` conservation law: every unit gauge preserves every state's norm.
///
/// This is a window, not the universal proof; the universal identity is the norm multiplicativity of the
/// quaternions. The window is exact arithmetic on the GA primitives, with no reals.
///
/// ```
/// use maph::structure::gauge::act;
/// use maph::quaternion::Quaternion;
///
/// let state = Quaternion::i();
/// let acted = act(&Quaternion::j(), &state);
/// assert!(acted.norm_squared().same_value(&state.norm_squared()));
/// ```
#[maph(subject = crate::subject::Algebra)]
fn the_unit_quaternion_action_preserves_the_norm() {
    let gauges = [
        Quaternion::one(),
        Quaternion::i(),
        Quaternion::j(),
        Quaternion::k(),
        half(),
    ];
    let states = [
        Quaternion::one(),
        Quaternion::i(),
        Quaternion::new(
            Component::one(),
            Component::one(),
            Component::zero(),
            Component::zero(),
        ),
        Quaternion::new(
            Component::one(),
            Component::zero(),
            Component::new(Magnitude::new(2, 1), Flip::Plain),
            Component::zero(),
        ),
    ];
    let mut gauge_index = 0usize;
    while gauge_index < gauges.len() {
        let gauge = gauges[gauge_index];
        assert!(
            gauge.norm_squared().magnitude().same_as(&Magnitude::one()),
            "the gauge element was not a unit"
        );
        let mut state_index = 0usize;
        while state_index < states.len() {
            let state = states[state_index];
            let acted = act(&gauge, &state);
            assert!(
                acted.norm_squared().same_value(&state.norm_squared()),
                "the SU(2) action changed the norm"
            );
            state_index += 1;
        }
        gauge_index += 1;
    }
}
