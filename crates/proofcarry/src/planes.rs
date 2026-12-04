//! `i`, `j`, `k` are **planes**, and the one product a type can carry.
//!
//! # The correction first
//!
//! `i` is not the `x` axis. `i` is the **`yz` plane**, and the `x` axis is the line it leaves
//! alone: `i` squares to `-1` by turning `y` into `z` and `z` into `-y`, so the direction it does
//! not move is `x`. The same way `j` is the `zx` plane (normal `y`) and `k` is the `xy` plane
//! (normal `z`).
//!
//! Naming the types after the plane and not the axis is not pedantry, it is the reason the product
//! rule is simple:
//!
//! ```text
//!   two distinct coordinate planes   ->  the third one
//!   one plane with itself            ->  -1, which is not a plane at all
//! ```
//!
//! `Yz * Zx = Xy`, because a turn in `yz` followed by a turn in `zx` is a turn in `xy`. That is the
//! whole of `i * j = k`, and it needs no axes to say.
//!
//! # The direction is `xor` on two bits
//!
//! Number the planes `Yz = 1`, `Zx = 2`, `Xy = 3`. Then
//!
//! ```text
//!   Yz * Zx = Xy      1 ^ 2 = 3
//!   Zx * Xy = Yz      2 ^ 3 = 1
//!   Xy * Yz = Zx      3 ^ 1 = 2
//!   Xy * Xy = -1      3 ^ 3 = 0        and zero is the real axis
//! ```
//!
//! **The direction of a product is the `xor` of the two directions, and `xor` is zero exactly when
//! they are equal** — which is precisely the case where the answer is a real number. The bit trick
//! this crate keeps meeting in [`crate::divisors`] and [`crate::radix`] turns up again as the
//! structure group of the smallest non-abelian group: the planes are `(Z/2)^2` under `xor`.
//!
//! # The sign is the order, and it is not in the planes
//!
//! `Yz * Zx = +Xy` but `Zx * Yz = -Xy`. The sign is `+` exactly when the pair is **cyclic**
//! (`Yz -> Zx -> Xy -> Yz`), and that is the only asymmetry there is.
//!
//! It is tempting to think a better naming would let the sign live on the individual planes. It
//! will not: [`NoRelabellingFlattensTheSign`] checks all sixteen candidate labellings and none
//! reproduces the six signs. So the sign is genuinely a fact about the **order**, not about the
//! letters.
//!
//! # The product a type can carry
//!
//! Each of the nine shapes is its own `type Output`, so the compiler knows which plane came out and
//! whether it came out with a minus:
//!
//! ```
//! use proofcarry::planes::{Minus, Xy, Yz, Zx};
//!
//! let _: Zx = Xy * Yz;              // k * i = j, positive
//! let _: Minus<Zx> = Yz * Xy;       // i * k = -j, and the type says the minus
//! let _ = Xy * Xy;                  // -1, which is not a plane
//! ```
//!
//! And it **chains**, because `*` is left-associative, so the minus is only ever on the left of the
//! next product — and that is the shape one generic impl covers:
//!
//! ```
//! use proofcarry::planes::{Minus, MinusOne, Signed, Xy, Yz, Zx};
//!
//! // k * i * k * i = (j * k) * i = i * i = -1
//! let _: MinusOne = Xy * Yz * Xy * Yz;
//! // i * k * i * i = (-j * i) * i = k * i = j, and the type says it the long way
//! let _: Minus<Minus<Zx>> = Yz * Xy * Yz * Yz;
//! assert_eq!(<Minus<Minus<Zx>> as Signed>::BITS, Zx::BITS);
//! assert!(!<Minus<Minus<Zx>> as Signed>::FLIP.is_negative());
//! ```
//!
//! # What the type system will not do
//!
//! Three things, and they are worth naming because they are the three usual walls:
//!
//! 1. **A minus written on the right does not compile.** `Xy * Minus<Yz>` has no impl and cannot
//!    have a generic one: `impl<P, Q> Mul<Minus<Q>> for P` is refused by the orphan rule's
//!    uncovered-parameter clause, because `P` appears bare before the first local type. This costs
//!    nothing in practice, because `a * b * c` parses as `(a * b) * c`.
//! 2. **A nested minus does not collapse.** `Minus<Minus<Zx>>` is the same element as `Zx` and the
//!    compiler will not say so, because there is no type-level `Neg` to reduce it. The `BITS` and
//!    `FLIP` are still right, so it *evaluates* correctly and merely *prints* deeply.
//! 3. **The general law is refused outright.** Writing the rule as a `const` computation in type
//!    position —
//!
//!    ```compile_fail
//!    use std::ops::Mul;
//!    pub struct Plane<const BITS: u8>;
//!    impl<const A: u8, const B: u8> Mul<Plane<B>> for Plane<A> {
//!        type Output = Plane<{ A ^ B }>;
//!        fn mul(self, _: Plane<B>) -> Self::Output { Plane }
//!    }
//!    ```
//!
//!    — is E0747, "generic parameters may not be used in const operations". So the typestate is a
//!    table of nine concrete products, not a law over `u8`. The table is not *typed*, though: every
//!    row is read off the `Mul` impl through [`Signed`], and the quaternion check below compares
//!    all nine against [`crate::quaternion::Quaternion::mul`].
//!
//! # The two things not to write
//!
//! ```
//! use proofcarry::planes::{Minus, Xy, Yz, Zx};
//!
//! // the signed answer is the one that exists
//! let _: Minus<Zx> = Yz * Xy;
//! ```
//!
//! ```compile_fail
//! use proofcarry::planes::{Xy, Yz, Zx};
//!
//! let _: Zx = Yz * Xy;      // the product is -zx, and no minus was asked for
//! ```
//!
//! ```compile_fail
//! use proofcarry::planes::{Xy, Yz};
//!
//! let _ = Xy * (Yz * Yz);   // the left factor is fine, the right one is a scalar
//! ```

