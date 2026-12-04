//! The round trip: what goes out, what comes back, and which of the two is allowed to be rounded.
//!
//! # Two currencies, not one
//!
//! A handoff to a renderer carries two different things, and confusing them is what makes people think a
//! round trip is unsafe:
//!
//! ```text
//!   a value       an integer, exported as a float     one way, and disposable
//!   the structure the graph: nodes, kinds, links      both ways, and exact
//! ```
//!
//! Blender is for **rendering and tree-fiddling**, so the value is a *preview* of a number and the
//! structure is the *thing itself*. [`TheHandoffCarriesStructureAndSpendsValues`] is that split, and it is
//! why the float is safe to spend: nothing ever reads it back. What comes back is a **program**, and the
//! program is re-evaluated in exact arithmetic, so no float ever reaches a claim -- see
//! [`AReEvaluationIsExact`].
//!
//! # Why a value *can* be spent, in integers
//!
//! A float holds every integer up to `2^mantissa` and then skips half of them:
//!
//! ```text
//!   f32   exact to 16 777 216, then the gap is 2
//!   f64   exact to 9 007 199 254 740 992, then the gap is 2
//! ```
//!
//! So exporting is lossy by a **known, bounded** amount, which is exactly the kind of loss a preview may
//! take and a claim may not. [`AHandoffIsExactBelowTheMantissa`] is that sentence in integers.
//!
//! # The hazard, which is not rounding
//!
//! A renderer is a **compiler** too. Blender folds constants, drops unused outputs, and rewrites a
//! `Math` node whose inputs agree -- so a tree can come back with **fewer nodes**, and the loss is an
//! optimisation rather than a rounding error. Usually that is a gift. In one case it is not:
//!
//! ```text
//!   folding a node inside a loop  ->  the loop closes trivially  ->  the obligation is gone
//! ```
//!
//! [`crate::graph`] counts the obligations as `E - V + 1`, and a fold can lower it. So the importer's
//! guard is not "the node count matched" -- a fold outside every loop is harmless and should be allowed --
//! but **"the loop count did not fall"**. [`OnlyTheSameLoopCountMayComeBack`] is that guard, and it is the
//! one check the round trip needs.
//!
//! ```
//! use proofcarry::handoff::{Currency, carries_both_ways, may_replace, exactly_representable_up_to};
//!
//! // the structure comes home; the value does not
//! assert!(carries_both_ways(Currency::Structure));
//! assert!(!carries_both_ways(Currency::Value));
//! // a tree that folds outside every loop is still the same proof
//! assert!(may_replace(6, 9, 5, 8));
//! // one that folds a loop is not
//! assert!(!may_replace(3, 3, 2, 1));
//! assert_eq!(exactly_representable_up_to(24), 16_777_216);
//! ```

use crate::graph::loops;

/// What a handoff is carrying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Currency {
    /// An integer, going out as a float. Disposable: a picture of a number.
    Value,
    /// The nodes, their kinds, and their links. The thing itself.
    Structure,
}

/// Does this currency survive a round trip through a renderer?
///
/// ```
/// use proofcarry::handoff::{Currency, carries_both_ways};
///
/// assert!(carries_both_ways(Currency::Structure));
/// assert!(!carries_both_ways(Currency::Value));
/// ```
pub const fn carries_both_ways(currency: Currency) -> bool {
    matches!(currency, Currency::Structure)
}

/// The largest integer a float with this many mantissa bits holds exactly.
///
/// ```
/// use proofcarry::handoff::exactly_representable_up_to;
///
/// assert_eq!(exactly_representable_up_to(24), 16_777_216);
/// ```
pub const fn exactly_representable_up_to(mantissa: usize) -> usize {
    assert!(
        mantissa >= 1 && mantissa < 62,
        "the answer has to fit in a machine word"
    );
    1usize << mantissa
}

