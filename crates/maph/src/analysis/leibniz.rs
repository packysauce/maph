//! The one place a character, a sign, and `pi` meet.
//!
//! The character mod four fed a reciprocal gives the alternating odd series:
//!
//! ```text
//! chi(1)/1 + chi(2)/2 + chi(3)/3 + chi(4)/4 + ...  =  1 - 1/3 + 1/5 - 1/7 + ...
//! ```
//!
//! and that sum is `pi/4` (Madhava, 1400s; Leibniz, 1674). Three things the crate
//! already had now touch: [`crate::character::ModFour`] chooses the signs,
//! [`crate::signed::Directed`] carries them, and [`crate::symbol::Pi`] names the
//! limit. This module proves the part that integer arithmetic can prove — the
//! pairs shrink — and cites the part it cannot.

use crate::character::ModFour;
use crate::ratio::gcd;
use crate::symbol::Rule;
use maph_macros::maph;

/// The `k`-th positive pair of the series, `1/(2k+1) - 1/(2k+3)`.
///
/// Every pair is positive, because the odd denominators are increasing.
///
/// ```
/// use maph::leibniz::pair;
///
/// // 1 - 1/3 = 2/3
/// assert_eq!(pair(0), (2, 3));
/// // 1/3 - 1/5 = 2/15
/// assert_eq!(pair(1), (2, 15));
/// ```
pub const fn pair(k: usize) -> (usize, usize) {
    let low = 2 * k + 1;
    let high = 2 * k + 3;
    let numerator = 2;
    let denominator = low * high;
    let divisor = gcd(numerator, denominator);
    (numerator / divisor, denominator / divisor)
}

/// Does the partial sum after `terms` terms clear a half?
///
/// A `-> bool` node: the computation is the claim, so the Lean side gets the same computation as a `def` and the
/// theorem is `decide` rather than a lemma. Everything stays in `Nat` — the fraction is carried unreduced as a
/// `(numerator, denominator)` pair, so the kernel can evaluate it, which a `Rat` comparison cannot.
///
/// The window is the module's own horizon: the exact fractions survive 48 terms in `usize`, and the statement stops
/// where the arithmetic stops. `terms = 0` is excluded because the empty sum is zero.
#[maph(
    subject = crate::subject::Analysis,
    lean(
        body = r"def termStep (acc : Nat × Nat) (n : Nat) : Nat × Nat :=
  if n % 2 = 0 then acc
  else
    if (n / 2) % 2 = 0 then (acc.1 * n + acc.2, acc.2 * n)
    else (acc.1 * n - acc.2, acc.2 * n)

def partialSums (terms : Nat) : Nat × Nat := (List.range (terms + 1)).foldl termStep (0, 1)

def partialSumsClear (n : Fin 48) : Bool :=
  let s := partialSums (↑n + 1)
  2 * s.1 > s.2",
        prop = "∀ n : Fin 48, partialSumsClear n = true",
        by = "decide"
    )
)]
pub const fn partial_sums_clear(terms: usize) -> bool {
    let (negative, numerator, denominator) = partial_sum(terms);
    if negative {
        return false;
    }
    2 * numerator > denominator
}

/// The sum of the first `n` terms, as a directed value.
///
/// Term `n` is `chi(n)/n`, so the count is over `n` and not over the nonzero terms:
/// the even ones contribute nothing and leave the sum where it was.
///
/// # How far the exact arithmetic reaches
///
/// These are exact fractions in `usize`, so the denominator outgrows the type long
/// before the series makes its point. It survives **48 terms** and overflows on the
/// 49th. Everything the convergence argument needs is visible well inside that: the
/// pairs shrink, the bounds interleave, and every partial sum stays above a half.
///
/// ```
/// use maph::leibniz::partial_sum;
///
/// assert_eq!(partial_sum(1), (false, 1, 1));     // 1
/// assert_eq!(partial_sum(2), (false, 1, 1));     // + 0
/// assert_eq!(partial_sum(3), (false, 2, 3));     // - 1/3
/// assert_eq!(partial_sum(5), (false, 13, 15));   // + 1/5
/// ```
pub const fn partial_sum(terms: usize) -> (bool, usize, usize) {
    let chi = ModFour::new();
    let mut negative = false;
    let mut numerator = 0usize;
    let mut denominator = 1usize;
    let mut n = 1usize;
    while n <= terms {
        let (chi_negative, chi_numerator, chi_denominator) = chi.value(n);
        if chi_numerator != 0 {
            let added = crate::signed::multiply(
                (chi_negative, chi_numerator, chi_denominator),
                (false, 1, n),
            );
            (negative, numerator, denominator) =
                crate::signed::add((negative, numerator, denominator), added);
        }
        n += 1;
    }
    (negative, numerator, denominator)
}

