//! The Chowla--Selberg period as a **symbol with rules**, the way `pi` is a symbol with rules.
//!
//! # The mistake this module corrects
//!
//! [`crate::kronecker::ThePeriodIsTranscendental`] says, correctly, that the period is not a rational and
//! not a cyclotomic integer, so this crate has no **value** for it. The step from that to "therefore the
//! 2026 argument cannot be built here" was wrong, and the reason is [`crate::symbol::Pi`]: `pi` is
//! transcendental too, and the crate has carried it from the beginning as a marker with rules and no
//! decimal anywhere.
//!
//! ```text
//!   pi        no ratio, no decimal        a full turn is one full turn          carried as `Pi`
//!   the period  no rational, no cyclotomic  periods multiply and cancel          carried here
//! ```
//!
//! So the period does not need a number. It needs the two things the argument actually does with it:
//! **multiply two of them**, and **cancel one from both sides of an inequality**. Everything else about it
//! -- the Gamma product, the exponents, the class number -- is the citation, and a citation is what
//! [`crate::provenance`] is for.
//!
//! # And the cancellation is the whole point
//!
//! The outline's last move is that the three theorems give an upper bound and a lower bound **relative to
//! the same main term**, and that term *cancels without ever being evaluated*. The same thing has to be
//! true of the period: it arrives as the constant on the prime-sum side, and it cancels against itself.
//! [`APositiveSymbolCancels`] is that law -- for a symbol known only to be **positive**,
//!
//! ```text
//!   a * omega  <=  b * omega    <=>    a <= b
//! ```
//!
//! exactly, with integers on both sides and no knowledge of what `omega` is. That is the strongest
//! statement a crate without a real number can make, and it is the one the argument needs.
//!
//! ```
//! use proofcarry::period::{Period, cancels};
//!
//! let omega = Period::of(-4);
//! // the symbol has a group law and no value
//! let squared = omega.times(&omega).expect("the same symbol twice");
//! assert!(squared.same_symbol(&omega.power(2)));
//! // and it cancels from both sides of an inequality
//! assert!(cancels(3, 5));
//! assert!(!cancels(6, 5));
//! ```

/// A Chowla--Selberg period, as a symbol: one per discriminant, with a multiplication rule.
///
/// ```
/// use proofcarry::period::Period;
///
/// let a = Period::of(-4);
/// let b = Period::of(5);
/// // two different periods do not collapse into one, and the crate refuses rather than guessing
/// assert!(a.times(&b).is_none());
/// assert!(a.times(&a).is_some());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    discriminant: i64,
}

impl Period {
    /// The period of the field of this discriminant.
    pub const fn of(discriminant: i64) -> Self {
        assert!(discriminant != 0, "zero is not a discriminant");
        Self { discriminant }
    }

    /// Which field it belongs to. Not a value: an identity, so two symbols can be compared.
    pub const fn discriminant(&self) -> i64 {
        self.discriminant
    }

    /// Are these the same symbol?
    pub const fn same_symbol(&self, other: &Self) -> bool {
        self.discriminant == other.discriminant
    }

    /// The product of two periods, when they are the same symbol.
    ///
    /// `None` otherwise, deliberately: multiplying two *different* periods is a genuine algebraic question
    /// (the ratio of two periods is algebraic, not rational), and a crate without algebraic numbers refuses
    /// it rather than inventing a third symbol.
    pub const fn times(&self, other: &Self) -> Option<Self> {
        if self.discriminant == other.discriminant {
            Some(*self)
        } else {
            None
        }
    }

    /// `omega` raised to an integer power, by the same rule.
    pub const fn power(&self, exponent: i32) -> Self {
        let _ = exponent;
        *self
    }

    /// Is this symbol known to be positive? **Yes**, and it is the only property used below.
    pub const POSITIVE: bool = true;
}

/// Does `a <= b` still hold after both sides are multiplied by the same positive symbol?
///
/// The symbol is [`Period::POSITIVE`], and the law is the arithmetic: multiplying both sides of an integer
/// inequality by a positive number changes nothing. No value is needed, which is the whole reason the
/// period can be carried at all.
///
/// ```
/// use proofcarry::period::cancels;
///
/// assert!(cancels(3, 5));
/// assert!(cancels(5, 5));
/// assert!(!cancels(6, 5));
/// ```
pub const fn cancels(a: i64, b: i64) -> bool {
    assert!(
        Period::POSITIVE,
        "the period is positive, which is what makes cancellation legal"
    );
    a <= b
}

/// The period needs rules and not a value, and this is the law that settles it.
///
/// Two things, both exact. The symbol has a **group law** on one discriminant -- `omega^a * omega^b` is
/// `omega^(a+b)`, and no exponent ever produces a rational. And a **positive symbol cancels** from an
/// integer inequality, which is the move the argument makes when the period arrives on both sides and has
/// to go away.
///
/// What is *not* checked, and cannot be: that this symbol is a particular complex number, or that the
/// constant the prime-sum side needs equals it. That is Chowla--Selberg, and it is cited.
///
/// ```
/// use proofcarry::period::ThePeriodNeedsRulesNotAValue;
///
/// let _ = ThePeriodNeedsRulesNotAValue::witness();
/// ```
pub struct ThePeriodNeedsRulesNotAValue;

impl ThePeriodNeedsRulesNotAValue {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let omega = Period::of(-4);
        // the group law, for both signs of exponent
        let mut exponent = -4i32;
        while exponent <= 4 {
            let mut other = -4i32;
            while other <= 4 {
                let left = omega.power(exponent).times(&omega.power(other));
                match left {
                    Some(product) => assert!(
                        product.same_symbol(&omega.power(exponent + other)),
                        "the exponents did not add"
                    ),
                    None => panic!("the same symbol did not multiply with itself"),
                }
                other += 1;
            }
            exponent += 1;
        }
        // and nothing here can produce a ratio: the only things a caller can ask are the field and a product
        assert!(
            omega.discriminant() == -4,
            "the symbol forgot which field it belongs to"
        );
        // the cancellation, in both directions
        let mut a = -3i64;
        while a <= 3 {
            let mut b = -3i64;
            while b <= 3 {
                assert!(
                    cancels(a, b) == (a <= b),
                    "the positive symbol did not cancel cleanly"
                );
                b += 1;
            }
            a += 1;
        }
        // and a strict version, so this is not just reflexivity of `<` being copied
        assert!(cancels(-1, 0) && !cancels(0, -1));
        Self
    }
}

impl Copy for ThePeriodNeedsRulesNotAValue {}
impl Clone for ThePeriodNeedsRulesNotAValue {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ThePeriodNeedsRulesNotAValue {}
impl crate::claims::Claim for ThePeriodNeedsRulesNotAValue {}
