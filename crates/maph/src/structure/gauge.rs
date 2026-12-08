//! The first real sector: `SU(2)` as unit quaternions, acting by conjugation.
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

use crate::quaternion::{Component, Flip, Magnitude, Quaternion};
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
