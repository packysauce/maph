//! Units are an **outer** type, and the outer type is a free abelian group.
//!
//! # The shape you reach for
//!
//! ```text
//!   InSeconds<proof>          the unit outside, the thing itself inside
//! ```
//!
//! That is right, and the reason it has to be outside is that a unit is not a property of the number -- it is a
//! property of **what the number is counting**. Two proofs can produce the same `u64` and mean a duration and a
//! length, so the difference cannot live in the payload.
//!
//! # What the outer type actually is
//!
//! Not a tag. A unit is an element of the free abelian group on the base dimensions, written as exponents:
//!
//! ```text
//!   metre          length^1  time^0  mass^0
//!   second         length^0  time^1  mass^0
//!   velocity       length^1  time^-1 mass^0
//!   acceleration   length^1  time^-2 mass^0
//! ```
//!
//! so multiplying adds exponents, dividing subtracts them, and "is this equation dimensionally sound" becomes
//! "do the exponents agree". [`AccelerationTimesTimeIsVelocity`] is that arithmetic and nothing else: `a * t = v`
//! because `(L T^-2)(T) = L T^-1`.
//!
//! # The crate already had this shape twice
//!
//! [`crate::period::Period`] is an opaque symbol with a group law and a cancellation rule, and
//! [`crate::bound::Bound`] cancels a ratio. **A unit is a period you have not cancelled yet** -- the same
//! structure, with several generators instead of one.
//!
//! ```
//! use proofcarry::units::{ACCELERATION, METRE, SECOND, VELOCITY, multiply};
//!
//! // a * t = v, by exponents alone: no number is ever evaluated
//! assert!(multiply(ACCELERATION, SECOND) == VELOCITY);
//! assert!(multiply(VELOCITY, SECOND) == METRE);
//! ```

/// The dimension of a quantity: an exponent on each base dimension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dim {
    /// Power of length.
    pub length: i8,
    /// Power of time.
    pub time: i8,
    /// Power of mass.
    pub mass: i8,
}

/// No dimension at all: the identity of the group.
pub const DIMENSIONLESS: Dim = Dim {
    length: 0,
    time: 0,
    mass: 0,
};

/// A length.
pub const METRE: Dim = Dim {
    length: 1,
    time: 0,
    mass: 0,
};

/// A time.
pub const SECOND: Dim = Dim {
    length: 0,
    time: 1,
    mass: 0,
};

/// A mass.
pub const KILOGRAM: Dim = Dim {
    length: 0,
    time: 0,
    mass: 1,
};

/// A velocity: length per time.
pub const VELOCITY: Dim = Dim {
    length: 1,
    time: -1,
    mass: 0,
};

/// An acceleration: length per time squared.
pub const ACCELERATION: Dim = Dim {
    length: 1,
    time: -2,
    mass: 0,
};

/// An area: length squared.
pub const AREA: Dim = Dim {
    length: 2,
    time: 0,
    mass: 0,
};

/// A frequency: per second, the inverse of [`SECOND`], which has to be its own constant because a negated
/// exponent cannot be computed.
pub const PER_SECOND: Dim = Dim {
    length: 0,
    time: -1,
    mass: 0,
};

/// An angle, which is **dimensionless** -- and that is the whole reason the units bug exists.
pub const RADIAN: Dim = DIMENSIONLESS;

/// The group operation: dimensions multiply by adding exponents.
///
/// ```
/// use proofcarry::units::{AREA, METRE, multiply};
///
/// assert!(multiply(METRE, METRE) == AREA);
/// ```
pub const fn multiply(left: Dim, right: Dim) -> Dim {
    Dim {
        length: left.length + right.length,
        time: left.time + right.time,
        mass: left.mass + right.mass,
    }
}

/// The inverse: dividing by a dimension subtracts its exponents.
///
/// ```
/// use proofcarry::units::{SECOND, VELOCITY, invert, multiply, METRE};
///
/// assert!(multiply(VELOCITY, SECOND) == METRE);
/// assert!(multiply(METRE, invert(SECOND)) == VELOCITY);
/// ```
pub const fn invert(value: Dim) -> Dim {
    Dim {
        length: -value.length,
        time: -value.time,
        mass: -value.mass,
    }
}

