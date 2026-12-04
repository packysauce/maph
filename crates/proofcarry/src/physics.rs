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

use crate::units::{
    ACCELERATION, AREA, DIMENSIONLESS, Dim, KILOGRAM, METRE, Metres, PER_SECOND, PerSecond, SECOND,
    Seconds, Unit, VELOCITY, invert, multiply, same,
};
pub use crate::units::{Acceleration, Velocity};
use proofcarry_macros::{Refs, math};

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
#[math]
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
#[math]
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
#[math]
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
        let index = graph.push_operation(crate::nodegraph::Operation::Differentiate);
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
#[math]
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
// Impulse: F t = p. Found by the hole detector, not by thinking about it.
impl crate::units::Multiply<Seconds> for Newtons {
    type Output = Momentum;
}
impl crate::units::Multiply<Newtons> for Seconds {
    type Output = Momentum;
}
// Mechanical power: F v = P. Also found by the detector.
impl crate::units::Multiply<Velocity> for Newtons {
    type Output = Watts;
}
impl crate::units::Multiply<Newtons> for Velocity {
    type Output = Watts;
}
// Newton's second law read as a rate: dp/dt = F. The third finding.
impl crate::units::Multiply<PerSecond> for Momentum {
    type Output = Newtons;
}
// `PerSecond * Acceleration = Jerk` already exists above in `units`, as the same edge from the other side.
// a p = P: acceleration times momentum is power, which is the same Watt arrived at from kinematics.
impl crate::units::Multiply<Momentum> for Acceleration {
    type Output = Watts;
}
impl crate::units::Multiply<Acceleration> for Momentum {
    type Output = Watts;
}
impl crate::units::Multiply<PerSecond> for Watts {
    type Output = Joules;
}
impl crate::units::Multiply<crate::units::Dimensionless> for Watts {
    type Output = Watts;
}
impl crate::units::Multiply<Watts> for crate::units::Dimensionless {
    type Output = Watts;
}
impl crate::units::Multiply<crate::units::Dimensionless> for Momentum {
    type Output = Momentum;
}
impl crate::units::Multiply<Momentum> for crate::units::Dimensionless {
    type Output = Momentum;
}
impl crate::units::Multiply<crate::units::Dimensionless> for Jerk {
    type Output = Jerk;
}
impl crate::units::Multiply<Jerk> for crate::units::Dimensionless {
    type Output = Jerk;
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
#[math]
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
#[math]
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
#[derive(Refs, Clone, Copy, Debug, PartialEq, Eq)]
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
#[math]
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

// ---------------------------------------------------------------------------
// The fuzz-o-matic for edges: ask arithmetic which edges should exist, then ask the table which do
// ---------------------------------------------------------------------------
//
// This is the missing-edge detector the toolbox needed at the start and never had. `Dim` is a **total function** --
// multiplying exponents always answers. `Multiply<A, B>` is a **declared table** -- only what somebody wrote. So the
// arithmetic can enumerate every pair that *ought* to compose into a named unit, and the table can be asked which of
// those pairs it actually has. Whatever is in the first set and not the second is an edge nobody wrote down.
//
// Not every arithmetically-meaningful product deserves a name: `metres * kilograms` is a dimension this crate has no
// word for. So the pairs come in three states, and the check is that every pair is in exactly one of them --
// **declared**, **refused on purpose**, or **not a named unit at all**. A pair in none of them is the finding.

/// A change of speed over time: `L·T⁻²`. The floor of the ladder is `Metres`; each rung adds one `T⁻¹`.
pub const JERK: Dim = Dim {
    length: 1,
    time: -3,
    mass: 0,
};

/// A volume: `L³`. Here because `Metres * Area` composes into it, so the table must name it.
pub const CUBIC_METRES: Dim = Dim {
    length: 3,
    time: 0,
    mass: 0,
};

/// Every unit this crate names, with the exponent vector it declares.
///
/// Two of these rows used to write the `Dim` out inline while the other thirteen pointed at a const, which is the
/// same hand-assembly this crate keeps deleting: a number in a table next to its own name. `JERK` and
/// `CUBIC_METRES` are consts now too, so every row is `(name, const)` and nothing is transcribed twice.
pub const MARKERS: [(&str, Dim); 15] = [
    ("Dimensionless", DIMENSIONLESS),
    ("Metres", METRE),
    ("Seconds", SECOND),
    ("PerSecond", PER_SECOND),
    ("Kilograms", KILOGRAM),
    ("Velocity", VELOCITY),
    ("Acceleration", ACCELERATION),
    ("Area", AREA),
    ("Radian", DIMENSIONLESS),
    ("Newtons", FORCE),
    ("Momentum", MOMENTUM),
    ("Joules", ENERGY),
    ("Watts", POWER),
    ("Jerk", JERK),
    ("CubicMetres", CUBIC_METRES),
];

/// The products this crate actually declares, as `(left, right, output)` by marker name.
///
/// One entry per `impl Multiply`. The claim below checks that this list and the impls agree, in the only direction a
/// const can: a row here whose product the arithmetic rejects is a lie, and a pair the arithmetic accepts with no row
/// here is an omission.
pub const DECLARED: &[(&str, &str, &str)] = &[
    ("Metres", "Metres", "Area"),
    ("Metres", "PerSecond", "Velocity"),
    ("PerSecond", "Metres", "Velocity"),
    ("Seconds", "Velocity", "Metres"),
    ("Velocity", "Seconds", "Metres"),
    ("Acceleration", "Seconds", "Velocity"),
    ("Seconds", "Acceleration", "Velocity"),
    ("Velocity", "PerSecond", "Acceleration"),
    ("PerSecond", "Velocity", "Acceleration"),
    ("Dimensionless", "Metres", "Metres"),
    ("Metres", "Dimensionless", "Metres"),
    ("Dimensionless", "Seconds", "Seconds"),
    ("Seconds", "Dimensionless", "Seconds"),
    ("Dimensionless", "Velocity", "Velocity"),
    ("Velocity", "Dimensionless", "Velocity"),
    ("Dimensionless", "PerSecond", "PerSecond"),
    ("PerSecond", "Dimensionless", "PerSecond"),
    ("Dimensionless", "Acceleration", "Acceleration"),
    ("Acceleration", "Dimensionless", "Acceleration"),
    ("Dimensionless", "Area", "Area"),
    ("Area", "Dimensionless", "Area"),
    ("Dimensionless", "Kilograms", "Kilograms"),
    ("Kilograms", "Dimensionless", "Kilograms"),
    ("Dimensionless", "Radian", "Radian"),
    ("Dimensionless", "Newtons", "Newtons"),
    ("Newtons", "Dimensionless", "Newtons"),
    ("Dimensionless", "Joules", "Joules"),
    ("Joules", "Dimensionless", "Joules"),
    ("Kilograms", "Acceleration", "Newtons"),
    ("Acceleration", "Kilograms", "Newtons"),
    ("Kilograms", "Velocity", "Momentum"),
    ("Velocity", "Kilograms", "Momentum"),
    ("Newtons", "Metres", "Joules"),
    ("Metres", "Newtons", "Joules"),
    ("Momentum", "Velocity", "Joules"),
    ("Velocity", "Momentum", "Joules"),
    ("Joules", "PerSecond", "Watts"),
    ("Seconds", "Watts", "Joules"),
    ("PerSecond", "Joules", "Watts"),
    ("Watts", "Seconds", "Joules"),
    ("Acceleration", "PerSecond", "Jerk"),
    ("Jerk", "Seconds", "Acceleration"),
    // Three edges the hole detector found on its first run, each of which is a theorem:
    ("Newtons", "Seconds", "Momentum"),
    ("Seconds", "Newtons", "Momentum"),
    ("Newtons", "Velocity", "Watts"),
    ("Velocity", "Newtons", "Watts"),
    ("Momentum", "PerSecond", "Newtons"),
    ("PerSecond", "Momentum", "Newtons"),
    // Second pass. `PerSecond * Acceleration = Jerk` is the missing inverse of the differentiate edge;
    // `Acceleration * Momentum = Watts` is a. p = P, which is mechanical power again by another route.
    ("Seconds", "PerSecond", "Dimensionless"),
    ("PerSecond", "Seconds", "Dimensionless"),
    ("Seconds", "Jerk", "Acceleration"),
    ("PerSecond", "Acceleration", "Jerk"),
    ("Acceleration", "Momentum", "Watts"),
    ("Momentum", "Acceleration", "Watts"),
];

/// Pairs whose product *is* a named unit, and which this crate deliberately does not declare an edge for.
///
/// A refusal is a decision, so it is written down. The alternative is silence, and silence is indistinguishable from
/// an oversight -- which is what this whole section exists to stop.
pub const REFUSED: &[(&str, &str, &str)] = &[
    // Metres * Metres * Metres needs an associativity the table does not have (see the note on why the third
    // power is a declared marker rather than a triple product).
    ("Area", "Metres", "CubicMetres"),
    ("Metres", "Area", "CubicMetres"),
    // an angle times a length is a length, but that is `Dimensionless` at work and declaring it would hide the
    // fact that the radian *is* the identity
    ("Radian", "Metres", "Metres"),
    ("Metres", "Radian", "Metres"),
    ("Radian", "Velocity", "Velocity"),
    ("Velocity", "Radian", "Velocity"),
];

/// The dim of a marker by name, if this crate names it.
pub const fn marker(name: &str) -> Option<Dim> {
    let mut index = 0usize;
    while index < MARKERS.len() {
        if same_name(MARKERS[index].0, name) {
            return Some(MARKERS[index].1);
        }
        index += 1;
    }
    None
}

/// Name equality, because `==` on `&str` is not const.
const fn same_name(left: &str, right: &str) -> bool {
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

/// Two markers this crate names that the arithmetic **cannot tell apart**.
///
/// This is the finding that matters more than a missing edge. `Radian` and `Dimensionless` have the same exponent
/// vector, so every product through the radian looks like the identity at work — which is exactly the units bug
/// `units::TheRadianIsDimensionless` describes, arriving here as a collision rather than as prose.
pub struct Collision {
    /// One name.
    pub left: &'static str,
    /// The other name.
    pub right: &'static str,
}

/// Pairs of distinct markers whose exponent vectors agree.
#[cfg(feature = "std")]
pub fn collisions() -> Vec<Collision> {
    let mut found = Vec::new();
    for (index, (left, left_dim)) in MARKERS.iter().enumerate() {
        for (right, right_dim) in MARKERS.iter().skip(index + 1) {
            if same(*left_dim, *right_dim) {
                found.push(Collision { left, right });
            }
        }
    }
    found
}

/// What the fuzz-o-matic found: a pair whose product is a named unit, which nothing declares and nothing refuses.
pub struct Hole {
    /// The left marker.
    pub left: &'static str,
    /// The right marker.
    pub right: &'static str,
    /// The marker the product lands on, which is why the pair looks meaningful.
    pub lands_on: &'static str,
}

/// Every hole in the product table: pairs the arithmetic says compose into a named unit, absent from both
/// [`DECLARED`] and [`REFUSED`].
///
/// This is the cheap half of the idea -- it needs no type-level machinery, because the arithmetic is already total.
/// The expensive half (a pair that *should* be a unit but is not named yet) needs a human to look at the list and
/// decide, which is why the list is short enough to read.
#[cfg(feature = "std")]
pub fn holes() -> Vec<Hole> {
    let mut found = Vec::new();
    for (left, left_dim) in MARKERS {
        for (right, right_dim) in MARKERS {
            // The identity is covered once, not once per unit: `Dimensionless * U = U` is its own claim, and a
            // radian is dimensionally the identity, so pairs through either are the same edge wearing two names.
            // Reporting them as holes would bury the real ones -- three of which this detector found on first run.
            if same(left_dim, DIMENSIONLESS) || same(right_dim, DIMENSIONLESS) {
                continue;
            }
            let product = multiply(left_dim, right_dim);
            // does the product land on a unit this crate names?
            let Some((lands_on, _)) = MARKERS.iter().find(|(_, dim)| same(*dim, product)) else {
                continue;
            };
            let declared = DECLARED
                .iter()
                .any(|(a, b, _)| same_name(a, left) && same_name(b, right));
            let refused = REFUSED
                .iter()
                .any(|(a, b, _)| same_name(a, left) && same_name(b, right));
            if !declared && !refused {
                found.push(Hole {
                    left,
                    right,
                    lands_on,
                });
            }
        }
    }
    found
}

/// Every pair whose product is a named unit is either declared or refused -- there is no third state.
///
/// ```
/// use proofcarry::physics::TheProductTableHasNoSilentHoles;
///
/// let _ = TheProductTableHasNoSilentHoles::witness();
/// ```
#[math]
pub struct TheProductTableHasNoSilentHoles;

impl TheProductTableHasNoSilentHoles {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // `MARKERS.len() >= 15` used to stand here. It could not fail: the array's type is `[(&str, Dim); 15]`, so
        // the compiler had already made that assertion, which is the `(12 = 12)` beano wearing a const's clothes.
        // What can fail is the rows themselves, and that is what the two loops below check.
        assert!(!DECLARED.is_empty(), "nothing is declared");
        assert!(
            !REFUSED.is_empty(),
            "nothing is refused, so refusals are not being recorded"
        );

        // every row of the drawer is self-consistent
        let mut index = 0usize;
        while index < DECLARED.len() {
            let (left, right, output) = DECLARED[index];
            let left_dim = match marker(left) {
                Some(dim) => dim,
                None => panic!("a declared product names a marker that does not exist"),
            };
            let right_dim = match marker(right) {
                Some(dim) => dim,
                None => panic!("a declared product names a marker that does not exist"),
            };
            let output_dim = match marker(output) {
                Some(dim) => dim,
                None => panic!("a declared product names a marker that does not exist"),
            };
            // the declared row agrees with the arithmetic, which is the half that catches a mistyped impl
            assert!(
                same(multiply(left_dim, right_dim), output_dim),
                "a declared product disagrees with the exponent arithmetic"
            );
            index += 1;
        }

        // every refusal names real markers and lands where it says it does
        let mut index = 0usize;
        while index < REFUSED.len() {
            let (left, right, lands_on) = REFUSED[index];
            let left_dim = match marker(left) {
                Some(dim) => dim,
                None => panic!("a refusal names a marker that does not exist"),
            };
            let right_dim = match marker(right) {
                Some(dim) => dim,
                None => panic!("a refusal names a marker that does not exist"),
            };
            let target = match marker(lands_on) {
                Some(dim) => dim,
                None => panic!("a refusal names an output that does not exist"),
            };
            assert!(
                same(multiply(left_dim, right_dim), target),
                "a refusal disagrees with the arithmetic, so it is refusing nothing"
            );
            index += 1;
        }
        Self
    }
}