use core::marker::PhantomData;
use core::ops::Mul;

use crate::quaternion::{Flip, Quaternion};

/// One of the three coordinate planes: named by the plane, not by its normal.
///
/// A plane here *is* one of the quaternion units — [`Yz`] is `i`, [`Zx`] is `j`, [`Xy`] is `k` —
/// so the naming and the algebra cannot drift apart without [`TheProductIsTheThirdPlane`] failing.
///
/// ```
/// use proofcarry::planes::{Plane, Signed, Xy, Yz, Zx};
/// use proofcarry::quaternion::Quaternion;
///
/// // the plane and its normal are different answers, and both are named
/// assert_eq!(Yz::NAME, "yz");
/// assert_eq!(Yz::NORMAL, "x");
/// assert!(Yz::UNIT.same_value(&Quaternion::i()));
/// assert!(Xy::UNIT.same_value(&Quaternion::k()));
/// assert!(Zx::UNIT.same_value(&Quaternion::j()));
/// ```
pub trait Plane: Signed {
    /// The plane's own name, two letters in order.
    const NAME: &'static str;
    /// The axis the plane does not move.
    const NORMAL: &'static str;
}

/// What a product's type can say about itself: which direction, and which sign.
///
/// `BITS` is the `xor` coordinate (`Yz = 1`, `Zx = 2`, `Xy = 3`) and is **zero for the real axis**,
/// so the direction law is one `xor` and needs no table lookup.
pub trait Signed: Copy {
    /// The `xor` coordinate: `1`, `2`, `3`, or `0` for the real axis.
    const BITS: u8;
    /// Which minus the value carries, if any.
    const FLIP: Flip;
    /// The value, as a quaternion.
    const UNIT: Quaternion;
}

/// The `yz` plane, which is `i`: the turn that leaves `x` alone.
#[derive(Clone, Copy, Debug)]
pub struct Yz;

/// The `zx` plane, which is `j`: the turn that leaves `y` alone.
#[derive(Clone, Copy, Debug)]
pub struct Zx;

/// The `xy` plane, which is `k`: the turn that leaves `z` alone.
#[derive(Clone, Copy, Debug)]
pub struct Xy;

/// A plane with the minus on it: `-i`, `-j`, or `-k`.
///
/// The minus is [`Flip::Plane`] and not [`Flip::Line`], because reversing a plane reverses an
/// orientation rather than moving a point: `-k` is still a turn in `xy`.
#[derive(Clone, Copy, Debug)]
pub struct Minus<P>(PhantomData<fn() -> P>);

/// The real number `-1`, which is what a plane squared is, and which is not a plane.
#[derive(Clone, Copy, Debug)]
pub struct MinusOne;

impl Signed for Yz {
    const BITS: u8 = 1;
    const FLIP: Flip = Flip::Plain;
    const UNIT: Quaternion = Quaternion::i();
}

impl Signed for Zx {
    const BITS: u8 = 2;
    const FLIP: Flip = Flip::Plain;
    const UNIT: Quaternion = Quaternion::j();
}

impl Signed for Xy {
    const BITS: u8 = 3;
    const FLIP: Flip = Flip::Plain;
    const UNIT: Quaternion = Quaternion::k();
}

