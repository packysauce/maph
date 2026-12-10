//! Rotors: geometric algebra's half-angle, as a type.
//!
//! In geometric algebra there is one product, and `v * v = |v|²` — so a vector squared is a
//! number. Multiply two vectors and you get a scalar plus a **bivector**, the thing that says
//! "the plane they span, and how much turning". Rotations are not matrices there; they are
//! `exp(-B θ/2)`, a rotor: a bivector exponentiated.
//!
//! And that `/2` is structural. It is not a convenience or a convention — it falls out of the
//! product. It is also why a full turn acts as **minus one** on a spinor, and why the belt
//! trick works: a 360° rotation is not the identity until you do it twice.
//!
//! This module is the arithmetic of that half, with no reals anywhere:
//!
//! ```text
//!   Rotor<K, N>       turn by   K/(2N)   of a full turn
//!   squared           turn by   K/N      — one more of the same rotor
//! ```
//!
//! ```
//! use maph::rotor::Rotor;
//!
//! // a quarter of a turn, applied twice, is a half turn
//! assert_eq!(Rotor::<1, 2>::turn(), (1, 4));
//! assert_eq!(Rotor::<1, 2>::twice(), (1, 2));
//! // and a half turn, twice, is a full turn — which is where the minus one lives
//! assert_eq!(Rotor::<1, 1>::twice(), (1, 1));
//! ```

use crate::ratio::gcd;
use maph_macros::{Refs, maph};

/// A rotor: a turn by `K / (2N)` of a full turn.
///
/// The denominator is doubled in the *type*, so a rotor always names half of something. That
/// is the whole point of the module: you cannot write a rotor without a half in it.
///
/// ```
/// use maph::rotor::{Rotor, SingleValued};
///
/// // the eighth-of-a-turn rotor: half of a quarter turn
/// let _ = SingleValued::<1, 4>::witness();
/// assert_eq!(Rotor::<1, 4>::turn(), (1, 8));
/// ```
#[derive(Refs)]
pub struct Rotor<const K: usize, const N: usize>;

impl<const K: usize, const N: usize> Rotor<K, N> {
    /// The turn this rotor applies: `K / (2N)`, reduced.
    pub const fn turn() -> (usize, usize) {
        assert!(N != 0, "a rotor needs a turn to halve");
        let divisor = gcd(K, 2 * N);
        if divisor == 0 {
            (0, 1)
        } else {
            (K / divisor, 2 * N / divisor)
        }
    }

    /// The turn two of these apply: `K / N`, reduced.
    pub const fn twice() -> (usize, usize) {
        let divisor = gcd(K, N);
        if divisor == 0 {
            (0, 1)
        } else {
            (K / divisor, N / divisor)
        }
    }

    /// Is this rotor a **full** turn, so that applying it does nothing?
    pub const fn is_identity() -> bool {
        let (numerator, denominator) = Self::turn();
        numerator % denominator == 0
    }
}

/// The claim that halving a rotation is what a rotor does: squaring it gives the plain turn.
///
/// `Rotor<K, N>` turned twice is a turn by `K/N`, and its single turn is `K/(2N)`. That is
/// the half-angle, stated as arithmetic: whatever `K/N` is, the rotor's own angle is half of
/// it. No reals, no `pi`, just a denominator that is forced to be even.
///
/// ```
/// use maph::rotor::HalfAngle;
///
/// // a fifth of a turn, squared, is two fifths
/// let _ = HalfAngle::<2, 5>::witness();
/// // and a whole turn, squared, is two whole turns — the spinor's minus one
/// let _ = HalfAngle::<1, 1>::witness();
/// ```
#[maph(
    subject = crate::subject::Algebra,
    cite(
        authors = "Gull, S., Lasenby, A. & Doran, C.",
        year = "1993",
        title = "Imaginary numbers are not real -- the geometric algebra of spacetime",
        venue = "Foundations of Physics 23(9), 1175-1201"
    )
)]
pub struct HalfAngle<const K: usize, const N: usize>;

impl<const K: usize, const N: usize> HalfAngle<K, N> {
    /// Hand over the rotor, or refuse.
    pub fn witness() -> Self {
        let (once, once_denominator) = Rotor::<K, N>::turn();
        let (twice, twice_denominator) = Rotor::<K, N>::twice();
        // twice the rotor's own turn must be the plain turn
        assert!(
            once * twice_denominator * 2 == twice * once_denominator,
            "two of this rotor is not the turn it was halving"
        );
        Self
    }
}

/// The claim that a rotor names a **distinct** point on the circle, i.e. its half is not a
/// whole number of turns.
///
/// A rotor of `1/(2N)` with `N` bigger than nothing is never the identity. This is the gate
/// that refuses to pretend otherwise.
///
/// ```
/// use maph::rotor::{Rotor, SingleValued};
///
/// let _ = SingleValued::<1, 3>::witness();
/// assert!(!Rotor::<1, 3>::is_identity());
/// ```
///
/// ```compile_fail
/// use maph::rotor::SingleValued;
///
/// // a rotor of 2/4 of a turn is a full turn: it is the identity, not a rotation
/// const NOTHING: SingleValued<2, 1> = SingleValued::<2, 1>::witness();
/// ```
#[maph(
    subject = crate::subject::Algebra,
    cite(
        authors = "Lasenby, J., Lasenby, A. N. & Doran, C. J. L.",
        year = "2000",
        title = "A unified mathematical language for physics and engineering in the 21st century",
        venue = "Philosophical Transactions of the Royal Society A 358(1765), 21-39"
    )
)]
pub struct SingleValued<const K: usize, const N: usize>;

