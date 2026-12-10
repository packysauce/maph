//! A scale, carried in the type.
//!
//! `Frac` is exact and has no ceiling: its denominator is whatever the last operation left there, so a sum of twelve
//! terms of `zeta` accumulates a product of squares and runs out of `i128` before the mathematics does. `Fix` makes
//! the opposite trade: a fixed denominator, declared once, as a parameter.
//!
//! ```text
//!   Frac        an arbitrary denominator, exact           overflows
//!   Fix<FRAC>   a fixed denominator of 2^-FRAC            cannot hold 1/3
//! ```
//!
//! They are complements, not rivals. Neither is a float, and neither rounds silently: `Fix` is exact for every
//! **dyadic**, and dyadics are a subring of `Q`, so nothing here weakens a rule `Frac` or `Elem` keeps.
//!
//! # Precision is a parameter, like every other number in this crate
//!
//! `Modulo<N>`, `Chi<Q>`, `Root<Q, CEIL>` — the pattern is that what is *known* goes in the type and what is
//! *computed* stays a value. A precision is known at the call site, so `Fix<20>` is a different type from `Fix<8>`,
//! and adding them does not compile. Widening is available and is the only conversion that loses nothing.
//!
//! ```
//! use maph::fix::Fix;
//!
//! // a whole number at two scales is the same number
//! let coarse = Fix::<8>::from_int(1).widen::<16>();
//! assert_eq!(coarse.bits(), Fix::<16>::from_int(1).bits());
//! ```
//!
//! ```compile_fail
//! use maph::fix::Fix;
//! // a scale is part of the type: one `Fix` is not the other
//! let narrowed: Fix<8> = Fix::<16>::from_int(1);
//! # let _ = narrowed;
//! ```
//!
//! # What the scale buys, and what it costs
//!
//! At `FRAC = 20` a quarter is exact, a tenth is not, and the whole part has 43 bits left. That is the trade written
//! down: `2^FRAC` is the resolution and `i64::MAX >> FRAC` is the range, and which of those a computation needs is a
//! decision somebody has to make rather than a detail that happens at run time.
use maph_macros::maph;

/// A fixed-point number: an `i64` in units of `2^-FRAC`.
///
/// The scale is the parameter, so the number is exact at that scale and nowhere else. There is no zero-cost
/// conversion to a float and no `From` that loses precision; `to_f64` exists to print, and its name says so.
///
/// ```
/// use maph::fix::Fix;
///
/// let half = Fix::<8>::from_bits(128);      // 128 / 256
/// assert_eq!(half.whole(), 0);
/// assert_eq!(half.fraction_bits(), 128);
/// assert_eq!(Fix::<8>::from_int(3).bits(), 768);
/// ```
pub struct Fix<const FRAC: u32>(i64);

impl<const FRAC: u32> Fix<FRAC> {
    /// The number the bits already name, at this scale.
    pub const fn from_bits(bits: i64) -> Self {
        Self(bits)
    }

    /// A whole number, placed at this scale.
    pub const fn from_int(whole: i64) -> Self {
        assert!(FRAC < 62, "the scale leaves no room for a whole number");
        Self(whole << FRAC)
    }

    /// The bits, unchanged.
    pub const fn bits(self) -> i64 {
        self.0
    }

    /// The whole part, rounded toward negative infinity by the shift.
    pub const fn whole(self) -> i64 {
        self.0 >> FRAC
    }

    /// The bits below the point.
    pub const fn fraction_bits(self) -> i64 {
        assert!(FRAC < 62, "the scale is too large to mask");
        self.0 & ((1i64 << FRAC) - 1)
    }

    /// The value as a float, for printing. Not a conversion: a `f64` holds 53 bits, so a wide `Fix` loses some.
    pub const fn to_f64(self) -> f64 {
        (self.0 as f64) / ((1u64 << FRAC) as f64)
    }

    /// The same number at a finer scale, exactly.
    ///
    /// The one conversion that loses nothing, and the reason it is a method with a bound rather than an implicit
    /// coercion: narrowing would round, and rounding is what this crate refuses to do quietly.
    pub const fn widen<const TO: u32>(self) -> Fix<TO> {
        assert!(TO >= FRAC, "a scale can widen and not narrow");
        assert!(TO < 62, "the wider scale leaves no room for a whole number");
        Fix::<TO>(self.0 << (TO - FRAC))
    }
}

impl<const FRAC: u32> Copy for Fix<FRAC> {}
impl<const FRAC: u32> Clone for Fix<FRAC> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Add two values at the same scale, exactly.
///
/// Same scale means same unit, so this is one integer addition — no shift, no rounding, and overflow is the only way
/// it can be wrong.
pub const fn add(a: i64, b: i64) -> i64 {
    a + b
}

/// Subtract two values at the same scale, exactly.
pub const fn subtract(a: i64, b: i64) -> i64 {
    a - b
}

/// Multiply two values at the same scale, through an `i128` and back down.
///
/// The intermediate is not an optimisation: `i64 * i64` overflows at any useful scale, and in release that overflow
/// is silent. The shift **floors** rather than truncating toward zero, because `>>` on a negative is arithmetic —
/// which is a decision, and the reason [`MultiplicationKeepsTheThird`] states where the lost bit goes.
pub const fn multiply<const FRAC: u32>(a: i64, b: i64) -> i64 {
    ((a as i128 * b as i128) >> FRAC) as i64
}

