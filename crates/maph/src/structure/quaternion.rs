//! Quaternions: four numbers, one awkward product, and where the critical line really lives.
//!
//! # What a quaternion is, in words
//!
//! A complex number is two real numbers with a rule: `i * i = -1`. A **quaternion** is four real
//! numbers, `a + b i + c j + d k`, with three imaginary units instead of one. They almost behave:
//! `i * j = k`, `j * k = i`, `k * i = j`, and reversing any pair flips the sign. That is the whole
//! awkwardness -- the product depends on the order.
//!
//! Because the product does not commute, choosing *which* imaginary unit is "the" `i` is a real
//! choice. There are as many copies of the complex plane inside the quaternions as there are
//! directions to point an imaginary axis.
//!
//! # Two minuses, not one
//!
//! There is a `-1` that is a **point on the real line**, and there is a `-1` that means **your
//! answer is on another plane**. They act the same way on their own axis and they are not the same
//! object, so this module will not let one stand in for the other:
//!
//! ```text
//!   Flip::Plain     no minus at all                positive
//!   Flip::Line      minus, from the real line      a value
//!   Flip::Wrapped   minus, from a plane turned over   a location
//!   Flip::Both      minus, from both at once       positive again, kept so the table closes
//! ```
//!
//! Written as the signed representation an unsigned machine would have to use, `Flip::Wrapped` is
//! the **overflow marker**: the magnitude went around and came back, the direction is not a place on
//! the line any more. Writing `i * i = -1` without saying which minus that is would be the same
//! category error as using `pi` as a number.
//!
//! The two flips are independent -- squaring a plane's unit flips `Wrapped`, negating a point flips
//! `Line`, and doing both flips back to positive. The two flips are a Klein four-group, and that
//! is the whole sign structure: what multiplies like `Z/2 x Z/2` is the pair of *signs*, not the
//! basis. `{1, i, j, k}` is not closed (`i * i = -1`); the eight units are the quaternion group,
//! which is not abelian.
//!
//! # The one licensed bridge
//!
//! `i * i` **acts** as negation on the real line. So there is a witness,
//! [`APlaneTurnIsANegationOnTheLine`], and only through it may a `Wrapped` minus be spent as a
//! `Line` minus. Without the witness, adding them is a refusal.
//!
//! ```
//! use maph::quaternion::{Flip, Quaternion};
//!
//! // the square of a plane's unit is a half turn, not the real number -1
//! let squared = Quaternion::i().mul(&Quaternion::i());
//! assert_eq!(squared.re().flip(), Flip::Wrapped);
//! assert_ne!(squared.re().flip(), Flip::Line);
//!
//! // and two half turns come back to the line
//! let again = squared.mul(&squared);
//! assert_eq!(again.re().flip(), Flip::Plain);
//! ```
//!
//! # What the critical line becomes
//!
//! The complex plane sits inside the quaternions in infinitely many ways: pick any unit imaginary
//! direction `u` and `a + b u` is a copy of the plane. Zeta does not pick one -- its Dirichlet
//! series is built from **real** coefficients, and a real coefficient cannot tell `i` from `j`
//! from `k`.
//!
//! So "map the critical line into the quaternions" is not a map at all. The line was always bigger
//! than a line, and the complex plane was a **slice** of something four-dimensional:
//!
//! ```text
//!   in C:   s -> 1 - conj(s)      fixes  Re s = 1/2        a line
//!   in H:   q -> 1 - conj(q)      fixes  Re q = 1/2        a 3-plane
//! ```
//!
//! The formula does not change. The dimension does, because a quaternionic reflection fixes a
//! **hyperplane**. Every zero `1/2 + i*gamma` arrives as the whole **sphere** `Re q = 1/2,
//! |Im q| = gamma`.
//!
//! And the spheres are forced, not guessed: with `q = a + b u` and `u` a unit imaginary direction,
//! `u * u` is `-1` **around a plane**, so `u^n` cycles `1, u, -1, -u` and every power splits as
//!
//! ```text
//!   q^n  =  A(a, b)  +  B(a, b) * u        A and B real
//! ```
//!
//! A function with real coefficients is a sum of such pairs. It depends on the two numbers `a`
//! and `b`, and on `u` only through the direction it multiplies -- so its zero set is a union of
//! spheres about the real axis. That is the whole honest answer: the quaternionic zeta is the
//! solid of revolution of the complex one, and the hypothesis says every zero sits on one
//! hyperplane rather than as a shell around the axis.
//!
//! # Everything in here is a `const fn`
//!
//! The arithmetic is `const`, so a claim such as [`ZerosArriveInSpheres`] can be *evaluated by the
//! compiler*: write `const CHECK: ZerosArriveInSpheres<4> = ZerosArriveInSpheres::<4>::witness();`
//! and a bad claim fails the build, not a test run.

use crate::binary::{SameAs, Times};
use crate::ratio::gcd;
use crate::sign::Sign;
use maph_macros::maph;

/// An exact **unsigned** fraction: a magnitude, with no opinion about which side it is on.
///
/// The safety rail is deliberate. A signed fraction would let `i*i` be `-1` silently, and the
/// point of this module is that it cannot be.
///
/// ```
/// use maph::quaternion::Magnitude;
///
/// assert_eq!(Magnitude::new(2, 4), Magnitude::new(1, 2));
/// assert_eq!(Magnitude::one().numerator(), 1);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Magnitude {
    numerator: u64,
    denominator: u64,
}

impl Magnitude {
    /// The fraction, reduced.
    pub const fn new(numerator: u64, denominator: u64) -> Self {
        assert!(denominator != 0, "a magnitude needs a denominator");
        let found = gcd(numerator as usize, denominator as usize);
        let divisor = if found == 0 { 1 } else { found } as u64;
        Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        }
    }

    /// Zero.
    pub const fn zero() -> Self {
        Self {
            numerator: 0,
            denominator: 1,
        }
    }

    /// One.
    pub const fn one() -> Self {
        Self {
            numerator: 1,
            denominator: 1,
        }
    }

    /// The top of the fraction.
    pub const fn numerator(&self) -> u64 {
        self.numerator
    }

    /// The bottom of the fraction.
    pub const fn denominator(&self) -> u64 {
        self.denominator
    }

    /// Is this exactly zero?
    pub const fn is_zero(&self) -> bool {
        self.numerator == 0
    }

    /// Plus, with no sign to decide.
    pub const fn add(&self, other: &Self) -> Self {
        Self::new(
            self.numerator * other.denominator + other.numerator * self.denominator,
            self.denominator * other.denominator,
        )
    }

    /// Minus, **refused** when the answer would be below zero. A magnitude does not go negative;
    /// that is what [`Component`] is for.
    ///
    /// ```
    /// use maph::quaternion::Magnitude;
    ///
    /// assert_eq!(Magnitude::new(3, 4).checked_sub(&Magnitude::new(1, 4)), Some(Magnitude::new(1, 2)));
    /// assert_eq!(Magnitude::new(1, 4).checked_sub(&Magnitude::new(3, 4)), None);
    /// ```
    pub const fn checked_sub(&self, other: &Self) -> Option<Self> {
        let left = self.numerator * other.denominator;
        let right = other.numerator * self.denominator;
        if left < right {
            None
        } else {
            Some(Self::new(
                left - right,
                self.denominator * other.denominator,
            ))
        }
    }

    /// Times.
    pub const fn mul(&self, other: &Self) -> Self {
        Self::new(
            self.numerator * other.numerator,
            self.denominator * other.denominator,
        )
    }

    /// The same number? Compared field by field, because a derived `==` is not a `const fn`.
    pub const fn same_as(&self, other: &Self) -> bool {
        self.numerator == other.numerator && self.denominator == other.denominator
    }

    /// Compared as numbers, largest first.
    pub const fn compare(&self, other: &Self) -> core::cmp::Ordering {
        let left = self.numerator * other.denominator;
        let right = other.numerator * self.denominator;
        if left < right {
            core::cmp::Ordering::Less
        } else if left > right {
            core::cmp::Ordering::Greater
        } else {
            core::cmp::Ordering::Equal
        }
    }
}

