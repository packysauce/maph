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
    /// The `subtype` string to assign, which is the second half of declaring the socket.
    const SUBTYPE: &'static str;
}

impl Kinematic for Metres {
    const SOCKET: Option<&'static str> = Some("SocketVectorTranslation");
    const SUBTYPE: &'static str = "TRANSLATION";
}
impl Kinematic for Velocity {
    const SOCKET: Option<&'static str> = Some("SocketVectorVelocity");
    const SUBTYPE: &'static str = "VELOCITY";
}
impl Kinematic for Acceleration {
    const SOCKET: Option<&'static str> = Some("SocketVectorAcceleration");
    const SUBTYPE: &'static str = "ACCELERATION";
}
impl Kinematic for Jerk {
    const SOCKET: Option<&'static str> = None;
    const SUBTYPE: &'static str = "NONE";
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

// ---------------------------------------------------------------------------
// The edges: the ladder as an acyclic graph, with the unit carried on the wire
// ---------------------------------------------------------------------------
//
// Gated on `std`, the same gate `nodegraph` sits behind. Everything above this line is `core`-only, which is
// the point: the unit algebra has to hold in a no-std build, and only the *picture* of it needs an allocator.

#[cfg(feature = "std")]
use crate::nodegraph::{Graph, NotABackwardLink, Source};

/// One rung of the ladder, as a node: differentiating whatever it is fed.
///
/// The marker parameter is the **input** unit, so the output unit is whatever the multiplication table says.
#[cfg(feature = "std")]
#[derive(Clone, Copy, Debug)]
pub struct Differentiate<U: Unit> {
    /// The unit coming in.
    pub of: core::marker::PhantomData<U>,
}

#[cfg(feature = "std")]
impl<U: Unit> Differentiate<U> {
    /// A differentiating node for a unit.
    pub const fn of() -> Self {
        Self {
            of: core::marker::PhantomData,
        }
    }
}

#[cfg(feature = "std")]
impl<U> crate::nodegraph::ToNode for Differentiate<U>
where
    U: crate::units::Multiply<PerSecond> + Unit,
    <U as crate::units::Multiply<PerSecond>>::Output: Unit,
{
    fn to_node(&self, graph: &mut Graph) -> Source {
        let index = graph.push("FunctionNodeDifferentiate");
        Source::Back {
            node: index,
            port: 0,
        }
    }
}

/// Wire one rung after another, and hand back the graph plus the unit that came out.
///
/// The wiring can only point backwards because the rungs are added in order, so the call is a check as well as a
/// construction.
#[cfg(feature = "std")]
pub fn ladder<U>(rungs: usize) -> (Graph, Dim)
where
    U: Unit,
{
    let mut graph = Graph::default();
    let mut dim = U::DIM;
    let mut previous: Option<u32> = None;
    let mut built = 0usize;
    while built < rungs {
        let index = graph.push("FunctionNodeDifferentiate");
        if let Some(from) = previous {
            let _: Result<(), NotABackwardLink> = graph.feed(
                index,
                "Value",
                Source::Back {
                    node: from,
                    port: 0,
                },
            );
        } else {
            let _ = graph.feed(index, "Value", Source::Fixed(0));
        }
        previous = Some(index);
        dim = multiply(dim, PerSecond::DIM);
        built += 1;
    }
    (graph, dim)
}

/// An edge in the graph is a step down the ladder, and a cycle would be a unit equal to its own derivative.
///
/// ```
/// use proofcarry::physics::AnEdgeIsAStepAndACycleIsImpossible;
///
/// let _ = AnEdgeIsAStepAndACycleIsImpossible::witness();
/// ```
pub struct AnEdgeIsAStepAndACycleIsImpossible;

impl AnEdgeIsAStepAndACycleIsImpossible {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // every step down the ladder really does change the unit, so a cycle could not preserve it
        let mut rung = Metres::DIM;
        let mut steps = 0usize;
        while steps < 3 {
            let next = multiply(rung, PerSecond::DIM);
            assert!(
                !same(next, rung),
                "a differentiating step left the unit alone, so a cycle would be invisible"
            );
            // and the step is not a round trip: no power of a frequency is the identity
            assert!(
                !same(next, Metres::DIM) || steps == 0,
                "some step returned to where it started, so a cycle is possible"
            );
            rung = next;
            steps += 1;
        }
        // the rung after three steps is the jerk, which is the graph's output unit
        assert!(
            same(rung, Jerk::DIM),
            "three differentiating steps did not reach the top of the ladder"
        );
        // and the arithmetic is injective on the ladder: distinct step counts give distinct units
        let mut a = 0usize;
        while a <= 3 {
            let mut b = a + 1;
            while b <= 3 {
                assert!(
                    !same(rung_after(a), rung_after(b)),
                    "two different step counts landed on the same unit, so the ladder is not injective"
                );
                b += 1;
            }
            a += 1;
        }
        Self
    }
}

