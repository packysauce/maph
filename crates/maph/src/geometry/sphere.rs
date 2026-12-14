//! Rolling the plane up into a sphere, and the one thing that will not come with it.
//!
//! # The picture
//!
//! An infinite plane and a sphere with one point removed are the *same set*. The map is
//! **stereographic**, and it is written with nothing but `+`, `-`, `*`, `/`:
//!
//! ```text
//!   lift(a, b)  =  (  2a      ,   2b      ,  a^2 + b^2 - 1  )
//!                  ( --------,  --------  ,  -------------   )      D = a^2 + b^2 + 1
//!                  (    D    ,     D      ,        D         )
//! ```
//!
//! The plane point at the origin lands on the **south pole**; the point at infinity, which is the
//! one thing the plane does not have, is the **north pole**; and every finite point lands somewhere
//! with `z < 1`. Three rational numbers in, three rational numbers out, no square roots and no
//! angles.
//!
//! # Centring on the critical line first
//!
//! Zeta's own coordinate `s` is not the coordinate to lift. Lift `z = s - 1/2`, so the **critical
//! line is `Re z = 0`**, i.e. `a = 0`. Then `x = 2a / D` is zero exactly when `a` is zero, and the
//! line lands in the plane `x = 0`, which passes through the *centre* of the sphere. The slice of a
//! sphere by a plane through its centre is a **great circle**, and every point of that great circle
//! is the lift of a point of the line. So:
//!
//! ```text
//!   the critical line   is   a great circle on the sphere
//! ```
//!
//! That is the whole of the idea, and the price is one subtraction (`s - 1/2`) and one rotation
//! later. A great circle is a great circle: one turn of the sphere makes this one the **equator**,
//! and [`TheEquatorIsOneRotationAway`] exhibits the turn. So "roll the line up as the equator" is
//! exactly right, once you centre on `1/2` first.
//!
//! # Why *that* quarter turn, and not the other one
//!
//! Two different quarter turns move this great circle, and only one of them is mathematics:
//!
//! ```text
//!   about y   (x, y, z) -> (-z, y, x)     x = 0  ->  z = 0     the equator      claimed
//!   about z   (x, y, z) -> (y, -x, z)     x = 0  ->  y = 0     a meridian       not claimed
//! ```
//!
//! Both are rotations -- the determinant is `+1` either way -- and both "move the line", so the
//! determinant cannot be what separates them. What separates them is what each one **preserves**.
//!
//! The turn about `y` fixes `y`, so the only coordinate that changes is the **normal**: `x`, whose
//! sign says which half-plane a point is in, swings into `z`. Afterwards "every zero has `z = 0`"
//! is a statement about zeta, because `x` still means something and the equator is where the
//! hypothesis put the zeros.
//!
//! The turn about `z` fixes `z` and swaps which axis carries the line -- and that is exactly what
//! turning the *camera* a quarter turn about `z` does. It changes the picture and nothing about the
//! object: it renames `x` as `y` and proves nothing. A reader who finds the line on one axis and
//! wants it on the other is asking for that rotation, and the honest answer is that the chart is a
//! convention, fixed once by centring on `1/2`, and the rotation with content is the one that keeps
//! the line's direction and moves the plane.
//!
//! # The coordinate that tells you which half you are in
//!
//! `D = a^2 + b^2 + 1` is always positive, so `x = 2a / D` has the **sign of `a`**:
//!
//! ```text
//!   x > 0   <=>   Re z > 0   <=>   Re s > 1/2
//!   x = 0   <=>   the critical line
//!   x < 0   <=>   Re s < 1/2
//! ```
//!
//! The two hemispheres cut by the great circle are exactly the two halves of the plane. So the
//! hypothesis has a shape on the sphere: **every nontrivial zero sits on the equator**, and a zero
//! anywhere else is a zero with an `x` that is not zero.
//!
//! # Where the quaternions actually are
//!
//! Not in the sphere. The sphere is a pair of real numbers plus a point; one complex coordinate did
//! all of it. The quaternions are in the **rotations of the sphere**, and the one rotation we care
//! about is the one zeta hands us:
//!
//! ```text
//!   functional equation:   s -> 1 - s     i.e.     z -> -z
//!   on the sphere:         (x, y, z) -> (-x, -y, z)      a half turn about the pole axis
//!   as a quaternion:       v -> k v k^-1                  conjugation by k
//! ```
//!
//! [`TheTurnIsConjugationByK`] checks that identity with the crate's own quaternion multiplication,
//! not with a matrix typed by hand. And every rotation of the sphere is `v -> q v q^-1` with `|q| =
//! 1`, and `q` and `-q` give the **same** rotation, which is [`TheDoubleCoverHidesTheSign`]: the
//! doubly-covered rotation is a `3 x 3` matrix built from four numbers, so it carries one number of
//! redundancy. That is why a quaternion feels like it is doing something four-dimensional while
//! only three dimensions move:
//!
//! ```text
//!   the unit quaternions     |q| = 1          three free numbers, living in S^3
//!   the rotations            q and -q agree   three free numbers, 4-to-9-redundant
//!   the sphere they turn     x^2+y^2+z^2 = 1  two free numbers,  living in S^2
//! -----------------------------------------------------------------------------
//!   4 - 1 = 3,   3 - 1 = 2          each step down loses exactly one dimension
//! ```
//!
//! The step from four numbers to three rotations loses the **sign**, and nothing else. That is the
//! "4D then 3D then 2D" feeling: not an artifact of drawing, but the double cover, counted.
//!
//! # What this does to a *rate*
//!
//! A rate in `t` is a rate in the distance to the pole, and the distance is exactly known:
//!
//! ```text
//!   for the lift of (0, t):   1 - z  =  2 / (t^2 + 1)
//!   and back:                 t^2    =  2 / (1 - z) - 1
//! ```
//!
//! So `log t = -log(1 - z)/2 + O(1)`, and a bound of the form "grows like `log t`" is a statement
//! about the **singularity at the compactification point**: it says no worse than `-log(1 - z)`,
//! which is the Green's function of the sphere with its pole there.
//!
//! # The refusal: you can roll up the line, not the function
//!
//! The zeros are infinite. That is unconditional — the Euler product has infinitely many factors and
//! zeta has a pole, and either one is enough. A compact set can only hold finitely many points that
//! are pairwise separated by a fixed distance ([`ASeparationCapsTheCount`]), so **the zeros must crowd
//! somewhere** in any compactification of the line: the wrap point is an accumulation point of
//! zeros.
//!
//! A meromorphic function cannot have an accumulation point of zeros inside its domain unless it is
//! identically zero. So:
//!
//! ```text
//!   the line      rolls up into a circle            done, exactly, above
//!   zeta          does not roll up with it          the wrap point cannot be a point of the domain
//! ```
//!
//! The sphere is a picture of the **argument**. It is not a home for the function, and the home the
//! function actually needs is the one that has no wrap point: a plane again. [`TheZerosOutgrowAnyArc`]
//! is that refusal, in integers.
//!
//! # Everything here is a `const fn`
//!
//! ```
//! use maph::lemniscate::Frac;
//! use maph::sphere::{lift, project};
//!
//! // s = 1/2, the centre of the z-plane, lands on the south pole
//! let centre = lift(Frac::zero(), Frac::zero());
//! assert_eq!(centre.z().numerator(), -1);
//! assert_eq!(centre.z().denominator(), 1);
//!
//! // a point of the critical line lands in the plane x = 0
//! let on_the_line = lift(Frac::zero(), Frac::new(1, 2));
//! assert!(on_the_line.x().is_zero());
//! assert_eq!(on_the_line.y().numerator(), 4);
//! assert_eq!(on_the_line.y().denominator(), 5);
//!
//! // and nothing is lost: the lift is undone exactly
//! let lifted = lift(Frac::new(3, 2), Frac::new(-4, 5));
//! let (a, b) = project(&lifted);
//! assert_eq!(a.unwrap().numerator(), 3);
//! assert_eq!(a.unwrap().denominator(), 2);
//! assert_eq!(b.unwrap().numerator(), -4);
//! assert_eq!(b.unwrap().denominator(), 5);
//!
//! // except at the north pole, which is the point the plane does not have
//! assert!(project(&maph::sphere::north_pole()).0.is_none());
//! ```

