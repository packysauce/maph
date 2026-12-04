//! Numbers with a direction.
//!
//! The tower counts upwards and refuses to go below zero: `Minus` is a subtraction
//! that will not underflow. That is right for counting and wrong for the plane,
//! where a character takes the value `-1` and a zero sits at `-2`.
//!
//! # The design call
//!
//! The sign is a **wrapper**, not a change to the tower. `Minus` keeps refusing to
//! underflow, because a refusal is information; a directed number is a different
//! object, and it says so in its name. Nothing about counting gets weaker.
//!
//! The canonical form is one flag, one magnitude, one denominator, with exactly
//! one zero: `+0/1`. A negative zero is refused, because two names for one number
//! is how comparisons start lying.
//!
//! # Which signed number, and why there are two
//!
//! The crate has two carriers for one idea, and they answer different questions:
//!
//! ```text
//!   Directed<NEGATIVE, N, D>   the sign is a TYPE     a statement: "this is negative"
//!   lemniscate::Frac           the sign is a VALUE    a number: add two, the sign falls out
//! ```
//!
//! **`Directed` is for claims about a sign.** `Directed<true, 1, 2>` is not a number that happens to be
//! negative; it *is* the assertion, and the crate's valve makes that cheap -- applying a type parameter is
//! free. It is the right carrier where a sign is *known* at the call site and where a negative zero must be
//! unrepresentable, which is why the compile-fail on `Directed<true, 0, 1>` is part of its contract.
//!
//! **`Frac` is for arithmetic.** A bracket's ends, a nest's lows and highs, a bound's coefficient -- none of
//! those has a sign known in advance, and a *computed* sign cannot be a type parameter: that is E0747, the
//! same wall [`crate::planes`] hits, and it is the reason a nest of eight brackets cannot be built out of
//! `Directed`.
//!
//! So the rule is the one the crate applies everywhere: **a type parameter for what is known, a value for
//! what is computed.** Nothing is decided by preference, and neither carrier replaces the other.
//!
//! # And the sign was here before this module was
//!
//! The beano layer already had signedness by proximity: [`crate::binary::Minus`] is a subtraction that
//! refuses to underflow and canonicalises `2 - 2` to `Zero` rather than `Twice<Zero>`. That is the *same*
//! decision this module makes explicit --
//!
//! ```text
//!   a negative magnitude is unrepresentable     binary: 0 - 1 does not typecheck
//!                                               signed: Directed<true, 0, 1> does not typecheck
//!   there is one zero, and it is unsigned       binary: 2 - 2 is Zero
//!                                               signed: +0/1, and -6/-8 folds to +3/4
//! ```
//!
//! -- so [`TheTwoCanonsAreOneRule`] puts the same numbers through both and insists they agree. What this
//! module added was not a sign; it was a **comparison**, and a place for the sign to be a type.
//!
//! # One order, two dialects
//!
//! [`compare`] is **the** signed order, and it lives here because comparing signed numbers is this module's
//! business. [`crate::limit::le`] is an adapter that compares two `Frac`s, and
//! [`crate::limit::TheFracOrderIsTheSignedOrder`] converts one dialect to the other across a sweep of
//! denominators and insists they agree -- a cross-check, not a delegation, because delegation would hide the
//! duplicate instead of proving it harmless.

use crate::ratio::gcd;

/// A fraction with a direction: `-N/D` when the flag is set, `+N/D` otherwise.
///
/// ```
/// use proofcarry::signed::Directed;
///
/// // -2, which the tower cannot say on its own
/// let minus_two = Directed::<true, 2, 1>::new();
/// assert!(minus_two.is_negative());
/// assert_eq!(minus_two.magnitude(), (2, 1));
///
/// // and +1/2, the ordinary kind
/// let half = Directed::<false, 1, 2>::new();
/// assert!(!half.is_negative());
/// ```
///
/// ```compile_fail
/// use proofcarry::signed::Directed;
/// // there is exactly one zero, and it is not negative
/// const NEG_ZERO: Directed<true, 0, 1> = Directed::<true, 0, 1>::new();
/// ```
pub struct Directed<const NEGATIVE: bool, const N: usize, const D: usize>;

