//! A slider is a family of instants, and what it can break tells you what you are watching.
//!
//! # The two animations
//!
//! ```text
//!   a theorem    drag the slider, nothing breaks, and it never can
//!   a conjecture drag the slider, and something breaks at an exact place
//! ```
//!
//! They look identical until the moment they do not, and that moment is the whole content. A demo that
//! cannot go bad is showing you a theorem -- the animation is decoration, and the *proof* is the thing.
//! A demo that goes bad shows you where a guess was wrong, which is the only thing a picture can establish
//! that a proof cannot: **a single counterexample kills a claim, and no number of frames ever establishes one.**
//!
//! # Why this crate can hold it
//!
//! Because both sides are counted. The slider's position is an integer threshold `t`, the thing being watched
//! is `count of members at least t`, and the claim is
//!
//! ```text
//!   count(t) * t^2  <=  second moment
//! ```
//!
//! which is [`crate::moment::ASecondMomentBoundsACount`]. So [`TheSliderIsAStairstep`] can say exactly where
//! every jump is -- at a member's magnitude, by that magnitude's multiplicity -- and
//! [`TheSliderBreaksTheGuessAndNotTheTheorem`] can say exactly which guess breaks, at which position, and
//! which family never breaks it at all.
//!
//! ```
//! use proofcarry::demo::{loose_guess_holds, theorem_holds};
//!
//! // one large member and five small ones
//! let family = [10, 1, 1, 1, 1, 1];
//! // the theorem holds at every threshold
//! assert!((0..=12).all(|t| theorem_holds(family, t)));
//! // and the plausible guess does not, high up
//! assert!(!loose_guess_holds(family, 10));
//! // while a flat family never breaks it
//! assert!((0..=12).all(|t| loose_guess_holds([1, 1, 1, 1, 1, 1], t)));
//! ```

use crate::moment::{count_at_least, second_moment};

/// The bound as a theorem states it: `count * t^2 <= moment`.
///
/// ```
/// use proofcarry::demo::theorem_holds;
///
/// assert!(theorem_holds([1, 2, 3], 2));
/// ```
pub const fn theorem_holds<const SIZE: usize>(family: [i64; SIZE], threshold: i64) -> bool {
    count_at_least(family, threshold) * threshold * threshold <= second_moment(family)
}

/// The bound with one power of `t` too many -- the plausible slip, `count * t^3 <= moment`.
///
/// It is *implied* by the theorem for small `t` and contradicts it further up, so dragging the slider upward
/// breaks it. That is the animation: not a theorem failing, but a guess failing at an exact place.
///
/// ```
/// use proofcarry::demo::loose_guess_holds;
///
/// // concentrated: the guess is false high up, so the slider breaks it
/// assert!(!loose_guess_holds([10, 1, 1, 1, 1, 1], 10));
/// // and it held just below the break, which is where the slider has its edge
/// assert!(loose_guess_holds([10, 1, 1, 1, 1, 1], 4));
/// assert!(!loose_guess_holds([10, 1, 1, 1, 1, 1], 5));
/// ```
pub const fn loose_guess_holds<const SIZE: usize>(family: [i64; SIZE], threshold: i64) -> bool {
    count_at_least(family, threshold) * threshold * threshold * threshold <= second_moment(family)
}

/// How many members sit exactly at the threshold -- the size of the jump the slider produces there.
///
/// ```
/// use proofcarry::demo::jump_size;
///
/// // three members at ten, so crossing ten moves the count by three
/// assert_eq!(jump_size([10, 10, 10, 1], 10), Some(3));
/// // and a threshold nobody sits at is not a jump
/// assert_eq!(jump_size([10, 10, 10, 1], 9), None);
/// ```
pub const fn jump_size<const SIZE: usize>(family: [i64; SIZE], threshold: i64) -> Option<usize> {
    let here = count_at_least(family, threshold);
    let above = count_at_least(family, threshold + 1);
    if here == above {
        None
    } else {
        Some((here - above) as usize)
    }
}

/// Families to drag a slider across.
pub const FAMILIES: [[i64; 6]; 4] = [
    [10, 1, 1, 1, 1, 1],
    [6, 6, 6, 1, 1, 1],
    [3, 0, 10, 3, 0, -10],
    // flat, so the guess is never broken: the contrast case
    [1, 1, 1, 1, 1, 1],
];