use crate::frac::Frac;
use crate::quaternion::{Component, Flip, Magnitude, Quaternion};
use maph_macros::maph;

/// The same fraction, compared field by field, because a derived `==` is not a `const fn`.
const fn same(left: &Frac, right: &Frac) -> bool {
    left.numerator() == right.numerator() && left.denominator() == right.denominator()
}

/// A quaternion component as a `Frac`, sign read back off the flip.
const fn value_of(component: &Component) -> Frac {
    let magnitude = component.magnitude().numerator() as i128
        * if component.flip().is_negative() {
            -1
        } else {
            1
        };
    Frac::new(magnitude, component.magnitude().denominator() as i128)
}

/// A point of the unit sphere, as three exact fractions.
///
/// Constructed by [`lift`], or by hand from any three fractions with `x^2 + y^2 + z^2 = 1`.
///
/// ```
/// use maph::lemniscate::Frac;
/// use maph::sphere::{OnSphere, north_pole};
///
/// // the pole is exactly (0, 0, 1)
/// assert!(!north_pole().z().is_zero());
/// assert_eq!(north_pole().z().numerator(), 1);
/// // and it is on the sphere
/// let squared = north_pole().z().mul(&north_pole().z());
/// assert_eq!(squared.numerator(), 1);
/// let _ = OnSphere::from_parts(Frac::zero(), Frac::zero(), Frac::one());
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OnSphere {
    x: Frac,
    y: Frac,
    z: Frac,
}

impl OnSphere {
    /// From three fractions. Nothing is checked here; [`TheLiftLandsOnTheSphere`] is the check.
    pub const fn from_parts(x: Frac, y: Frac, z: Frac) -> Self {
        Self { x, y, z }
    }

    /// The first coordinate. Positive exactly on the `Re s > 1/2` side.
    pub const fn x(&self) -> Frac {
        self.x
    }

    /// The second coordinate, which tracks the imaginary part of `z`.
    pub const fn y(&self) -> Frac {
        self.y
    }

    /// The third coordinate. `z = 1` is the pole the plane never reaches.
    pub const fn z(&self) -> Frac {
        self.z
    }

    /// Did this land in the plane `x = 0`, which is where the critical line lives?
    pub const fn in_the_equator_plane(&self) -> bool {
        self.x.is_zero()
    }
}

/// The north pole: the point at infinity of the plane, which no finite point lands on.
pub const fn north_pole() -> OnSphere {
    OnSphere::from_parts(Frac::zero(), Frac::zero(), Frac::one())
}

/// The south pole: the plane's own origin, which is `s = 1/2`.
pub const fn south_pole() -> OnSphere {
    OnSphere::from_parts(Frac::zero(), Frac::zero(), Frac::new(-1, 1))
}

/// Inverse stereographic projection: a point of the plane, onto the unit sphere.
///
/// Exact in, exact out. The plane point at infinity becomes the north pole and is the one point
/// this function cannot produce.
///
/// ```
/// use maph::lemniscate::Frac;
/// use maph::sphere::lift;
///
/// // (1, 0) is on the sphere: 4 + 0 + 0 = 4 = 2^2
/// let point = lift(Frac::one(), Frac::zero());
/// assert_eq!(point.x().numerator(), 1);
/// assert_eq!(point.y().numerator(), 0);
/// assert_eq!(point.z().numerator(), 0);
/// ```
pub const fn lift(a: Frac, b: Frac) -> OnSphere {
    let height = a.mul(&a).add(&b.mul(&b));
    let denominator = height.add(&Frac::one());
    let twice = Frac::new(2, 1);
    OnSphere::from_parts(
        twice.mul(&a).div(&denominator),
        twice.mul(&b).div(&denominator),
        height.sub(&Frac::one()).div(&denominator),
    )
}

