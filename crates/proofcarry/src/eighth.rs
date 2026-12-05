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