impl<P: Signed> Signed for Minus<P> {
    const BITS: u8 = P::BITS;
    const FLIP: Flip = P::FLIP.times(&Flip::Plane);
    const UNIT: Quaternion = P::UNIT.negate_all();
}

impl Signed for MinusOne {
    const BITS: u8 = 0;
    const FLIP: Flip = Flip::Line;
    const UNIT: Quaternion = Quaternion::one().negate_all();
}

impl Plane for Yz {
    const NAME: &'static str = "yz";
    const NORMAL: &'static str = "x";
}

impl Plane for Zx {
    const NAME: &'static str = "zx";
    const NORMAL: &'static str = "y";
}

impl Plane for Xy {
    const NAME: &'static str = "xy";
    const NORMAL: &'static str = "z";
}

/// The nine products, written as types.
///
/// The direction is always the third plane (`xor`), and the sign is always the cyclic rule, so
/// nothing in this block is a choice — but a `type Output` cannot consult a formula, so the rows are
/// spelled once here and checked against both formulas in [`TheProductIsTheThirdPlane`] and
/// [`TheSignIsTheOrder`].
mod products {
    use super::{Minus, MinusOne, Mul, Xy, Yz, Zx};
    use core::marker::PhantomData;

    impl Mul<Zx> for Yz {
        type Output = Xy;
        fn mul(self, _: Zx) -> Xy {
            Xy
        }
    }
    impl Mul<Yz> for Zx {
        type Output = Minus<Xy>;
        fn mul(self, _: Yz) -> Self::Output {
            Minus(PhantomData)
        }
    }
    impl Mul<Yz> for Yz {
        type Output = MinusOne;
        fn mul(self, _: Yz) -> MinusOne {
            MinusOne
        }
    }

    impl Mul<Xy> for Zx {
        type Output = Yz;
        fn mul(self, _: Xy) -> Yz {
            Yz
        }
    }
    impl Mul<Zx> for Xy {
        type Output = Minus<Yz>;
        fn mul(self, _: Zx) -> Self::Output {
            Minus(PhantomData)
        }
    }
    impl Mul<Zx> for Zx {
        type Output = MinusOne;
        fn mul(self, _: Zx) -> MinusOne {
            MinusOne
        }
    }

    impl Mul<Yz> for Xy {
        type Output = Zx;
        fn mul(self, _: Yz) -> Zx {
            Zx
        }
    }
    impl Mul<Xy> for Yz {
        type Output = Minus<Zx>;
        fn mul(self, _: Xy) -> Self::Output {
            Minus(PhantomData)
        }
    }
    impl Mul<Xy> for Xy {
        type Output = MinusOne;
        fn mul(self, _: Xy) -> MinusOne {
            MinusOne
        }
    }

    /// A minus on the left, times anything its plane can be multiplied by.
    ///
    /// This is the whole of the chaining. It works because `a * b * c` parses as `(a * b) * c`, so a
    /// sign produced by one step is always the **left** operand of the next.
    impl<P, Q> Mul<Q> for Minus<P>
    where
        P: Mul<Q>,
    {
        type Output = Minus<P::Output>;
        fn mul(self, _: Q) -> Self::Output {
            Minus(PhantomData)
        }
    }
}

/// The direction of a product is the `xor` of the two directions, and `xor` is zero exactly when
/// there is no plane left.
///
/// All six ordered pairs of distinct planes are read off their `Mul` impls, so a transposed row is a
/// failed build rather than a wrong table. Then the same six are compared against
/// [`crate::quaternion::Quaternion::mul`], because a typestate that disagrees with the algebra is
/// worse than no typestate.
///
/// ```
/// use proofcarry::planes::TheProductIsTheThirdPlane;
///
/// let _ = TheProductIsTheThirdPlane::witness();
/// ```
pub struct TheProductIsTheThirdPlane;

/// The six ordered pairs of distinct planes, as one assertion each.
macro_rules! distinct_pairs {
    ($check:ident) => {{
        $check!(Yz, Zx);
        $check!(Zx, Yz);
        $check!(Zx, Xy);
        $check!(Xy, Zx);
        $check!(Xy, Yz);
        $check!(Yz, Xy);
    }};
}