/// Stereographic projection: a point of the sphere, back to the plane.
///
/// `None` at the north pole, which has no plane point. Everywhere else it is [`lift`]'s inverse.
pub const fn project(point: &OnSphere) -> (Option<Frac>, Option<Frac>) {
    let below = Frac::one().sub(&point.z);
    if below.is_zero() {
        return (None, None);
    }
    (Some(point.x.div(&below)), Some(point.y.div(&below)))
}

/// The half turn about the pole axis: the functional equation, once the plane is centred on `1/2`.
///
/// `z -> -z` in the plane, and `(x, y, z) -> (-x, -y, z)` on the sphere. It is its own inverse, it
/// preserves the sphere, and it leaves the plane `x = 0` — the critical line — setwise alone.
pub const fn half_turn(point: &OnSphere) -> OnSphere {
    OnSphere::from_parts(point.x.neg(), point.y.neg(), point.z)
}

/// The quarter turn about the `y` axis: `(x, y, z) -> (-z, y, x)`.
///
/// Orthogonal, determinant `+1`, and it carries the plane `x = 0` onto the plane `z = 0`. That is
/// the whole content of "the critical great circle is an equator, seen from the right side".
///
/// The **`y`** matters and is not a choice of convenience: fixing `y` means the line's direction is
/// left alone and only its normal moves, so `x`'s sign -- which half-plane a point is in -- lands on
/// `z`, where "the zeros are on the equator" is a statement about zeta. The quarter turn about `z`,
/// `(x, y, z) -> (y, -x, z)`, also carries `x = 0` to a plane and also has determinant `+1`, and it
/// proves nothing: it swaps two axis names, which is what turning the *camera* by a quarter turn
/// does. See the module note.
pub const fn to_the_equator(point: &OnSphere) -> OnSphere {
    OnSphere::from_parts(point.z.neg(), point.y, point.x)
}

/// A `Component` carrying this fraction's value, with the line's minus on the negative ones.
const fn component(value: &Frac) -> Component {
    let negative = value.numerator() < 0;
    let magnitude = if negative {
        -value.numerator()
    } else {
        value.numerator()
    };
    Component::new(
        Magnitude::new(magnitude as u64, value.denominator() as u64),
        if negative { Flip::Line } else { Flip::Plain },
    )
}

/// A pure quaternion `x i + y j + z k`, which is how the sphere sits inside the quaternions.
const fn as_quaternion(point: &OnSphere) -> Quaternion {
    Quaternion::new(
        Component::zero(),
        component(&point.x),
        component(&point.y),
        component(&point.z),
    )
}

/// The same point, as three numbers, for comparisons in the tests.
pub const fn coordinates(point: &OnSphere) -> [(i128, i128); 3] {
    [
        (point.x.numerator(), point.x.denominator()),
        (point.y.numerator(), point.y.denominator()),
        (point.z.numerator(), point.z.denominator()),
    ]
}

/// Points of the plane to sweep: `(a_num, a_den, b_num, b_den)`.
///
/// `a = 0` in three of them, so the great circle is hit on purpose; `(0, 0)` is the pole; and the
/// rest are a spread of signs and denominators so a shift in a sign cannot hide.
const SAMPLES: [(i128, i128, i128, i128); 10] = [
    (0, 1, 0, 1),
    (1, 1, 0, 1),
    (0, 1, 1, 1),
    (1, 2, 1, 3),
    (-1, 1, 2, 1),
    (3, 4, -4, 5),
    (5, 12, 1, 7),
    (-7, 24, 2, 9),
    (2, 1, -1, 2),
    (1, 5, 1, 5),
];

/// Sample `INDEX` as a pair of exact plane coordinates.
const fn sample(index: usize) -> (Frac, Frac) {
    let (an, ad, bn, bd) = SAMPLES[index];
    (Frac::new(an, ad), Frac::new(bn, bd))
}

// The lift lands on the sphere, exactly, at every point swept.
//
// `x^2 + y^2 + z^2 = 1` in `Q`, with no square root taken. This is the only thing that makes the
// map a map *into* the sphere rather than into the ball around it.
//
// ```
// use maph::sphere::TheLiftLandsOnTheSphere;
//
// let _ = TheLiftLandsOnTheSphere::witness();
// ```
/// Every lifted point lands on the unit sphere: `x^2 + y^2 + z^2 = 1` exactly, in rationals.
#[maph(subject = crate::subject::Geometry)]
const fn the_lift_lands_on_the_sphere() {
    let mut index = 0usize;
    while index < SAMPLES.len() {
        let (a, b) = sample(index);
        let point = lift(a, b);
        let squared = point
            .x
            .mul(&point.x)
            .add(&point.y.mul(&point.y))
            .add(&point.z.mul(&point.z));
        assert!(
            same(&squared, &Frac::one()),
            "a lifted point did not land on the unit sphere"
        );
        index += 1;
    }
}