impl<const NEGATIVE: bool, const N: usize, const D: usize> Directed<NEGATIVE, N, D> {
    /// The number, provided it is in canonical form.
    pub const fn new() -> Self {
        assert!(D != 0, "a fraction needs a denominator");
        assert!(gcd(N, D) == 1, "the magnitude must be in lowest terms");
        assert!(
            !(NEGATIVE && N == 0),
            "there is one zero, and it is not negative"
        );
        Self
    }

    /// Is it below zero?
    pub const fn is_negative(&self) -> bool {
        NEGATIVE
    }

    /// Is it zero?
    pub const fn is_zero(&self) -> bool {
        N == 0
    }

    /// The size, without the direction.
    pub const fn magnitude(&self) -> (usize, usize) {
        (N, D)
    }

    /// The same number, pointing the other way.
    pub const fn negated(&self) -> (bool, usize, usize) {
        if N == 0 {
            (false, 0, 1)
        } else {
            (!NEGATIVE, N, D)
        }
    }
}

impl<const NEGATIVE: bool, const N: usize, const D: usize> Copy for Directed<NEGATIVE, N, D> {}
impl<const NEGATIVE: bool, const N: usize, const D: usize> Clone for Directed<NEGATIVE, N, D> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Add two directed fractions, as triples `(negative, numerator, denominator)`.
///
/// ```
/// use proofcarry::signed::add;
///
/// // -2 + 3 = 1
/// assert_eq!(add((true, 2, 1), (false, 3, 1)).0, false);
/// assert_eq!(add((true, 2, 1), (false, 3, 1)).1, 1);
///
/// // -2 + 1 = -1
/// assert_eq!(add((true, 2, 1), (false, 1, 1)), (true, 1, 1));
/// ```
pub const fn add(a: (bool, usize, usize), b: (bool, usize, usize)) -> (bool, usize, usize) {
    let left = a.1 * b.2;
    let right = b.1 * a.2;
    let denominator = a.2 * b.2;
    let (negative, numerator) = if a.0 == b.0 {
        (a.0, left + right)
    } else if left >= right {
        (a.0, left - right)
    } else {
        (b.0, right - left)
    };
    canonical(negative, numerator, denominator)
}

/// Multiply two directed fractions.
///
/// ```
/// use proofcarry::signed::multiply;
///
/// // (-1/2) * (-1/2) = 1/4
/// assert_eq!(multiply((true, 1, 2), (true, 1, 2)), (false, 1, 4));
/// ```
pub const fn multiply(a: (bool, usize, usize), b: (bool, usize, usize)) -> (bool, usize, usize) {
    canonical(a.0 != b.0, a.1 * b.1, a.2 * b.2)
}

/// Put a triple into the one canonical shape: lowest terms, and a zero that is
/// not negative.
pub const fn canonical(
    negative: bool,
    numerator: usize,
    denominator: usize,
) -> (bool, usize, usize) {
    assert!(denominator != 0, "a fraction needs a denominator");
    let divisor = gcd(numerator, denominator);
    if numerator == 0 {
        (false, 0, 1)
    } else if divisor == 0 {
        (negative, numerator, denominator)
    } else {
        (negative, numerator / divisor, denominator / divisor)
    }
}

/// Turn a directed fraction upside down.
///
/// The reason exponents need a sign: `p^-s` is `1/p^s`, so a negative exponent is a
/// reciprocal, and a reciprocal of a directed number points the same way.
///
/// ```
/// use proofcarry::signed::reciprocal;
///
/// assert_eq!(reciprocal((true, 2, 3)), (true, 3, 2));
/// assert_eq!(reciprocal((false, 4, 1)), (false, 1, 4));
/// ```
pub const fn reciprocal(a: (bool, usize, usize)) -> (bool, usize, usize) {
    assert!(a.1 != 0, "zero has no reciprocal");
    canonical(a.0, a.2, a.1)
}

