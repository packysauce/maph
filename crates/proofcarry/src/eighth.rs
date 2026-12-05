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
use proofcarry_macros::math;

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

/// `(2 cos)^2 = 2` and `(2 sin)^2 = -2`, so the eighth turn's cosine is `sqrt 2 / 2` and its sine is the same.
///
/// ```
/// use proofcarry::eighth::{TheEighthTurnHasAnExactCosine, twice_cosine, twice_sine};
///
/// let _ = TheEighthTurnHasAnExactCosine::witness();
/// // both are exact, and both Moduli are 2: `z + z^-1 = sqrt 2` and `z - z^-1 = i sqrt 2`
/// assert_eq!(twice_cosine().squared_modulus(), Some(2));
/// assert_eq!(twice_sine().squared_modulus(), Some(2));
/// ```
///
/// # What the check is
///
/// It multiplies in `Z[zeta_8]` and reads off the rational coefficient, so it is arithmetic on integers with a
/// reduction by `zeta^4 = -1` between the steps. It cannot be satisfied by a decimal, and it cannot report a
/// magnitude: the value it certifies is `sqrt 2 / 2`, and the square is the simplest exact witness of that.
#[math(subject = crate::subject::Geometry, const_check = true)]
pub struct TheEighthTurnHasAnExactCosine;

impl TheEighthTurnHasAnExactCosine {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let cosine = twice_cosine();
        let sine = twice_sine();

        // (2 cos)^2 = 4 cos^2 = 4 * (1/2) = 2
        let cosine_squared = cosine.multiply(&cosine);
        assert!(
            matches!(cosine_squared.as_rational(), Some(2)),
            "the eighth turn's cosine did not square to a half"
        );

        // `z - z^-1 = 2i sin(pi/4)`, so its square is `-4 sin^2 = -2`: the sign is the `i`, and it survives squaring
        let sine_squared = sine.multiply(&sine);
        assert!(
            matches!(sine_squared.as_rational(), Some(-2)),
            "z - z^-1 did not square to minus two"
        );

        // `cos^2 + sin^2 = 1` at double scale: 2 + (-2) = 0
        let sum = cosine_squared.add(&sine_squared);
        assert!(
            matches!(sum.as_rational(), Some(0)),
            "the squares did not sum to the right multiple of one"
        );

        Self
    }
}