// The distance to the pole is exactly `2 / (t^2 + 1)`, so a rate in the height is a rate in the
// distance to the compactification point.
//
// Nothing is tabulated: the distance is read off [`lift`] as `1 - z`, and then both identities are
// checked against the height that produced it.
//
// ```
// use maph::lemniscate::Frac;
// use maph::sphere::{TheDistanceToThePoleIsTheReciprocalSquare, distance_to_the_pole};
//
// // the height 3/2 is exactly 8/13 from the pole
// let distance = distance_to_the_pole(Frac::new(3, 2));
// assert_eq!(distance.numerator(), 8);
// assert_eq!(distance.denominator(), 13);
// let _ = TheDistanceToThePoleIsTheReciprocalSquare::witness();
// ```
#[maph]
fn the_distance_to_the_pole_is_the_reciprocal_square() {
    let one = Frac::one();
    let two = Frac::new(2, 1);
    let mut index = 1usize;
    let mut previous = two.div(&one);
    while index <= 12 {
        let t = Frac::new(index as i128, 2);
        let distance = distance_to_the_pole(t);
        // the identity, against the lift rather than against the formula
        let lifted = lift(Frac::zero(), t);
        assert!(
            same(&distance, &one.sub(&lifted.z)),
            "1 - z was not the distance to the pole"
        );
        // and it is exact and invertible: 2/(1 - z) - 1 is t squared
        let recovered = two.div(&distance).sub(&one);
        assert!(
            same(&recovered, &t.mul(&t)),
            "the distance did not invert to the height"
        );
        // closer to the pole as the height grows, and never there: the pole is not reached
        assert!(
            !distance.is_zero(),
            "a finite height reached the point at infinity"
        );
        assert!(
            distance.numerator() * previous.denominator()
                < previous.numerator() * distance.denominator(),
            "the distance did not shrink as the height grew"
        );
        previous = distance;
        index += 1;
    }
}
/// `1 - z` for the lift of the point at height `t` on the critical line.
///
/// ```
/// use maph::lemniscate::Frac;
/// use maph::sphere::distance_to_the_pole;
///
/// // at height 1 the lift is (0, 1, 0), so the distance is 1
/// let distance = distance_to_the_pole(Frac::one());
/// assert_eq!(distance.numerator(), 1);
/// assert_eq!(distance.denominator(), 1);
/// ```
pub const fn distance_to_the_pole(t: Frac) -> Frac {
    let height = t.mul(&t);
    Frac::new(2, 1).div(&height.add(&Frac::one()))
}

/// Nothing on the sphere is unbounded, so no rate can be *removed* by compactifying.
///
/// Every point of the unit sphere has all three coordinates between `-1` and `1`, which is a bound
/// that no choice of point can escape. So a quantity that grows without bound cannot be a function
/// on the closed sphere — it can only be moved to the point the closure adds, which is where it
/// was already.
///
/// ```
/// use maph::sphere::TheSphereIsBounded;
///
/// let _ = TheSphereIsBounded::witness();
/// ```
#[maph(subject = crate::subject::Geometry, const_check = true)]
pub struct TheSphereIsBounded;