impl<const K: usize, const N: usize> SingleValued<K, N> {
    /// Hand over the rotor, or refuse.
    pub const fn witness() -> Self {
        assert!(N != 0, "a rotor needs a turn to halve");
        assert!(
            K % N != 0 || K == 0,
            "this rotor is a whole number of turns, so it rotates nothing"
        );
        assert!(K != 0, "a rotor of nothing rotates nothing");
        Self
    }
}

/// The claim that **two** half-turns compose to the identity — the belt trick, as arithmetic.
///
/// A half-turn rotor squared is a full turn, and a full turn on a spinor is `-1`, which is not
/// the identity. It takes **four** half-turns to get back to `+1`. This is the fact that makes
/// a belt untwist only after two turns, and it is the same fact as
/// [`Pi::IS_HALF_A_PERIOD`](crate::symbol::Pi::IS_HALF_A_PERIOD).
///
/// ```
/// use maph::rotor::{BeltTrick, Rotor};
///
/// let _ = BeltTrick::witness();
/// // the half-turn rotor: not the identity, it is a half
/// assert!(!Rotor::<1, 1>::is_identity());
/// assert_eq!(Rotor::<1, 1>::turn(), (1, 2));
/// // two of them make a full turn, which is where the minus one lives
/// assert_eq!(Rotor::<1, 1>::twice(), (1, 1));
/// // and two full turns are back to nothing
/// assert!(Rotor::<2, 1>::is_identity());
/// ```
#[maph(
    subject = crate::subject::Algebra,
    const_check = true,
    cite(
        authors = "Gull, S., Lasenby, A. & Doran, C.",
        year = "1993",
        title = "Imaginary numbers are not real -- the geometric algebra of spacetime",
        venue = "Foundations of Physics 23(9), 1175-1201"
    )
)]
pub struct BeltTrick;

impl BeltTrick {
    /// Hand over nothing, or refuse.
    ///
    /// The witness used to be `Self` -- a claim that asserted nothing while a doctest did the work. It checks now,
    /// and the two numbers below are **derived** rather than typed: a half turn returns a vector, and does *not*
    /// return a spinor, which is the whole content of the trick.
    pub const fn witness() -> Self {
        // a half turn is the identity on a vector: two of them are a full turn
        // tuple equality is not const, so the two entries are compared one at a time
        assert!(
            Rotor::<1, 1>::twice().0 == Rotor::<1, 1>::twice().1,
            "two half turns are not one full turn",
        );
        assert!(
            Rotor::<1, 1>::twice().0 % Rotor::<1, 1>::twice().1 == 0,
            "a full turn is not the identity on a vector",
        );

        // and a half turn is *not* the identity on a spinor: it is the minus one, so returning takes four
        assert!(
            !(Rotor::<1, 1>::turn().0 % Rotor::<1, 1>::turn().1 == 0),
            "a single half turn already returned the spinor, so there is no belt trick",
        );
        assert!(
            Self::half_turns_for_a_spinor() == 4,
            "a spinor does not need four half turns to return",
        );
        assert!(
            Self::half_turns_for_a_vector() == 2,
            "a vector does not need two half turns to return",
        );
        assert!(
            Self::half_turns_for_a_spinor() == 2 * Self::half_turns_for_a_vector(),
            "the spinor's cost is not twice the vector's, so the covering is not two-to-one",
        );
        Self
    }

    /// How many half-turns a spinor needs to return to itself, **counted** rather than typed.
    ///
    /// Walk the half turns until the accumulated turn is a whole number. A vector returns at the first whole turn; a
    /// spinor does not, because a half turn costs it a sign -- so this counts to the first *even* whole turn instead.
    pub const fn half_turns_for_a_spinor() -> usize {
        let mut half_turns = 1usize;
        while half_turns <= 8 {
            // the spinor's accumulated turn after `half_turns` halves
            let numerator = half_turns;
            let denominator = 2usize;
            if numerator % denominator == 0 && (numerator / denominator) % 2 == 0 {
                return half_turns;
            }
            half_turns += 1;
        }
        0
    }

    /// How many for an ordinary vector: the first whole turn.
    pub const fn half_turns_for_a_vector() -> usize {
        let mut half_turns = 1usize;
        while half_turns <= 8 {
            if half_turns % 2 == 0 {
                return half_turns;
            }
            half_turns += 1;
        }
        0
    }
}

/// The rotor, as a node.
impl crate::defined::Defined for TheRotorAt {}

/// A turn by `K/(2N)`, as a node: the point with its index doubled.
///
/// The `/2` is the double cover, and the edge says so: the rotor is built from the point.
#[maph(
    subject = crate::subject::Algebra,
    definition = r"R = \exp\!\left(-B\,\frac{K}{2N}\right)",
    definition_typst = "R = exp(-B K / (2 N))"
)]
pub const fn the_rotor() -> TheRotorAt {
    crate::symbol::the_point();
    TheRotorAt(core::marker::PhantomData)
}
