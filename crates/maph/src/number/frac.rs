//! The exact rational: what `1/3` means when a decimal is not allowed to exist.
//!
//! It lived in `analysis::lemniscate` because that was its first user, and the crate root said so: *"it keeps its
//! home there because that is where its first user was"*. The layers gate showed the cost — every domain that
//! spends a fraction was reaching *up* into analysis for the arithmetic — so it lives where arithmetic lives now.
//! `analysis::lemniscate` re-exports it, so the old path still resolves.

use maph_macros::Refs;

/// A signed exact fraction, reduced, with the denominator positive.
#[derive(Refs, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Frac {
    /// The top, which carries the sign.
    numerator: i128,
    /// The bottom, which is positive: the sign lives in the numerator, not here.
    denominator: i128,
}

/// The greatest common divisor of two magnitudes.
const fn gcd(a: i128, b: i128) -> i128 {
    let mut x = if a < 0 { -a } else { a };
    let mut y = if b < 0 { -b } else { b };
    while y != 0 {
        let remainder = x % y;
        x = y;
        y = remainder;
    }
    x
}

impl Frac {
    /// The fraction, reduced, with a positive denominator.
    pub const fn new(numerator: i128, denominator: i128) -> Self {
        assert!(denominator != 0, "a fraction needs a denominator");
        let sign = if denominator < 0 { -1 } else { 1 };
        let divisor = gcd(numerator, denominator);
        let divisor = if divisor == 0 { 1 } else { divisor };
        Self {
            numerator: sign * numerator / divisor,
            denominator: sign * denominator / divisor,
        }
    }

    /// Zero.
    pub const fn zero() -> Self {
        Self::new(0, 1)
    }

    /// One.
    pub const fn one() -> Self {
        Self::new(1, 1)
    }

    /// The top.
    pub const fn numerator(&self) -> i128 {
        self.numerator
    }

    /// The bottom.
    pub const fn denominator(&self) -> i128 {
        self.denominator
    }

    /// Is this exactly zero?
    pub const fn is_zero(&self) -> bool {
        self.numerator == 0
    }

    /// Plus.
    pub const fn add(&self, other: &Self) -> Self {
        Self::new(
            self.numerator * other.denominator + other.numerator * self.denominator,
            self.denominator * other.denominator,
        )
    }

    /// Minus.
    pub const fn sub(&self, other: &Self) -> Self {
        Self::new(
            self.numerator * other.denominator - other.numerator * self.denominator,
            self.denominator * other.denominator,
        )
    }

    /// Times.
    pub const fn mul(&self, other: &Self) -> Self {
        Self::new(
            self.numerator * other.numerator,
            self.denominator * other.denominator,
        )
    }

    /// Divided by a whole number.
    pub const fn over(&self, divisor: i128) -> Self {
        assert!(divisor != 0, "cannot divide a fraction by zero");
        Self::new(self.numerator, self.denominator * divisor)
    }

    /// Divided by another fraction.
    pub const fn div(&self, other: &Self) -> Self {
        assert!(other.numerator != 0, "cannot divide by a zero fraction");
        Self::new(
            self.numerator * other.denominator,
            self.denominator * other.numerator,
        )
    }

    /// Negated.
    pub const fn neg(&self) -> Self {
        Self::new(-self.numerator, self.denominator)
    }

    /// The same quantity, as a `const fn`.
    ///
    /// `==` is `PartialEq`, a trait method, and const trait impls are unstable — so a `const fn` that has to compare
    /// fractions spells the fields out. This is the `Camera` pattern: every trait-shaped operation gets an inherent
    /// twin the compiler can evaluate, and the trait stays for ergonomics at live call sites only.
    pub const fn same(&self, other: &Self) -> bool {
        self.numerator == other.numerator && self.denominator == other.denominator
    }
}

// The operators are the methods. A fraction is a value, so the arithmetic traits are the natural spelling at a call
// site, and every one of them delegates: there is one reduction, in `new`, and these add no arithmetic.
impl core::ops::Add for Frac {
    type Output = Frac;
    fn add(self, rhs: Frac) -> Frac {
        Frac::add(&self, &rhs)
    }
}

impl core::ops::Sub for Frac {
    type Output = Frac;
    fn sub(self, rhs: Frac) -> Frac {
        Frac::sub(&self, &rhs)
    }
}

impl core::ops::Mul for Frac {
    type Output = Frac;
    fn mul(self, rhs: Frac) -> Frac {
        Frac::mul(&self, &rhs)
    }
}

impl core::ops::Div for Frac {
    type Output = Frac;
    fn div(self, rhs: Frac) -> Frac {
        Frac::div(&self, &rhs)
    }
}

impl core::ops::Neg for Frac {
    type Output = Frac;
    fn neg(self) -> Frac {
        Frac::neg(&self)
    }
}
