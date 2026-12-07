//! Frobenius for two and three: every amount from two is payable.
//!
//! **Theorem.** Every whole number `n ≥ 2` is `2a + 3b` for some whole `a` and `b`.
//!
//! This is the smallest case of the Frobenius coin problem, and the reason it is worth
//! carrying is that its proof is an **induction**, not a search: two is payable, one more
//! two keeps an amount payable, and those two facts between them reach every amount. A
//! sweep can check the first ten thousand; the unruly number here is `1`, which is the
//! Frobenius number of `{2, 3}` — the largest amount that cannot be paid.
//!
//! # Why this theorem and not a bigger one
//!
//! `{3, 5}` would be the next case up, and its proof needs `(n - 10) / 3` to behave, which
//! the Lean side of this repository cannot currently discharge. `{2, 3}` is the largest
//! case whose proof fits in the vocabulary both sides share — a parity split, a division by
//! a constant, and two coin counts. Staying inside that boundary is more useful than a
//! bigger statement nobody can check.

use maph_macros::maph;
/// The change for `n`: how many twos, how many threes. Nothing if it cannot be paid.
///
/// Built by induction on the amount rather than by search: every amount of two or more pays
/// with one more two than the amount two below it does. The recursion is the proof.
///
/// ```
/// use maph::coins::change;
///
/// assert_eq!(change(2), Some((1, 0)));   // 2
/// assert_eq!(change(3), Some((0, 1)));   // 3
/// assert_eq!(change(5), Some((1, 1)));   // 2 + 3
/// assert_eq!(change(11), Some((4, 1)));  // 8 + 3
/// assert_eq!(change(1), None);           // the gap
/// ```
pub const fn change(n: usize) -> Option<(usize, usize)> {
    if n == 2 {
        Some((1, 0))
    } else if n == 3 {
        Some((0, 1))
    } else if n > 3 {
        match change(n - 2) {
            Some((twos, threes)) => Some((twos + 1, threes)),
            None => None,
        }
    } else {
        None
    }
}

/// What a change is worth: `2a + 3b`.
pub const fn worth(twos: usize, threes: usize) -> usize {
    2 * twos + 3 * threes
}

/// The claim that an amount **is** payable, with the coins handed over.
///
/// You state the amount; the gate finds the change and checks it adds up. `1` is refused,
/// which is the whole point: it is the largest amount that cannot be paid.
///
/// ```
/// use maph::coins::Payable;
///
/// let _ = Payable::<2>::witness();
/// let _ = Payable::<9>::witness();
/// assert_eq!(Payable::<11>::worth(), 11);
/// ```
///
/// ```compile_fail
/// use maph::coins::Payable;
/// // one cannot be paid with twos and threes
/// const GAP: Payable<1> = Payable::<1>::witness();
/// ```
#[maph(subject = crate::subject::Numbers)]
pub struct Payable<const N: usize>;

impl<const N: usize> Payable<N> {
    /// Hand over the amount, or refuse.
    pub const fn witness() -> Self {
        match change(N) {
            Some((twos, threes)) => {
                assert!(worth(twos, threes) == N, "the change does not add up");
            }
            None => panic!("this amount cannot be paid"),
        }
        Self
    }

    /// What it is worth — which is `N`, or the gate would not have built.
    pub const fn worth() -> usize {
        N
    }

    /// The coins.
    pub const fn coins() -> (usize, usize) {
        match change(N) {
            Some(coins) => coins,
            None => (0, 0),
        }
    }
}

/// The induction step, and it is **universal**: any payable amount stays payable when a two
/// is added, whatever the coins were.
///
/// `2(a + 1) + 3b = 2a + 3b + 2`. That is the whole step, quantified over every pair of
/// coin counts — which is why the argument below is an induction rather than a sweep.
///
/// ```
/// use maph::coins::AddATwo;
///
/// // one more two, and the amount grows by exactly two
/// let _ = AddATwo::<0, 0>::witness();
/// let _ = AddATwo::<3, 4>::witness();
/// assert_eq!(AddATwo::<3, 4>::grown(), (4, 4));  // one more two
/// ```
#[maph(subject = crate::subject::Numbers)]
pub struct AddATwo<const TWOS: usize, const THREES: usize>;

impl<const TWOS: usize, const THREES: usize> AddATwo<TWOS, THREES> {
    /// Hand over the coins, or refuse.
    pub const fn witness() -> Self {
        assert!(
            worth(TWOS + 1, THREES) == worth(TWOS, THREES) + 2,
            "adding a two did not add two"
        );
        Self
    }

    /// The coins after the step.
    pub const fn grown() -> (usize, usize) {
        (TWOS + 1, THREES)
    }

    /// How much the amount grew by.
    pub const fn grew_by() -> usize {
        2
    }
}