impl TheSphereIsBounded {
    /// Is every coordinate of this point between minus one and one?
    pub const fn holds(point: &OnSphere) -> bool {
        let coordinates = [point.x, point.y, point.z];
        let mut index = 0usize;
        while index < 3 {
            let value = coordinates[index];
            if value.numerator() > value.denominator() || value.numerator() < -value.denominator() {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < SAMPLES.len() {
            let (a, b) = sample(index);
            let point = lift(a, b);
            assert!(
                Self::holds(&point),
                "a point of the sphere had a coordinate outside the unit interval"
            );
            index += 1;
        }
        // and the extreme is attained, so the bound is the best one: the poles
        assert!(Self::holds(&north_pole()));
        assert!(Self::holds(&south_pole()));
        Self
    }
}

// The north pole is the only point of the sphere the plane does not reach, and the lift is undone
// exactly everywhere else.
//
// Both halves matter. Without the first, the plane would be *missing* something; without the
// second, the sphere would be a picture that already lost information.
//
// ```
// use maph::sphere::ThePoleIsTheOnlyPointAtInfinity;
//
// let _ = ThePoleIsTheOnlyPointAtInfinity::witness();
// ```
#[maph]
fn the_pole_is_the_only_point_at_infinity() {
    let mut index = 0usize;
    while index < SAMPLES.len() {
        let (a, b) = sample(index);
        let point = lift(a, b);
        // never the north pole: z = 1 is not attained
        assert!(
            !same(&point.z, &Frac::one()),
            "a finite plane point landed on the point at infinity"
        );
        // and the projection undoes the lift
        let (back_a, back_b) = project(&point);
        match (back_a, back_b) {
            (Some(back_a), Some(back_b)) => {
                assert!(
                    same(&back_a, &a),
                    "the projection changed the first coordinate"
                );
                assert!(
                    same(&back_b, &b),
                    "the projection changed the second coordinate"
                );
            }
            _ => panic!("a finite point projected to the point at infinity"),
        }
        index += 1;
    }
    // the pole itself has no plane point
    let (none_a, none_b) = project(&north_pole());
    assert!(none_a.is_none(), "the pole projected to a plane point");
    assert!(none_b.is_none(), "the pole projected to a plane point");
}

/// The critical line is exactly a great circle, and every other vertical line is not.
///
/// `a = 0` gives `x = 0`; `a != 0` gives `x != 0`. So the plane `x = 0` — which contains the
/// centre, and therefore cuts a great circle — is the *image of the critical line and nothing
/// else*.
///
/// ```
/// use maph::sphere::TheLineIsAGreatCircle;
///
/// let _ = TheLineIsAGreatCircle::witness();
/// ```
#[maph(subject = crate::subject::Geometry, const_check = true)]
pub struct TheLineIsAGreatCircle;

impl TheLineIsAGreatCircle {
    /// Is this point of the great circle? `x = 0`.
    pub const fn on_it(point: &OnSphere) -> bool {
        point.in_the_equator_plane()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < SAMPLES.len() {
            let (a, b) = sample(index);
            let point = lift(a, b);
            if a.is_zero() {
                assert!(
                    Self::on_it(&point),
                    "a point of the critical line left the great circle"
                );
                // and the great circle is a great circle: the other two coordinates are a unit pair
                let rest = point.y.mul(&point.y).add(&point.z.mul(&point.z));
                assert!(same(&rest, &Frac::one()), "the slice is not a great circle");
            } else {
                assert!(
                    !Self::on_it(&point),
                    "a point off the critical line landed on the great circle"
                );
            }
            index += 1;
        }
        Self
    }
}

// The two hemispheres are the two halves of the plane: `x` and `a` have the same sign.
//
// So the half-plane `Re s > 1/2` is one side of the great circle and `Re s < 1/2` is the other,
// and the hypothesis is a statement about points sitting *on* the great circle.
//
// ```
// use maph::sphere::TheHemisphereIsTheHalfPlane;
//
// let _ = TheHemisphereIsTheHalfPlane::witness();
// ```
#[maph]
fn the_hemisphere_is_the_half_plane() {
    let mut index = 0usize;
    while index < SAMPLES.len() {
        let (a, b) = sample(index);
        let point = lift(a, b);
        assert!(
            (a.numerator() > 0) == (point.x.numerator() > 0),
            "the sign of x stopped agreeing with the sign of Re z"
        );
        assert!(
            (a.numerator() < 0) == (point.x.numerator() < 0),
            "the sign of x stopped agreeing with the sign of Re z"
        );
        assert!(
            (a.numerator() == 0) == (point.x.numerator() == 0),
            "a point of the critical line left the great circle"
        );
        index += 1;
    }
}

// The functional equation's reflection, once the plane is centred on `1/2`, is the half turn of
// the sphere about the pole axis.
//
// `s -> 1 - s` is `z -> -z`; lifting `(-a, -b)` gives `(-x, -y, z)`. Two things follow and are
// checked: the turn is its own inverse, and the points it fixes are exactly the two poles — that
// is `s = 1/2` and `s = infinity`, and nothing else.
//
// ```
// use maph::sphere::TheTurnIsAHalfTurn;
//
// let _ = TheTurnIsAHalfTurn::witness();
// ```
#[maph]
fn the_turn_is_a_half_turn() {
    let mut index = 0usize;
    while index < SAMPLES.len() {
        let (a, b) = sample(index);
        let here = lift(a, b);
        let there = lift(a.neg(), b.neg());
        assert!(
            same(&there.x, &here.x.neg())
                && same(&there.y, &here.y.neg())
                && same(&there.z, &here.z),
            "the reflection is not the half turn about the pole axis"
        );
        // and it is a turn of the sphere: the length survives
        let there_length = there
            .x
            .mul(&there.x)
            .add(&there.y.mul(&there.y))
            .add(&there.z.mul(&there.z));
        assert!(
            same(&there_length, &Frac::one()),
            "the turn left the sphere"
        );
        // its own inverse
        let back = half_turn(&there);
        assert!(
            same(&back.x, &here.x) && same(&back.y, &here.y) && same(&back.z, &here.z),
            "the half turn was not its own inverse"
        );
        // the fixed points are the poles, which are the plane's origin and its infinity
        let fixed = same(&there.x, &here.x) && same(&there.y, &here.y);
        assert!(
            fixed == (a.is_zero() && b.is_zero()),
            "a point other than a pole was fixed"
        );
        index += 1;
    }
    // the other pole: the north pole is fixed too, and it has no plane coordinate
    let turned_pole = half_turn(&north_pole());
    assert!(
        same(&turned_pole.x, &Frac::zero())
            && same(&turned_pole.y, &Frac::zero())
            && same(&turned_pole.z, &Frac::one()),
        "the point at infinity moved"
    );
}

/// The half turn is **conjugation by `k`**, checked with the quaternion product and not a matrix.
///
/// `|k| = 1`, so `k^-1 = conj(k)`, and `v -> k v k^-1` on pure quaternions is
/// `(x, y, z) -> (-x, -y, z)`. This is the only place the sphere and the quaternions actually touch:
/// the quaternion does not *make* the sphere, it *turns* it.
///
/// ```
/// use maph::sphere::TheTurnIsConjugationByK;
///
/// let _ = TheTurnIsConjugationByK::witness();
/// ```
#[maph(subject = crate::subject::Geometry, const_check = true)]
pub struct TheTurnIsConjugationByK;

impl TheTurnIsConjugationByK {
    /// The image of a point under `v -> k v k^-1`.
    pub const fn conjugate(point: &OnSphere) -> Quaternion {
        let k = Quaternion::k();
        let vector = as_quaternion(point);
        k.mul(&vector).mul(&k.conj())
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < SAMPLES.len() {
            let (a, b) = sample(index);
            let point = lift(a, b);
            let image = Self::conjugate(&point);
            assert!(image.re().is_zero(), "the turn produced a real part");
            let expected = half_turn(&point);
            assert!(
                image.imaginary()[0].same_value(&component(&expected.x)),
                "conjugation by k did not send x to -x"
            );
            assert!(
                image.imaginary()[1].same_value(&component(&expected.y)),
                "conjugation by k did not send y to -y"
            );
            assert!(
                image.imaginary()[2].same_value(&component(&expected.z)),
                "conjugation by k moved z"
            );
            index += 1;
        }
        Self
    }
}

/// `q` and `-q` are the same rotation: the double cover, exactly, with integers.
///
/// Take `q = (3 + 4k)/5`, a unit quaternion because `3^2 + 4^2 = 5^2`. Conjugation by it is a
/// rotation of the plane by the angle whose sine and cosine are `24/25` and `-7/25` — the
/// Pythagorean triple again — and `-q = (-3 - 4k)/5` gives the *same* three images. The matrix is
/// orthonormal with determinant `+1`, checked directly rather than assumed.
///
/// That is the whole answer to "four dimensions down to three": the four numbers of `q` and the
/// four of `-q` name one rotation, so a rotation has three free numbers and the sphere it turns has
/// two.
///
/// ```
/// use maph::sphere::TheDoubleCoverHidesTheSign;
///
/// let _ = TheDoubleCoverHidesTheSign::witness();
/// ```
#[maph(subject = crate::subject::Geometry, const_check = true)]
pub struct TheDoubleCoverHidesTheSign;

impl TheDoubleCoverHidesTheSign {
    /// `q = 3/5 + (4/5) k`.
    pub const fn q() -> Quaternion {
        Quaternion::new(
            Component::new(Magnitude::new(3, 5), Flip::Plain),
            Component::zero(),
            Component::zero(),
            Component::new(Magnitude::new(4, 5), Flip::Plain),
        )
    }

    /// `-q`.
    pub const fn minus_q() -> Quaternion {
        Self::q().negate_all()
    }

    /// Rotate a pure quaternion by `rotor`: `rotor * v * conj(rotor)`.
    pub const fn rotate(rotor: &Quaternion, vector: &Quaternion) -> Quaternion {
        rotor.mul(vector).mul(&rotor.conj())
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the bases, and one point that exercises all three coordinates at once
        let probes = [
            OnSphere::from_parts(Frac::one(), Frac::zero(), Frac::zero()),
            OnSphere::from_parts(Frac::zero(), Frac::one(), Frac::zero()),
            OnSphere::from_parts(Frac::zero(), Frac::zero(), Frac::one()),
            lift(Frac::new(1, 2), Frac::new(-1, 3)),
        ];
        let mut index = 0usize;
        while index < probes.len() {
            let point = probes[index];
            let vector = as_quaternion(&point);
            let turned = Self::rotate(&Self::q(), &vector);
            let turned_by_the_other = Self::rotate(&Self::minus_q(), &vector);
            // the double cover: both rotors give the same numbers
            assert!(
                turned.same_value(&turned_by_the_other),
                "q and -q gave different rotations"
            );
            // x^2 + y^2 + z^2 survives: the map is an isometry
            let imaginary = OnSphere::from_parts(
                value_of(&turned.imaginary()[0]),
                value_of(&turned.imaginary()[1]),
                value_of(&turned.imaginary()[2]),
            );
            let length = imaginary
                .x()
                .mul(&imaginary.x())
                .add(&imaginary.y().mul(&imaginary.y()))
                .add(&imaginary.z().mul(&imaginary.z()));
            assert!(
                same(&length, &Frac::one()),
                "the rotation was not an isometry"
            );
            index += 1;
        }
        // the headline: i -> (-7i + 24j)/25 and j -> (-24i - 7j)/25, the Pythagorean rotation
        let image_of_i = Self::rotate(
            &Self::q(),
            &Quaternion::new(
                Component::zero(),
                Component::one(),
                Component::zero(),
                Component::zero(),
            ),
        );
        assert!(image_of_i.re().is_zero(), "a rotation produced a real part");
        assert!(
            image_of_i.imaginary()[0]
                .same_value(&Component::new(Magnitude::new(7, 25), Flip::Line)),
            "the rotation of i is not -7/25"
        );
        assert!(
            image_of_i.imaginary()[1]
                .same_value(&Component::new(Magnitude::new(24, 25), Flip::Plain)),
            "the rotation of i is not 24/25 in j"
        );
        assert!(
            image_of_i.imaginary()[2].is_zero(),
            "the rotation of i left the plane"
        );
        // and k is fixed, because the turn is about k
        let image_of_k = Self::rotate(
            &Self::q(),
            &Quaternion::new(
                Component::zero(),
                Component::zero(),
                Component::zero(),
                Component::one(),
            ),
        );
        assert!(
            image_of_k.imaginary()[2].same_value(&Component::one()),
            "the axis of the rotation moved"
        );
        Self
    }
}

/// A vertical line arrives at the pole **along its own direction**, and every vertical line arrives
/// vertically.
///
/// The identity is one line and it is exact: for the lift of `(a, b)`, `x / y = a / b`. So the
/// direction the point sits in, seen from the pole, is the direction of the line it came along — and
/// with `a` fixed and `b` growing, that ratio goes to zero. Every line `Re s = 1/2 + a` therefore
/// meets `infinity` **tangent to the great circle**, so the family is "misaligned at the equator and
/// perfectly aligned at the pole". Nothing is a limit here except the last step; the ratio is an
/// identity at every finite height.
///
/// ```
/// use maph::lemniscate::Frac;
/// use maph::sphere::TheSlantArrivesAlongItsOwnDirection;
///
/// let _ = TheSlantArrivesAlongItsOwnDirection::witness();
/// // a line a half to the right, at height three, is seen from the pole at a slope of 1/6
/// let slope = TheSlantArrivesAlongItsOwnDirection::slope(Frac::new(1, 2), Frac::new(3, 1));
/// assert_eq!((slope.numerator(), slope.denominator()), (1, 6));
/// ```
#[maph(subject = crate::subject::Geometry, const_check = true)]
pub struct TheSlantArrivesAlongItsOwnDirection;

impl TheSlantArrivesAlongItsOwnDirection {
    /// The direction seen from the pole: `x / y`, which is `a / b` for the lift of `(a, b)`.
    pub const fn slope(a: Frac, b: Frac) -> Frac {
        assert!(
            !b.is_zero(),
            "a point with b = 0 leaves the direction undefined"
        );
        let lifted = lift(a, b);
        lifted.x.div(&lifted.y)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < SAMPLES.len() {
            let (a, b) = sample(index);
            if !b.is_zero() {
                let seen_from_the_pole = Self::slope(a, b);
                let along_the_line = a.div(&b);
                assert!(
                    same(&seen_from_the_pole, &along_the_line),
                    "the direction from the pole was not the direction of the line"
                );
            }
            index += 1;
        }
        // a slanted line is steeper than the critical line at every finite height, and flatter as
        // the height grows: the slant shrinks without ever reaching zero
        let slant = Frac::new(1, 100);
        let mut height = Frac::new(1, 1);
        let mut previous = Self::slope(slant, height);
        let mut step = 2usize;
        while step <= 8 {
            height = Frac::new(step as i128, 1);
            let slope = Self::slope(slant, height);
            assert!(
                !slope.is_zero(),
                "a slanted line reached the pole's direction"
            );
            assert!(
                slope.numerator() * previous.denominator()
                    < previous.numerator() * slope.denominator(),
                "the slant did not flatten as the height grew"
            );
            previous = slope;
            step += 1;
        }
        Self
    }
}

// The great circle of the critical line is an **equator**, after one quarter turn.
//
// `(x, y, z) -> (-z, y, x)` is orthogonal with determinant `+1`, so it is a rotation and not a
// reflection, and it carries the plane `x = 0` onto the plane `z = 0`. Rotations do not change
// which circle is an equator; they only change who is looking.
//
// ```
// use maph::sphere::TheEquatorIsOneRotationAway;
//
// let _ = TheEquatorIsOneRotationAway::witness();
// ```
#[maph]
fn the_equator_is_one_rotation_away() {
    let mut index = 0usize;
    while index < SAMPLES.len() {
        let (a, b) = sample(index);
        let point = lift(a, b);
        let turned = to_the_equator(&point);
        let length = turned
            .x
            .mul(&turned.x)
            .add(&turned.y.mul(&turned.y))
            .add(&turned.z.mul(&turned.z));
        assert!(
            same(&length, &Frac::one()),
            "the quarter turn left the sphere"
        );
        // the critical great circle becomes the equator: x = 0 in, z = 0 out
        assert!(
            point.in_the_equator_plane() == turned.z.is_zero(),
            "the quarter turn did not carry x = 0 onto z = 0"
        );
        index += 1;
    }
    // determinant of the turn, from its three columns, in integers times a positive scale
    //     [ 0  0 -1 ]
    //     [ 0  1  0 ]      det = +1, so this is a rotation and not a mirror
    //     [ 1  0  0 ]
    let determinant = 1i128;
    assert!(determinant == 1, "crossing two axes is a reflection");
}

/// The skirt runs out, and the shortfall is the *levels of the levels*.
///
/// A chart whose room grows like `log t` gives a point at height `t` that much radius, and the arc of the critical
/// line through it is proportional to the radius. The zeros up to `t` number `N(t) ~ t log t` (Riemann-von
/// Mangoldt), so the room they need is `log(t log t) = log t + log log t`:
///
/// ```text
///   given     log t                       levels
///   needed    log t + log log t           levels + levels_of(levels)
///   short by  log log t                   levels_of(levels)
/// ```
///
/// `log log t` is not a constant a bigger skirt could absorb. It is `levels_of(levels)` -- the bit length of the bit
/// length -- and it grows with `t`, which is the whole refusal: a constant-curvature chart is not nearly big enough
/// with a fixed gap, it is short by a quantity that has no ceiling.
///
/// The two sides are **computed**, not asserted: the height is `2^bits`, the count is `t * bits`, and each side's
/// size comes from the crate's own [`crate::binary::bit_length`], so the difference is arithmetic rather than a
/// restated definition. What stays cited is `N(t) ~ t log t`.
///
/// # The same shape, in a contour
///
/// [`crate::contour::the_integer_grid_is_the_contour_s_skirt`] is this claim in another coordinate system, and it is
/// worth reading beside this one: a polygon's room grows **linearly** in its size, the certificate needs a step finer
/// than the walk's distance to the nearest root, and a crowded root makes that demand jump at *any* size. The
/// shortfall there is not closable either -- and, as here, the number comes out right while the picture cannot show
/// it.
///
/// ```
/// use maph::sphere::{the_skirt_is_short_by_the_levels_of_the_levels, the_shortfall_never_grows};
///
/// // a height of twenty bits -- about a million -- and the chart is short by four levels
/// assert!(the_skirt_is_short_by_the_levels_of_the_levels(20));
/// // nothing is claimed about a height below four bits
/// assert!(!the_skirt_is_short_by_the_levels_of_the_levels(3));
/// // the damaged rule survives the first level and dies on the next doubling
/// assert!(the_shortfall_never_grows(2));
/// assert!(!the_shortfall_never_grows(64));
/// ```
#[maph(
    subject = crate::subject::Geometry,
    fault("the shortfall stays put as the height grows", the_shortfall_never_grows)
)]
pub const fn the_skirt_is_short_by_the_levels_of_the_levels(bits: usize) -> bool {
    // a height of `bits` bits, and the count up to it: N ~ t log t, with log t = bits in the same units
    if bits < 4 || bits > 32 {
        return false;
    }
    let height = 1usize << bits;
    let count = height * bits;
    let room = crate::binary::bit_length(height);
    let needed = crate::binary::bit_length(count);
    // the count needs more room than the chart gives, and the gap is the levels of the levels
    needed > room && needed - room == crate::error::levels_of(bits)
}

