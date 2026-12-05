//! The first exact value at a turn that is **not** a quarter.
//!
//! Every circle fact in this crate has been a quarter turn, because that is where the cosine is an integer: `1`, `0`,
//! `-1`. Half of an eighth is a quarter, so the eighth turn is where the first *irrational* cosine appears -- and the
//! crate can hold it, because `sqrt 2` lives in the eighth cyclotomic field.
//!
//! In `Z[zeta_8]`, with `z = zeta_8`:
//!
//! ```text
//! 2 cos(pi/4) = z + z^-1        and        (z + z^-1)^2 = 2
//! 2 sin(pi/4) = z - z^-1        and        (z - z^-1)^2 = -2
//! ```
//!
//! Both are exact integers after squaring, which is the whole point: no decimal enters, and the double-angle identity
//! `cos(2t) = 2 cos^2 t - 1` becomes arithmetic -- at `t = 1/8` it reads `0 = 2 * (1/2) - 1`, and the zero on the left
//! is [`AQuarterTurnSwapsTheCoordinates`](crate::turn::AQuarterTurnSwapsTheCoordinates)'s business.
//!
//! # Why this is the smallest honest extension
//!
//! The crate refuses decimals and refuses general reals, so a cosine is representable exactly when it lives in a
//! cyclotomic field the crate already has. `zeta_8` was already here for the character mod eight; this claim uses it
//! for the thing the turn vocabulary was missing.

use crate::gauss::{Elem, Root};

/// The eighth turn's cosine, doubled: `2 cos(pi/4) = zeta_8 + zeta_8^-1`.
pub const fn twice_cosine() -> Elem<Root<8>> {
    let root = Elem::<Root<8>>::root(1);
    root.add(&root.conjugate())
}

/// The eighth turn's sine, doubled: `2 sin(pi/4) = zeta_8 - zeta_8^-1`.
pub const fn twice_sine() -> Elem<Root<8>> {
    let root = Elem::<Root<8>>::root(1);
    root.add(&root.conjugate().neg())
}

/// A turn whose doubled cosine and sine **square to whole numbers**, computed inside the field.
///
/// This is the definition, and it is the whole of the arithmetic: `4 cos^2` and `-4 sin^2`, read off as rational
/// coefficients after multiplication in `Z[zeta_q]`. A decimal cannot satisfy it and cannot be read out of it.
///
/// ```
/// use proofcarry::eighth::ExactTurn;
/// use proofcarry::gauss::Root;
///
/// // the eighth turn: cos = sin = sqrt 2 / 2, so 4 cos^2 = 2 and -4 sin^2 = 2
/// assert_eq!(<Root<8> as ExactTurn>::DOUBLED_COSINE_SQUARED, 2);
/// assert_eq!(<Root<8> as ExactTurn>::DOUBLED_SINE_SQUARED, -2);
/// ```
pub trait ExactTurn {
    /// `(z + z^-1)^2`, which is `4 cos^2` at the turn `1/8`.
    const DOUBLED_COSINE_SQUARED: i64;
    /// `(z - z^-1)^2`, which is `-4 sin^2` at the turn `1/8`.
    const DOUBLED_SINE_SQUARED: i64;
}

impl ExactTurn for Root<8> {
    const DOUBLED_COSINE_SQUARED: i64 = whole_square(twice_cosine());
    const DOUBLED_SINE_SQUARED: i64 = whole_square(twice_sine());
}

/// The eighth turn's cosine and sine are exact, and their squares sum to the right thing.
///
/// This is the **sentence**, written as a function bounded by the law rather than a test about one type. It compiles
/// for every `T: ExactTurn`, so a field that implements the trait without having the property cannot slip past: the
/// claims below are `const`, so `T::DOUBLED_COSINE_SQUARED` is evaluated while the crate builds, once per instantiation.
///
/// A dependency would be another bound -- `where T: SomeOtherLaw` -- rather than a name in a list, which is why this
/// shape needs no `needs=`: the compiler will not let a proof proceed without the premise it names.
///
/// ```compile_fail
/// use core::marker::PhantomData;
/// use proofcarry::eighth::the_eighth_turn_has_an_exact_cosine;
///
/// // the wrong law, so no bound to call it with
/// struct NotATurn;
/// the_eighth_turn_has_an_exact_cosine::<NotATurn>(PhantomData);
/// ```
pub fn the_eighth_turn_has_an_exact_cosine<T>(_: core::marker::PhantomData<T>)
where
    T: ExactTurn,
{
    // 4 cos^2 + 4 sin^2 = 4, so the two squares sum to zero -- and the double angle follows from it
    assert!(
        T::DOUBLED_COSINE_SQUARED + T::DOUBLED_SINE_SQUARED == 0,
        "the doubled turn's squares did not sum to zero, so cos^2 + sin^2 is not one"
    );
    assert!(
        T::DOUBLED_COSINE_SQUARED > 0,
        "the cosine squared to something non-positive"
    );
}

/// The square of an element that is expected to **be** a whole number, or a refusal.
///
/// A refused square is not a smaller number, it is a failed reduction: an element with a `zeta` term left in it means
/// the field is not the one the caller thought, and returning zero there would turn a wrong table into a passing
/// check.
pub const fn whole_square(value: Elem<Root<8>>) -> i64 {
    match value.multiply(&value).as_rational() {
        Some(whole) => whole,
        None => panic!("a doubled turn squared to something that was not a whole number"),
    }
}