/// **The induction, as a function: every amount from two up to `up_to` pays, by `change`'s own recursion.**
///
/// Two and three are the base cases. Above them the step is fixed: the change at `n` is exactly one more two than the
/// change at `n - 2`, with the same threes, and its worth is `n`. `change` has no other branch, so a `Some` at `n` is
/// a chain of those steps down to a base case -- and this predicate walks the chain **up**, carrying the hypothesis
/// in the two previous changes instead of re-deriving it. That is why it is the induction and not a sweep that
/// happens to add up: the recipe itself is checked at every amount. Below two nothing pays, and the predicate says so
/// rather than passing vacuously.
///
/// The generated fuzz spec hands it one word, so the corpus walks every amount a byte can name; and
/// [`EveryAmountAbove<UP_TO>`] is this predicate evaluated at a bound.
///
/// ```
/// use maph::coins::{every_amount_from_two_is_payable, EveryAmountAbove, FrobeniusNumber};
///
/// let _ = EveryAmountAbove::<1000>::witness();
/// // the induction holds at a bound, and the gap is the one amount the base case excludes
/// assert!(every_amount_from_two_is_payable(11));
/// assert!(!FrobeniusNumber::payable(1));
/// ```
#[maph(
    subject = crate::subject::Numbers,
    fault("the descent by threes", the_descent_by_threes)
)]
pub const fn every_amount_from_two_is_payable(up_to: usize) -> bool {
    if up_to < 2 {
        // nothing is claimed below two, and the gap is checked rather than assumed
        return change(up_to).is_none();
    }
    let mut previous: Option<(usize, usize)> = None;
    let mut two_below: Option<(usize, usize)> = None;
    let mut n = 2usize;
    while n <= up_to {
        let current = match change(n) {
            Some(coins) => coins,
            None => return false,
        };
        // the coins are worth the amount they claim
        if worth(current.0, current.1) != n {
            return false;
        }
        if n > 3 {
            // the step: one more two than the amount two below, and no other coin changed
            let hypothesis = match two_below {
                Some(coins) => coins,
                None => return false,
            };
            if current.0 != hypothesis.0 + 1 || current.1 != hypothesis.1 {
                return false;
            }
        }
        two_below = previous;
        previous = Some(current);
        n += 1;
    }
    true
}

/// The damaged sibling: descend by threes instead of twos, which breaks at four -- the amount three below it is the gap.
pub const fn the_descent_by_threes(up_to: usize) -> bool {
    if up_to < 2 {
        return change(up_to).is_none();
    }
    let mut previous: Option<(usize, usize)> = None;
    let mut three_below: Option<(usize, usize)> = None;
    let mut n = 2usize;
    while n <= up_to {
        let current = match change(n) {
            Some(coins) => coins,
            None => return false,
        };
        if worth(current.0, current.1) != n {
            return false;
        }
        if n > 3 {
            let hypothesis = match three_below {
                Some(coins) => coins,
                None => return false,
            };
            if current.1 != hypothesis.1 + 1 || current.0 != hypothesis.0 {
                return false;
            }
        }
        three_below = previous;
        previous = Some(current);
        n += 1;
    }
    true
}

/// The claim that every amount from two up to `UP_TO` is payable.
///
/// The induction is [`every_amount_from_two_is_payable`], run out to the bound: the base cases at two and three, the
/// worth of the change at every amount, and the step -- one more two than the amount two below -- at every amount in
/// between. `UP_TO` is arbitrary, so the same witness holds at every bound anyone names; what a bound cannot reach is
/// the induction principle, which is arithmetic about `n` and not a `const fn`.
///
/// ```
/// use maph::coins::EveryAmountAbove;
///
/// let _ = EveryAmountAbove::<1000>::witness();
/// assert_eq!(EveryAmountAbove::<1000>::checked(), 999);
/// ```
#[maph(subject = crate::subject::Numbers)]
pub struct EveryAmountAbove<const UP_TO: usize>;

impl<const UP_TO: usize> EveryAmountAbove<UP_TO> {
    /// Hand over the bound, or refuse.
    pub const fn witness() -> Self {
        assert!(UP_TO >= 2, "the theorem starts at two");
        assert!(
            every_amount_from_two_is_payable(UP_TO),
            "an amount up to the bound did not pay by the induction"
        );
        Self
    }

    /// How many amounts were checked: everything from two to the bound.
    pub const fn checked() -> usize {
        UP_TO - 1
    }
}

/// The largest amount that **cannot** be paid with twos and threes.
///
/// One. Stated as a constant with a claim beside it, because a gap is a fact about the
/// theorem too: it is not "every amount from one", and the difference is exactly this.
///
/// ```
/// use maph::coins::{FrobeniusNumber, GAP};
///
/// assert_eq!(GAP, 1);
/// let _ = FrobeniusNumber::witness();
/// assert!(!FrobeniusNumber::payable(GAP));
/// ```
#[maph(subject = crate::subject::Numbers, cite(authors = "Brauer, A.", year = "1942", title = "On a problem of partitions", venue = "American Journal of Mathematics 64(1)"), const_check = true)]
pub struct FrobeniusNumber;

impl FrobeniusNumber {
    /// Hand over nothing, or refuse.
    pub const fn witness() -> Self {
        assert!(
            change(GAP).is_none(),
            "the gap is payable, so it is not a gap"
        );
        // and the amount just past it is payable, so the gap really is the largest
        match change(GAP + 1) {
            Some(_) => {}
            None => panic!("the amount past the gap is not payable"),
        }
        Self
    }

    /// Is this amount payable?
    pub const fn payable(n: usize) -> bool {
        change(n).is_some()
    }
}

/// The Frobenius number of `{2, 3}`: the largest amount that cannot be paid.
pub const GAP: usize = 1;

/// The theorem, as a type. The induction is **checked to every bound anyone names**:
/// [`every_amount_from_two_is_payable`] verifies the base cases and the step -- one more two than the amount two
/// below -- at every amount it is handed, the fuzz registry walks it over arbitrary amounts, and
/// [`EveryAmountAbove<UP_TO>`] composes it from two to the bound. What is not machine-checked is the induction
/// principle: "descending by two from `n >= 2` reaches two or three" is arithmetic about `n`, not a computation this
/// crate can run.
///
/// "Proved here" is a **claim about this crate**, not a check: there is no `is_proved()` returning `true`, because
/// a method whose body is the literal `true` is decoration and asserting it proves nothing. What the sentence rests
/// on is the two checked claims above, and on `change` having no branch but its base cases and its step.
#[maph(subject = crate::subject::Numbers, model = true)]
pub struct Frobenius;