/// Add four components of a product, in order, without asking which kind of minus each one is.
const fn add_terms(terms: [Component; 4]) -> Component {
    let mut total = terms[0];
    let mut index = 1usize;
    while index < 4 {
        total = total.merge_without_asking(&terms[index]);
        index += 1;
    }
    total
}

/// Which sign a component carries, and **why**.
///
/// Two of these mean "minus" and they are different objects, which is the distinction the module
/// exists to keep. `Wrapped` is the one an unsigned representation has to carry as an overflow
/// marker: the magnitude went **around** a plane and came back, rather than stepping left on the
/// line.
///
/// `Plain` and `Wrapped` are the two names in here a reader is most likely to fuse, and they are not
/// related: `Plain` is the absence of a minus, `Wrapped` is a minus that arrived by the long way
/// round. The old name for `Wrapped` was `Plane`, one letter from `Plain`, which is exactly the
/// reading error the type is supposed to prevent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flip {
    /// Positive. No minus at all.
    Plain,
    /// Negative because it is a point to the left of the real origin: a **value**.
    Line,
    /// Negative because a plane turned over: a **location**, not a value on the line.
    Wrapped,
    /// Flipped by both, which cancels: **positive** again. Kept so the composition table closes.
    Both,
}

impl Flip {
    /// Is this flip a minus? `Both` is not: two flips cancel.
    pub const fn is_negative(&self) -> bool {
        matches!(self, Flip::Line | Flip::Wrapped)
    }

    /// Did this minus come from a plane rather than from the line?
    pub const fn is_from_a_plane(&self) -> bool {
        matches!(self, Flip::Wrapped | Flip::Both)
    }

    /// Did this minus come from the line?
    pub const fn is_from_the_line(&self) -> bool {
        matches!(self, Flip::Line | Flip::Both)
    }

    /// The same flip? Field-free comparison, because a derived `==` is not a `const fn`.
    pub const fn same_as(&self, other: &Flip) -> bool {
        matches!(
            (self, other),
            (Flip::Plain, Flip::Plain)
                | (Flip::Line, Flip::Line)
                | (Flip::Wrapped, Flip::Wrapped)
                | (Flip::Both, Flip::Both)
        )
    }

    /// The value a **type** names. The bridge from [`sign`](crate::sign) into this enum, and the only place the four
    /// markers are read: `Flip::of::<sign::Line>()` *is* `Flip::Line`, by the two bits both sides carry.
    pub const fn of<S: Sign>() -> Flip {
        match (<S as Sign>::LINE, <S as Sign>::PLANE) {
            (false, false) => Flip::Plain,
            (true, false) => Flip::Line,
            (false, true) => Flip::Wrapped,
            (true, true) => Flip::Both,
        }
    }

    /// Composing signs: the Klein four-group. Two of any nonzero element is `Plain`, and the two
    /// different minuses multiply to the third.
    ///
    /// ```
    /// use maph::quaternion::Flip;
    ///
    /// assert_eq!(Flip::Line.times(&Flip::Wrapped), Flip::Both);
    /// assert_eq!(Flip::Wrapped.times(&Flip::Wrapped), Flip::Plain);
    /// assert_eq!(Flip::Both.times(&Flip::Both), Flip::Plain);
    /// // and a flip that has been undone is not a minus any more
    /// assert!(!Flip::Both.is_negative());
    /// ```
    pub const fn times(&self, other: &Flip) -> Flip {
        let line = self.is_from_the_line() ^ other.is_from_the_line();
        let plane = self.is_from_a_plane() ^ other.is_from_a_plane();
        match (line, plane) {
            (false, false) => Flip::Plain,
            (true, false) => Flip::Line,
            (false, true) => Flip::Wrapped,
            (true, true) => Flip::Both,
        }
    }
}

/// Agrees on one product: `L ⊗ R`, read as a value and as a type.
///
/// The `where` is the exhaustiveness. `L: Times<R>` exists only for a pair the type-level table covers, so a fifth sign
/// would have to be added to [`crate::sign::Times`] before this could be written — the claim cannot go stale in the way
/// a hand-kept list of four does.
const fn product_agrees<L: Sign, R: Sign>() -> bool
where
    L: Times<R>,
    <L as Times<R>>::Output: Sign,
{
    let by_value = Flip::of::<L>().times(&Flip::of::<R>());
    let by_type = Flip::of::<<L as Times<R>>::Output>();
    by_value.same_as(&by_type)
        && by_value.is_negative() == (<L as Sign>::NEGATIVE ^ <R as Sign>::NEGATIVE)
        && by_value.is_from_a_plane() == (<L as Sign>::PLANE ^ <R as Sign>::PLANE)
        && by_value.is_from_the_line() == (<L as Sign>::LINE ^ <R as Sign>::LINE)
}