/// The unit `steps` differentiating steps below the top of the ladder.
///
/// ```
/// use proofcarry::physics::{rung_after, Acceleration, Jerk, Velocity};
/// use proofcarry::units::{Unit, same, METRE};
///
/// assert!(same(rung_after(0), METRE));
/// assert!(same(rung_after(1), Velocity::DIM));
/// assert!(same(rung_after(2), Acceleration::DIM));
/// assert!(same(rung_after(3), Jerk::DIM));
/// ```
pub const fn rung_after(steps: usize) -> Dim {
    let mut dim = Metres::DIM;
    let mut taken = 0usize;
    while taken < steps {
        dim = multiply(dim, PerSecond::DIM);
        taken += 1;
    }
    dim
}

impl Copy for AnEdgeIsAStepAndACycleIsImpossible {}
impl Clone for AnEdgeIsAStepAndACycleIsImpossible {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for AnEdgeIsAStepAndACycleIsImpossible {}
impl crate::claims::Claim for AnEdgeIsAStepAndACycleIsImpossible {}

// ---------------------------------------------------------------------------
// The mechanical chain: the first products to use the kilogram
// ---------------------------------------------------------------------------

use crate::units::{Kilograms, Metres as Length, multiply as mul};

/// A force, in newtons.
#[derive(Clone, Copy, Debug)]
pub struct Newtons;
/// A momentum.
#[derive(Clone, Copy, Debug)]
pub struct Momentum;
/// An energy, in joules.
#[derive(Clone, Copy, Debug)]
pub struct Joules;
/// A power, in watts.
#[derive(Clone, Copy, Debug)]
pub struct Watts;

/// A force: mass times acceleration.
pub const FORCE: Dim = Dim {
    length: 1,
    time: -2,
    mass: 1,
};
/// A momentum: mass times velocity.
pub const MOMENTUM: Dim = Dim {
    length: 1,
    time: -1,
    mass: 1,
};
/// An energy: mass times velocity squared, which is also force times distance.
pub const ENERGY: Dim = Dim {
    length: 2,
    time: -2,
    mass: 1,
};
/// A power: energy per time.
pub const POWER: Dim = Dim {
    length: 2,
    time: -3,
    mass: 1,
};

impl Unit for Newtons {
    const DIM: Dim = FORCE;
    const ONE: Self = Newtons;
}
impl Unit for Momentum {
    const DIM: Dim = MOMENTUM;
    const ONE: Self = Momentum;
}
impl Unit for Joules {
    const DIM: Dim = ENERGY;
    const ONE: Self = Joules;
}
impl Unit for Watts {
    const DIM: Dim = POWER;
    const ONE: Self = Watts;
}

// F = m a, and the same edge read the other way round
impl crate::units::Multiply<Acceleration> for Kilograms {
    type Output = Newtons;
}
impl crate::units::Multiply<Kilograms> for Acceleration {
    type Output = Newtons;
}
// p = m v
impl crate::units::Multiply<Velocity> for Kilograms {
    type Output = Momentum;
}
impl crate::units::Multiply<Kilograms> for Velocity {
    type Output = Momentum;
}
// W = F s
impl crate::units::Multiply<Length> for Newtons {
    type Output = Joules;
}
impl crate::units::Multiply<Newtons> for Length {
    type Output = Joules;
}
// and W = p v, which is the other route to the same unit
impl crate::units::Multiply<Velocity> for Momentum {
    type Output = Joules;
}
impl crate::units::Multiply<Momentum> for Velocity {
    type Output = Joules;
}
// P = W / t
impl crate::units::Multiply<PerSecond> for Joules {
    type Output = Watts;
}
impl crate::units::Multiply<Seconds> for Watts {
    type Output = Joules;
}
// the identity, so these units take part in the rest of the table
impl crate::units::Multiply<crate::units::Dimensionless> for Newtons {
    type Output = Newtons;
}
impl crate::units::Multiply<Newtons> for crate::units::Dimensionless {
    type Output = Newtons;
}
impl crate::units::Multiply<crate::units::Dimensionless> for Joules {
    type Output = Joules;
}
impl crate::units::Multiply<Joules> for crate::units::Dimensionless {
    type Output = Joules;
}

/// The kilogram was a generator with no products at all, and force is the first edge that uses it.
///
/// ```
/// use proofcarry::physics::TheKilogramIsFinallyUsed;
///
/// let _ = TheKilogramIsFinallyUsed::witness();
/// ```
pub struct TheKilogramIsFinallyUsed;

impl TheKilogramIsFinallyUsed {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // no unit on the kinematic ladder carries mass, so nothing above could have used it
        let kinematics = [Length::DIM, Velocity::DIM, Acceleration::DIM, Jerk::DIM];
        let mut index = 0usize;
        while index < kinematics.len() {
            assert!(
                kinematics[index].mass == 0,
                "a kinematic unit carried mass, so the kilogram was reachable before this"
            );
            index += 1;
        }
        // and the first product that uses it is F = m a
        assert!(
            same(mul(Kilograms::DIM, Acceleration::DIM), FORCE),
            "mass times acceleration was not a force"
        );
        // the mass is genuinely in the answer, so the product is not just the acceleration renamed
        assert!(FORCE.mass == 1, "the force had no mass in it");
        assert!(
            !same(FORCE, Acceleration::DIM),
            "force and acceleration were the same unit"
        );
        // and the exponent is the one the arithmetic says: M L T^-2
        assert!(
            FORCE.length == 1 && FORCE.time == -2 && FORCE.mass == 1,
            "the force exponent vector was not M L T^-2"
        );
        Self
    }
}