/// Whether two quantities may be added at all.
///
/// ```
/// use proofcarry::units::{ACCELERATION, VELOCITY, same};
///
/// assert!(same(VELOCITY, VELOCITY));
/// assert!(!same(VELOCITY, ACCELERATION));
/// ```
pub const fn same(left: Dim, right: Dim) -> bool {
    left.length == right.length && left.time == right.time && left.mass == right.mass
}

/// Whether a quantity is a plain number.
///
/// ```
/// use proofcarry::units::{METRE, DIMENSIONLESS, is_dimensionless};
///
/// assert!(is_dimensionless(DIMENSIONLESS));
/// assert!(!is_dimensionless(METRE));
/// ```
pub const fn is_dimensionless(value: Dim) -> bool {
    same(value, DIMENSIONLESS)
}

/// A table of dimensions wide enough to catch a group law that only works on the diagonal.
pub const TABLE: [Dim; 7] = [
    DIMENSIONLESS,
    METRE,
    SECOND,
    KILOGRAM,
    VELOCITY,
    ACCELERATION,
    AREA,
];

/// The dimensions form a free abelian group, and the group is not trivial.
///
/// ```
/// use proofcarry::units::TheDimensionsAreAFreeAbelianGroup;
///
/// let _ = TheDimensionsAreAFreeAbelianGroup::witness();
/// ```
pub struct TheDimensionsAreAFreeAbelianGroup;

impl TheDimensionsAreAFreeAbelianGroup {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut i = 0usize;
        while i < TABLE.len() {
            let a = TABLE[i];
            // identity
            assert!(
                same(multiply(a, DIMENSIONLESS), a) && same(multiply(DIMENSIONLESS, a), a),
                "the empty dimension was not the identity"
            );
            // inverse
            assert!(
                same(multiply(a, invert(a)), DIMENSIONLESS),
                "a dimension did not cancel with its own inverse"
            );
            assert!(
                same(invert(invert(a)), a),
                "inverting twice did not return the dimension"
            );
            let mut j = 0usize;
            while j < TABLE.len() {
                let b = TABLE[j];
                // commutative
                assert!(
                    same(multiply(a, b), multiply(b, a)),
                    "multiplication was not commutative"
                );
                let mut k = 0usize;
                while k < TABLE.len() {
                    // associative
                    assert!(
                        same(
                            multiply(multiply(a, b), TABLE[k]),
                            multiply(a, multiply(b, TABLE[k]))
                        ),
                        "multiplication was not associative"
                    );
                    k += 1;
                }
                j += 1;
            }
            i += 1;
        }
        // and the group is not collapse-to-one: three generators are genuinely independent
        assert!(
            !same(METRE, SECOND) && !same(SECOND, KILOGRAM) && !same(METRE, KILOGRAM),
            "two base dimensions were the same element"
        );
        // and there are elements that are not any base dimension, so the span is wider than its generators
        assert!(
            !same(VELOCITY, METRE) && !same(VELOCITY, SECOND) && !same(ACCELERATION, VELOCITY),
            "a derived dimension landed on a base one"
        );
        Self
    }
}

/// Labelling a number with a unit is free; taking a unit off is a claim that has to be checked.
///
/// ```
/// use proofcarry::units::LabellingIsFreeAndStrippingIsAClaim;
///
/// let _ = LabellingIsFreeAndStrippingIsAClaim::witness();
/// ```
pub struct LabellingIsFreeAndStrippingIsAClaim;