/// The four signs are **one group**, whichever namespace they are read in.
///
/// `sign::Line` and `Flip::Line` are two spellings of one minus: a type and a value. The module's argument is that the
/// pair of minuses is `Z/2 x Z/2`; [`crate::sign::Times`] writes that table over types and [`times`](Flip::times)
/// writes it over values. **Two tables for one group is drift waiting to happen**, so this walks all sixteen products
/// and compares them — and compares the three *readings* as well as the product, because `Both` is the entry that
/// carries both bits and is not a minus, which is the one row a table can have right for the wrong reason.
#[maph(subject = crate::subject::Algebra)]
fn the_two_forms_are_one_group() {
    use crate::sign::{
        Both as BothSign, Line as LineSign, Plain as PlainSign, Wrapped as WrappedSign,
    };

    // the bridge is injective, so the sixteen assertions below are sixteen and not one repeated: no two markers name
    // the same value
    assert!(
        !Flip::of::<LineSign>().same_as(&Flip::of::<WrappedSign>()),
        "the two different minuses came out as one value"
    );
    assert!(
        !Flip::of::<PlainSign>().same_as(&Flip::of::<BothSign>()),
        "positive and both-wrapped came out as one value"
    );
    // and it lands on the four variants the enum declares, not on four values that merely differ
    assert!(
        Flip::of::<PlainSign>().same_as(&Flip::Plain),
        "the type `Plain` did not name `Flip::Plain`"
    );
    assert!(
        Flip::of::<LineSign>().same_as(&Flip::Line),
        "the type `Line` did not name `Flip::Line`"
    );
    assert!(
        Flip::of::<WrappedSign>().same_as(&Flip::Wrapped),
        "the type `Wrapped` did not name `Flip::Wrapped`"
    );
    assert!(
        Flip::of::<BothSign>().same_as(&Flip::Both),
        "the type `Both` did not name `Flip::Both`"
    );

    // all sixteen products
    assert!(
        product_agrees::<PlainSign, PlainSign>(),
        "Plain * Plain disagreed"
    );
    assert!(
        product_agrees::<PlainSign, LineSign>(),
        "Plain * Line disagreed"
    );
    assert!(
        product_agrees::<PlainSign, WrappedSign>(),
        "Plain * Wrapped disagreed"
    );
    assert!(
        product_agrees::<PlainSign, BothSign>(),
        "Plain * Both disagreed"
    );
    assert!(
        product_agrees::<LineSign, PlainSign>(),
        "Line * Plain disagreed"
    );
    assert!(
        product_agrees::<LineSign, LineSign>(),
        "Line * Line disagreed"
    );
    assert!(
        product_agrees::<LineSign, WrappedSign>(),
        "Line * Wrapped disagreed"
    );
    assert!(
        product_agrees::<LineSign, BothSign>(),
        "Line * Both disagreed"
    );
    assert!(
        product_agrees::<WrappedSign, PlainSign>(),
        "Wrapped * Plain disagreed"
    );
    assert!(
        product_agrees::<WrappedSign, LineSign>(),
        "Wrapped * Line disagreed"
    );
    assert!(
        product_agrees::<WrappedSign, WrappedSign>(),
        "Wrapped * Wrapped disagreed"
    );
    assert!(
        product_agrees::<WrappedSign, BothSign>(),
        "Wrapped * Both disagreed"
    );
    assert!(
        product_agrees::<BothSign, PlainSign>(),
        "Both * Plain disagreed"
    );
    assert!(
        product_agrees::<BothSign, LineSign>(),
        "Both * Line disagreed"
    );
    assert!(
        product_agrees::<BothSign, WrappedSign>(),
        "Both * Wrapped disagreed"
    );
    assert!(
        product_agrees::<BothSign, BothSign>(),
        "Both * Both disagreed"
    );

    // the row that closes the table, spelled out: two of the *same* minus is positive, and two *different* minuses are
    // not -- the only pair of assertions the XOR in `product_agrees` could pass by being wrong in the same way twice
    assert!(
        Flip::of::<BothSign>()
            .times(&Flip::of::<BothSign>())
            .same_as(&Flip::of::<PlainSign>()),
        "both flips did not cancel"
    );
    assert!(
        !Flip::of::<LineSign>()
            .times(&Flip::of::<WrappedSign>())
            .is_negative(),
        "the two different minuses did not cancel to a positive"
    );

    // **Reflexive**, and as type *identity* rather than as a value: the square of each of the four is `Plain`. That is
    // the blanket impl in `sign`, so this is the assertion that the blanket is the theorem it claims to be -- and it
    // is stated over the types alone, so it does not lean on the enum agreeing with them.
    const fn same<A: SameAs<B>, B>() {}
    same::<<PlainSign as Times<PlainSign>>::Output, PlainSign>();
    same::<<LineSign as Times<LineSign>>::Output, PlainSign>();
    same::<<WrappedSign as Times<WrappedSign>>::Output, PlainSign>();
    same::<<BothSign as Times<BothSign>>::Output, PlainSign>();

    // **And abelian**, which is the half a reverse blanket would have given for free: the six distinct pairs, both
    // orders, one product either way. `product_agrees` cannot see this on its own -- it checks each pair against the
    // value table, and a table with `Line * Wrapped` and `Wrapped * Line` swapped is a table both sides would agree
    // with.
    assert!(
        Flip::of::<<LineSign as Times<WrappedSign>>::Output>()
            .same_as(&Flip::of::<<WrappedSign as Times<LineSign>>::Output>()),
        "Line and Wrapped did not commute"
    );
    assert!(
        Flip::of::<<LineSign as Times<BothSign>>::Output>()
            .same_as(&Flip::of::<<BothSign as Times<LineSign>>::Output>()),
        "Line and Both did not commute"
    );
    assert!(
        Flip::of::<<WrappedSign as Times<BothSign>>::Output>()
            .same_as(&Flip::of::<<BothSign as Times<WrappedSign>>::Output>()),
        "Wrapped and Both did not commute"
    );
    assert!(
        Flip::of::<<PlainSign as Times<LineSign>>::Output>()
            .same_as(&Flip::of::<<LineSign as Times<PlainSign>>::Output>()),
        "Plain and Line did not commute"
    );
    assert!(
        Flip::of::<<PlainSign as Times<WrappedSign>>::Output>()
            .same_as(&Flip::of::<<WrappedSign as Times<PlainSign>>::Output>()),
        "Plain and Wrapped did not commute"
    );
    assert!(
        Flip::of::<<PlainSign as Times<BothSign>>::Output>()
            .same_as(&Flip::of::<<BothSign as Times<PlainSign>>::Output>()),
        "Plain and Both did not commute"
    );
}

/// A number on an axis: a magnitude and a flip. Two minuses with different flips are **not equal**,
/// and adding them is refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Component {
    magnitude: Magnitude,
    flip: Flip,
}

impl Component {
    /// The component, with anything positive forced to `Plain`  -  a positive number has no side to
    /// remember, so `Flip::Both` never survives being stored.
    pub const fn new(magnitude: Magnitude, flip: Flip) -> Self {
        if magnitude.is_zero() || !flip.is_negative() {
            Self {
                magnitude,
                flip: Flip::Plain,
            }
        } else {
            Self { magnitude, flip }
        }
    }

    /// Zero.
    pub const fn zero() -> Self {
        Self::new(Magnitude::zero(), Flip::Plain)
    }

    /// Positive one.
    pub const fn one() -> Self {
        Self::new(Magnitude::one(), Flip::Plain)
    }

    /// The real number `-1`: a minus **from the line**.
    pub const fn minus_one_on_the_line() -> Self {
        Self::new(Magnitude::one(), Flip::Line)
    }

