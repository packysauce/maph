//! The braid word, compared against the geometry that counts it.
//!
//! [`crate::structure::braid`] holds the arithmetic: an exponent sum, a parity, half of it. This module holds the
//! comparison, because comparing needs the crossing counter and the counter lives here. The layer order says the same
//! thing from the other side — `structure` may not reach up into `geometry` — so the seam is a file boundary rather
//! than a tolerance in a debt table.
//!
//! Two claims. The first makes the link *derived* rather than chosen: `σ₁σ₁` is a word, and its closure is the square
//! Hopf link. The second separates a coincidence from a rule: double the word and the counted number doubles with it.
use maph_macros::maph;

use crate::structure::braid::{TheExponentSumIsTheLinking, linking};

///
/// Two ways to the same integer. The word says `σ₁σ₁` has exponent sum two, so two strands and linking number one.
/// The geometry says the two rectangles of [`crate::geometry::curve::A_SQUARE_HOPF_LINK`] cross twice with the same
/// sign, so half their signed total is one as well.
///
/// The second is a count and the first is an identity, so this is the rung where the *link type* stops being a
/// choice of rectangles and becomes the closure of a word. The sign may differ — a view's handedness can flip it,
/// which the crossing counter already knows — so the magnitudes are what must agree.
#[maph(subject = crate::subject::Algebra)]
pub struct TheTwoCrossingsCloseToTheLink;

impl TheTwoCrossingsCloseToTheLink {
    /// The word's answer: one.
    pub const fn from_the_word() -> i64 {
        TheExponentSumIsTheLinking::hopf_word_linking()
    }

    /// The geometry's answer, counted from the rectangles in a generic view.
    pub const fn from_the_geometry() -> i64 {
        let view = crate::geometry::curve::TheSquareHopfLinkIsCountedOnce::views()[1];
        match crate::geometry::curve::crossings(
            &view,
            &crate::geometry::curve::square(),
            &crate::geometry::curve::piercer(),
        )
        .linking_number()
        {
            Some(number) => number,
            None => 0,
        }
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let word = Self::from_the_word();
        let geometry = Self::from_the_geometry();
        assert!(
            word == 1,
            "the two-crossing word does not close with linking one"
        );
        assert!(
            geometry == 1 || geometry == -1,
            "the rectangles do not count as a link of one"
        );
        // the magnitudes agree; the sign belongs to the view's handedness, not to the link
        let magnitude = if geometry < 0 { -geometry } else { geometry };
        assert!(
            magnitude == word,
            "the word and the geometry disagree about how many times the strands link"
        );
        // and a single crossing is refused, so the refusal is structural
        assert!(
            TheExponentSumIsTheLinking::one_crossing_is_not_a_link(),
            "one crossing was closed into a link"
        );
        Self
    }
}

/// The claim that **the link number scales with the word**.
///
/// `σ₁σ₁` closes with linking number one. `σ₁σ₁σ₁σ₁` closes with two — the same two strands, wound one more time.
/// The word says so by the exponent sum, and the geometry has to agree: [`crate::geometry::curve::piercer_twice`]
/// goes through the first loop's disc twice, both times the same way, so the counted number must come back doubled.
///
/// This is the rung that separates *matching* from *scaling*. At one crossing, a counter and a word could agree by
/// coincidence. Here the word doubles and the count doubles with it, in every view that is not degenerate — and a
/// degenerate view refuses instead of guessing, which is the same discipline the crossing counter was built with.
#[maph(subject = crate::subject::Algebra)]
pub struct TheLinkNumberScalesWithTheWord;

impl TheLinkNumberScalesWithTheWord {
    /// The word's answer for four crossings one way.
    pub const fn from_the_word() -> i64 {
        match linking(4, 0) {
            Some(number) => number,
            None => 0,
        }
    }

    /// How many generic views count the given loop as a link of the expected magnitude, checking every view.
    pub const fn count_views(expected: i64, twice: bool) -> usize {
        let views = crate::geometry::curve::TheSquareHopfLinkIsCountedOnce::views();
        let mut agreeing = 0usize;
        let mut at = 0usize;
        while at < 4 {
            let loop_ = if twice {
                crate::geometry::curve::piercer_twice()
            } else {
                crate::geometry::curve::piercer()
            };
            let counted = crate::geometry::curve::crossings(
                &views[at],
                &crate::geometry::curve::square(),
                &loop_,
            );
            match counted.linking_number() {
                Some(number) => {
                    let magnitude = if number < 0 { -number } else { number };
                    assert!(
                        magnitude == expected,
                        "a generic view counted the loop as a link of the wrong number"
                    );
                    agreeing += 1;
                }
                None => {
                    // a view that cannot count must say so, and must have a degeneracy to blame
                    assert!(
                        counted.degenerate > 0,
                        "a view refused a linking number with no degeneracy to blame"
                    );
                }
            }
            at += 1;
        }
        agreeing
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let word = Self::from_the_word();
        assert!(word == 2, "four crossings one way do not wind twice");
        // the doubled loop counts as two wherever the view is generic
        assert!(
            Self::count_views(2, true) >= 1,
            "no view counted the doubled piercer as a link of two"
        );
        // and the single loop still counts as one, so the number follows the word
        assert!(
            Self::count_views(1, false) >= 1,
            "no view counted the single piercer as a link of one"
        );
        Self
    }
}