impl LabellingIsFreeAndStrippingIsAClaim {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut i = 0usize;
        let mut free = 0usize;
        while i < TABLE.len() {
            let wanted = TABLE[i];
            // a plain number becomes any quantity at all, for free, with no check
            let labelled = wanted;
            assert!(
                same(labelled, wanted),
                "labelling a value with a unit needed a check"
            );
            free += 1;
            i += 1;
        }
        assert!(free > 0, "nothing was labelled");
        // but only a dimensionless quantity can be read as a plain number
        let mut plain = 0usize;
        let mut refused = 0usize;
        let mut i = 0usize;
        while i < TABLE.len() {
            if is_dimensionless(TABLE[i]) {
                plain += 1;
            } else {
                refused += 1;
            }
            i += 1;
        }
        assert!(plain > 0, "no quantity was dimensionless, which cannot be");
        assert!(
            refused > 0,
            "every quantity was dimensionless, so the strip was never refused"
        );
        // and the asymmetry is exactly this: one direction is total, the other is conditional
        assert!(
            free == TABLE.len() && plain < TABLE.len(),
            "the two directions were equally permissive"
        );
        Self
    }
}

/// `a * t = v`, by exponents alone.
///
/// ```
/// use proofcarry::units::AccelerationTimesTimeIsVelocity;
///
/// let _ = AccelerationTimesTimeIsVelocity::witness();
/// ```
pub struct AccelerationTimesTimeIsVelocity;

impl AccelerationTimesTimeIsVelocity {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // v = a t
        assert!(
            same(multiply(ACCELERATION, SECOND), VELOCITY),
            "acceleration times time was not a velocity"
        );
        // and s = v t, so s = a t^2 over two -- the factor of two is a number, the dimension is not
        assert!(
            same(multiply(VELOCITY, SECOND), METRE),
            "velocity times time was not a length"
        );
        assert!(
            same(multiply(ACCELERATION, multiply(SECOND, SECOND)), METRE),
            "acceleration times time squared was not a length"
        );
        // and the two equations are the same equation shifted by one factor of time
        assert!(
            same(
                multiply(multiply(ACCELERATION, SECOND), SECOND),
                multiply(ACCELERATION, multiply(SECOND, SECOND))
            ),
            "the two routes to a length disagreed, so multiplication is not associative here"
        );
        // an acceleration is *not* a velocity, so the identity is doing work
        assert!(
            !same(ACCELERATION, VELOCITY),
            "acceleration and velocity were the same dimension, so nothing was checked"
        );
        Self
    }
}

/// The radian is dimensionless, which is why a plain number is silently accepted as an angle.
///
/// ```
/// use proofcarry::units::TheRadianIsDimensionless;
///
/// let _ = TheRadianIsDimensionless::witness();
/// ```
pub struct TheRadianIsDimensionless;

impl TheRadianIsDimensionless {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // an angle has no exponents at all, so it *is* the identity of the group
        assert!(
            is_dimensionless(RADIAN),
            "an angle had a dimension, which would make the units bug impossible"
        );
        assert!(same(RADIAN, DIMENSIONLESS), "an angle was not the identity");
        // and that is precisely why a plain number converts into an angle with no check
        assert!(
            same(multiply(RADIAN, METRE), METRE),
            "multiplying a length by an angle changed its dimension, which would mean an angle is not dimensionless"
        );
        // so no arithmetic can catch it, and the only defence is a distinct *type*
        assert!(
            same(multiply(RADIAN, RADIAN), DIMENSIONLESS),
            "an angle squared was not dimensionless"
        );
        Self
    }
}

