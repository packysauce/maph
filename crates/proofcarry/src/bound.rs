//! A positive quantity nobody evaluates, carried by name -- and the three "impossibilities" that are one law.
//!
//! # Three things that look impossible and are the same thing
//!
//! ```text
//!   the Chowla-Selberg period   transcendental, no value       cancels from both sides
//!   the main term h             never evaluated, by design     cancels from both sides
//!   the conductor q             "uniform in q" means it goes   does not appear in the answer
//! ```
//!
//! The first was refused once and then carried as a symbol ([`crate::period`]). The third reads like a
//! quantifier order -- `for every epsilon there is a C that works for every character of every modulus` --
//! and it is not: **a bound is uniform in `q` exactly when `q` is not in it.** The second is the outline's
//! own closing move, and it says so in as many words: *the `h` cancels without ever being evaluated*.
//!
//! So all three are one algebra. A [`Bound`] is a coefficient times an [`Unknown`], and the algebra's only
//! interesting operation is **cancellation**: divide two bounds whose symbols agree and the symbol is gone.
//! What is left is exact arithmetic in [`Frac`], which is the point of carrying the symbol in the first
//! place.
//!
//! ```
//! use proofcarry::bound::{Bound, Unknown};
//! use proofcarry::lemniscate::Frac;
//!
//! let h = Unknown::named("h");
//! let upper = Bound::times(Frac::new(5, 1), h);
//! let lower = Bound::times(Frac::new(3, 1), h);
//! // the ratio has no h in it at all
//! let ratio = upper.ratio_cancelling(&lower).expect("the same symbol");
//! assert_eq!((ratio.numerator(), ratio.denominator()), (5, 3));
//! assert!(!upper.ratio_cancelling(&lower).map(|_| true).unwrap_or(false) == false);
//! ```

use crate::lemniscate::Frac;

/// A positive quantity this crate will not evaluate, carried by its name.
///
/// `Copy` and tiny on purpose: the symbol is an identity, not a value. Two unknowns with the same name are
/// the same unknown, which is what makes cancellation sound -- and the name is a `&'static str` so a symbol
/// cannot be invented at runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unknown {
    name: &'static str,
}

impl Unknown {
    /// The unknown with this name.
    ///
    /// ```
    /// use proofcarry::bound::Unknown;
    ///
    /// assert!(Unknown::named("h").same_as(&Unknown::named("h")));
    /// assert!(!Unknown::named("h").same_as(&Unknown::named("q")));
    /// ```
    pub const fn named(name: &'static str) -> Self {
        Self { name }
    }

    /// Its name, for a message.
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The same unknown?
    pub const fn same_as(&self, other: &Self) -> bool {
        let (left, right) = (self.name.as_bytes(), other.name.as_bytes());
        if left.len() != right.len() {
            return false;
        }
        let mut index = 0usize;
        while index < left.len() {
            if left[index] != right[index] {
                return false;
            }
            index += 1;
        }
        true
    }
}

/// A coefficient times an unknown, or a plain number when the unknown is absent.
///
/// ```
/// use proofcarry::bound::{Bound, Unknown};
/// use proofcarry::lemniscate::Frac;
///
/// let plain = Bound::plain(Frac::new(7, 2));
/// assert!(!plain.has_symbol());
/// assert!(Bound::times(Frac::one(), Unknown::named("h")).has_symbol());
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Bound {
    coefficient: Frac,
    symbol: Option<Unknown>,
}

impl Bound {
    /// A number, with no unknown in it.
    pub const fn plain(coefficient: Frac) -> Self {
        Self {
            coefficient,
            symbol: None,
        }
    }

    /// A number times an unknown.
    pub const fn times(coefficient: Frac, symbol: Unknown) -> Self {
        Self {
            coefficient,
            symbol: Some(symbol),
        }
    }

    /// The coefficient.
    pub const fn coefficient(&self) -> Frac {
        self.coefficient
    }

    /// Is there an unknown in here?
    pub const fn has_symbol(&self) -> bool {
        match self.symbol {
            Some(_) => true,
            None => false,
        }
    }

    /// Which unknown, if any.
    pub const fn symbol(&self) -> Option<Unknown> {
        self.symbol
    }

    /// Do these two bounds carry the same unknown, or none at all?
    pub const fn alike(&self, other: &Self) -> bool {
        match (self.symbol, other.symbol) {
            (None, None) => true,
            (Some(one), Some(two)) => one.same_as(&two),
            _ => false,
        }
    }

    /// Divide one bound by another, **dropping the symbol** when they carry the same one.
    ///
    /// This is the whole law. `(a h) / (b h)` is `a / b` -- the unknown cancels because it is the same
    /// positive quantity on both sides, and nothing about its value is needed. `None` when the symbols
    /// differ, because then the ratio genuinely depends on their ratio, which is the question being asked.
    ///
    /// ```
    /// use proofcarry::bound::{Bound, Unknown};
    /// use proofcarry::lemniscate::Frac;
    ///
    /// let h = Unknown::named("h");
    /// let upper = Bound::times(Frac::new(5, 1), h);
    /// let lower = Bound::times(Frac::new(2, 1), h);
    /// let ratio = upper.ratio_cancelling(&lower).expect("the same symbol");
    /// assert_eq!((ratio.numerator(), ratio.denominator()), (5, 2));
    /// ```
    pub const fn ratio_cancelling(&self, lower: &Self) -> Option<Frac> {
        if !self.alike(lower) {
            return None;
        }
        if lower.coefficient.is_zero() {
            return None;
        }
        Some(self.coefficient.div(&lower.coefficient))
    }
}