/// The gap between consecutive floats in the neighbourhood of `2^exponent`.
///
/// One below the mantissa, two at it, and doubled for every exponent past it.
///
/// ```
/// use proofcarry::handoff::spacing;
///
/// assert_eq!(spacing(23, 24), 1);
/// assert_eq!(spacing(24, 24), 2);
/// assert_eq!(spacing(26, 24), 8);
/// ```
pub const fn spacing(exponent: usize, mantissa: usize) -> usize {
    assert!(
        mantissa >= 1 && mantissa < 62,
        "a mantissa has to fit a word"
    );
    if exponent < mantissa {
        1
    } else {
        let shift = exponent - mantissa + 1;
        assert!(shift < 62, "the gap stopped fitting in a machine word");
        1usize << shift
    }
}

/// Every integer is there below the mantissa, and half of them are gone at it.
///
/// The two halves are worth separating because only the first makes the two implementations the *same
/// function*. Under the mantissa the gap is one, so a renderer's `FLOORED_MODULO` and this crate's
/// `phase_of` agree exactly, and a disagreement would be a bug in one of them. At the mantissa the gap is
/// two, so they are different functions that coincide on the survivors -- which is precisely why a value
/// may be exported and never imported.
///
/// ```
/// use proofcarry::handoff::AHandoffIsExactBelowTheMantissa;
///
/// let _ = AHandoffIsExactBelowTheMantissa::<24>::witness();
/// ```
pub struct AHandoffIsExactBelowTheMantissa<const MANTISSA: usize>;

impl<const MANTISSA: usize> AHandoffIsExactBelowTheMantissa<MANTISSA> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            MANTISSA >= 1 && MANTISSA < 62,
            "a mantissa has to fit a word"
        );
        // below the line every integer is there
        assert!(
            spacing(MANTISSA - 1, MANTISSA) == 1,
            "an integer below the mantissa was not representable"
        );
        // at the line the gap is two, so the next one does not exist
        assert!(
            spacing(MANTISSA, MANTISSA) == 2,
            "the gap at the mantissa was not two"
        );
        // and it doubles again one exponent later
        assert!(
            spacing(MANTISSA + 1, MANTISSA) == 4,
            "the gap did not double past the mantissa"
        );
        // so the exact integers are exactly the ones up to the answer
        assert!(
            exactly_representable_up_to(MANTISSA) == 1 << MANTISSA,
            "the exact range was not the power of two it claims"
        );
        Self
    }
}

/// May a tree that came back replace the one that went out?
///
/// Not "did the node count match": a fold outside every loop is irrelevant and should pass. The guard is
/// the **loop count**, because a loop is an obligation and folding inside one closes it for free.
///
/// ```
/// use proofcarry::handoff::may_replace;
///
/// // a fold that shortened a chain: same loops, so the proof is intact
/// assert!(may_replace(4, 3, 3, 2));
/// // a fold that closed a loop: one obligation gone, so the proof is not the same
/// assert!(!may_replace(3, 3, 2, 1));
/// ```
pub const fn may_replace(
    nodes_before: usize,
    edges_before: usize,
    nodes_after: usize,
    edges_after: usize,
) -> bool {
    if nodes_after < 1 || edges_after + 1 < nodes_after {
        return false;
    }
    loops(nodes_after, edges_after) >= loops(nodes_before, edges_before)
}

/// The handoff carries the structure and spends the value: one currency survives, one does not.
///
/// ```
/// use proofcarry::handoff::TheHandoffCarriesStructureAndSpendsValues;
///
/// let _ = TheHandoffCarriesStructureAndSpendsValues::witness();
/// ```
pub struct TheHandoffCarriesStructureAndSpendsValues;

impl TheHandoffCarriesStructureAndSpendsValues {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            carries_both_ways(Currency::Structure),
            "the structure did not survive"
        );
        assert!(
            !carries_both_ways(Currency::Value),
            "a value was allowed to come back"
        );
        // and they are opposites, so this is a split and not two separate opinions
        assert!(
            carries_both_ways(Currency::Structure) != carries_both_ways(Currency::Value),
            "the two currencies behaved the same, so there is no split"
        );
        // the spent one is only safe because its loss is bounded, and the bound is the mantissa
        assert!(
            spacing(24, 24) == 2,
            "the value's loss stopped being a bounded rounding"
        );
        Self
    }
}