/// Compare two directed numbers, exactly.
///
/// The missing operation. `signed` had addition, multiplication, reciprocals and a canonical form, and no
/// way to ask **which of two comes first** -- which is why [`crate::limit`] grew a comparison of its own on
/// `lemniscate::Frac`. One signed comparison belongs here, next to the sign, and everything else should use
/// it.
///
/// The cases are the sign first and the magnitudes second: a negative is below a non-negative, two
/// non-negatives compare by cross-multiplication, and two negatives compare the other way round.
///
/// ```
/// use core::cmp::Ordering;
/// use proofcarry::signed::compare;
///
/// assert_eq!(compare((false, 1, 3), (false, 1, 2)), Ordering::Less);
/// assert_eq!(compare((true, 1, 3), (false, 1, 2)), Ordering::Less);
/// // two negatives: the larger magnitude is the smaller number
/// assert_eq!(compare((true, 1, 2), (true, 1, 3)), Ordering::Less);
/// assert_eq!(compare((true, 1, 2), (false, 1, 2)), Ordering::Less);
/// ```
pub const fn compare(a: (bool, usize, usize), b: (bool, usize, usize)) -> core::cmp::Ordering {
    let a_nil = a.1 == 0;
    let b_nil = b.1 == 0;
    if a_nil && b_nil {
        return core::cmp::Ordering::Equal;
    }
    // a negative is below everything that is not, and zero is not negative
    match (a.0 && !a_nil, b.0 && !b_nil) {
        (true, false) => return core::cmp::Ordering::Less,
        (false, true) => return core::cmp::Ordering::Greater,
        _ => {}
    }
    // the magnitudes, cross-multiplied; two negatives have the order reversed
    let left = a.1 * b.2;
    let right = b.1 * a.2;
    if left == right {
        return core::cmp::Ordering::Equal;
    }
    let upward = left < right;
    if a.0 && !a_nil {
        if upward {
            core::cmp::Ordering::Greater
        } else {
            core::cmp::Ordering::Less
        }
    } else if upward {
        core::cmp::Ordering::Less
    } else {
        core::cmp::Ordering::Greater
    }
}

/// The directed numbers are **ordered**, which is what lets them carry a bracket's ends.
///
/// `signed` could add, multiply, invert and canonicalise, and could not answer "which is smaller". The
/// claim sweeps the cases that make a sign comparison wrong in practice: negative against positive of the
/// same magnitude, two negatives, and zero under both flags.
///
/// ```
/// use proofcarry::signed::DirectedNumbersAreOrdered;
///
/// let _ = DirectedNumbersAreOrdered::witness();
/// ```
pub struct DirectedNumbersAreOrdered;

impl DirectedNumbersAreOrdered {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        use core::cmp::Ordering;
        // a negative is below the same magnitude positive
        assert!(matches!(
            compare((true, 1, 2), (false, 1, 2)),
            Ordering::Less
        ));
        // and two negatives compare the other way round from their magnitudes: minus a half is BELOW
        // minus a third, even though a half is above a third
        assert!(matches!(
            compare((true, 1, 2), (true, 1, 3)),
            Ordering::Less
        ));
        // zero is the same number under either flag, and below every positive
        assert!(matches!(
            compare((false, 0, 1), (true, 0, 1)),
            Ordering::Equal
        ));
        assert!(matches!(
            compare((true, 0, 1), (false, 1, 9)),
            Ordering::Less
        ));
        // the order is total on a sweep: exactly one of less, equal, greater, and transitive on a chain
        let mut a = -3i64;
        while a <= 3 {
            let mut b = -3i64;
            while b <= 3 {
                let left = (a < 0, a.unsigned_abs() as usize, 1);
                let right = (b < 0, b.unsigned_abs() as usize, 1);
                let order = compare(left, right);
                let expected = if a < b {
                    Ordering::Less
                } else if a == b {
                    Ordering::Equal
                } else {
                    Ordering::Greater
                };
                assert!(
                    matches!((order, expected), (Ordering::Less, Ordering::Less))
                        || matches!((order, expected), (Ordering::Equal, Ordering::Equal))
                        || matches!((order, expected), (Ordering::Greater, Ordering::Greater)),
                    "the order disagreed with the integers"
                );
                b += 1;
            }
            a += 1;
        }
        Self
    }
}

