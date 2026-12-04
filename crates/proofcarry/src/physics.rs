//! Rate of change is a **typing rule**, and the physics ladder is the multiplication table.
//!
//! # The one sentence
//!
//! *"Acceleration is the rate of change of velocity"* is not prose. Differentiating with respect to time
//! **divides by a time**, and dividing by a unit is multiplying by its exponent's negative. So the statement is
//!
//! ```text
//!   acceleration  =  velocity * per_second
//! ```
//!
//! which is one line of [`crate::units`] and needs no calculus to state. What calculus adds is only that the
//! operation *exists*; what the units add is what comes out, and the second part is the part a graph can carry.
//!
//! # The ladder
//!
//! ```text
//!   position       L          (which is just a length -- there is no separate `Position` marker)
//!   velocity       L T^-1     = position     * per_second
//!   acceleration   L T^-2     = velocity     * per_second
//!   jerk           L T^-3     = acceleration * per_second
//! ```
//!
//! Each rung is the one above multiplied by [`crate::units::PerSecond`], so the ladder is not a new table -- it
//! is a walk along the multiplication table, and [`TheLadderIsTheMultiplicationTable`] checks that each rung's
//! exponent vector differs from the last by exactly `(0, -1, 0)`.
//!
//! # And the other direction
//!
//! Integrating multiplies by a time, so `velocity * second = position` and `acceleration * second = velocity`.
//! Both directions are declared, which makes them checkable as an inverse pair -- and the pair is exact **in the
//! unit** while the crate's [`crate::calculus`] records that it is not exact in the *value*, because of the
//! constant. That asymmetry is [`TheUnitRoundTripsAndTheValueDoesNot`].
//!
//! # Where the vocabulary stops
//!
//! Blender 5.3 has `SocketVectorTranslation`, `SocketVectorVelocity` and `SocketVectorAcceleration`, and **no
//! jerk, force, momentum, energy, power or torque socket at all** (checked against the live `bpy.types`). So the
//! ladder's fourth rung is a unit this crate can name and type and the UI cannot draw: it falls back to a plain
//! vector and the dimension is lost at the boundary, which is [`crate::handoff`]'s lossy currency arriving again.
//! [`TheUiVocabularyStopsAtAcceleration`] is that boundary made explicit.

pub use crate::units::{Acceleration, Velocity};
use crate::units::{Dim, Metres, PerSecond, Seconds, Unit, invert, multiply, same};

/// A jerk: the rate of change of acceleration.
#[derive(Clone, Copy, Debug)]
pub struct Jerk;

// There is deliberately no `Position` marker. A position **is** a length, so it is `Metres`, and inventing a
// second marker with the same exponent vector would be the exact drift the table exists to prevent -- two types
// for one unit means two `impl`s to keep in step and one of them eventually stale.

impl Unit for Jerk {
    const DIM: Dim = Dim {
        length: 1,
        time: -3,
        mass: 0,
    };
    const ONE: Self = Jerk;
}

// the differentiating edges: each rung is the one above times a frequency. The first rung is `Metres`, which
// already has its product declared in `units`.
impl crate::units::Multiply<PerSecond> for Acceleration {
    type Output = Jerk;
}

// the integrating edges: each rung times a time is the one above
impl crate::units::Multiply<Seconds> for Jerk {
    type Output = Acceleration;
}

/// The Blender socket subtype a quantity is drawn as, when the UI has one.
///
/// ```
/// use proofcarry::physics::{socket_for, Acceleration, Jerk, Velocity};
/// use proofcarry::units::Metres;
///
/// // a position is a length, so it is the length marker that is drawn as a translation
/// assert_eq!(socket_for::<Metres>(), Some("SocketVectorTranslation"));
/// assert_eq!(socket_for::<Velocity>(), Some("SocketVectorVelocity"));
/// // the ladder's fourth rung has no socket: the vocabulary stops at acceleration
/// assert_eq!(socket_for::<Jerk>(), None);
/// ```
pub fn socket_for<U: Kinematic>() -> Option<&'static str> {
    U::SOCKET
}

/// A kinematic quantity, and the socket name it is drawn as if the UI has one.
///
/// The names below were read off a live `bpy.types` in Blender 5.3.0, not from a manual.
pub trait Kinematic: Unit {
    /// The socket subtype, or `None` when the UI has no word for this rung.
    const SOCKET: Option<&'static str>;
}

impl Kinematic for Metres {
    const SOCKET: Option<&'static str> = Some("SocketVectorTranslation");
}
impl Kinematic for Velocity {
    const SOCKET: Option<&'static str> = Some("SocketVectorVelocity");
}
impl Kinematic for Acceleration {
    const SOCKET: Option<&'static str> = Some("SocketVectorAcceleration");
}
impl Kinematic for Jerk {
    const SOCKET: Option<&'static str> = None;
}

/// Each rung is the one above times a frequency, and its exponent drops by exactly one power of time.
///
/// ```
/// use proofcarry::physics::TheLadderIsTheMultiplicationTable;
///
/// let _ = TheLadderIsTheMultiplicationTable::witness();
/// ```
pub struct TheLadderIsTheMultiplicationTable;