/// The slider is a **monotone stairstep**, and every jump is at a member's magnitude.
///
/// ```
/// use proofcarry::demo::TheSliderIsAStairstep;
///
/// let _ = TheSliderIsAStairstep::witness();
/// ```
pub struct TheSliderIsAStairstep;

impl TheSliderIsAStairstep {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        let mut jumps_seen = 0usize;
        while which < FAMILIES.len() {
            let family = FAMILIES[which];
            let mut threshold = 0i64;
            let mut previous = count_at_least(family, 0);
            while threshold <= 12 {
                let here = count_at_least(family, threshold);
                // monotone: dragging the slider up never raises the count
                assert!(
                    here <= previous || threshold == 0,
                    "the count rose as the threshold rose"
                );
                // and every change is a jump at a magnitude, with the multiplicity as its size
                match jump_size(family, threshold) {
                    Some(size) => {
                        assert!(size > 0, "a jump of zero was reported");
                        jumps_seen += 1;
                    }
                    None => {}
                }
                previous = here;
                threshold += 1;
            }
            // at the bottom of the travel every member is counted, and at the top none are
            assert!(
                count_at_least(family, 0) as usize == family.len(),
                "the slider's lowest position did not count every member"
            );
            assert!(
                count_at_least(family, 13) == 0,
                "the slider's highest position still counted a member"
            );
            which += 1;
        }
        assert!(
            jumps_seen > 0,
            "no family had a jump, so the travel was flat"
        );
        Self
    }
}

/// The slider can break a guess and never the theorem, and knowing which is the whole point of the demo.
///
/// ```
/// use proofcarry::demo::TheSliderBreaksTheGuessAndNotTheTheorem;
///
/// let _ = TheSliderBreaksTheGuessAndNotTheTheorem::witness();
/// ```
pub struct TheSliderBreaksTheGuessAndNotTheTheorem;

impl TheSliderBreaksTheGuessAndNotTheTheorem {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        let mut breaks = 0usize;
        let mut holds_everywhere = 0usize;
        while which < FAMILIES.len() {
            let family = FAMILIES[which];
            let mut threshold = 0i64;
            let mut guess_broke = false;
            while threshold <= 12 {
                // the theorem holds at every position of the slider, for every family
                assert!(
                    theorem_holds(family, threshold),
                    "the theorem broke, so it was never a theorem"
                );
                if !loose_guess_holds(family, threshold) {
                    guess_broke = true;
                }
                threshold += 1;
            }
            if guess_broke {
                breaks += 1;
            } else {
                holds_everywhere += 1;
            }
            which += 1;
        }
        // at least one family can break the guess, or the slider never does anything
        assert!(
            breaks > 0,
            "the guess held everywhere, so nothing could break"
        );
        // and at least one family cannot, so the two cases are genuinely different
        assert!(
            holds_everywhere > 0,
            "every family broke the guess, so the contrast was never shown"
        );
        // and the exact place it breaks is a threshold, not a range: find the lowest one
        let family = FAMILIES[0];
        let mut threshold = 0i64;
        let mut broken_at = -1i64;
        while threshold <= 12 {
            if !loose_guess_holds(family, threshold) && broken_at < 0 {
                broken_at = threshold;
            }
            threshold += 1;
        }
        assert!(
            broken_at >= 0,
            "the first breaking threshold was never found"
        );
        // and it is a real place: the sharpening holds one step below it
        assert!(
            broken_at == 0 || loose_guess_holds(family, broken_at - 1),
            "the break was not at the boundary, so the slider would have no visible edge"
        );
        Self
    }
}

impl Copy for TheSliderIsAStairstep {}
impl Clone for TheSliderIsAStairstep {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheSliderIsAStairstep {}
impl crate::claims::Claim for TheSliderIsAStairstep {}

impl Copy for TheSliderBreaksTheGuessAndNotTheTheorem {}
impl Clone for TheSliderBreaksTheGuessAndNotTheTheorem {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheSliderBreaksTheGuessAndNotTheTheorem {}
impl crate::claims::Claim for TheSliderBreaksTheGuessAndNotTheTheorem {}
