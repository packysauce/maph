//! What matrix algebra actually needs from its entries, and nothing else.
//!
//! `matrix` was written over `i64` because integers were enough for determinants of small matrices. A group like
//! `SU(3)` needs entries in `Z[w]`, and a determinant does not care whether its scalars are integers, cyclotomic
//! numbers or anything else that can be added and multiplied -- so the operations are named here, once, and both
//! kinds of scalar implement them.
//!
//! The trait is deliberately **not** an arithmetic tower. There is no `Neg`, no `Div`, no ordering: a determinant
//! needs to add, subtract and multiply, and subtracting is what carries the sign of a permutation. Anything more
//! would be a promise the callers do not keep.

/// The operations a matrix needs from whatever it holds.
pub trait Ring: Copy + PartialEq {
    /// The additive identity.
    const ZERO: Self;
    /// The multiplicative identity.
    const ONE: Self;

    /// Sum.
    fn plus(self, other: Self) -> Self;
    /// Difference, which is what a permutation's sign costs.
    fn minus(self, other: Self) -> Self;
    /// Product.
    fn times(self, other: Self) -> Self;

    /// Is this the additive identity?
    fn is_zero(self) -> bool;
}

impl Ring for i64 {
    const ZERO: Self = 0;
    const ONE: Self = 1;

    fn plus(self, other: Self) -> Self {
        self + other
    }

    fn minus(self, other: Self) -> Self {
        self - other
    }

    fn times(self, other: Self) -> Self {
        self * other
    }

    fn is_zero(self) -> bool {
        self == 0
    }
}

/// The exact rationals join the contract — the characteristic-zero carrier
/// the cyclotomic layers (the carrier rings Q(ζ_N)) build their coefficients
/// from. `Frac::new` is a const fn, so the identities are const.
impl Ring for super::Frac {
    const ZERO: Self = super::Frac::new(0, 1);
    const ONE: Self = super::Frac::new(1, 1);

    fn plus(self, other: Self) -> Self {
        self + other
    }

    fn minus(self, other: Self) -> Self {
        self - other
    }

    fn times(self, other: Self) -> Self {
        self * other
    }

    fn is_zero(self) -> bool {
        self == Self::ZERO
    }
}