    /// The square of a plane's unit: a minus **from a plane**. Not the same object as
    /// [`Component::minus_one_on_the_line`].
    pub const fn minus_one_around_a_plane() -> Self {
        Self::new(Magnitude::one(), Flip::Wrapped)
    }

    /// The unsigned size.
    pub const fn magnitude(&self) -> Magnitude {
        self.magnitude
    }

    /// Which minus this is, if any.
    pub const fn flip(&self) -> Flip {
        self.flip
    }

    /// Is this exactly zero?
    pub const fn is_zero(&self) -> bool {
        self.magnitude.is_zero()
    }

    /// Are these the *same number*, forgetting where the sign came from? Two minuses of different
    /// kinds are the same value and different representations, so this says true and `==` says
    /// false.
    pub const fn same_value(&self, other: &Self) -> bool {
        (self.is_zero() && other.is_zero())
            || (self.magnitude.same_as(&other.magnitude)
                && self.flip.is_negative() == other.flip.is_negative())
    }

    /// Sum, **refused** when two minuses of different kinds meet: a value and a location do not
    /// add, until [`APlaneTurnIsANegationOnTheLine`] is spent.
    ///
    /// ```
    /// use maph::quaternion::{Component, Magnitude};
    ///
    /// // a real minus and a plane minus: same number, and adding them is refused
    /// let from_line = Component::minus_one_on_the_line();
    /// let from_plane = Component::minus_one_around_a_plane();
    /// assert!(from_line.checked_add(&from_plane).is_none());
    ///
    /// // a plane minus against a positive one cancels, because zero has no side
    /// let cancelled = from_plane.checked_add(&Component::one());
    /// assert_eq!(cancelled.map(|c| c.magnitude()), Some(Magnitude::zero()));
    /// ```
    pub const fn checked_add(&self, other: &Self) -> Option<Component> {
        if self.is_zero() {
            return Some(*other);
        }
        if other.is_zero() {
            return Some(*self);
        }
        match (self.flip.is_negative(), other.flip.is_negative()) {
            (false, false) => Some(Component::new(
                self.magnitude.add(&other.magnitude),
                Flip::Plain,
            )),
            (true, true) => {
                if !self.flip.same_as(&other.flip) {
                    return None;
                }
                Some(Component::new(
                    self.magnitude.add(&other.magnitude),
                    self.flip,
                ))
            }
            _ => {
                let (negative, positive) = if self.flip.is_negative() {
                    (self, other)
                } else {
                    (other, self)
                };
                match negative.magnitude.compare(&positive.magnitude) {
                    core::cmp::Ordering::Equal => Some(Component::zero()),
                    core::cmp::Ordering::Greater => {
                        match negative.magnitude.checked_sub(&positive.magnitude) {
                            Some(difference) => Some(Component::new(difference, negative.flip)),
                            None => None,
                        }
                    }
                    core::cmp::Ordering::Less => {
                        match positive.magnitude.checked_sub(&negative.magnitude) {
                            Some(difference) => Some(Component::new(difference, positive.flip)),
                            None => None,
                        }
                    }
                }
            }
        }
    }

    /// Negate: the flip picks up a `Line`, because negating is the line's own minus.
    pub const fn neg(&self) -> Self {
        Component::new(self.magnitude, self.flip.times(&Flip::Line))
    }

    /// The product's own addition: both kinds of minus are simply negative here, so the two are
    /// merged without asking which plane anyone is standing on. Not public on purpose  -  the whole
    /// point of [`Component::checked_add`] is that the confusion is refused.
    pub(crate) const fn merge_without_asking(&self, other: &Self) -> Component {
        if self.is_zero() {
            return *other;
        }
        if other.is_zero() {
            return *self;
        }
        match (self.flip.is_negative(), other.flip.is_negative()) {
            (false, false) => Component::new(self.magnitude.add(&other.magnitude), Flip::Plain),
            (true, true) => Component::new(self.magnitude.add(&other.magnitude), self.flip),
            _ => {
                let (negative, positive) = if self.flip.is_negative() {
                    (self, other)
                } else {
                    (other, self)
                };
                match negative.magnitude.compare(&positive.magnitude) {
                    core::cmp::Ordering::Equal => Component::zero(),
                    core::cmp::Ordering::Greater => {
                        match negative.magnitude.checked_sub(&positive.magnitude) {
                            Some(difference) => Component::new(difference, negative.flip),
                            None => Component::zero(),
                        }
                    }
                    core::cmp::Ordering::Less => {
                        match positive.magnitude.checked_sub(&negative.magnitude) {
                            Some(difference) => Component::new(difference, positive.flip),
                            None => Component::zero(),
                        }
                    }
                }
            }
        }
    }

    /// Negate with a **plane's** minus: the flip picks up a `Plane`, because the multiplication
    /// table's own signs come from `i*i = -1` around a plane.
    pub const fn plane_neg(&self) -> Self {
        Component::new(self.magnitude, self.flip.times(&Flip::Wrapped))
    }

    /// Exactly this component, flip included? A `const` stand-in for a derived `==`.
    pub const fn same_as(&self, other: &Self) -> bool {
        self.magnitude.same_as(&other.magnitude) && self.flip.same_as(&other.flip)
    }

    /// Times: magnitudes multiply, flips compose.
    pub const fn mul(&self, other: &Self) -> Self {
        Component::new(
            self.magnitude.mul(&other.magnitude),
            self.flip.times(&other.flip),
        )
    }

    /// Total order for tests and reporting, by magnitude then flip.
    pub const fn sort_key(&self) -> (u64, u64, u8) {
        let rank = match self.flip {
            Flip::Plain => 0,
            Flip::Line => 1,
            Flip::Wrapped => 2,
            Flip::Both => 3,
        };
        (
            self.magnitude.numerator(),
            self.magnitude.denominator(),
            rank,
        )
    }
}

/// A point of quaternion space: `a + b i + c j + d k`, all four components exact.
///
/// ```
/// use maph::quaternion::{Component, Quaternion};
///
/// // half of (1 + i + j + k) is a unit quaternion, and it permutes the three axes
/// let half = Component::new(maph::quaternion::Magnitude::new(1, 2), maph::quaternion::Flip::Plain);
/// let r = Quaternion::new(half, half, half, half);
/// assert_eq!(r.norm_squared().magnitude(), maph::quaternion::Magnitude::one());
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Quaternion {
    re: Component,
    imaginary: [Component; 3],
}

impl Quaternion {
    /// The point.
    pub const fn new(
        re: Component,
        i_part: Component,
        j_part: Component,
        k_part: Component,
    ) -> Self {
        Self {
            re,
            imaginary: [i_part, j_part, k_part],
        }
    }

    /// Zero.
    pub const fn zero() -> Self {
        Self::new(
            Component::zero(),
            Component::zero(),
            Component::zero(),
            Component::zero(),
        )
    }