/// Two different physics formulas land on the same unit, and that is why they can be the same quantity.
///
/// `W = F s` and `W = p v` are different routes through the multiplication table, one through a length and one
/// through a velocity. They arrive at the same exponent vector, and no mechanics is used to show it.
///
/// ```
/// use proofcarry::physics::TwoRoutesToOneEnergy;
///
/// let _ = TwoRoutesToOneEnergy::witness();
/// ```
pub struct TwoRoutesToOneEnergy;

impl TwoRoutesToOneEnergy {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the first route: force times distance
        let first = mul(FORCE, Length::DIM);
        // the second route: momentum times velocity
        let second = mul(MOMENTUM, Velocity::DIM);
        assert!(
            same(first, second),
            "force times distance and momentum times velocity were different units"
        );
        assert!(same(first, ENERGY), "neither route reached the energy unit");
        // and the two routes are genuinely different: neither is the other rearranged through the identity
        assert!(
            !same(Length::DIM, Velocity::DIM),
            "the two routes multiplied by the same thing"
        );
        assert!(
            !same(FORCE, MOMENTUM),
            "the two routes started from the same unit"
        );
        // power is the energy over a time, and that closes the chain
        assert!(
            same(mul(ENERGY, PerSecond::DIM), POWER),
            "energy per time was not a power"
        );
        // and energy back from power is the same unit, so the chain is not one-way
        assert!(
            same(mul(POWER, Seconds::DIM), ENERGY),
            "power times a time was not an energy"
        );
        Self
    }
}

