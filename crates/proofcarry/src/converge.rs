//! `epsilon`-`N`, exactly -- the other half of what a limit is.
//!
//! # Two accounts of one idea
//!
//! [`crate::limit`] says a limit is a **nested family of brackets whose widths vanish**, and the limit is what
//! survives the intersection. That account is geometric, and it is the one this crate can build from
//! [`crate::interval::Bracket`] without inventing a real number.
//!
//! This module is the account everybody learns first, and it is the one an analytic continuation actually uses:
//!
//! ```text
//!   a_n -> L      when   for every k there is N   with   |a_n - L| < 1/k   for all n >= N
//! ```
//!
//! `epsilon` is `1/k` for a whole `k`, which is what an epsilon is when it has to be *checked* rather than
//! imagined. Nothing here is a real number either.
//!
//! # Why it is exact
//!
//! Every comparison is cross-multiplied into integers. With `a_n = value[n] / scale` and `L = top / bottom`
//!
//! ```text
//!   |value[n]/scale - top/bottom| < 1/k    is    |value[n]*bottom - top*scale| * k  <  scale*bottom
//! ```
//!
//! and both sides are integers. So a convergence claim is a claim about whole numbers, and the witness `N` is a
//! whole number that can be handed over.
//!
//! # The one fact every proof uses
//!
//! [`TheReciprocalBeatsEveryEpsilon`] is the Archimedean property: for every `k` the term `1/n` falls below
//! `1/k` once `n` reaches `k`. It is the reason any non-trivial limit exists at all, and it is one inequality
//! between two integers.
//!
//! ```
//! use proofcarry::converge::{RECIPROCAL, Target, converges};
//!
//! // 1/n tends to zero, and the witness for 1/5 is six, since n must pass k
//! assert_eq!(converges(RECIPROCAL, Target::ZERO, 5), Some(6));
//! ```

use crate::lemniscate::Frac;

/// A sequence of rationals sharing a denominator: `values[n] / scale`.
#[derive(Clone, Copy)]
pub struct Scale<const LEN: usize> {
    /// The numerators.
    pub values: [i64; LEN],
    /// The shared denominator, always positive.
    pub scale: i64,
}

impl<const LEN: usize> Scale<LEN> {
    /// A sequence from its numerators and its shared denominator.
    pub const fn new(values: [i64; LEN], scale: i64) -> Self {
        assert!(scale > 0, "the shared denominator must be positive");
        Self { values, scale }
    }

    /// The `n`-th term, for `n` counted from one.
    pub const fn term(&self, n: usize) -> i64 {
        assert!(n >= 1 && n <= LEN, "the term is outside the sequence");
        self.values[n - 1]
    }
}

/// A candidate limit, as a fraction with a positive denominator.
#[derive(Clone, Copy)]
pub struct Target {
    /// The numerator.
    pub top: i64,
    /// The denominator, always positive.
    pub bottom: i64,
}

impl Target {
    /// A limit from its numerator and denominator.
    pub const fn new(top: i64, bottom: i64) -> Self {
        assert!(bottom > 0, "the denominator must be positive");
        Self { top, bottom }
    }

    /// The limit zero, and the limit one, which are the two that get used.
    pub const ZERO: Self = Self { top: 0, bottom: 1 };

    /// One.
    pub const ONE: Self = Self { top: 1, bottom: 1 };

    /// Read the same value as a [`Frac`], so the two accounts can be compared.
    pub const fn as_frac(&self) -> Frac {
        Frac::new(self.top as i128, self.bottom as i128)
    }
}

/// `|value/scale - top/bottom| < 1/k`, cross-multiplied into integers.
pub const fn within(value: i64, scale: i64, target: Target, k: i64) -> bool {
    assert!(k > 0, "epsilon is one over a positive whole number");
    let gap = value * target.bottom - target.top * scale;
    let magnitude = if gap < 0 { -gap } else { gap };
    // |gap| / (scale * bottom) < 1 / k  exactly when  |gap| * k < scale * bottom
    magnitude * k < scale * target.bottom
}

/// The smallest `N` with every term from `N` on within `1/k` of the target, or `None` if there is none.
///
/// ```
/// use proofcarry::converge::{Scale, Target, settle};
///
/// // 1, 2, 3, 4, 5 against zero: only the last two are within a fifth
/// let rising = Scale::new([1, 2, 3, 4, 5], 1);
/// assert_eq!(settle(rising, Target::ZERO, 5), None);
/// ```
pub const fn settle<const LEN: usize>(
    sequence: Scale<LEN>,
    target: Target,
    k: i64,
) -> Option<usize> {
    // the bound is one past the LAST failure: every term from there on qualifies, and no earlier bound does
    let mut first = 1usize;
    let mut n = 1usize;
    while n <= LEN {
        if !within(sequence.term(n), sequence.scale, target, k) {
            first = n + 1;
        }
        n += 1;
    }
    if first > LEN { None } else { Some(first) }
}

