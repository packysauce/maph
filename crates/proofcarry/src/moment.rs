//! The second moment, and the reason it is a **count** and not an average.
//!
//! # The tool two blocked nodes needed and neither listed
//!
//! [The outline](../docs/alpoge-claude.md) says theorem B is *"a second-moment argument shows a controlled
//! number of translates fill almost all of the target space"*, and a zero-density estimate for quadratic twists
//! is the same technology over a family of characters. Neither was on the table, because "second moment" does
//! not look like a tool -- it looks like a definition. It is a tool, and the reason is one inequality:
//!
//! ```text
//!   the number of members at least t   <=   the second moment / t^2
//! ```
//!
//! That is Markov's inequality, and it converts an **average** into a **count**. A small second moment does not
//! tell you what a typical member is; it tells you that **most members cannot be large**, and "most" is exactly
//! what "enough forms" and "almost every twist" need.
//!
//! # Why this crate can hold it
//!
//! Markov's inequality is exact arithmetic over a finite family: no distribution, no probability space, and no
//! limit. [`ASecondMomentBoundsACount`] checks it by counting, and the count is the whole content.
//!
//! And the second moment already appears in this crate under three other names, which is the point of giving it
//! one:
//!
//! ```text
//!   crate::gradient::MeanSquareBoundsTheValue     a mean square bounding a value
//!   crate::spectrum::ParsevalForBits              a second moment computed two ways
//!   crate::unitary::TheDFTMatrixIsUnitary         the same, as a matrix identity
//! ```
//!
//! [`ParsevalIsTheSecondMomentComputedTwoWays`] says that out loud, because a reader who meets three of them
//! separately will implement a fourth.
//!
//! ```
//! use proofcarry::moment::{count_at_least, second_moment};
//!
//! // one large member and five small ones: the moment is dominated by the large one
//! let family = [10, 1, 1, 1, 1, 1];
//! assert_eq!(second_moment(family), 105);
//! // and no more than 105/100 members are at least ten -- which is one
//! assert!(count_at_least(family, 10) * 100 <= second_moment(family));
//! ```

/// The sum of squares of a family.
///
/// ```
/// use proofcarry::moment::second_moment;
///
/// assert_eq!(second_moment([1, 2, 3]), 14);
/// assert_eq!(second_moment([0, 0, 0]), 0);
/// ```
pub const fn second_moment<const SIZE: usize>(family: [i64; SIZE]) -> i64 {
    let mut total = 0i64;
    let mut index = 0usize;
    while index < SIZE {
        total += family[index] * family[index];
        index += 1;
    }
    total
}

/// How many members have magnitude at least `threshold`.
///
/// The magnitude, not the value, so a family straddling zero is counted honestly.
///
/// ```
/// use proofcarry::moment::count_at_least;
///
/// assert_eq!(count_at_least([3, -4, 0, 1], 3), 2);
/// assert_eq!(count_at_least([3, -4, 0, 1], 5), 0);
/// ```
pub const fn count_at_least<const SIZE: usize>(family: [i64; SIZE], threshold: i64) -> i64 {
    assert!(threshold >= 0, "a threshold is a magnitude");
    let mut count = 0i64;
    let mut index = 0usize;
    while index < SIZE {
        let member = if family[index] < 0 {
            -family[index]
        } else {
            family[index]
        };
        if member >= threshold {
            count += 1;
        }
        index += 1;
    }
    count
}

/// The sum, which is what a *first* moment knows.
///
/// ```
/// use proofcarry::moment::total;
///
/// assert_eq!(total([1, 2, 3]), 6);
/// assert_eq!(total([3, 2, 1]), 6);
/// ```
pub const fn total<const SIZE: usize>(family: [i64; SIZE]) -> i64 {
    let mut sum = 0i64;
    let mut index = 0usize;
    while index < SIZE {
        sum += family[index];
        index += 1;
    }
    sum
}