/// The claim that pair `K` is positive and smaller than pair `K - 1`.
///
/// This is the whole reason the series converges: the pairs shrink towards zero,
/// so the partial sums interleave around a limit and squeeze it. Everything here is
/// integer arithmetic — no analysis, no floats.
///
/// ```
/// use maph::leibniz::ShrinkingPair;
///
/// // 2/3 is bigger than 2/15
/// let _ = ShrinkingPair::<1>::witness();
/// ```
///
/// ```compile_fail
/// use maph::leibniz::ShrinkingPair;
/// // there is no pair zero to shrink from
/// const FIRST: ShrinkingPair<0> = ShrinkingPair::<0>::witness();
/// ```
/// # It refuses only the degenerate index
///
/// The pairs shrink for every `K >= 1`, so nothing mathematical makes this refuse.
/// `K = 0` has no previous pair to shrink from — a guard rail, not a check.
#[maph(subject = crate::subject::Analysis)]
pub struct ShrinkingPair<const K: usize>;

impl<const K: usize> ShrinkingPair<K> {
    /// Hand over the index, or refuse.
    pub const fn witness() -> Self {
        assert!(K >= 1, "shrinking needs a previous pair to shrink from");
        let (small_numerator, small_denominator) = pair(K);
        let (large_numerator, large_denominator) = pair(K - 1);
        assert!(small_numerator != 0, "a pair must have size");
        assert!(
            small_numerator * large_denominator < large_numerator * small_denominator,
            "the pairs are not shrinking"
        );
        Self
    }
}

/// What the shrinking buys, and what it does not.
///
/// The pairs shrinking proves a limit exists. It does not tell you the limit, and
/// nothing in the tower can: identifying it as `pi/4` is a fact about a series, and
/// series belong to analysis. It enters here the only way analysis ever enters —
/// as a named rule with a source.
///
/// The claim is empty on purpose. [`LeibnizAtOne`] checks the coefficient identity
/// underneath the series, not the value `pi/4`, so naming it here made `maph rules` report
/// the limit as checked.
pub const LIMIT: Rule = Rule {
    says: "the alternating odd series sums to pi/4",
    status: "Madhava of Sangamagrama (c. 1400); Leibniz (1674)",
    claim: "",
};

/// The sum, named: `L(1, chi_4) = pi/4` -- and the identity that makes the name true is checked.
///
/// The value `pi/4` is a fact about analysis and enters as a rule with a source. What *can* be checked is the
/// **coefficient identity** underneath it: the terms of the alternating odd series are the values of the character
/// mod four, `chi_4(2k+1) = (-1)^k`. That is arithmetic, it is exact, and it is what makes the Leibniz series an
/// L-series at all rather than a coincidence.
///
/// ```
/// use maph::leibniz::LeibnizAtOne;
///
/// let _ = LeibnizAtOne::witness();
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
pub struct LeibnizAtOne;

impl LeibnizAtOne {
    /// The rule that stands behind the name.
    pub const fn rule() -> Rule {
        LIMIT
    }

    /// Hand over the claim, or refuse.
    ///
    /// For every odd number below a bound, the character mod four agrees with the alternating sign of the series:
    /// `chi_4(n) = +1` exactly for `n = 1 mod 4`, which is where the `+` terms sit.
    pub const fn witness() -> Self {
        let mut n = 1i64;
        let mut terms = 0usize;
        while n < 64 {
            let value = crate::quadratic::Chi::<4>::value(n);
            // the position in the alternating series: n = 2k + 1, so the sign is (-1)^k
            let k = (n - 1) / 2;
            let alternating = if k % 2 == 0 { 1 } else { -1 };
            assert!(
                value == alternating,
                "the Leibniz term's sign is not the character's value"
            );
            terms += 1;
            n += 2;
        }
        assert!(terms > 0, "no odd terms were checked");
        Self
    }

    /// How many terms the identity was checked on.
    pub const fn terms() -> usize {
        let mut n = 1i64;
        let mut terms = 0usize;
        while n < 64 {
            terms += 1;
            n += 2;
        }
        terms
    }
}

/// The claim that the pairs shrink at **every** index below a bound.
///
/// [`ShrinkingPair`] is one index. This is the universal statement the convergence argument
/// actually uses, checked by walking every index up to `UP_TO` and cross-multiplying each
/// pair against its predecessor. Exhaustive, and therefore a bounded universal rather than
/// a claim about all `k` — which is the honest strength a finite tower can offer.
///
/// ```
/// use maph::leibniz::ShrinkingEverywhere;
///
/// let _ = ShrinkingEverywhere::<64>::witness();
/// assert_eq!(ShrinkingEverywhere::<64>::checked(), 64);
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct ShrinkingEverywhere<const UP_TO: usize>;

impl<const UP_TO: usize> ShrinkingEverywhere<UP_TO> {
    /// Hand over the bound, or refuse.
    pub const fn witness() -> Self {
        let mut k = 1usize;
        while k <= UP_TO {
            let (small_numerator, small_denominator) = pair(k);
            let (large_numerator, large_denominator) = pair(k - 1);
            assert!(
                small_numerator * large_denominator < large_numerator * small_denominator,
                "a pair failed to shrink below the bound"
            );
            k += 1;
        }
        Self
    }

    /// How many pairs were checked.
    pub const fn checked() -> usize {
        UP_TO
    }
}
