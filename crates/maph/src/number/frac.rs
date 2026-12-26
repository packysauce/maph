//! The exact rational: what `1/3` means when a decimal is not allowed to exist.
//!
//! It lived in `analysis::lemniscate` because that was its first user, and the crate root said so: *"it keeps its
//! home there because that is where its first user was"*. The layers gate showed the cost — every domain that
//! spends a fraction was reaching *up* into analysis for the arithmetic — so it lives where arithmetic lives now.
//! `analysis::lemniscate` re-exports it, so the old path still resolves.
//!
//! Every operation **refuses rather than wraps**. A fraction that overflowed is still a fraction: it reduces, it
//! compares, and it gets cited, so the failure has no symptom. `checked_*` is a `const fn`, so the refusal happens
//! while the crate builds — a build that succeeds has already checked.

use maph_macros::Refs;

/// A signed exact fraction, reduced, with the denominator positive.
#[derive(Refs, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Frac {
    /// The top, which carries the sign.
    numerator: i128,
    /// The bottom, which is positive: the sign lives in the numerator, not here.
    denominator: i128,
}

/// The greatest common divisor of two magnitudes.
///
/// Euclid runs on the signed values — the result's sign follows the last dividend, so the magnitude is taken at the
/// end — because `i128::MIN` has no positive counterpart to start from. `new` refuses that pair before this is
/// reached.
pub const fn gcd(a: i128, b: i128) -> i128 {
    let mut x = a;
    let mut y = b;
    while y != 0 {
        let remainder = x % y;
        x = y;
        y = remainder;
    }
    if x < 0 { -x } else { x }
}

/// The value, or a refusal.
///
/// A wrapped fraction is a *plausible* number, which is the one outcome this module exists to forbid: a `1/3` that
/// silently became a `1/2` still reduces, still compares, and still gets cited. Every arithmetic step goes through
/// here, and `checked_*` is a `const fn`, so the refusal is evaluated while the crate builds — a build that succeeds
/// has already checked.
const fn exact(value: Option<i128>) -> i128 {
    match value {
        Some(value) => value,
        None => panic!("a fraction overflowed: its terms do not fit i128"),
    }
}

impl Frac {
    /// The fraction, reduced, with a positive denominator.
    ///
    /// The one value that cannot be reduced here is `i128::MIN`, which has no positive counterpart: it is refused by
    /// comparison rather than by `checked_mul`, because the sweeps in [`crate::ratio`] call this a hundred thousand
    /// times inside a single const evaluation and rustc's per-item wall is measured in seconds.
    pub const fn new(numerator: i128, denominator: i128) -> Self {
        assert!(denominator != 0, "a fraction needs a denominator");
        // `MIN % -1` overflows before `gcd` has reduced anything, so that pair is refused before the reduction
        assert!(
            numerator != i128::MIN || (denominator != -1 && denominator != i128::MIN),
            "a fraction overflowed: its terms do not fit i128"
        );
        let sign = if denominator < 0 { -1 } else { 1 };
        let common = gcd(numerator, denominator);
        let common = if common == 0 { 1 } else { common };
        let numerator = numerator / common;
        let denominator = denominator / common;
        assert!(
            sign > 0 || (numerator != i128::MIN && denominator != i128::MIN),
            "a fraction overflowed: its terms do not fit i128"
        );
        Self {
            numerator: sign * numerator,
            denominator: sign * denominator,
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
        let left = exact(self.numerator.checked_mul(other.denominator));
        let right = exact(other.numerator.checked_mul(self.denominator));
        Self::new(
            exact(left.checked_add(right)),
            exact(self.denominator.checked_mul(other.denominator)),
        )
    }

    /// Minus.
    pub const fn sub(&self, other: &Self) -> Self {
        let left = exact(self.numerator.checked_mul(other.denominator));
        let right = exact(other.numerator.checked_mul(self.denominator));
        Self::new(
            exact(left.checked_sub(right)),
            exact(self.denominator.checked_mul(other.denominator)),
        )
    }

    /// Times.
    pub const fn mul(&self, other: &Self) -> Self {
        Self::new(
            exact(self.numerator.checked_mul(other.numerator)),
            exact(self.denominator.checked_mul(other.denominator)),
        )
    }

    /// Divided by a whole number.
    pub const fn over(&self, divisor: i128) -> Self {
        assert!(divisor != 0, "cannot divide a fraction by zero");
        Self::new(self.numerator, exact(self.denominator.checked_mul(divisor)))
    }

    /// Divided by another fraction.
    pub const fn div(&self, other: &Self) -> Self {
        assert!(other.numerator != 0, "cannot divide by a zero fraction");
        Self::new(
            exact(self.numerator.checked_mul(other.denominator)),
            exact(self.denominator.checked_mul(other.numerator)),
        )
    }

    /// Negated.
    pub const fn neg(&self) -> Self {
        Self::new(exact(self.numerator.checked_neg()), self.denominator)
    }

    /// The same quantity, as a `const fn`.
    ///
    /// `==` is `PartialEq`, a trait method, and const trait impls are unstable — so a `const fn` that has to compare
    /// fractions spells the fields out. This is the `Camera` pattern: every trait-shaped operation gets an inherent
    /// twin the compiler can evaluate, and the trait stays for ergonomics at live call sites only.
    pub const fn same(&self, other: &Self) -> bool {
        self.numerator == other.numerator && self.denominator == other.denominator
    }

    /// The magnitude. The denominator is always positive, so only the
    /// numerator's sign moves; `neg` carries the overflow refusal.
    pub const fn abs(&self) -> Self {
        if self.numerator < 0 {
            self.neg()
        } else {
            *self
        }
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

// The ordering rides the cross-multiplication: the denominators are positive
// by construction, so the products' signs are the fractions' order, exactly.
// The products are overflow-refused, never wrapped — a wrapped comparison is
// a plausible lie, which is what this module exists to forbid.
impl core::cmp::PartialOrd for Frac {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl core::cmp::Ord for Frac {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        let left = exact(self.numerator.checked_mul(other.denominator));
        let right = exact(other.numerator.checked_mul(self.denominator));
        left.cmp(&right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ordering_is_the_cross_multiplication() {
        assert!(Frac::new(1, 2) < Frac::new(2, 3));
        assert!(Frac::new(-1, 2) < Frac::new(1, 3));
        assert!(Frac::new(1, 3) > Frac::new(-1, 2));
        // equal values in different shapes order equal
        assert!(Frac::new(1, 2) == Frac::new(2, 4));
        assert!(Frac::new(1, 2) <= Frac::new(2, 4));
        // the sort is total
        let mut v = vec![
            Frac::new(3, 7),
            Frac::new(-1, 1),
            Frac::new(0, 5),
            Frac::new(1, 1),
        ];
        v.sort();
        let nums: Vec<i128> = v.iter().map(|x| x.numerator()).collect();
        assert_eq!(nums, vec![-1, 0, 3, 1], "sorted: -1, 0, 3/7, 1");
    }

    #[test]
    fn abs_is_the_magnitude() {
        assert!(Frac::new(-3, 4).abs() == Frac::new(3, 4));
        assert!(Frac::new(3, 4).abs() == Frac::new(3, 4));
    }
}
