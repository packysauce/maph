//! Where `Gamma` and `pi` meet, and the reason the pair is named rather than assumed.
//!
//! It lived in `analysis::symbol` because `pi` is the symbol it touches, and `symbol` was the crate's home for
//! constants. The claim needs the gamma table, so it stays in `analysis` and the rest of `symbol` went down to
//! `number::circle`.

use maph_macros::maph;

use crate::symbol::{Rule, contains, has_decimal};

/// Where `Gamma` and `pi` meet: the half-integer value.
///
/// `Gamma(1/2) = sqrt(pi)`, the third rule of [`Gamma::RULES`](crate::gamma::Gamma::RULES). Named here so that a
/// statement about the completed zeta function can say what it is standing on at the
/// one point where the two symbols touch.
///
/// ```
/// use maph::gamma::Gamma;
/// use maph::gamma_half::GammaAtHalf;
///
/// assert!(GammaAtHalf::rule().says.contains("square root of pi"));
/// assert_eq!(GammaAtHalf::rule().status, Gamma::RULES[2].status);
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct GammaAtHalf;

impl GammaAtHalf {
    /// Hand over the citation, or refuse.
    ///
    /// The mathematics is the Gaussian integral, which is analysis and not arithmetic, so what can be checked is the
    /// *citation*: the rule exists, it names a source, and the source is not a decimal pretending to be a meaning.
    pub const fn witness() -> Self {
        let rule = Self::rule();
        assert!(!rule.status.is_empty(), "a cited rule with no source");
        assert!(
            !has_decimal(rule.status),
            "the source is a decimal, which is a number pretending to be a meaning"
        );
        Self
    }

    /// The rule this rests on, found by content rather than by index.
    ///
    /// The gamma table moved from a symbol to a function, and an index is a fact about a table's order.
    pub const fn rule() -> Rule {
        let mut index = 0usize;
        while index < crate::gamma::Gamma::RULES.len() {
            let rule = crate::gamma::Gamma::RULES[index];
            if contains(rule.says, "square root of pi") {
                return rule;
            }
            index += 1;
        }
        panic!("the half-integer rule is not in the gamma table")
    }
}