impl Copy for DirectedNumbersAreOrdered {}
impl Clone for DirectedNumbersAreOrdered {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for DirectedNumbersAreOrdered {}
impl crate::claims::Claim for DirectedNumbersAreOrdered {}

/// The beano layer and this one make the **same** canonicalisation decision, and neither is new.
///
/// [`crate::binary::Minus`] is signedness by proximity: a subtraction that refuses to underflow, and that
/// canonicalises `2 - 2` to `Zero` rather than `Twice<Zero>`. This module is the same rule with the sign
/// made explicit:
///
/// ```text
///   binary::Minus   0 - 1 does not typecheck      2 - 2 is Zero, never Twice<Zero>
///   signed            -0 does not typecheck        +0/1 is the only zero
///   Frac              -0/7 is 0/1                 -6/-8 is +3/4, because two minuses cancel
/// ```
///
/// Two refusals of the same thing -- **a negative magnitude** -- and one canonical form of the same thing,
/// **a single unsigned zero**. The beano layer gets it from the shape of the type, and this one from the
/// flag plus `gcd`, and they had better agree: the claim below puts the same numbers through both.
///
/// The interesting case is a **double negation**, because that is where a sign rule is usually wrong:
/// `-6/-8` is `+3/4` in `Frac` because the denominator's sign is folded in, and `(true,3,1) * (true,1,4)`
/// is `(false,3,4)` here because two negatives multiply to a positive. Same answer, different machinery.
///
/// ```
/// use proofcarry::signed::TheTwoCanonsAreOneRule;
///
/// let _ = TheTwoCanonsAreOneRule::witness();
/// ```
pub struct TheTwoCanonsAreOneRule;

impl TheTwoCanonsAreOneRule {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the beano layer's canonical zero: two minus two is Zero, and zero is unsigned by construction
        type TwoMinusTwo =
            <crate::binary::number!(2) as crate::binary::Minus<crate::binary::number!(2)>>::Output;
        let beano = crate::binary::count::<TwoMinusTwo>();
        assert!(beano == 0, "the beano layer's 2 - 2 was not zero");
        // and the result is the canonical Zero rather than a doubled zero, which `count` cannot see --
        // the shape is checked by naming the type
        let _: TwoMinusTwo = crate::binary::Zero;
        // this layer's canonical zero, from a denominator that wanted to sign it
        let (negative, magnitude, denominator) =
            crate::limit::as_directed(crate::lemniscate::Frac::new(0, -7));
        assert!(!negative, "a zero took a sign");
        assert!(
            magnitude == 0 && denominator == 1,
            "the zero was not canonical"
        );
        // the double negation, both ways
        let folded = crate::lemniscate::Frac::new(-6, -8);
        assert!(
            folded.numerator() == 3 && folded.denominator() == 4,
            "the double negation did not fold"
        );
        let (negative, magnitude, denominator) = multiply((true, 3, 1), (true, 1, 4));
        assert!(!negative, "two negatives did not give a positive");
        assert!(
            magnitude == 3 && denominator == 4,
            "the magnitudes did not multiply"
        );
        Self
    }
}

impl Copy for TheTwoCanonsAreOneRule {}
impl Clone for TheTwoCanonsAreOneRule {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheTwoCanonsAreOneRule {}
impl crate::claims::Claim for TheTwoCanonsAreOneRule {}
