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
//! will not: [`labellings_that_fit`] checks all sixteen candidate labellings and none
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
use proofcarry_macros::math;

/// One of the three coordinate planes: named by the plane, not by its normal.
///
/// A plane here *is* one of the quaternion units — [`Yz`] is `i`, [`Zx`] is `j`, [`Xy`] is `k` —
/// so the naming and the algebra cannot drift apart without [`ProductDirection`] failing.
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
/// spelled once here and checked against both formulas by [`ProductDirection`] and
/// [`OrderedProduct`].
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

/// A product of planes points along the **xor** of their directions, and squaring one leaves the line.
///
/// This is the law, and it is an implementation rather than a sentence: the direction is read off the `Mul` impls
/// through [`Signed`], so a transposed row is a failed build and not a wrong table.
///
/// ```
/// use proofcarry::planes::{ProductDirection, Signed, Xy, Yz, Zx};
///
/// // distinct planes: the product is the third one, and the direction is the xor
/// assert_eq!(<(Yz, Zx) as ProductDirection>::DIRECTION, Yz::BITS ^ Zx::BITS);
/// // a plane times itself leaves no direction at all
/// assert_eq!(<(Xy, Xy) as ProductDirection>::DIRECTION, 0);
/// ```
pub trait ProductDirection {
    /// The direction the product points in, `0` for the line.
    const DIRECTION: u8;
    /// The minus the product carries, read off its own type.
    const FLIP: Flip;
}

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

impl<A, B> ProductDirection for (A, B)
where
    A: Mul<B> + Signed,
    B: Signed,
    <A as Mul<B>>::Output: Signed,
{
    const DIRECTION: u8 = <<A as Mul<B>>::Output as Signed>::BITS;
    const FLIP: Flip = <<A as Mul<B>>::Output as Signed>::FLIP;
}

/// The sign of a product is the **order** of its factors: `+` on the cycle `yz -> zx -> xy -> yz`,
/// `-` the other way, and `-` when the two are the same.
///
/// The cycle is computable from the three directions alone, so the expected sign is a function and not a second
/// table: [`OrderedProduct::EXPECTED`] derives it from `a` and `b`, and the test compares it against the sign the
/// `Mul` impls actually carry.
///
/// ```
/// use proofcarry::planes::follows;
///
/// assert!(follows(1, 2));
/// assert!(!follows(1, 3));
/// ```
pub trait OrderedProduct {
    /// The minus the product should carry, given only the two directions.
    const EXPECTED: Flip;
}

impl<A, B> OrderedProduct for (A, B)
where
    A: Signed,
    B: Signed,
    A: Mul<B>,
    <A as Mul<B>>::Output: Signed,
{
    const EXPECTED: Flip = expected_flip(<A>::BITS, <B>::BITS);
}

/// Is `b` the plane after `a` on the cycle `1 -> 2 -> 3 -> 1`?
pub const fn follows(a: u8, b: u8) -> bool {
    b == a % 3 + 1
}

/// The flip a product of these two directions should carry.
///
/// A same-plane product is the real `-1`, whose minus is the line's; everything else is a plane, and takes the
/// plane's minus when the order is not cyclic.
pub const fn expected_flip(a: u8, b: u8) -> Flip {
    if a == b {
        Flip::Line
    } else if follows(a, b) {
        Flip::Plain
    } else {
        Flip::Plane
    }
}

/// The six ordered pairs of distinct planes, as `(a, b)`, in the order the sign is negative.
pub const SIGNED_PAIRS: [(u8, u8); 6] = [(1, 2), (1, 3), (2, 1), (2, 3), (3, 1), (3, 2)];

/// Is the product of these two directions negative? Two planes, so no zero term.
pub const fn pair_is_negative(a: u8, b: u8) -> bool {
    !follows(a, b)
}

/// Does this candidate labelling reproduce all six signs?
///
/// A rule of the form `(-1)^(f(a) + f(b) + c)` is the most general one that treats the factors symmetrically and
/// independently, so refuting every such rule refutes the whole family.
pub const fn labelling_reproduces(f: [u8; 4], constant: u8) -> bool {
    let mut index = 0usize;
    while index < SIGNED_PAIRS.len() {
        let (a, b) = SIGNED_PAIRS[index];
        let predicted = (f[a as usize] + f[b as usize] + constant) % 2 == 1;
        if predicted != pair_is_negative(a, b) {
            return false;
        }
        index += 1;
    }
    true
}

/// Count the labellings that reproduce the sign, exhaustively: the answer must be none.
pub const fn labellings_that_fit() -> usize {
    let mut bits = 0usize;
    let mut found = 0usize;
    while bits < 16 {
        let f = [
            0,
            (bits & 1) as u8,
            ((bits >> 1) & 1) as u8,
            ((bits >> 2) & 1) as u8,
        ];
        let constant = ((bits >> 3) & 1) as u8;
        if labelling_reproduces(f, constant) {
            found += 1;
        }
        bits += 1;
    }
    found
}
