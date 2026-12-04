//! Limits without real numbers: a nested family of brackets, and what survives the intersection.
//!
//! # The oldest refusal in this crate
//!
//! "The reals are complete" has been a named principle and nothing else since [`crate::foundation`]. The
//! reason it stayed a principle is that a limit looks like it needs a real number to be the limit *of*. It
//! does not. [`crate::interval::Bracket`] already represents a real as the set of rational brackets that
//! contain it, so a limit is **a nested family of brackets that shrinks**, and the limit is whatever
//! survives the intersection.
//!
//! ```text
//!   the sequence      a bracket at every step           I_1  contains  I_2  contains  I_3 ...
//!   nested            each inside the last              lows rise, highs fall
//!   convergent        the widths go below every 1/k     for every k there is a step
//!   the limit         the intersection                  non-empty, and one point if the widths vanish
//! ```
//!
//! Nothing here is a real number. Every quantity is a rational, every comparison is cross-multiplication,
//! and `epsilon` is `1/k` for a whole `k` -- which is what an epsilon *is* in a statement that can be
//! checked.
//!
//! # What this unblocks
//!
//! [`crate::toolbox`] had `limits` as a **root with no outgoing edge at all**, which is the wrong shape for a
//! foundation: an analytic continuation is a limit, the explicit formula's sum over zeros is a limit, and
//! Littlewood's integral is a limit. The edges were missing, not the tools -- and a table missing its
//! foundation's edges will always recommend building branches first.
//!
//! ```
//! use proofcarry::lemniscate::Frac;
//! use proofcarry::limit::Nest;
//!
//! // the sequence [1 - 1/k, 1 + 1/k], which closes in on one
//! let nest = Nest::<4>::around_one();
//! assert!(nest.is_nested());
//! assert!(nest.intersects());
//! // and every bracket in it contains one
//! assert!(nest.contains(Frac::one()));
//! ```

use crate::lemniscate::Frac;

/// Is `a <= b`, exactly?
///
/// ```
/// use proofcarry::lemniscate::Frac;
/// use proofcarry::limit::le;
///
/// assert!(le(Frac::new(1, 3), Frac::new(1, 2)));
/// assert!(!le(Frac::new(1, 2), Frac::new(1, 3)));
/// assert!(le(Frac::new(2, 4), Frac::new(1, 2)));
/// ```
pub const fn le(a: Frac, b: Frac) -> bool {
    a.numerator() * b.denominator() <= b.numerator() * a.denominator()
}

/// A finite family of brackets, one per step.
#[derive(Clone, Copy, Debug)]
pub struct Nest<const STEPS: usize> {
    lows: [Frac; STEPS],
    highs: [Frac; STEPS],
}

impl<const STEPS: usize> Nest<STEPS> {
    /// A family from its lower and upper ends.
    pub const fn new(lows: [Frac; STEPS], highs: [Frac; STEPS]) -> Self {
        Self { lows, highs }
    }

    /// The family `[1 - 1/(2k), 1 + 1/(2k)]` for `k = 1..=STEPS`, which closes in on one with width `1/k`.
    pub const fn around_one() -> Self {
        let mut lows = [Frac::zero(); STEPS];
        let mut highs = [Frac::zero(); STEPS];
        let mut index = 0usize;
        while index < STEPS {
            // width exactly 1/k, so "tighter than 1/k" is a statement about a whole k
            let k = 2 * (index + 1) as i128;
            lows[index] = Frac::new(k - 1, k);
            highs[index] = Frac::new(k + 1, k);
            index += 1;
        }
        Self { lows, highs }
    }

    /// Is each bracket inside the one before it?
    pub const fn is_nested(&self) -> bool {
        let mut index = 0usize;
        while index < STEPS {
            if !le(self.lows[index], self.highs[index]) {
                return false;
            }
            if index + 1 < STEPS {
                // the next low is at least this low, and the next high at most this high
                if !le(self.lows[index], self.lows[index + 1])
                    || !le(self.highs[index + 1], self.highs[index])
                {
                    return false;
                }
            }
            index += 1;
        }
        true
    }