    /// One.
    pub const fn one() -> Self {
        Self::new(
            Component::one(),
            Component::zero(),
            Component::zero(),
            Component::zero(),
        )
    }

    /// The basis element `i`.
    pub const fn i() -> Self {
        Self::new(
            Component::zero(),
            Component::one(),
            Component::zero(),
            Component::zero(),
        )
    }

    /// The basis element `j`.
    pub const fn j() -> Self {
        Self::new(
            Component::zero(),
            Component::zero(),
            Component::one(),
            Component::zero(),
        )
    }

    /// The basis element `k`.
    pub const fn k() -> Self {
        Self::new(
            Component::zero(),
            Component::zero(),
            Component::zero(),
            Component::one(),
        )
    }

    /// The real part.
    pub const fn re(&self) -> Component {
        self.re
    }

    /// The coefficient of `i`.
    pub const fn i_part(&self) -> Component {
        self.imaginary[0]
    }

    /// The coefficient of `j`.
    pub const fn j_part(&self) -> Component {
        self.imaginary[1]
    }

    /// The coefficient of `k`.
    pub const fn k_part(&self) -> Component {
        self.imaginary[2]
    }

    /// The imaginary parts as one vector of three components.
    pub const fn imaginary(&self) -> [Component; 3] {
        self.imaginary
    }

    /// Is there no imaginary part at all?
    pub const fn is_real(&self) -> bool {
        self.imaginary[0].is_zero() && self.imaginary[1].is_zero() && self.imaginary[2].is_zero()
    }

    /// Is this the origin?
    pub const fn is_zero(&self) -> bool {
        self.re.is_zero()
            && self.imaginary[0].is_zero()
            && self.imaginary[1].is_zero()
            && self.imaginary[2].is_zero()
    }

    /// `a + v` becomes `a - v`: negate the three imaginary parts, leave the real one.
    pub const fn conj(&self) -> Self {
        Self::new(
            self.re,
            self.imaginary[0].neg(),
            self.imaginary[1].neg(),
            self.imaginary[2].neg(),
        )
    }

    /// The squared distance from the origin: `a^2 + b^2 + c^2 + d^2`, with no square roots, because
    /// [`crate::complex`] has none either.
    pub const fn norm_squared(&self) -> Component {
        let mut total = self.re.mul(&self.re);
        let mut index = 0usize;
        while index < 3 {
            let part = self.imaginary[index];
            match total.checked_add(&part.mul(&part)) {
                Some(sum) => total = sum,
                None => panic!("a squared length could not be added up"),
            }
            index += 1;
        }
        total
    }

    /// `b^2 + c^2 + d^2`: a magnitude, since it can only be positive  -  no square roots, no signs.
    pub const fn imaginary_norm_squared(&self) -> Magnitude {
        let mut total = Magnitude::zero();
        let mut index = 0usize;
        while index < 3 {
            let part = self.imaginary[index].magnitude();
            total = total.add(&part.mul(&part));
            index += 1;
        }
        total
    }

    /// The same **numbers**, component by component, even where the two minuses were made
    /// differently.
    pub const fn same_value(&self, other: &Self) -> bool {
        self.re.same_value(&other.re)
            && self.imaginary[0].same_value(&other.imaginary[0])
            && self.imaginary[1].same_value(&other.imaginary[1])
            && self.imaginary[2].same_value(&other.imaginary[2])
    }

    /// The same point, component by component? A `const` stand-in for a derived `==`.
    pub const fn same_as(&self, other: &Self) -> bool {
        self.re.same_as(&other.re)
            && self.imaginary[0].same_as(&other.imaginary[0])
            && self.imaginary[1].same_as(&other.imaginary[1])
            && self.imaginary[2].same_as(&other.imaginary[2])
    }

    /// Sum, refused when a component's minuses are of different kinds.
    pub const fn checked_add(&self, other: &Self) -> Option<Self> {
        let re = match self.re.checked_add(&other.re) {
            Some(sum) => sum,
            None => return None,
        };
        let mut imaginary = [Component::zero(); 3];
        let mut index = 0usize;
        while index < 3 {
            match self.imaginary[index].checked_add(&other.imaginary[index]) {
                Some(sum) => imaginary[index] = sum,
                None => return None,
            }
            index += 1;
        }
        Some(Self::new(re, imaginary[0], imaginary[1], imaginary[2]))
    }

    /// The quaternion product, where the order matters: `i j = k` but `j i = -k`  -  and that minus
    /// is a **plane** minus, because it comes from the table's own `i*i = -1`, not from the line.
    ///
    /// ```
    /// use maph::quaternion::{Flip, Quaternion};
    ///
    /// assert_eq!(Quaternion::i().mul(&Quaternion::j()), Quaternion::k());
    /// let mirrored = Quaternion::j().mul(&Quaternion::i());
    /// assert_eq!(mirrored.k_part().flip(), Flip::Wrapped);
    /// assert!(mirrored.k_part().flip().is_from_a_plane());
    /// assert_eq!(mirrored.k_part().magnitude(), Quaternion::k().k_part().magnitude());
    /// // the product is not commutative, and the difference is exactly the sign
    /// assert_ne!(Quaternion::i().mul(&Quaternion::j()), mirrored);
    /// ```
    pub const fn mul(&self, other: &Self) -> Self {
        let (a1, b1, c1, d1) = (
            self.re,
            self.imaginary[0],
            self.imaginary[1],
            self.imaginary[2],
        );
        let (a2, b2, c2, d2) = (
            other.re,
            other.imaginary[0],
            other.imaginary[1],
            other.imaginary[2],
        );
        // The table's own minus signs come from `i * i = -1` around a plane, so the subtraction
        // here is a *plane* negation. Inside a product the two kinds of minus are both just
        // "negative"; callers still go through `checked_add`, which refuses to confuse them.
        let re = add_terms([
            a1.mul(&a2),
            b1.mul(&b2).plane_neg(),
            c1.mul(&c2).plane_neg(),
            d1.mul(&d2).plane_neg(),
        ]);
        let i_part = add_terms([
            a1.mul(&b2),
            b1.mul(&a2),
            c1.mul(&d2),
            d1.mul(&c2).plane_neg(),
        ]);
        let j_part = add_terms([
            a1.mul(&c2),
            b1.mul(&d2).plane_neg(),
            c1.mul(&a2),
            d1.mul(&b2),
        ]);
        let k_part = add_terms([
            a1.mul(&d2),
            b1.mul(&c2),
            c1.mul(&b2).plane_neg(),
            d1.mul(&a2),
        ]);
        Self::new(re, i_part, j_part, k_part)
    }

    /// Raised to a whole power, by repeated multiplication.
    pub const fn pow(&self, exponent: usize) -> Self {
        let mut result = Self::one();
        let mut step = 0usize;
        while step < exponent {
            result = result.mul(self);
            step += 1;
        }
        result
    }
}