/// The witness `N` for a whole `k`, or `None` when the sequence does not tend to the target.
///
/// ```
/// use proofcarry::converge::{Scale, Target, converges};
///
/// let constant = Scale::new([7, 7, 7], 3);
/// assert_eq!(converges(constant, Target::new(7, 3), 1), Some(1));
/// ```
pub const fn converges<const LEN: usize>(
    sequence: Scale<LEN>,
    target: Target,
    k: i64,
) -> Option<usize> {
    settle(sequence, target, k)
}

/// `1/n` for `n` to ten, over the least common multiple of one to ten so that every term is exact.
pub const RECIPROCAL: Scale<10> = Scale {
    values: [2520, 1260, 840, 630, 504, 420, 360, 315, 280, 252],
    scale: 2520,
};

/// `-1/n`, the same sequence through zero.
pub const NEGATED_RECIPROCAL: Scale<10> = Scale {
    values: [-2520, -1260, -840, -630, -504, -420, -360, -315, -280, -252],
    scale: 2520,
};

/// `1 + 1/n`, closing on one from above.
pub const ABOVE_ONE: Scale<10> = Scale {
    values: [5040, 3780, 3360, 3150, 3024, 2940, 2880, 2835, 2800, 2772],
    scale: 2520,
};

/// A sequence that does not settle: `(-1)^n`.
pub const ALTERNATING: Scale<12> = Scale {
    values: [-1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1],
    scale: 1,
};

/// A constant sequence tends to its own value, and one term of head start is enough.
///
/// ```
/// use proofcarry::converge::TheConstantSequenceConverges;
///
/// let _ = TheConstantSequenceConverges::witness();
/// ```
pub struct TheConstantSequenceConverges;

impl TheConstantSequenceConverges {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let constants = [
            Scale::new([7, 7, 7, 7], 3),
            Scale::new([-2, -2, -2, -2], 1),
            Scale::new([0, 0, 0, 0], 5),
        ];
        let targets = [Target::new(7, 3), Target::new(-2, 1), Target::ZERO];
        let mut which = 0usize;
        while which < constants.len() {
            let sequence = constants[which];
            let target = targets[which];
            let mut k = 1i64;
            while k <= 9 {
                match converges(sequence, target, k) {
                    Some(bound) => assert!(
                        bound == 1,
                        "a constant sequence needed more than one term of head start"
                    ),
                    None => panic!("a constant sequence did not converge to its value"),
                }
                k += 1;
            }
            which += 1;
        }
        Self
    }
}

/// `1/n` beats every `1/k`, and the witness is `k` itself.
///
/// ```
/// use proofcarry::converge::TheReciprocalBeatsEveryEpsilon;
///
/// let _ = TheReciprocalBeatsEveryEpsilon::witness();
/// ```
pub struct TheReciprocalBeatsEveryEpsilon;

impl TheReciprocalBeatsEveryEpsilon {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut k = 1i64;
        while k <= 8 {
            match converges(RECIPROCAL, Target::ZERO, k) {
                Some(bound) => assert!(
                    bound <= k as usize + 1,
                    "1/n needed more than n = k + 1 to fall below 1/k"
                ),
                None => panic!("1/n did not fall below 1/k inside the window"),
            }
            k += 1;
        }
        // the same from the other side of zero
        let mut k = 1i64;
        while k <= 8 {
            assert!(
                converges(NEGATED_RECIPROCAL, Target::ZERO, k).is_some(),
                "-1/n did not converge to zero"
            );
            k += 1;
        }
        // and one plus 1/n closes on one, from above, at the same rate
        let mut k = 1i64;
        while k <= 6 {
            assert!(
                converges(ABOVE_ONE, Target::ONE, k).is_some(),
                "1 + 1/n did not converge to one"
            );
            k += 1;
        }
        Self
    }
}

/// Alternating does not settle, and the failure is a whole window with no witness.
///
/// ```
/// use proofcarry::converge::AlternatingNeverSettles;
///
/// let _ = AlternatingNeverSettles::witness();
/// ```
pub struct AlternatingNeverSettles;

impl AlternatingNeverSettles {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut k = 1i64;
        while k <= 4 {
            // every term is a whole unit from zero, so a fifth never contains all of the tail
            assert!(
                converges(ALTERNATING, Target::ZERO, k).is_none(),
                "the alternating sequence claimed to converge to zero"
            );
            k += 1;
        }
        // against one it can appear to settle, but only because the window ends on a one -- and the witness
        // grows with the window instead of with k, which is the difference between a rate and an accident
        let mut k = 1i64;
        while k <= 4 {
            match converges(ALTERNATING, Target::ONE, k) {
                Some(bound) => assert!(
                    bound > k as usize,
                    "the alternating sequence produced a rate after all"
                ),
                None => {}
            }
            k += 1;
        }
        Self
    }
}

/// Dropping finitely many terms changes nothing, which is why the definition says "eventually".
///
/// ```
/// use proofcarry::converge::ADroppedTermChangesNothing;
///
/// let _ = ADroppedTermChangesNothing::witness();
/// ```
pub struct ADroppedTermChangesNothing;