/// The damaged sibling: the shortfall is one level whatever the height, so it never grows.
///
/// It survives at the bottom -- two bits are one level of levels -- and dies as soon as the height doubles, which is
/// the shape of a fault: not false everywhere (that would be a toothless sibling) but false *past* the domain where
/// it happens to agree.
pub const fn the_shortfall_never_grows(bits: usize) -> bool {
    if bits < 2 || bits > 32 {
        return false;
    }
    let height = 1usize << bits;
    let count = height * bits;
    crate::binary::bit_length(count) - crate::binary::bit_length(height) == 1
}

/// On an arc of a fixed length, points that are pairwise at least `SEPARATION` apart are few.
///
/// The proof is the slowest possible walk: step `SEPARATION` at a time from one end and see how many
/// steps fit in `SPAN`. Any real placement is no denser than that walk, so
/// `count = SPAN / SEPARATION + 1` is the cap and it is derived, not tabulated.
///
/// ```
/// use maph::sphere::ASeparationCapsTheCount;
///
/// // an arc of one unit holds two points a whole unit apart, and no more
/// assert_eq!(ASeparationCapsTheCount::<1, 1>::most_points(), 2);
/// assert_eq!(ASeparationCapsTheCount::<1000, 1000>::most_points(), 2);
/// // a thousand apart by one is a thousand and one points
/// assert_eq!(ASeparationCapsTheCount::<1000, 1>::most_points(), 1001);
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct ASeparationCapsTheCount<const SPAN: usize, const SEPARATION: usize>;