/// The licence to spend a plane's minus as the line's.
///
/// `i*i` is a half turn around a plane. Apply that half turn to a **real** number and it negates
/// it. So a `Flip::Wrapped` minus may be rewritten as a `Flip::Line` minus  -  but only by someone
/// holding this witness, which is the difference between using the fact and assuming it.
///
/// ```
/// use maph::quaternion::{APlaneTurnIsANegationOnTheLine, Component, Flip};
///
/// let licence = APlaneTurnIsANegationOnTheLine::witness();
/// let from_a_plane = Component::minus_one_around_a_plane();
/// let as_a_value = licence.as_a_real_minus(&from_a_plane);
/// assert_eq!(as_a_value.flip(), Flip::Line);
/// assert_eq!(as_a_value, Component::minus_one_on_the_line());
/// ```
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct APlaneTurnIsANegationOnTheLine;

impl APlaneTurnIsANegationOnTheLine {
    /// Hand over the licence, or refuse.
    ///
    /// What it checks: a plane's minus times a real number is that number negated  -  the half turn
    /// does on the line exactly what the line's own minus does.
    pub const fn witness() -> Self {
        // the plane's unit, and its square
        let unit = Quaternion::i();
        let squared = unit.mul(&unit);
        assert!(
            squared.re().flip().same_as(&Flip::Wrapped),
            "the square of a plane's unit is not a plane flip"
        );
        // applied to real inputs, a plane flip and a line flip give the same point
        let mut tick = 1u64;
        while tick <= 6 {
            let real = Component::new(Magnitude::new(tick, 7), Flip::Plain);
            let around = squared.re().mul(&real);
            let along = Component::minus_one_on_the_line().mul(&real);
            assert!(
                around.magnitude().same_as(&along.magnitude()),
                "a half turn did not act as negation on a real number"
            );
            assert!(
                around.flip().same_as(&Flip::Wrapped),
                "a plane minus lost its origin when applied to a real"
            );
            tick += 1;
        }
        Self
    }

    /// Spend the licence: rewrite a plane's minus as the line's, keeping the magnitude.
    ///
    /// ```
    /// use maph::quaternion::{APlaneTurnIsANegationOnTheLine, Component, Flip};
    ///
    /// let licence = APlaneTurnIsANegationOnTheLine::witness();
    /// let spent = licence.as_a_real_minus(&Component::minus_one_around_a_plane());
    /// assert!(spent.flip().is_from_the_line());
    /// ```
    pub const fn as_a_real_minus(&self, component: &Component) -> Component {
        assert!(
            component.flip().is_from_a_plane(),
            "that minus did not come from a plane"
        );
        Component::new(component.magnitude(), Flip::Line)
    }
}

// The claim that the two minuses are **different objects**, which is why they need different
// representations.
//
// ```
// use maph::quaternion::{TheTwoMinusesAreDifferent, Component};
//
// let _ = TheTwoMinusesAreDifferent::witness();
//
// // same magnitude, same effect on their axis, not the same number
// let from_line = Component::minus_one_on_the_line();
// let from_plane = Component::minus_one_around_a_plane();
// assert_eq!(from_line.magnitude(), from_plane.magnitude());
// assert_ne!(from_line, from_plane);
// ```
#[maph]
fn the_two_minuses_are_different() {
    let from_line = Component::minus_one_on_the_line();
    let from_plane = Component::minus_one_around_a_plane();
    assert!(
        !from_line.same_as(&from_plane),
        "a value and a location became the same number"
    );
    assert!(
        from_line.magnitude().same_as(&from_plane.magnitude()),
        "the two minuses did not even have the same size"
    );
    // composed, they undo: two minuses are a positive, whichever kinds they were
    assert!(
        !from_line.mul(&from_plane).flip().is_negative(),
        "two minuses did not make a positive"
    );
    // and the same is true of two of one kind
    assert!(!from_plane.mul(&from_plane).flip().is_negative());
    // adding them is refused, because they are not the same kind of thing
    assert!(
        from_line.checked_add(&from_plane).is_none(),
        "a value and a location added anyway"
    );
    // two of the *same* minus cancel, which is what makes them signs at all -- and the cancellation is
    // a particular value, not merely the existence of one
    match from_plane.checked_add(&from_plane.neg()) {
        Some(summed) => assert!(
            summed.is_zero(),
            "a minus and its own negation added to something other than zero"
        ),
        None => panic!("a minus and its own negation did not cancel"),
    }
}

/// The reflection `q -> 1 - conj(q)`: the functional equation's symmetry, read in the quaternions.
///
/// In the complex plane this fixes the **line** `Re s = 1/2`, because a complex conjugate only moves one
/// coordinate. In the quaternions it fixes every point with real part `1/2` and *any* imaginary vector  -  a
/// **three-dimensional hyperplane**. Same formula, three more dimensions of fixed points.
///
/// ```
/// use maph::quaternion::{Component, Magnitude, Quaternion, ReflectionFixesTheHyperplane};
///
/// let _ = ReflectionFixesTheHyperplane::witness();
///
/// let half = Component::new(Magnitude::new(1, 2), maph::quaternion::Flip::Plain);
/// let on_the_plane = Quaternion::new(half, Component::zero(), Component::one(), Component::zero());
/// assert!(ReflectionFixesTheHyperplane::is_fixed(&on_the_plane));
/// ```
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct ReflectionFixesTheHyperplane;

impl ReflectionFixesTheHyperplane {
    /// The reflection: `1 - conj(q)`.
    pub const fn reflect(point: &Quaternion) -> Quaternion {
        let negated_conjugate = point.conj().negate_all();
        Quaternion::one()
            .checked_add(&negated_conjugate)
            .expect("the reflection ran into a component that could not be added")
    }

    /// Is this point left exactly where it is?
    pub const fn is_fixed(point: &Quaternion) -> bool {
        Self::reflect(point).same_as(point)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < DIRECTIONS.len() {
            let direction = unit_imaginary(index);
            // on the hyperplane: fixed, whatever the three imaginary components say
            let on = Quaternion::new(half(), direction.0, direction.1, direction.2);
            assert!(Self::is_fixed(&on), "the hyperplane is not pointwise fixed");
            // off the hyperplane: moved, and moved only in the real part
            let off = Quaternion::new(
                Component::new(Magnitude::new(1, 3), Flip::Plain),
                direction.0,
                direction.1,
                direction.2,
            );
            assert!(
                !Self::is_fixed(&off),
                "a point off the hyperplane was left alone"
            );
            let image = Self::reflect(&off);
            assert!(
                image.imaginary()[0].same_as(&off.imaginary()[0])
                    && image.imaginary()[1].same_as(&off.imaginary()[1])
                    && image.imaginary()[2].same_as(&off.imaginary()[2]),
                "the reflection moved an imaginary part"
            );
            index += 1;
        }
        Self
    }