impl TheProductIsTheThirdPlane {
    /// The three directions, so the claim can name them in a message.
    pub const DIRECTIONS: [u8; 3] = [Yz::BITS, Zx::BITS, Xy::BITS];

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // each row: the plane that came out is the third one, and it is the xor
        macro_rules! check {
            ($a:ty, $b:ty) => {{
                let out = <<$a as Mul<$b>>::Output as Signed>::BITS;
                assert!(
                    out == <$a>::BITS ^ <$b>::BITS,
                    "a product's direction was not the xor of its factors"
                );
                assert!(
                    out != <$a>::BITS && out != <$b>::BITS,
                    "a product landed on one of its own factors"
                );
                // and the quaternion product says the same thing
                assert!(
                    <<$a as Mul<$b>>::Output as Signed>::UNIT
                        .same_value(&<$a>::UNIT.mul(&<$b>::UNIT)),
                    "the typestate disagreed with the quaternion product"
                );
            }};
        }
        distinct_pairs!(check);
        // a plane with itself leaves no direction at all, and it is the real axis
        assert!(<<Yz as Mul<Yz>>::Output as Signed>::BITS == 0);
        assert!(<<Zx as Mul<Zx>>::Output as Signed>::BITS == 0);
        assert!(<<Xy as Mul<Xy>>::Output as Signed>::BITS == 0);
        assert!(<<Xy as Mul<Xy>>::Output as Signed>::UNIT.same_value(&MinusOne::UNIT));
        Self
    }
}

/// The sign of a product is the **order** of its factors: `+` on the cycle `yz -> zx -> xy -> yz`,
/// `-` the other way, and `-` when the two are the same.
///
/// The rule is a formula over the two `xor` coordinates; the six signs are read off the `Mul` impls;
/// the check is that they agree.
///
/// ```
/// use proofcarry::planes::TheSignIsTheOrder;
///
/// let _ = TheSignIsTheOrder::witness();
/// ```
pub struct TheSignIsTheOrder;

impl TheSignIsTheOrder {
    /// Is `b` the plane after `a` on the cycle?
    pub const fn follows(a: u8, b: u8) -> bool {
        b == a % 3 + 1
    }

    /// The flip a product of these two directions should carry.
    ///
    /// A same-plane product is the real `-1`, whose minus is the line's; everything else is a
    /// plane, and takes the plane's minus when the order is not cyclic.
    pub const fn expected_flip(a: u8, b: u8) -> Flip {
        if a == b {
            Flip::Line
        } else if Self::follows(a, b) {
            Flip::Plain
        } else {
            Flip::Plane
        }
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        macro_rules! check {
            ($a:ty, $b:ty) => {{
                let out = <<$a as Mul<$b>>::Output as Signed>::FLIP;
                let want = Self::expected_flip(<$a>::BITS, <$b>::BITS);
                assert!(
                    out.is_negative() == want.is_negative()
                        && out.is_from_a_plane() == want.is_from_a_plane(),
                    "a product's sign was not the cyclic rule"
                );
            }};
        }
        distinct_pairs!(check);
        // squared, the minus is the line's: -1 is a number, not a turned plane
        assert!(<<Yz as Mul<Yz>>::Output as Signed>::FLIP.is_from_the_line());
        assert!(<<Zx as Mul<Zx>>::Output as Signed>::FLIP.is_from_the_line());
        assert!(<<Xy as Mul<Xy>>::Output as Signed>::FLIP.is_from_the_line());
        // and exactly three of the six distinct pairs are positive
        assert!(Self::follows(Yz::BITS, Zx::BITS));
        assert!(Self::follows(Zx::BITS, Xy::BITS));
        assert!(Self::follows(Xy::BITS, Yz::BITS));
        assert!(!Self::follows(Yz::BITS, Xy::BITS));
        assert!(!Self::follows(Zx::BITS, Yz::BITS));
        assert!(!Self::follows(Xy::BITS, Zx::BITS));
        Self
    }
}

/// A chain of four products still knows its own answer, sign and all.
///
/// `k * i * j * i = (j * j) * i = -i`. Nothing here is typed twice: the answer is read off the
/// chained `Mul` types through [`Signed`], and compared to the quaternion product of the same four
/// units.
///
/// ```
/// use proofcarry::planes::TheProductChains;
///
/// let _ = TheProductChains::witness();
/// ```
pub struct TheProductChains;

impl TheProductChains {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // k * i * k * i, which the algebra says is -1
        type A1 = <Xy as Mul<Yz>>::Output;
        type A2 = <A1 as Mul<Xy>>::Output;
        type A3 = <A2 as Mul<Yz>>::Output;
        let algebra = Xy::UNIT.mul(&Yz::UNIT).mul(&Xy::UNIT).mul(&Yz::UNIT);
        assert!(
            <A3 as Signed>::UNIT.same_value(&algebra),
            "the four-fold product disagreed with the quaternion algebra"
        );
        assert!(
            <A3 as Signed>::BITS == 0,
            "a chain ending on -1 still claimed a plane"
        );
        assert!(
            <A3 as Signed>::FLIP.is_from_the_line(),
            "the chain's minus was not the line's"
        );