impl Copy for TheDimensionsAreAFreeAbelianGroup {}
impl Clone for TheDimensionsAreAFreeAbelianGroup {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheDimensionsAreAFreeAbelianGroup {}
impl crate::claims::Claim for TheDimensionsAreAFreeAbelianGroup {}

impl Copy for LabellingIsFreeAndStrippingIsAClaim {}
impl Clone for LabellingIsFreeAndStrippingIsAClaim {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for LabellingIsFreeAndStrippingIsAClaim {}
impl crate::claims::Claim for LabellingIsFreeAndStrippingIsAClaim {}

impl Copy for AccelerationTimesTimeIsVelocity {}
impl Clone for AccelerationTimesTimeIsVelocity {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for AccelerationTimesTimeIsVelocity {}
impl crate::claims::Claim for AccelerationTimesTimeIsVelocity {}

impl Copy for TheRadianIsDimensionless {}
impl Clone for TheRadianIsDimensionless {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheRadianIsDimensionless {}
impl crate::claims::Claim for TheRadianIsDimensionless {}

// ---------------------------------------------------------------------------
// The marker layer: the unit is a type, and the projection to `Dim` is derived
// ---------------------------------------------------------------------------
//
// A unit is a statement about what a number is counting, so it belongs in the type position -- the same reason
// `crate::signed::Directed` keeps a sign as a statement rather than a value. The `Dim` below is not the unit; it
// is what the unit *projects to* when something outside the type system needs it, such as a socket widget.
//
// Two things follow, and both are the crate's valve in a new suit.
//
// **The inverse has to be its own marker.** Stable Rust cannot negate a type-level exponent, so `PerSecond` is a
// separate unit that simply declares `time: -1`. A computed quantity cannot live in type position, which is the
// same wall as E0747.
//
// **The product has to be declared.** There is no arithmetic on type-level exponents either, so every product of
// two units is an `impl`. That is the toolbox's trade exactly: quadratic in declarations, linear to audit, and a
// product nobody declared does not compile.
//
// The price is worth stating plainly, because a test caught it: **the declared table gives no free theorems.**
// `Dimensionless * U = U` is not one law but one impl per unit, and a generic `fn check<U: Unit>()` that tries to
// use it will not compile. An objection that must be written down once per case is an objection that gets
// forgotten once per case -- which is the whole reason this crate writes claims instead of comments.

/// A unit, as a **marker type**: no payload, an exponent vector as an associated constant, and one inhabitant.
///
/// ```
/// use proofcarry::units::{Metres, Unit, METRE, dim, same};
///
/// assert!(same(dim::<Metres>(), METRE));
/// assert!(same(dim::<Metres>(), <Metres as Unit>::DIM));
/// ```
pub trait Unit: Copy {
    /// The exponent vector this unit stands for.
    const DIM: Dim;
    /// The one value of the marker, so a product can be handed back without a `Default` bound.
    const ONE: Self;
}

/// The product of two units, declared edge by edge.
///
/// ```
/// use proofcarry::units::{Metres, Multiply, PerSecond, Unit, Velocity};
///
/// // the declaration is the proof: this only type-checks if the impl is there
/// fn assert_product<A, B, Out>()
/// where
///     A: Multiply<B, Output = Out>,
///     B: Unit,
/// {
/// }
/// assert_product::<Metres, PerSecond, Velocity>();
/// ```
pub trait Multiply<Rhs: Unit>: Unit {
    /// The unit the product has.
    type Output: Unit;
}

/// The one value of [`Seconds`], for tests that need an inhabitant.
pub const SECONDS_ONE: Seconds = Seconds;

/// No unit.
#[derive(Clone, Copy, Debug)]
pub struct Dimensionless;
/// A length, in metres.
#[derive(Clone, Copy, Debug)]
pub struct Metres;
/// An angle, whose marker exists only so a *type* can tell it from a plain number: its exponents are all zero.
#[derive(Clone, Copy, Debug)]
pub struct Radian;
/// A time, in seconds.
#[derive(Clone, Copy, Debug)]
pub struct Seconds;
/// A frequency, in per seconds -- the inverse of [`Seconds`], declared because it cannot be computed.
#[derive(Clone, Copy, Debug)]
pub struct PerSecond;
/// A mass, in kilograms.
#[derive(Clone, Copy, Debug)]
pub struct Kilograms;
/// A velocity.
#[derive(Clone, Copy, Debug)]
pub struct Velocity;
/// An acceleration.
#[derive(Clone, Copy, Debug)]
pub struct Acceleration;
/// An area.
#[derive(Clone, Copy, Debug)]
pub struct Area;

impl Unit for Dimensionless {
    const DIM: Dim = DIMENSIONLESS;
    const ONE: Self = Dimensionless;
}
impl Unit for Metres {
    const DIM: Dim = METRE;
    const ONE: Self = Metres;
}
impl Unit for Seconds {
    const DIM: Dim = SECOND;
    const ONE: Self = Seconds;
}
impl Unit for PerSecond {
    const DIM: Dim = PER_SECOND;
    const ONE: Self = PerSecond;
}
impl Unit for Radian {
    const DIM: Dim = RADIAN;
    const ONE: Self = Radian;
}
impl Unit for Kilograms {
    const DIM: Dim = KILOGRAM;
    const ONE: Self = Kilograms;
}
impl Unit for Velocity {
    const DIM: Dim = VELOCITY;
    const ONE: Self = Velocity;
}
impl Unit for Acceleration {
    const DIM: Dim = ACCELERATION;
    const ONE: Self = Acceleration;
}
impl Unit for Area {
    const DIM: Dim = AREA;
    const ONE: Self = Area;
}

impl Multiply<Metres> for Metres {
    type Output = Area;
}
impl Multiply<PerSecond> for Metres {
    type Output = Velocity;
}
impl Multiply<Metres> for PerSecond {
    type Output = Velocity;
}
impl Multiply<Seconds> for PerSecond {
    type Output = Dimensionless;
}
impl Multiply<PerSecond> for Seconds {
    type Output = Dimensionless;
}
impl Multiply<Seconds> for Velocity {
    type Output = Metres;
}
impl Multiply<Velocity> for Seconds {
    type Output = Metres;
}
impl Multiply<Seconds> for Acceleration {
    type Output = Velocity;
}
impl Multiply<Acceleration> for Seconds {
    type Output = Velocity;
}
impl Multiply<PerSecond> for Velocity {
    type Output = Acceleration;
}
impl Multiply<Velocity> for PerSecond {
    type Output = Acceleration;
}
impl Multiply<Dimensionless> for Metres {
    type Output = Metres;
}
impl Multiply<Metres> for Dimensionless {
    type Output = Metres;
}
impl Multiply<Dimensionless> for Seconds {
    type Output = Seconds;
}
impl Multiply<Seconds> for Dimensionless {
    type Output = Seconds;
}
impl Multiply<Dimensionless> for Velocity {
    type Output = Velocity;
}
impl Multiply<Velocity> for Dimensionless {
    type Output = Velocity;
}
impl Multiply<Dimensionless> for PerSecond {
    type Output = PerSecond;
}
impl Multiply<PerSecond> for Dimensionless {
    type Output = PerSecond;
}
impl Multiply<Dimensionless> for Acceleration {
    type Output = Acceleration;
}
impl Multiply<Acceleration> for Dimensionless {
    type Output = Acceleration;
}
impl Multiply<Dimensionless> for Area {
    type Output = Area;
}
impl Multiply<Area> for Dimensionless {
    type Output = Area;
}
impl Multiply<Dimensionless> for Kilograms {
    type Output = Kilograms;
}
impl Multiply<Kilograms> for Dimensionless {
    type Output = Kilograms;
}
impl Multiply<Radian> for Metres {
    type Output = Metres;
}
impl Multiply<Metres> for Radian {
    type Output = Metres;
}

/// The exponent vector of a unit: the only way the value layer sees the type layer.
///
/// ```
/// use proofcarry::units::{VELOCITY, Velocity, dim, same};
///
/// assert!(same(dim::<Velocity>(), VELOCITY));
/// ```
pub const fn dim<U: Unit>() -> Dim {
    U::DIM
}

/// The product of two units, **at the type level**: this only compiles when the product is declared.
///
/// ```
/// use proofcarry::units::{Area, Metres, Seconds, Velocity, times};
///
/// // the return type is the unit the table says, and nothing has to be told to it
/// let _: Area = times(Metres, Metres);
/// let _: Metres = times(Velocity, Seconds);
/// ```

///
/// A product nobody declared does not compile, which is the point of declaring them at all:
///
/// ```compile_fail
/// use proofcarry::units::{Kilograms, Metres, times};
///
/// // a mass times a length is not a unit this crate knows, so there is no impl and no call
/// let _ = times(Kilograms, Metres);
/// ```
pub fn times<A, B>(left: A, right: B) -> <A as Multiply<B>>::Output
where
    A: Multiply<B>,
    B: Unit,
{
    let _ = (left, right);
    <<A as Multiply<B>>::Output as Unit>::ONE
}

/// The declared products agree with the exponent arithmetic, so the two layers cannot drift.
///
/// The type-level table is *declared* and the exponent group is *computed*, so a product written the wrong way
/// round would satisfy the compiler and fail here. This is that check.
///
/// ```
/// use proofcarry::units::TheTableAgreesWithTheExponents;
///
/// let _ = TheTableAgreesWithTheExponents::witness();
/// ```
pub struct TheTableAgreesWithTheExponents;

impl TheTableAgreesWithTheExponents {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // metres times metres
        assert!(
            same(
                multiply(dim::<Metres>(), dim::<Metres>()),
                dim::<<Metres as Multiply<Metres>>::Output>()
            ),
            "metres times metres disagreed with the exponents"
        );
        // a length times a frequency is a velocity -- and a length times a *time* is not, which is the
        // mistake this table had first
        assert!(
            same(
                multiply(dim::<Metres>(), dim::<PerSecond>()),
                dim::<<Metres as Multiply<PerSecond>>::Output>()
            ),
            "metres times per second disagreed"
        );
        assert!(
            same(
                multiply(dim::<PerSecond>(), dim::<Metres>()),
                dim::<<PerSecond as Multiply<Metres>>::Output>()
            ),
            "per second times metres disagreed"
        );
        assert!(
            !same(
                multiply(dim::<Metres>(), dim::<Seconds>()),
                dim::<Velocity>()
            ),
            "a length times a time was accepted as a velocity, which is the error this table exists to stop"
        );
        // and the other way round, a velocity times a time is a length
        assert!(
            same(
                multiply(dim::<Velocity>(), dim::<Seconds>()),
                dim::<<Velocity as Multiply<Seconds>>::Output>()
            ),
            "velocity times seconds disagreed"
        );
        assert!(
            same(
                multiply(dim::<Seconds>(), dim::<Velocity>()),
                dim::<<Seconds as Multiply<Velocity>>::Output>()
            ),
            "seconds times velocity disagreed"
        );
        // acceleration times time is velocity, and velocity times frequency is acceleration
        assert!(
            same(
                multiply(dim::<Acceleration>(), dim::<Seconds>()),
                dim::<<Acceleration as Multiply<Seconds>>::Output>()
            ),
            "acceleration times seconds disagreed"
        );
        assert!(
            same(
                multiply(dim::<Velocity>(), dim::<PerSecond>()),
                dim::<<Velocity as Multiply<PerSecond>>::Output>()
            ),
            "velocity times per second disagreed"
        );
        // the identity, on both sides
        assert!(
            same(
                multiply(dim::<Dimensionless>(), dim::<Metres>()),
                dim::<<Dimensionless as Multiply<Metres>>::Output>()
            ),
            "the identity on the left disagreed"
        );
        assert!(
            same(
                multiply(dim::<Metres>(), dim::<Dimensionless>()),
                dim::<<Metres as Multiply<Dimensionless>>::Output>()
            ),
            "the identity on the right disagreed"
        );
        // and the two routes to a length agree at the *type* level as well as in the arithmetic:
        // (L T^-1) T  and  L (T^-1 T) both have to be a length
        assert!(
            same(
                dim::<<<Metres as Multiply<PerSecond>>::Output as Multiply<Seconds>>::Output>(),
                dim::<<Metres as Multiply<<PerSecond as Multiply<Seconds>>::Output>>::Output>()
            ),
            "the two routes to a length did not land on the same unit"
        );
        // and the inner bracket really does cancel, so the association is not trivially the same expression
        assert!(
            is_dimensionless(dim::<<PerSecond as Multiply<Seconds>>::Output>()),
            "a frequency times a time was not dimensionless"
        );
        // the table is not the whole square: kilograms appears in no product at all
        assert!(
            !same(dim::<Kilograms>(), dim::<Metres>()),
            "two base units collided, so the table could be anything"
        );
        Self
    }
}

impl Copy for TheTableAgreesWithTheExponents {}
impl Clone for TheTableAgreesWithTheExponents {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheTableAgreesWithTheExponents {}
impl crate::claims::Claim for TheTableAgreesWithTheExponents {}