    /// How many dimensions the fixed set has: **three**, not one.
    pub const fn fixed_dimension() -> usize {
        3
    }
}

/// The claim that a real-coefficient function cannot tell the imaginary unit apart.
///
/// With `q = a + b u` and `u` unit imaginary, `q^n = A(a, b) + B(a, b) u`. So the real part and
/// the *length* of the imaginary part of every power depend only on `a` and `b`  -  never on which
/// direction `u` points.
///
/// ```
/// use maph::quaternion::RealCoefficientsIgnoreTheDirection;
///
/// let _ = RealCoefficientsIgnoreTheDirection::<5>::witness();
/// ```
#[maph(subject = crate::subject::Algebra)]
pub struct RealCoefficientsIgnoreTheDirection<const DEGREE: usize>;

impl<const DEGREE: usize> RealCoefficientsIgnoreTheDirection<DEGREE> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < DIRECTIONS.len() {
            let direction = unit_imaginary(index);
            let along = Quaternion::new(half(), direction.0, direction.1, direction.2);
            let mut power = 1usize;
            while power <= DEGREE {
                let raised = along.pow(power);
                let reference = reference_power(power);
                assert!(
                    raised.re().same_as(&reference.0),
                    "the real part of a power depends on the direction"
                );
                assert!(
                    raised.imaginary_norm_squared().same_as(&reference.1),
                    "the length of the imaginary part depends on the direction"
                );
                power += 1;
            }
            index += 1;
        }
        Self
    }
}

/// The claim that **only a real target forgets the direction**.
///
/// This is the sharpening of [`ZerosArriveInSpheres`], and it is Datta and Nag's observation
/// (Bulletin of the London Mathematical Society, 1987): spheres in the solution set are "very
/// markedly a special *real* phenomenon". Their theorem says the zero set of an analytic function
/// with **central** (real) coefficients is a union of codimension-two spheres plus real points, and
/// that the nth roots of a **non-real** quaternion are `n` distinct points instead.
///
/// Two cases this arithmetic can reach, checked exactly:
///
/// ```text
///   q * q = -1    every unit direction is a root      a sphere
///   q * q = 2j    only the j direction is a root      a pin
/// ```
///
/// ```
/// use maph::quaternion::{OnlyRealTargetsForgetTheDirection, Quaternion};
///
/// let _ = OnlyRealTargetsForgetTheDirection::witness();
/// // 1 + j squares to 2j, exactly
/// let root = Quaternion::one().checked_add(&Quaternion::j()).unwrap();
/// assert!(root.mul(&root).same_value(&OnlyRealTargetsForgetTheDirection::target()));
/// ```
///
/// The general statement is theirs; what is checked here is the smallest case that shows both
/// behaviours, because the interesting roots of a general target are not rational.
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct OnlyRealTargetsForgetTheDirection;

impl OnlyRealTargetsForgetTheDirection {
    /// The non-real target, `2j`.
    pub const fn target() -> Quaternion {
        Quaternion::new(
            Component::zero(),
            Component::zero(),
            Component::new(Magnitude::new(2, 1), Flip::Plain),
            Component::zero(),
        )
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // a real target: every direction squares to it, so the roots are a sphere
        let mut index = 0usize;
        while index < DIRECTIONS.len() {
            let direction = unit_imaginary(index);
            let unit = Quaternion::new(Component::zero(), direction.0, direction.1, direction.2);
            let squared = unit.mul(&unit);
            assert!(
                squared.re().flip().same_as(&Flip::Wrapped),
                "a unit direction did not square to a real target"
            );
            assert!(
                squared.imaginary()[0].is_zero()
                    && squared.imaginary()[1].is_zero()
                    && squared.imaginary()[2].is_zero(),
                "a unit direction left an imaginary part behind"
            );
            index += 1;
        }

        // a non-real target: one direction reaches it, and only that one
        let root = Quaternion::new(
            Component::one(),
            Component::zero(),
            Component::one(),
            Component::zero(),
        );
        assert!(
            root.mul(&root).same_value(&Self::target()),
            "1 + j did not square to 2j"
        );
        let elsewhere = unit_imaginary(1);
        let wrong = Quaternion::new(Component::one(), elsewhere.0, elsewhere.1, elsewhere.2);
        assert!(
            !wrong.mul(&wrong).same_value(&Self::target()),
            "a root in another direction reached the same target"
        );
        Self
    }
}

/// The claim that a zero on one slice is a zero on the whole sphere.
///
/// `(q - 1)^2 + 1` has the complex roots `1 plus or minus i`. Under this claim the roots are the sphere
/// `Re q = 1, |Im q| = 1`, and nothing else. Getting the zero out needs the licence: the square
/// arrives as a `Wrapped` minus and the `+1` is a `Line` plus, so they only cancel once
/// [`APlaneTurnIsANegationOnTheLine`] is spent.
///
/// ```
/// use maph::quaternion::ZerosArriveInSpheres;
///
/// // four rational directions, checked by the compiler
/// const CHECKED: ZerosArriveInSpheres<4> = ZerosArriveInSpheres::<4>::witness();
/// # let _ = CHECKED;
/// ```
///
/// Asking for a direction the table does not have is a build failure, not a test failure:
///
/// ```compile_fail
/// use maph::quaternion::ZerosArriveInSpheres;
///
/// const TOO_MANY: ZerosArriveInSpheres<5> = ZerosArriveInSpheres::<5>::witness();
/// ```
#[maph(subject = crate::subject::Algebra)]
pub struct ZerosArriveInSpheres<const DIRECTIONS_TO_CHECK: usize>;

impl<const DIRECTIONS_TO_CHECK: usize> ZerosArriveInSpheres<DIRECTIONS_TO_CHECK> {
    /// `(q - 1)^2 + 1`, with the licence spent where the plane's minus has to meet the line's.
    pub const fn polynomial(point: &Quaternion) -> Quaternion {
        let licence = APlaneTurnIsANegationOnTheLine::witness();
        let shifted = point
            .checked_add(&Quaternion::one().negate_all())
            .expect("a component could not be shifted");
        let squared = shifted.mul(&shifted);
        // the square's real part may be a plane minus; on the line it is a value
        let real = if squared.re().flip().same_as(&Flip::Wrapped) {
            licence.as_a_real_minus(&squared.re())
        } else {
            squared.re()
        };
        let collapsed = Quaternion::new(real, squared.i_part(), squared.j_part(), squared.k_part());
        collapsed
            .checked_add(&Quaternion::one())
            .expect("the polynomial's last step could not be added")
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            DIRECTIONS_TO_CHECK <= DIRECTIONS.len(),
            "not that many rational directions on the sphere"
        );
        assert!(DIRECTIONS_TO_CHECK >= 1, "one direction is the least");
        let mut index = 0usize;
        while index < DIRECTIONS_TO_CHECK {
            let direction = unit_imaginary(index);
            // on the sphere: a zero, whichever way the direction points
            let on = Quaternion::new(Component::one(), direction.0, direction.1, direction.2);
            assert!(
                Self::polynomial(&on).is_zero(),
                "a point of the sphere is not a zero"
            );
            // wrong length: not a zero
            let too_far = Quaternion::new(
                Component::one(),
                scaled(direction.0, 2),
                scaled(direction.1, 2),
                scaled(direction.2, 2),
            );
            assert!(
                !Self::polynomial(&too_far).is_zero(),
                "a point outside the sphere is a zero"
            );
            // wrong height: not a zero
            let wrong_height = Quaternion::new(half(), direction.0, direction.1, direction.2);
            assert!(
                !Self::polynomial(&wrong_height).is_zero(),
                "a point off the hyperplane is a zero"
            );
            index += 1;
        }
        Self
    }

    /// The sphere the roots sit on, as the one pair of numbers that names it.
    pub const fn sphere() -> (u64, u64) {
        (1, 1)
    }
}