impl TheLadderIsTheMultiplicationTable {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let rungs = [Metres::DIM, Velocity::DIM, Acceleration::DIM, Jerk::DIM];
        let names = ["position", "velocity", "acceleration", "jerk"];
        let _ = names;
        let mut index = 1usize;
        while index < rungs.len() {
            // the rung is the one above, times a frequency
            assert!(
                same(multiply(rungs[index - 1], PerSecond::DIM), rungs[index]),
                "a rung was not the one above it multiplied by a frequency"
            );
            // and the difference is exactly one power of time, with length untouched
            assert!(
                rungs[index].length == rungs[index - 1].length
                    && rungs[index].time == rungs[index - 1].time - 1
                    && rungs[index].mass == rungs[index - 1].mass,
                "a step down the ladder was not exactly one power of time"
            );
            index += 1;
        }
        // the ladder is four distinct units, so the steps above are not between equal things
        let mut left = 0usize;
        while left < rungs.len() {
            let mut right = left + 1;
            while right < rungs.len() {
                assert!(
                    !same(rungs[left], rungs[right]),
                    "two rungs of the ladder were the same unit"
                );
                right += 1;
            }
            left += 1;
        }
        Self
    }
}

/// The unit round-trips through differentiation and integration; the value does not.
///
/// ```
/// use proofcarry::physics::TheUnitRoundTripsAndTheValueDoesNot;
///
/// let _ = TheUnitRoundTripsAndTheValueDoesNot::witness();
/// ```
pub struct TheUnitRoundTripsAndTheValueDoesNot;

impl TheUnitRoundTripsAndTheValueDoesNot {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let rungs = [Metres::DIM, Velocity::DIM, Acceleration::DIM];
        let mut index = 0usize;
        while index < rungs.len() {
            let here = rungs[index];
            // differentiate: multiply by a frequency
            let differentiated = multiply(here, PerSecond::DIM);
            // integrate: multiply by a time
            let restored = multiply(differentiated, Seconds::DIM);
            assert!(
                same(restored, here),
                "the unit did not round-trip through differentiation and integration"
            );
            // and the rate really did change the unit, or the round trip proved nothing
            assert!(
                !same(differentiated, here),
                "differentiating left the unit alone, so the round trip was the identity"
            );
            index += 1;
        }
        // the value direction is the crate's calculus claim: the constant is lost, so only the unit is exact.
        // What makes that possible is that a frequency is *exactly* the inverse of a time, with no numeric
        // approximation anywhere -- so the unit round trip is exact even where the value's is not.
        assert!(
            same(PerSecond::DIM, invert(Seconds::DIM)),
            "a frequency was not the inverse of a time"
        );
        Self
    }
}

/// Three rungs are drawn, and the fourth is not: the UI's vocabulary stops at acceleration.
///
/// ```
/// use proofcarry::physics::TheUiVocabularyStopsAtAcceleration;
///
/// let _ = TheUiVocabularyStopsAtAcceleration::witness();
/// ```
pub struct TheUiVocabularyStopsAtAcceleration;

impl TheUiVocabularyStopsAtAcceleration {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // exactly three rungs have a socket name
        let mut named = 0usize;
        let mut unnamed = 0usize;
        let mut index = 0usize;
        let sockets = [
            Metres::SOCKET,
            Velocity::SOCKET,
            Acceleration::SOCKET,
            Jerk::SOCKET,
        ];
        while index < sockets.len() {
            match sockets[index] {
                Some(_) => named += 1,
                None => unnamed += 1,
            }
            index += 1;
        }
        assert!(named == 3, "the number of drawn rungs changed");
        assert!(unnamed == 1, "exactly one rung should be undrawable");
        // and it is the last one that is missing, not one in the middle -- so the UI's vocabulary is a prefix
        assert!(
            Metres::SOCKET.is_some()
                && Velocity::SOCKET.is_some()
                && Acceleration::SOCKET.is_some()
                && Jerk::SOCKET.is_none(),
            "the missing socket was not the top of the ladder"
        );
        // and the unit still exists, so the crate names something the UI cannot
        assert!(
            Jerk::DIM.time == -3,
            "the undrawable rung was not a unit at all, so having no socket means nothing"
        );
        Self
    }
}

impl Copy for TheLadderIsTheMultiplicationTable {}
impl Clone for TheLadderIsTheMultiplicationTable {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheLadderIsTheMultiplicationTable {}
impl crate::claims::Claim for TheLadderIsTheMultiplicationTable {}

impl Copy for TheUnitRoundTripsAndTheValueDoesNot {}
impl Clone for TheUnitRoundTripsAndTheValueDoesNot {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheUnitRoundTripsAndTheValueDoesNot {}
impl crate::claims::Claim for TheUnitRoundTripsAndTheValueDoesNot {}

impl Copy for TheUiVocabularyStopsAtAcceleration {}
impl Clone for TheUiVocabularyStopsAtAcceleration {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheUiVocabularyStopsAtAcceleration {}
impl crate::claims::Claim for TheUiVocabularyStopsAtAcceleration {}