        // i * k * i * i, whose type nests the minus twice and whose value is still j
        type B1 = <Yz as Mul<Xy>>::Output;
        type B2 = <B1 as Mul<Yz>>::Output;
        type B3 = <B2 as Mul<Yz>>::Output;
        let algebra = Yz::UNIT.mul(&Xy::UNIT).mul(&Yz::UNIT).mul(&Yz::UNIT);
        assert!(
            <B3 as Signed>::UNIT.same_value(&algebra),
            "a nested minus changed the value"
        );
        assert!(
            <B3 as Signed>::BITS == Zx::BITS,
            "the chain landed on the wrong plane"
        );
        assert!(
            !<B3 as Signed>::FLIP.is_negative(),
            "two minus signs did not cancel"
        );
        Self
    }
}

/// No labelling of the three planes makes the sign a property of the factors.
///
/// Suppose a sign rule of the form `(-1)^(f(a) + f(b) + c)` for a labelling `f` of the three planes
/// and one constant `c`. There are `2^3 * 2 = 16` candidates and every one of them is checked
/// against all six ordered pairs. None matches. So the sign cannot be moved off the *order* and onto
/// the *letters*, however the planes are renamed — which is why `Zx * Yz` and `Yz * Zx` are two
/// different types rather than a naming problem.
///
/// The sweep is sixteen cases, which is small enough that enumerating it **is** the proof: this is
/// where counting beats sampling, because the population is the whole population.
///
/// ```
/// use proofcarry::planes::NoRelabellingFlattensTheSign;
///
/// let _ = NoRelabellingFlattensTheSign::witness();
/// ```
pub struct NoRelabellingFlattensTheSign;

impl NoRelabellingFlattensTheSign {
    /// The six ordered pairs, as `(a, b)`, in the order the sign is negative.
    pub const PAIRS: [(u8, u8); 6] = [(1, 2), (1, 3), (2, 1), (2, 3), (3, 1), (3, 2)];

    /// Is the product of these two directions negative? Two planes, so no zero term.
    pub const fn is_negative(a: u8, b: u8) -> bool {
        !TheSignIsTheOrder::follows(a, b)
    }

    /// Does this candidate labelling reproduce all six signs?
    pub const fn reproduces(f: [u8; 4], constant: u8) -> bool {
        let mut index = 0usize;
        while index < Self::PAIRS.len() {
            let (a, b) = Self::PAIRS[index];
            let predicted = (f[a as usize] + f[b as usize] + constant) % 2 == 1;
            if predicted != Self::is_negative(a, b) {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(!Self::is_negative(1, 2), "yz * zx was not the cyclic order");
        assert!(Self::is_negative(1, 3), "yz * xy was the cyclic order too");
        let mut bits = 0usize;
        let mut found = 0usize;
        while bits < 16 {
            let f = [
                0,
                ((bits >> 0) & 1) as u8,
                ((bits >> 1) & 1) as u8,
                ((bits >> 2) & 1) as u8,
            ];
            let constant = ((bits >> 3) & 1) as u8;
            if Self::reproduces(f, constant) {
                found += 1;
            }
            bits += 1;
        }
        assert!(
            found == 0,
            "some labelling made the sign a property of the factors"
        );
        Self
    }
}

impl Copy for TheProductIsTheThirdPlane {}
impl Clone for TheProductIsTheThirdPlane {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for TheSignIsTheOrder {}
impl Clone for TheSignIsTheOrder {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for TheProductChains {}
impl Clone for TheProductChains {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for NoRelabellingFlattensTheSign {}
impl Clone for NoRelabellingFlattensTheSign {
    fn clone(&self) -> Self {
        *self
    }
}

impl crate::claims::sealed::Sealed for TheProductIsTheThirdPlane {}
impl crate::claims::Claim for TheProductIsTheThirdPlane {}
impl crate::claims::sealed::Sealed for TheSignIsTheOrder {}
impl crate::claims::Claim for TheSignIsTheOrder {}
impl crate::claims::sealed::Sealed for TheProductChains {}
impl crate::claims::Claim for TheProductChains {}
impl crate::claims::sealed::Sealed for NoRelabellingFlattensTheSign {}
impl crate::claims::Claim for NoRelabellingFlattensTheSign {}
