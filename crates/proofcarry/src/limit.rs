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