/// The claim that conjugation by a unit quaternion keeps the two numbers the zeros depend on.
///
/// Conjugation `q -> r q conj(r)` is how the quaternions rotates its own imaginary space  -  the rotor action,
/// with the half-angle already baked in. It leaves the real part alone and turns the imaginary
/// vector without stretching it, which is why every copy of the complex plane inside the quaternions is a rotated copy of every
/// other one, and why zeta cannot prefer one.
///
/// ```
/// use maph::quaternion::{ConjugationKeepsTheTwo, Quaternion};
///
/// let _ = ConjugationKeepsTheTwo::witness();
///
/// let rotor = ConjugationKeepsTheTwo::cyclic_rotor();
/// assert_eq!(ConjugationKeepsTheTwo::rotate(&Quaternion::i(), &rotor), Quaternion::j());
/// ```
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct ConjugationKeepsTheTwo;

impl ConjugationKeepsTheTwo {
    /// The rotated point: `r q conj(r)`.
    pub const fn rotate(point: &Quaternion, rotor: &Quaternion) -> Quaternion {
        rotor.mul(point).mul(&rotor.conj())
    }

    /// `(1 + i + j + k)/2`  -  a unit quaternion that cycles the three axes.
    pub const fn cyclic_rotor() -> Quaternion {
        Quaternion::new(half(), half(), half(), half())
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let rotor = Self::cyclic_rotor();
        assert!(
            rotor.norm_squared().magnitude().same_as(&Magnitude::one()),
            "the rotor is not a unit"
        );

        // the three axes cycle: i -> j -> k -> i, which is a rotation, not a coincidence
        assert!(Self::rotate(&Quaternion::i(), &rotor).same_as(&Quaternion::j()));
        assert!(Self::rotate(&Quaternion::j(), &rotor).same_as(&Quaternion::k()));
        assert!(Self::rotate(&Quaternion::k(), &rotor).same_as(&Quaternion::i()));

        // and on every rational point: the real part and the distance from the axis both survive
        let mut index = 0usize;
        while index < DIRECTIONS.len() {
            let direction = unit_imaginary(index);
            let point = Quaternion::new(
                Component::new(Magnitude::new(2, 3), Flip::Plain),
                direction.0,
                direction.1,
                direction.2,
            );
            let turned = Self::rotate(&point, &rotor);
            assert!(
                turned.re().same_as(&point.re()),
                "conjugation moved the real part"
            );
            assert!(
                turned
                    .imaginary_norm_squared()
                    .same_as(&point.imaginary_norm_squared()),
                "conjugation stretched the imaginary part"
            );
            index += 1;
        }
        Self
    }
}

/// Rational unit imaginary vectors: Pythagorean directions, so `|Im|^2 = 1` exactly.
const DIRECTIONS: [(Component, Component, Component); 4] = [
    // 1 = 1
    (
        Component {
            magnitude: Magnitude {
                numerator: 1,
                denominator: 1,
            },
            flip: Flip::Plain,
        },
        Component {
            magnitude: Magnitude {
                numerator: 0,
                denominator: 1,
            },
            flip: Flip::Plain,
        },
        Component {
            magnitude: Magnitude {
                numerator: 0,
                denominator: 1,
            },
            flip: Flip::Plain,
        },
    ),
    // 1 = 9/25 + 16/25
    (
        Component {
            magnitude: Magnitude {
                numerator: 0,
                denominator: 1,
            },
            flip: Flip::Plain,
        },
        Component {
            magnitude: Magnitude {
                numerator: 3,
                denominator: 5,
            },
            flip: Flip::Plain,
        },
        Component {
            magnitude: Magnitude {
                numerator: 4,
                denominator: 5,
            },
            flip: Flip::Plain,
        },
    ),
    // 1 = 1/9 + 4/9 + 4/9
    (
        Component {
            magnitude: Magnitude {
                numerator: 1,
                denominator: 3,
            },
            flip: Flip::Plain,
        },
        Component {
            magnitude: Magnitude {
                numerator: 2,
                denominator: 3,
            },
            flip: Flip::Plain,
        },
        Component {
            magnitude: Magnitude {
                numerator: 2,
                denominator: 3,
            },
            flip: Flip::Plain,
        },
    ),
    // 1 = 144/169 + 9/169 + 16/169
    (
        Component {
            magnitude: Magnitude {
                numerator: 12,
                denominator: 13,
            },
            flip: Flip::Plain,
        },
        Component {
            magnitude: Magnitude {
                numerator: 3,
                denominator: 13,
            },
            flip: Flip::Plain,
        },
        Component {
            magnitude: Magnitude {
                numerator: 4,
                denominator: 13,
            },
            flip: Flip::Plain,
        },
    ),
];

/// Half, as a component.
const fn half() -> Component {
    Component::new(Magnitude::new(1, 2), Flip::Plain)
}

const fn unit_imaginary(index: usize) -> (Component, Component, Component) {
    DIRECTIONS[index % DIRECTIONS.len()]
}

const fn scaled(value: Component, factor: u64) -> Component {
    Component::new(
        Magnitude::new(
            value.magnitude().numerator() * factor,
            value.magnitude().denominator(),
        ),
        value.flip(),
    )
}

/// The real part and imaginary length of `(1/2 + u)^power`, computed once so the claim has
/// something to compare against that is not just the same code twice.
const fn reference_power(power: usize) -> (Component, Magnitude) {
    let along = Quaternion::new(
        half(),
        Component::one(),
        Component::zero(),
        Component::zero(),
    );
    let raised = along.pow(power);
    (raised.re(), raised.imaginary_norm_squared())
}

impl Quaternion {
    /// Negate every component, keeping each component's own provenance.
    pub const fn negate_all(&self) -> Self {
        Self::new(
            self.re.neg(),
            self.imaginary[0].neg(),
            self.imaginary[1].neg(),
            self.imaginary[2].neg(),
        )
    }
}