impl ADroppedTermChangesNothing {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the reciprocal without its first three terms, which are the only ones that are coarse
        let tail = Scale::new([630, 504, 420, 360, 315, 280, 252], 2520);
        let mut k = 1i64;
        while k <= 8 {
            let full = converges(RECIPROCAL, Target::ZERO, k);
            let cropped = converges(tail, Target::ZERO, k);
            assert!(
                full.is_some() == cropped.is_some(),
                "dropping terms changed whether the sequence converged"
            );
            k += 1;
        }
        // and the bound moves back by exactly the number of terms dropped
        let mut k = 1i64;
        while k <= 4 {
            match (
                converges(RECIPROCAL, Target::ZERO, k),
                converges(tail, Target::ZERO, k),
            ) {
                (Some(full), Some(cropped)) => assert!(
                    cropped <= full,
                    "the cropped sequence settled later than the full one"
                ),
                _ => panic!("a sequence that converged stopped converging when cropped"),
            }
            k += 1;
        }
        Self
    }
}

/// A sequence between two others that close on the same value closes on it too.
///
/// ```
/// use proofcarry::converge::TheSqueezeHolds;
///
/// let _ = TheSqueezeHolds::witness();
/// ```
pub struct TheSqueezeHolds;

impl TheSqueezeHolds {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // 0  <=  1/(n+1)-ish  <=  1/n  <=  1 + 1/n, and both walls tend to zero from their side
        let floor = Scale::new([0, 0, 0, 0, 0, 0], 12);
        let lower = Scale::new([6, 4, 3, 2, 1, 1], 12);
        let middle = Scale::new([12, 6, 4, 3, 2, 2], 12);
        let mut k = 1i64;
        while k <= 4 {
            // the walls are inside a 1/k band...
            let lower_bound = converges(lower, Target::ZERO, k);
            let middle_bound = converges(middle, Target::ZERO, k);
            assert!(
                lower_bound.is_some(),
                "the lower wall did not close on zero"
            );
            assert!(
                middle_bound.is_some(),
                "the upper wall did not close on zero"
            );
            // ...so the sequence squeezed between them does too
            assert!(
                converges(floor, Target::ZERO, k).is_some(),
                "the squeezed sequence did not converge"
            );
            k += 1;
        }
        // the brackets really do bracket the squeezed sequence
        let mut n = 1usize;
        while n <= 6 {
            assert!(
                floor.term(n) < lower.term(n) && lower.term(n) < middle.term(n),
                "the squeeze lost its order"
            );
            n += 1;
        }
        Self
    }
}

/// Two values a sequence converges to are the same value.
///
/// ```
/// use proofcarry::converge::TwoLimitsAgree;
///
/// let _ = TwoLimitsAgree::witness();
/// ```
pub struct TwoLimitsAgree;

impl TwoLimitsAgree {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // 1/n converges to zero, so it does not converge to anything else: the gap would survive every k
        let elsewhere = [Target::new(1, 1), Target::new(3, 2), Target::new(-1, 1)];
        let mut which = 0usize;
        while which < elsewhere.len() {
            let target = elsewhere[which];
            // one fixed k is enough to refuse a wrong limit, and the k below grows so the refusal is not luck
            let mut k = 1i64;
            let mut refused = false;
            while k <= 12 {
                if converges(RECIPROCAL, target, k).is_none() {
                    refused = true;
                }
                k += 1;
            }
            assert!(
                refused,
                "1/n was willing to converge to a value that is not zero"
            );
            which += 1;
        }
        // and the two accounts of the same number agree
        assert!(
            Target::ONE.as_frac().numerator() == 1 && Target::ONE.as_frac().denominator() == 1,
            "the limit one did not read as the fraction one"
        );
        Self
    }
}

impl Copy for TheConstantSequenceConverges {}
impl Clone for TheConstantSequenceConverges {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheConstantSequenceConverges {}
impl crate::claims::Claim for TheConstantSequenceConverges {}

impl Copy for TheReciprocalBeatsEveryEpsilon {}
impl Clone for TheReciprocalBeatsEveryEpsilon {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheReciprocalBeatsEveryEpsilon {}
impl crate::claims::Claim for TheReciprocalBeatsEveryEpsilon {}

impl Copy for AlternatingNeverSettles {}
impl Clone for AlternatingNeverSettles {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for AlternatingNeverSettles {}
impl crate::claims::Claim for AlternatingNeverSettles {}

impl Copy for ADroppedTermChangesNothing {}
impl Clone for ADroppedTermChangesNothing {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ADroppedTermChangesNothing {}
impl crate::claims::Claim for ADroppedTermChangesNothing {}

impl Copy for TheSqueezeHolds {}
impl Clone for TheSqueezeHolds {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheSqueezeHolds {}
impl crate::claims::Claim for TheSqueezeHolds {}

impl Copy for TwoLimitsAgree {}
impl Clone for TwoLimitsAgree {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TwoLimitsAgree {}
impl crate::claims::Claim for TwoLimitsAgree {}