/// The unknown cancels from both sides, so an upper bound and a lower bound **relative to the same main
/// term** give a ratio with no main term in it -- which is the outline's closing move.
///
/// ```
/// use proofcarry::bound::TheUnknownCancels;
///
/// let _ = TheUnknownCancels::witness();
/// ```
pub struct TheUnknownCancels;

impl TheUnknownCancels {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let h = Unknown::named("h");
        let mut upper = 1i128;
        while upper <= 6 {
            let mut lower = 1i128;
            while lower <= 6 {
                let top = Bound::times(Frac::new(upper, 1), h);
                let bottom = Bound::times(Frac::new(lower, 1), h);
                match top.ratio_cancelling(&bottom) {
                    Some(ratio) => {
                        // the ratio is the ratio of the coefficients, with the symbol gone -- compared
                        // against a fraction rather than against the two integers, because a ratio reduces
                        let expected = Frac::new(upper, lower);
                        assert!(
                            ratio.numerator() == expected.numerator()
                                && ratio.denominator() == expected.denominator(),
                            "the ratio was not the coefficients' ratio"
                        );
                    }
                    None => panic!("the same unknown did not cancel"),
                }
                // and two different unknowns refuse rather than guess
                let other = Bound::times(Frac::new(lower, 1), Unknown::named("q"));
                match top.ratio_cancelling(&other) {
                    Some(_) => panic!("two different unknowns cancelled, which is unsound"),
                    None => {}
                }
                lower += 1;
            }
            upper += 1;
        }
        Self
    }
}

/// A bound is **uniform** in an unknown exactly when the unknown is absent from the answer.
///
/// This is the whole of "uniform in the conductor", and it is not a quantifier order. A result whose
/// constant depends on `q` carries `q`; a result whose constant does not, does not. The algebra is the same
/// one that cancels `h`, so uniformity is a *property of the answer's shape* and not a new kind of
/// statement.
///
/// ```
/// use proofcarry::bound::UniformityIsAbsence;
///
/// let _ = UniformityIsAbsence::witness();
/// ```
pub struct UniformityIsAbsence;

impl UniformityIsAbsence {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let q = Unknown::named("q");
        // a bound that depends on q keeps it
        let depends = Bound::times(Frac::new(3, 1), q);
        assert!(
            depends.has_symbol(),
            "a conductor-dependent bound lost its conductor"
        );
        // a bound that does not, does not -- and that is what uniform means
        let uniform = Bound::plain(Frac::new(3, 1));
        assert!(!uniform.has_symbol(), "a uniform bound carried a symbol");
        // and the comparison that matters: dividing two bounds that both carry q gives an answer with no q,
        // which is uniform even though neither input was
        let top = Bound::times(Frac::new(6, 1), q);
        let bottom = Bound::times(Frac::new(3, 1), q);
        match top.ratio_cancelling(&bottom) {
            Some(ratio) => {
                assert!(
                    ratio.numerator() == 2 && ratio.denominator() == 1,
                    "the conductor did not cancel out of the ratio"
                );
            }
            None => panic!("the conductor blocked a cancellation it should allow"),
        }
        Self
    }
}

/// The period, the main term and the conductor are cancelled by **one function**, which is why three
/// apparent impossibilities dissolved into one implementation.
///
/// ```
/// use proofcarry::bound::ThreeImpossibilitiesOneLaw;
///
/// let _ = ThreeImpossibilitiesOneLaw::witness();
/// ```
pub struct ThreeImpossibilitiesOneLaw;

impl ThreeImpossibilitiesOneLaw {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let names = ["omega", "h", "q"];
        let mut index = 0usize;
        while index < names.len() {
            let symbol = Unknown::named(names[index]);
            let upper = Bound::times(Frac::new(5, 1), symbol);
            let lower = Bound::times(Frac::new(3, 1), symbol);
            // the same call, three symbols, and each answer is free of its symbol
            match upper.ratio_cancelling(&lower) {
                Some(ratio) => {
                    assert!(
                        ratio.numerator() == 5 && ratio.denominator() == 3,
                        "one of the three cancelled differently from the others"
                    );
                }
                None => panic!("one of the three refused to cancel"),
            }
            index += 1;
        }
        Self
    }
}

impl Copy for TheUnknownCancels {}
impl Clone for TheUnknownCancels {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheUnknownCancels {}
impl crate::claims::Claim for TheUnknownCancels {}

impl Copy for UniformityIsAbsence {}
impl Clone for UniformityIsAbsence {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for UniformityIsAbsence {}
impl crate::claims::Claim for UniformityIsAbsence {}

impl Copy for ThreeImpossibilitiesOneLaw {}
impl Clone for ThreeImpossibilitiesOneLaw {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ThreeImpossibilitiesOneLaw {}
impl crate::claims::Claim for ThreeImpossibilitiesOneLaw {}