/// Divide a value by a **whole** number, truncating toward zero.
///
/// One integer division at the same scale, so the truncation is a decision rather than an accident:
/// the part below one unit is lost, and a caller that needs it must carry it in a bound.
///
/// There is no division of one value by another value at this scale. Their ratio need not be a
/// dyadic, and this carrier is exact for dyadics only — which is the same fact as
/// [`unit_fraction_fits`], seen from the other side.
pub const fn divide_by_whole(a: i64, d: i64) -> i64 {
    assert!(d != 0, "a whole divisor cannot be zero");
    a / d
}

/// Is `1 / d` representable at this scale?
///
/// Exactly when `d` is a power of two no larger than `2^FRAC`. `2` is always representable (given a scale at all),
/// `3` never is — which is the whole difference between this carrier and `Frac`.
pub const fn unit_fraction_fits(d: i64, frac: u32) -> bool {
    if d <= 0 || frac >= 62 {
        return false;
    }
    let mut rest = d;
    while rest > 1 {
        if rest % 2 != 0 {
            return false;
        }
        rest /= 2;
    }
    // `d` is a power of two; it fits when its exponent is within the scale
    d <= 1i64 << frac
}

/// Addition at one scale is **exact**, which is what a fixed point is for.
///
/// A sweep, because the claim is about every pair and not about a specimen: adding at the same scale is one integer
/// addition, so the sum of two representable numbers is the number the integers say it is.
///
/// ```
/// use maph::fix::{add, Fix};
///
/// assert_eq!(add(Fix::<8>::from_int(3).bits(), Fix::<8>::from_int(4).bits()), 7 << 8);
/// ```
#[maph]
fn addition_at_one_scale_is_exact() {
    let mut a = -50i64;
    while a <= 50 {
        let mut b = -50i64;
        while b <= 50 {
            let sum = add(Fix::<8>::from_int(a).bits(), Fix::<8>::from_int(b).bits());
            assert!(
                sum == Fix::<8>::from_int(a + b).bits(),
                "adding at one scale was not the same as adding the integers"
            );
            b += 1;
        }
        a += 1;
    }
}

/// A third is **never** representable, at any scale.
///
/// `2^FRAC` is never divisible by three — the residue alternates 1, 2, 1, 2 — so no power-of-two denominator can name
/// a third. This is the sharp edge of the carrier and it is worth stating as a claim rather than a caveat: `Frac`
/// holds the third and overflows, `Fix` holds the range and cannot say the number.
///
/// ```
/// use maph::fix::unit_fraction_fits;
///
/// assert!(unit_fraction_fits(2, 1));   // a half, at a scale of a half
/// assert!(!unit_fraction_fits(2, 0));  // a scale of one has no room below it
/// assert!(!unit_fraction_fits(3, 40)); // and a third never fits
/// ```
#[maph]
fn a_third_is_never_representable() {
    let mut frac = 0u32;
    while frac <= 40 {
        assert!(
            !unit_fraction_fits(3, frac),
            "a third was representable at a power-of-two scale"
        );
        // and every dyadic is, once the scale is wide enough
        if frac >= 3 {
            assert!(
                unit_fraction_fits(8, frac),
                "an eighth was not representable at a scale that has room for it"
            );
        }
        frac += 1;
    }
}

/// The third, times three, comes back **one ulp short** — and the rounding is named.
///
/// At `FRAC = 8` the best name for a third is `85/256`. Multiplying by three gives `255/256`, not one. The claim fixes
/// which way it errs, because "close" is not a property: the product is short, the shift floors, and a computation
/// that iterates this will drift downward by a known amount rather than by an unknown one.
///
/// ```
/// use maph::fix::{multiply, Fix};
///
/// // 85/256, doubled
/// assert_eq!(multiply::<8>(85, 2 << 8), 170);
/// ```
#[maph]
fn multiplication_keeps_the_third() {
    let third = 85i64; // 85/256, the nearest name at FRAC = 8
    let product = multiply::<8>(third, Fix::<8>::from_int(3).bits());
    assert!(
        product == 255,
        "three times the nearest third was not 255/256 at this scale"
    );
    assert!(
        product != Fix::<8>::from_int(1).bits(),
        "three times the nearest third was exactly one after all"
    );
    // and the same product, at four times the scale, is a different number: the scale is part of the answer
    let fine = multiply::<10>(third << 2, Fix::<10>::from_int(3).bits());
    assert!(
        fine == 1020,
        "the finer scale did not give the finer product"
    );
}

/// The scales compose: multiplication by `2^FRAC` is exact, and by anything else is not.
#[maph]
fn multiplication_by_a_power_of_two_is_exact() {
    let mut a = -20i64;
    while a <= 20 {
        let mut shift = 0u32;
        while shift <= 4 {
            let scaled = multiply::<8>(Fix::<8>::from_int(a).bits(), 1i64 << (8 + shift));
            assert!(
                scaled == Fix::<8>::from_int(a << shift).bits(),
                "multiplying by a power of two lost something"
            );
            shift += 1;
        }
        a += 1;
    }
}