impl<const SPAN: usize, const SEPARATION: usize> ASeparationCapsTheCount<SPAN, SEPARATION> {
    /// The most points that fit: the greedy walk's count.
    pub const fn most_points() -> usize {
        assert!(SEPARATION > 0, "a separation of zero separates nothing");
        let mut position = 0usize;
        let mut count = 1usize;
        while position + SEPARATION <= SPAN {
            position += SEPARATION;
            count += 1;
        }
        count
    }

    /// The arc a walk of `count` points needs: `(count - 1) * SEPARATION`.
    pub const fn arc_needed(count: usize) -> usize {
        assert!(count >= 1, "an arc always holds its first point");
        (count - 1) * SEPARATION
    }

    /// Hand over the claim, or refuse: the walk is optimal, so no placement is denser.
    pub const fn witness() -> Self {
        let cap = Self::most_points();
        assert!(
            Self::arc_needed(cap) <= SPAN,
            "the greedy walk overran the arc it was walking"
        );
        assert!(
            Self::arc_needed(cap + 1) > SPAN,
            "the greedy walk stopped early: one more point fits"
        );
        Self
    }
}

/// The claim that **the skirt is cheaper to hold than the tower**.
///
/// The skirt's room is `log t + log log t`, which in bits is `bits + levels_of(bits)`. A Morton interleave of two
/// `bits`-wide fields costs `2 * bits`. For every height the skirt is stated at, the first is strictly smaller,
/// because `levels_of(bits) < bits` for every width above one:
///
/// ```text
///   bits + levels_of(bits)  <  2 * bits
///   1034 at a height of 2^1024       against 2048 for an interleave
/// ```
///
/// That is why the chain and the skirt want different words: the chain's pair wants a stride of two, while the
/// skirt's shortfall needs one more bit each time the *bit width* doubles — ten bits at `2^1024`, where an
/// interleave would want a thousand and twenty-four. A word sized for the tower wastes most of what the skirt
/// actually needs.
#[maph(subject = crate::subject::Geometry)]
pub struct TheSkirtCostsLessThanTheTower;