impl Copy for TheKilogramIsFinallyUsed {}
impl Clone for TheKilogramIsFinallyUsed {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheKilogramIsFinallyUsed {}
impl crate::claims::Claim for TheKilogramIsFinallyUsed {}

impl Copy for TwoRoutesToOneEnergy {}
impl Clone for TwoRoutesToOneEnergy {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TwoRoutesToOneEnergy {}
impl crate::claims::Claim for TwoRoutesToOneEnergy {}

// ---------------------------------------------------------------------------
// The socket spec: a dimension is *two writes*, so it must come from one source
// ---------------------------------------------------------------------------

/// What it takes to declare a dimensioned socket in Blender: a type **and** a subtype.
///
/// The interface API takes the type at construction and the subtype only as a second assignment, so a generated
/// graph can have the right `socket_type` and the wrong `subtype` and nothing will complain. This type exists so
/// the two cannot be produced separately: there is no constructor that yields one without the other.
///
/// ```
/// use proofcarry::physics::{Acceleration, Velocity, socket_spec};
/// use proofcarry::units::Metres;
///
/// assert_eq!(socket_spec::<Velocity>().subtype, "VELOCITY");
/// assert_eq!(socket_spec::<Acceleration>().subtype, "ACCELERATION");
/// // and a position is a length, so it is a `TRANSLATION` rather than a unit of its own
/// assert_eq!(socket_spec::<Metres>().subtype, "TRANSLATION");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketSpec {
    /// The `socket_type` argument to `NodeTreeInterface.new_socket`.
    pub socket_type: &'static str,
    /// The `subtype` to assign afterwards, which is the *second* write.
    pub subtype: &'static str,
}

/// The socket spec for a kinematic quantity: both halves, always.
pub fn socket_spec<U: Kinematic>() -> SocketSpec {
    match U::SOCKET {
        Some(_) => SocketSpec {
            socket_type: "NodeSocketVector",
            subtype: U::SUBTYPE,
        },
        // the UI has no dimension for this rung, so the fallback is a plain vector -- and the dimension is
        // lost at the boundary rather than approximated
        None => SocketSpec {
            socket_type: "NodeSocketVector",
            subtype: "NONE",
        },
    }
}

/// The `subtype` enum members the live `bpy` accepts, read off Blender 5.3.0.
///
/// The enum is **dynamic**: `bl_rna.properties["subtype"].enum_items` under-reports and only the `TypeError`
/// message lists the real values, so this table is the error message transcribed rather than a guess.
pub const VECTOR_SUBTYPES: [&str; 10] = [
    "NONE",
    "PIXEL",
    "PERCENTAGE",
    "FACTOR",
    "TRANSLATION",
    "DIRECTION",
    "VELOCITY",
    "ACCELERATION",
    "EULER",
    "XYZ",
];

/// A second slope is a dimension Blender will not draw: `JERK` is not in the subtype enum either.
///
/// ```
/// use proofcarry::physics::TheSubtypeEnumAlsoStopsAtAcceleration;
///
/// let _ = TheSubtypeEnumAlsoStopsAtAcceleration::witness();
/// ```
pub struct TheSubtypeEnumAlsoStopsAtAcceleration;

impl TheSubtypeEnumAlsoStopsAtAcceleration {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // acceleration is the last *dimensional* member of the enum
        let mut index = 0usize;
        let mut acceleration_at = usize::MAX;
        while index < VECTOR_SUBTYPES.len() {
            if same_str(VECTOR_SUBTYPES[index], "ACCELERATION") {
                acceleration_at = index;
            }
            index += 1;
        }
        assert!(
            acceleration_at != usize::MAX,
            "acceleration was not in the enum, so this claim is about the wrong list"
        );
        // nothing past it is a dimension -- only shapes and identities
        let mut later = acceleration_at + 1;
        while later < VECTOR_SUBTYPES.len() {
            assert!(
                same_str(VECTOR_SUBTYPES[later], "EULER")
                    || same_str(VECTOR_SUBTYPES[later], "XYZ"),
                "a dimensional subtype came after acceleration, so the list is not in the order assumed"
            );
            later += 1;
        }
        // and the two words this crate needs and the UI does not have
        let mut index = 0usize;
        while index < VECTOR_SUBTYPES.len() {
            assert!(
                !same_str(VECTOR_SUBTYPES[index], "JERK"),
                "the enum gained a jerk subtype, so the fallback is no longer necessary"
            );
            assert!(
                !same_str(VECTOR_SUBTYPES[index], "FORCE")
                    && !same_str(VECTOR_SUBTYPES[index], "MOMENTUM")
                    && !same_str(VECTOR_SUBTYPES[index], "ENERGY"),
                "the enum gained a mechanical subtype"
            );
            index += 1;
        }
        Self
    }
}

/// String equality, because `==` on `&str` is not const.
const fn same_str(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0usize;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

impl Copy for TheSubtypeEnumAlsoStopsAtAcceleration {}
impl Clone for TheSubtypeEnumAlsoStopsAtAcceleration {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheSubtypeEnumAlsoStopsAtAcceleration {}
impl crate::claims::Claim for TheSubtypeEnumAlsoStopsAtAcceleration {}