/// Markov's inequality, exactly: **the number of large members is bounded by the second moment.**
///
/// `count(t) * t * t <= sum of squares`, for every whole threshold. This is the whole engine of a
/// second-moment argument, and it is arithmetic -- the estimate is not statistical, it is a count.
///
/// ```
/// use proofcarry::moment::ASecondMomentBoundsACount;
///
/// let _ = ASecondMomentBoundsACount::witness();
/// ```
pub struct ASecondMomentBoundsACount;

impl ASecondMomentBoundsACount {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        let mut checked = 0usize;
        while which < FAMILIES.len() {
            let family = FAMILIES[which];
            let moment = second_moment(family);
            let mut threshold = 1i64;
            while threshold <= 12 {
                let count = count_at_least(family, threshold);
                assert!(
                    count * threshold * threshold <= moment,
                    "the count of large members exceeded the second moment's bound"
                );
                checked += 1;
                threshold += 1;
            }
            which += 1;
        }
        assert!(checked > 0, "no family was swept");
        // and the bound is attained, so it is not vacuous: one member at t with nothing else
        let tight = [3, 0, 0, 0];
        assert!(
            count_at_least(tight, 3) * 9 == second_moment(tight),
            "the bound was not tight"
        );
        // while two families with the same first moment have different second ones, which is why the second
        // moment is a different fact and not a refinement of the first
        // both sum to nine, and their second moments are 39 and 21
        let flat = [1, 1, 1, 6];
        let other = [3, 2, 2, 2];
        assert!(
            total(flat) == total(other),
            "the two families do not share a first moment"
        );
        assert!(
            second_moment(flat) != second_moment(other),
            "the second moments agreed, so the families were the same in both"
        );
        Self
    }
}

/// The families the claims sweep: a spike, a flat one, a straddling one, and a growing one.
pub const FAMILIES: [[i64; 4]; 5] = [
    [3, 0, 0, 0],
    [1, 1, 1, 6],
    [3, 1, 1, 3],
    [-4, 2, 0, 1],
    [1, 2, 3, 4],
];

/// Parseval *is* the second moment computed two ways, so the three places it appears are one fact.
///
/// `sum of |X(k)|^2 = N * sum of |x(j)|^2` for the DFT of `x` -- the same number computed in the time domain and
/// in the frequency domain. Written as a matrix identity it is `F F* = N I`; written as an average it is
/// "the mean square of the spectrum is the mean square of the signal". All three are this claim.
///
/// ```
/// use proofcarry::moment::ParsevalIsTheSecondMomentComputedTwoWays;
///
/// let _ = ParsevalIsTheSecondMomentComputedTwoWays::witness();
/// ```
pub struct ParsevalIsTheSecondMomentComputedTwoWays;

impl ParsevalIsTheSecondMomentComputedTwoWays {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        while which < SEQUENCES.len() {
            let sequence = SEQUENCES[which];
            let spectrum = crate::unitary::dft::<crate::gauss::Zeta4, 4>(sequence);
            // the frequency-domain moment, as a whole number
            let mut spectral = 0i64;
            let mut k = 0usize;
            while k < 4 {
                match spectrum[k].squared_modulus() {
                    Some(value) => spectral += value,
                    None => panic!("a spectral entry had no whole squared modulus"),
                }
                k += 1;
            }
            // the time-domain moment, scaled by the transform's own N
            let time = second_moment(sequence);
            assert!(
                spectral == 4 * time,
                "Parseval failed: the two ways of computing the moment disagreed"
            );
            which += 1;
        }
        Self
    }
}

/// The sequences Parseval is checked on, including one with negative entries.
pub const SEQUENCES: [[i64; 4]; 4] = [[1, 0, 0, 0], [1, 2, 3, 4], [3, -1, 4, -1], [-2, 0, 2, 0]];

impl Copy for ASecondMomentBoundsACount {}
impl Clone for ASecondMomentBoundsACount {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ASecondMomentBoundsACount {}
impl crate::claims::Claim for ASecondMomentBoundsACount {}

impl Copy for ParsevalIsTheSecondMomentComputedTwoWays {}
impl Clone for ParsevalIsTheSecondMomentComputedTwoWays {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ParsevalIsTheSecondMomentComputedTwoWays {}
impl crate::claims::Claim for ParsevalIsTheSecondMomentComputedTwoWays {}
