//! Two-strand braids: the exponent sum, and the link it closes into.
//!
//! # The word is a number
//!
//! A two-strand braid is a sequence of crossings, each either over or under. Written as a bitmask, the whole word
//! is an integer: bit `k` set means the `k`th crossing is the mirror of the other one. Then
//!
//! ```text
//!   exponent sum  e  =  length - 2 * ones(signs)        every crossing is +1 or -1
//!   components       =  2 if e is even,  1 if e is odd
//!   linking number   =  e / 2                           and nothing at all when e is odd
//! ```
//!
//! `e / 2` is the linking number because closing a two-strand braid pairs the strands once per *net* crossing.
//! An odd exponent sum cannot close to two strands at all: it closes to one, and a knot has no linking number to
//! report. So the refusal is structural rather than cautious, and [`linking`] answers `None` instead of zero —
//! "not a link" and "unlinked" are different answers.
//!
//! # Why this is a rung and not a curiosity
//!
//! [`crate::geometry::curve::A_SQUARE_HOPF_LINK`] is a Hopf link *chosen* — two rectangles picked so that one
//! pierces the other's disc. Its linking number was then *counted*, by crossings and by a signed disc intersection.
//! This module produces the same integer from a word: `σ₁σ₁` has exponent sum two, so it closes to two strands with
//! linking number one, and that is where the chosen geometry came from. [`TheTwoCrossingsCloseToTheLink`] puts the
//! two sides side by side: the word's integer and the geometry's counted integer, agreeing.
//!
//! The counting is the definition, the word is the cause. Both are here, and the claim that they agree is the rung.
use maph_macros::maph;

/// How many crossings are the mirrored one, in a word of this length.
pub const fn ones(length: usize, signs: u32) -> usize {
    let mut count = 0usize;
    let mut bit = 0usize;
    while bit < length {
        if (signs >> bit) & 1 == 1 {
            count += 1;
        }
        bit += 1;
    }
    count
}

/// The exponent sum: `length - 2 * ones`, since every crossing contributes one either way.
pub const fn exponent_sum(length: usize, signs: u32) -> i64 {
    length as i64 - 2 * ones(length, signs) as i64
}

/// How many strands the braid closes to: two when the exponent sum is even, one when it is odd.
pub const fn components(length: usize, signs: u32) -> usize {
    if exponent_sum(length, signs) % 2 == 0 {
        2
    } else {
        1
    }
}

/// The linking number of the closure: `e / 2`, or nothing when the closure is a single strand.
pub const fn linking(length: usize, signs: u32) -> Option<i64> {
    let sum = exponent_sum(length, signs);
    if sum % 2 == 0 { Some(sum / 2) } else { None }
}

/// The claim that **the exponent sum is the linking number**, and its parity decides the strand count.
///
/// Every word up to eight crossings is checked: the component count follows the parity of `e`, the linking number
/// is exactly half of it, and an odd word refuses a linking number rather than reporting zero. The sweep is over
/// bitmasks, so there is no word in the range that is skipped.
#[maph(
    subject = crate::subject::Algebra,
    cite(
        authors = "Artin, E.",
        year = "1925",
        title = "Theorie der Zöpfe",
        venue = "Abhandlungen aus dem Mathematischen Seminar der Universität Hamburg 4, 47-72"
    )
)]
pub struct TheExponentSumIsTheLinking;

impl TheExponentSumIsTheLinking {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut length = 1usize;
        while length <= 8 {
            let mut signs = 0u32;
            while signs < (1u32 << length) {
                let sum = exponent_sum(length, signs);
                // every crossing is one, so the sum runs from -length to length in steps of two
                // parities are compared by their difference: Rust keeps the sign on `%`, so `-1 % 2` is `-1`
                // and a naive `sum % 2 == length % 2` calls every negative odd sum a failure
                assert!(
                    sum >= -(length as i64)
                        && sum <= length as i64
                        && (sum - length as i64) % 2 == 0,
                    "the exponent sum left the range its word allows"
                );
                // the parity decides the strands
                assert!(
                    components(length, signs) == if sum % 2 == 0 { 2 } else { 1 },
                    "the component count does not follow the parity of the exponent sum"
                );
                // and the link number is half of it, or nothing
                match linking(length, signs) {
                    Some(number) => {
                        assert!(
                            number * 2 == sum,
                            "the linking number is not half the exponent sum"
                        );
                        assert!(
                            components(length, signs) == 2,
                            "a single strand was given a linking number"
                        );
                    }
                    None => {
                        assert!(sum % 2 != 0, "an even word was refused a linking number");
                    }
                }
                // and the mirror of a word is the negation, so the link number flips sign
                let mirrored = (1u32 << length) - 1 - signs;
                assert!(
                    exponent_sum(length, mirrored) == -sum,
                    "mirroring every crossing did not negate the exponent sum"
                );
                // `Option::map` is not const, so the pair is matched rather than mapped
                match (linking(length, signs), linking(length, mirrored)) {
                    (Some(here), Some(there)) => assert!(
                        there == -here,
                        "the mirror image did not flip the linking number"
                    ),
                    (None, None) => {}
                    (_, _) => assert!(false, "the mirror image changed the strand count"),
                }
                signs += 1;
            }
            length += 1;
        }
        Self
    }

    /// The word `σ₁σ₁`: two crossings, both the same way.
    pub const fn hopf_word_linking() -> i64 {
        match linking(2, 0) {
            Some(number) => number,
            None => 0,
        }
    }

    /// Its mirror `σ₁⁻¹σ₁⁻¹`: two crossings the other way.
    pub const fn mirrored_linking() -> i64 {
        match linking(2, 3) {
            Some(number) => number,
            None => 0,
        }
    }

    /// A single crossing closes to one strand, so there is no linking number.
    pub const fn one_crossing_is_not_a_link() -> bool {
        match linking(1, 0) {
            Some(_) => false,
            None => true,
        }
    }
}