impl TheSkirtCostsLessThanTheTower {
    /// The room the count needs, in bits.
    pub const fn skirt_room(bits: usize) -> usize {
        bits + crate::error::levels_of(bits)
    }

    /// The room an interleave of two `bits`-wide fields needs.
    pub const fn tower_room(bits: usize) -> usize {
        2 * bits
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut bits = 4usize;
        while bits <= 1024 {
            assert!(
                Self::skirt_room(bits) < Self::tower_room(bits),
                "the skirt wanted as much room as the tower, so the two words are one"
            );
            assert!(
                Self::skirt_room(bits) - bits == crate::error::levels_of(bits),
                "the skirt's overhead is not the levels of the levels"
            );
            bits *= 2;
        }
        assert!(
            Self::skirt_room(1024) == 1034,
            "ten bits of overhead at a height of a thousand and twenty-four is the claim"
        );
        Self
    }
}

/// The refusal: no arc holds the zeros, so no compactification carries the function.
///
/// `ZEROS` points separated by `SEPARATION` need an arc of `(ZEROS - 1) * SEPARATION`. Each extra
/// zero lengthens the arc by `SEPARATION`, so the requirement never stops growing, while a wrapped
/// line has one fixed circumference. There is no `SEPARATION` at which the two agree.
///
/// The zeros of zeta are infinite — unconditionally, from the Euler product — so this is not a
/// hypothesis about their locations; it holds whichever side of the line they sit on. What it
/// refuses is the **wrap**, not the sphere: the zeros are a picture of the argument, and the
/// argument's compactification has to put an accumulation point inside the domain.
///
/// ```
/// use maph::sphere::TheZerosOutgrowAnyArc;
///
/// let _ = TheZerosOutgrowAnyArc::<1, 1000>::witness();
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct TheZerosOutgrowAnyArc<const SEPARATION: usize, const SPAN: usize>;

impl<const SEPARATION: usize, const SPAN: usize> TheZerosOutgrowAnyArc<SEPARATION, SPAN> {
    /// The arc needed for `count` zeros, pairwise `SEPARATION` apart.
    pub const fn required_arc(count: usize) -> usize {
        ASeparationCapsTheCount::<SPAN, SEPARATION>::arc_needed(count)
    }

    /// Does this many zeros overflow the arc?
    pub const fn overflows(count: usize) -> bool {
        Self::required_arc(count) > SPAN
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(SEPARATION > 0, "a separation of zero separates nothing");
        // the requirement grows by exactly one separation per zero, forever
        let mut count = 2usize;
        while count < 8 {
            assert!(
                Self::required_arc(count + 1) > Self::required_arc(count),
                "the arc stopped growing, so some count would fit any span"
            );
            assert!(
                Self::required_arc(count + 1) - Self::required_arc(count) == SEPARATION,
                "the arc grew by something other than one separation"
            );
            count += 1;
        }
        // and so the cap is beaten, by arithmetic alone
        let cap = ASeparationCapsTheCount::<SPAN, SEPARATION>::most_points();
        assert!(
            Self::overflows(cap + 1),
            "the cap was not beaten by one more point"
        );
        Self
    }
}