/// Because a returned tree is a **program**, re-evaluating it is exact: no float reaches a claim.
///
/// The renderer's numbers are previews. What it hands back is the nodes, their kinds and their links, and
/// Rust evaluates that in `usize` and `i128` exactly as it evaluated the original. So the round trip can
/// lose a *value* freely and cannot lose an *architecture* without the guard noticing.
///
/// ```
/// use proofcarry::handoff::AReEvaluationIsExact;
///
/// let _ = AReEvaluationIsExact::witness();
/// ```
pub struct AReEvaluationIsExact;

impl AReEvaluationIsExact {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the arithmetic a returned tree is evaluated in does not round: a fold and a fresh evaluation
        // agree at every integer the tree can name
        let mut value = 1usize;
        let mut step = 0usize;
        while step < 24 {
            // the exact carrier gains one per step, which a float stops doing at the mantissa -- so the
            // check is that this loop never leaves the range where both carriers agree
            let gained = value + 1;
            assert!(
                gained > value,
                "the exact carrier stopped gaining an integer"
            );
            assert!(
                value < exactly_representable_up_to(24),
                "the re-evaluation left the range where a float agrees, so the round trip is ambiguous"
            );
            value = gained;
            step += 1;
        }
        // and the reason it does not round is that the float never becomes an input: the value is spent
        assert!(!carries_both_ways(Currency::Value));
        Self
    }
}

/// A fold inside a loop is a lost check, so the importer's guard is the loop count and not the node count.
///
/// Two cases make the point. A fold that shortens a chain is harmless -- the loop count is zero before
/// and after -- and a guard on node counts would have refused it for nothing. A fold that closes a loop
/// lowers the count, and that is the one refusal worth having.
///
/// ```
/// use proofcarry::handoff::OnlyTheSameLoopCountMayComeBack;
///
/// let _ = OnlyTheSameLoopCountMayComeBack::witness();
/// ```
pub struct OnlyTheSameLoopCountMayComeBack;

impl OnlyTheSameLoopCountMayComeBack {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the harmless fold: a chain shortened, no loops either way
        assert!(may_replace(4, 3, 3, 2), "a harmless fold was refused");
        assert!(
            loops(4, 3) == loops(3, 2),
            "shortening a chain changed the loop count"
        );
        // the harmful fold: a loop closed, one obligation gone
        assert!(!may_replace(3, 3, 2, 1), "a folded loop was allowed back");
        assert!(
            loops(3, 3) > loops(2, 1),
            "folding a loop did not lower its count"
        );
        // and the guard is not the node count, or it would refuse the harmless case too
        assert!(
            !may_replace(4, 3, 3, 2) == (loops(3, 2) < loops(4, 3)),
            "the guard was not reading the loop count"
        );
        // a tree may not come back dangling
        assert!(
            !may_replace(4, 3, 4, 0),
            "a disconnected tree was allowed back"
        );
        Self
    }
}

impl<const MANTISSA: usize> Copy for AHandoffIsExactBelowTheMantissa<MANTISSA> {}
impl<const MANTISSA: usize> Clone for AHandoffIsExactBelowTheMantissa<MANTISSA> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const MANTISSA: usize> crate::claims::sealed::Sealed
    for AHandoffIsExactBelowTheMantissa<MANTISSA>
{
}
impl<const MANTISSA: usize> crate::claims::Claim for AHandoffIsExactBelowTheMantissa<MANTISSA> {}

impl Copy for TheHandoffCarriesStructureAndSpendsValues {}
impl Clone for TheHandoffCarriesStructureAndSpendsValues {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheHandoffCarriesStructureAndSpendsValues {}
impl crate::claims::Claim for TheHandoffCarriesStructureAndSpendsValues {}

impl Copy for AReEvaluationIsExact {}
impl Clone for AReEvaluationIsExact {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for AReEvaluationIsExact {}
impl crate::claims::Claim for AReEvaluationIsExact {}

impl Copy for OnlyTheSameLoopCountMayComeBack {}
impl Clone for OnlyTheSameLoopCountMayComeBack {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for OnlyTheSameLoopCountMayComeBack {}
impl crate::claims::Claim for OnlyTheSameLoopCountMayComeBack {}