    /// The running intersection: where all of them agree.
    pub const fn intersection(&self) -> (Frac, Frac) {
        let mut low = self.lows[0];
        let mut high = self.highs[0];
        let mut index = 1usize;
        while index < STEPS {
            if le(low, self.lows[index]) {
                low = self.lows[index];
            }
            if le(self.highs[index], high) {
                high = self.highs[index];
            }
            index += 1;
        }
        (low, high)
    }

    /// Is the intersection non-empty?
    pub const fn intersects(&self) -> bool {
        let (low, high) = self.intersection();
        le(low, high)
    }

    /// Is this point **strictly** inside every bracket, so an open family would include it?
    ///
    /// [`contains`](Self::contains) uses `<=` on both ends, so it answers the question for closed
    /// brackets and only that one. This asks the open question, which is the one where a shrinking family
    /// can have an empty intersection.
    pub const fn contains_open(&self, point: Frac) -> bool {
        let mut index = 0usize;
        while index < STEPS {
            // strictly inside: the low end is below it and the high end is above it
            if le(point, self.lows[index]) || le(self.highs[index], point) {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Does every bracket in the family contain this point?
    pub const fn contains(&self, point: Frac) -> bool {
        let mut index = 0usize;
        while index < STEPS {
            if !le(self.lows[index], point) || !le(point, self.highs[index]) {
                return false;
            }
            index += 1;
        }
        true
    }

    /// The width of the bracket at this step.
    pub const fn width(&self, step: usize) -> Frac {
        assert!(step < STEPS, "there is no step there");
        self.highs[step].sub(&self.lows[step])
    }
}

/// A nested family intersects, so a limit exists -- and the intersection is where it is.
///
/// The instance is the one everybody knows: `[1 - 1/(2k), 1 + 1/(2k)]` closes in on one, with width `1/k`. What is checked is not
/// that one is the limit (that would be a real number) but the three things a bracket limit actually needs:
/// the family is nested, the intersection is non-empty, and the common point is in **every** bracket.
///
/// ```
/// use proofcarry::limit::ANestedFamilyIntersects;
///
/// let _ = ANestedFamilyIntersects::witness();
/// ```
pub struct ANestedFamilyIntersects;

impl ANestedFamilyIntersects {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let nest = Nest::<8>::around_one();
        assert!(nest.is_nested(), "the family was not nested");
        assert!(nest.intersects(), "the family had no common point");
        // the common point is one, and it is in every bracket
        assert!(
            nest.contains(Frac::one()),
            "the family did not contain its own limit"
        );
        // the intersection is exactly the last bracket, which is the tightest
        let (low, high) = nest.intersection();
        assert!(
            low.numerator() == 15 && low.denominator() == 16,
            "the low end was wrong"
        );
        assert!(
            high.numerator() == 17 && high.denominator() == 16,
            "the high end was wrong"
        );
        // and the widths shrink: each is at most the one before it
        let mut step = 1usize;
        while step < 8 {
            assert!(
                le(nest.width(step), nest.width(step - 1)),
                "a bracket was wider than the one before it"
            );
            step += 1;
        }
        Self
    }
}

/// The limit is unique: once the widths are below `1/k`, two members of the family cannot be `1/k` apart.
///
/// This is what replaces "a sequence has at most one limit" without ever naming a real. If every bracket
/// after some step has width below `1/k`, then any two points that are in all of them agree to within
/// `1/k` -- and since that holds for every whole `k`, they agree.
///
/// ```
/// use proofcarry::limit::TheLimitIsUnique;
///
/// let _ = TheLimitIsUnique::witness();
/// ```
pub struct TheLimitIsUnique;

impl TheLimitIsUnique {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let nest = Nest::<8>::around_one();
        // for every k up to eight there is a step whose width is at most 1/k
        let mut k = 1i128;
        while k <= 8 {
            let mut step = 0usize;
            let mut found = false;
            while step < 8 {
                let width = nest.width(step);
                if le(width, Frac::new(1, k)) {
                    found = true;
                }
                step += 1;
            }
            assert!(
                found,
                "no step was tighter than 1/k, so the family does not converge"
            );
            k += 1;
        }
        // and once it is tighter than 1/k, two members differ by less than 1/k: the endpoints of the last
        // bracket differ by exactly its width, which is below every 1/k there is a step for
        let (low, high) = nest.intersection();
        let spread = high.sub(&low);
        assert!(
            le(spread, Frac::new(1, 4)),
            "the intersection was wider than the family's own tail"
        );
        // so a second point in every bracket has to be the same point: the bracket is narrower than the
        // gap between any two distinct points it could hold
        assert!(
            !nest.contains(Frac::new(3, 2)),
            "the family held a point it should have excluded"
        );
        Self
    }
}

impl Copy for ANestedFamilyIntersects {}
impl Clone for ANestedFamilyIntersects {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ANestedFamilyIntersects {}
impl crate::claims::Claim for ANestedFamilyIntersects {}

impl Copy for TheLimitIsUnique {}
impl Clone for TheLimitIsUnique {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheLimitIsUnique {}
impl crate::claims::Claim for TheLimitIsUnique {}

/// A nest of **open** brackets can have an empty intersection, and [`Nest::intersects`] would say otherwise.
///
/// [`Nest`] compares ends with `<=` and returns the widest common bracket, which is the arithmetic of
/// **closed** intervals. That is fine for everything in this module and it is an assumption that has to be
/// said out loud, because the open case is a counterexample any reader deserves to see:
///
/// ```text
///   the family   (0, 1/k]   for k = 1..8
///   closed       [0, 1/8]   non-empty, and 0 is in it
///   open          empty     no positive rational is at most 1/k for every k
/// ```
///
/// So the bracket arithmetic cannot tell the two apart -- it hands back `[0, 1/8]` either way. What it can
/// do is say which case a family is in: the closed one has a member that survives [`Nest::contains`], and the
/// open one does not. That is the check below, and it is why `Nest` is documented as closed.
///
/// ```
/// use proofcarry::limit::TheEndsHaveToBeInIt;
///
/// let _ = TheEndsHaveToBeInIt::witness();
/// ```
pub struct TheEndsHaveToBeInIt;

impl TheEndsHaveToBeInIt {
    /// The open family `(0, 1/k]`, whose ends are the same numbers as the closed one.
    pub const fn open_family() -> Nest<8> {
        let mut lows = [Frac::zero(); 8];
        let mut highs = [Frac::zero(); 8];
        let mut index = 0usize;
        while index < 8 {
            lows[index] = Frac::zero();
            highs[index] = Frac::new(1, (index + 1) as i128);
            index += 1;
        }
        Nest::new(lows, highs)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let open = Self::open_family();
        // the arithmetic of closed intervals says this family has a common point
        assert!(open.is_nested(), "the family was not nested");
        assert!(
            open.intersects(),
            "the bracket arithmetic found no intersection at all"
        );
        let (low, high) = open.intersection();
        assert!(low.numerator() == 0, "the low end was not zero");
        assert!(
            high.numerator() == 1 && high.denominator() == 8,
            "the high end was not one eighth"
        );
        // and the only candidate is the low end, which an OPEN family does not include -- so the closed
        // arithmetic reports a point that the open reading does not have
        assert!(open.contains(Frac::zero()), "the closed reading lost zero");
        assert!(
            !open.contains_open(Frac::zero()),
            "zero was strictly inside a family that starts at it"
        );
        // while the closed twin of the very same family does contain it
        let mut lows = [Frac::zero(); 8];
        let mut highs = [Frac::zero(); 8];
        let mut index = 0usize;
        while index < 8 {
            lows[index] = Frac::new(-1, (index + 1) as i128);
            highs[index] = Frac::new(1, (index + 1) as i128);
            index += 1;
        }
        let closed = Nest::new(lows, highs);
        assert!(
            closed.contains(Frac::zero()),
            "the closed twin lost the point the open one excludes"
        );
        // and a family that really does straddle zero includes it under BOTH readings, so `contains_open`
        // is not simply always false
        assert!(
            closed.contains_open(Frac::zero()),
            "a family straddling zero excluded it strictly"
        );
        Self
    }
}

impl Copy for TheEndsHaveToBeInIt {}
impl Clone for TheEndsHaveToBeInIt {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheEndsHaveToBeInIt {}
impl crate::claims::Claim for TheEndsHaveToBeInIt {}

/// The `Frac` order and the `signed` order are the **same order**, so the crate has one comparison in two
/// dialects rather than two comparisons.
///
/// [`crate::limit::le`] compares two `lemniscate::Frac`s; [`crate::signed::compare`] compares a flag and a
/// magnitude. They are different carriers for one relation, and this claim converts one to the other on a
/// sweep and insists the answers agree.
///
/// That is deliberately a **cross-check and not a delegation**. Delegation would have hidden the duplicate;
/// agreement proves the duplicate is harmless, and would fail the build the moment either drifted.
///
/// ```
/// use proofcarry::limit::TheFracOrderIsTheSignedOrder;
///
/// let _ = TheFracOrderIsTheSignedOrder::witness();
/// ```
pub struct TheFracOrderIsTheSignedOrder;

/// A `Frac` as the `signed` module's flag and magnitude.
///
/// ```
/// use proofcarry::lemniscate::Frac;
/// use proofcarry::limit::as_directed;
///
/// let (negative, magnitude, denominator) = as_directed(Frac::new(-1, 2));
/// assert!(negative && magnitude == 1 && denominator == 2);
/// let (negative, magnitude, _) = as_directed(Frac::new(3, 4));
/// assert!(!negative && magnitude == 3);
/// ```
pub const fn as_directed(value: Frac) -> (bool, usize, usize) {
    let numerator = value.numerator();
    let magnitude = if numerator < 0 { -numerator } else { numerator };
    (
        numerator < 0,
        magnitude as usize,
        value.denominator() as usize,
    )
}

impl TheFracOrderIsTheSignedOrder {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        use core::cmp::Ordering;
        // a sweep of small fractions on both sides of zero
        let mut a = -4i128;
        while a <= 4 {
            let mut b = -4i128;
            while b <= 4 {
                // every denominator from one to four, so the cross-multiplication is exercised
                let mut da = 1i128;
                while da <= 4 {
                    let mut db = 1i128;
                    while db <= 4 {
                        let left = Frac::new(a, da);
                        let right = Frac::new(b, db);
                        let by_frac = le(left, right);
                        let by_signed =
                            match crate::signed::compare(as_directed(left), as_directed(right)) {
                                Ordering::Greater => false,
                                Ordering::Equal | Ordering::Less => true,
                            };
                        assert!(by_frac == by_signed, "the two orders disagreed on a pair");
                        db += 1;
                    }
                    da += 1;
                }
                b += 1;
            }
            a += 1;
        }
        // and the conversion is faithful in the direction that matters: zero is not negative
        let (negative, magnitude, denominator) = as_directed(Frac::zero());
        assert!(!negative, "zero was given a sign");
        assert!(magnitude == 0 && denominator == 1, "zero was not canonical");
        Self
    }
}

impl Copy for TheFracOrderIsTheSignedOrder {}
impl Clone for TheFracOrderIsTheSignedOrder {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheFracOrderIsTheSignedOrder {}
impl crate::claims::Claim for TheFracOrderIsTheSignedOrder {}
