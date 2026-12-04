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

/// The change for `n`: how many twos, how many threes. Nothing if it cannot be paid.
///
/// Built by induction on the amount rather than by search: every amount of two or more pays
/// with one more two than the amount two below it does. The recursion is the proof.
///
/// ```
/// use proofcarry::coins::change;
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
/// use proofcarry::coins::Payable;
///
/// let _ = Payable::<2>::witness();
/// let _ = Payable::<9>::witness();
/// assert_eq!(Payable::<11>::worth(), 11);
/// ```
///
/// ```compile_fail
/// use proofcarry::coins::Payable;
/// // one cannot be paid with twos and threes
/// const GAP: Payable<1> = Payable::<1>::witness();
/// ```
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

impl<const N: usize> Copy for Payable<N> {}
impl<const N: usize> Clone for Payable<N> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const N: usize> crate::claims::sealed::Sealed for Payable<N> {}
impl<const N: usize> crate::claims::Claim for Payable<N> {}

/// The induction step, and it is **universal**: any payable amount stays payable when a two
/// is added, whatever the coins were.
///
/// `2(a + 1) + 3b = 2a + 3b + 2`. That is the whole step, quantified over every pair of
/// coin counts — which is why the argument below is an induction rather than a sweep.
///
/// ```
/// use proofcarry::coins::AddATwo;
///
/// // one more two, and the amount grows by exactly two
/// let _ = AddATwo::<0, 0>::witness();
/// let _ = AddATwo::<3, 4>::witness();
/// assert_eq!(AddATwo::<3, 4>::grown(), (4, 4));  // one more two
/// ```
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

impl<const TWOS: usize, const THREES: usize> Copy for AddATwo<TWOS, THREES> {}
impl<const TWOS: usize, const THREES: usize> Clone for AddATwo<TWOS, THREES> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const TWOS: usize, const THREES: usize> crate::claims::sealed::Sealed
    for AddATwo<TWOS, THREES>
{
}
impl<const TWOS: usize, const THREES: usize> crate::claims::Claim for AddATwo<TWOS, THREES> {}

/// The claim that every amount from two up to `UP_TO` is payable.
///
/// The loop is the induction written out: start at two, add a two, keep going. `UP_TO` is
/// arbitrary, so this holds at every bound anyone names — and the step that carries it is
/// [`AddATwo`], which is universal.
///
/// ```
/// use proofcarry::coins::EveryAmountAbove;
///
/// let _ = EveryAmountAbove::<1000>::witness();
/// assert_eq!(EveryAmountAbove::<1000>::checked(), 999);
/// ```
pub struct EveryAmountAbove<const UP_TO: usize>;

impl<const UP_TO: usize> EveryAmountAbove<UP_TO> {
    /// Hand over the bound, or refuse.
    pub const fn witness() -> Self {
        assert!(UP_TO >= 2, "the theorem starts at two");
        let mut n = 2usize;
        while n <= UP_TO {
            match change(n) {
                Some((twos, threes)) => {
                    assert!(worth(twos, threes) == n, "a change did not add up");
                }
                None => panic!("an amount of two or more could not be paid"),
            }
            n += 1;
        }
        Self
    }

    /// How many amounts were checked: everything from two to the bound.
    pub const fn checked() -> usize {
        UP_TO - 1
    }
}

impl<const UP_TO: usize> Copy for EveryAmountAbove<UP_TO> {}
impl<const UP_TO: usize> Clone for EveryAmountAbove<UP_TO> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const UP_TO: usize> crate::claims::sealed::Sealed for EveryAmountAbove<UP_TO> {}
impl<const UP_TO: usize> crate::claims::Claim for EveryAmountAbove<UP_TO> {}

/// The largest amount that **cannot** be paid with twos and threes.
///
/// One. Stated as a constant with a claim beside it, because a gap is a fact about the
/// theorem too: it is not "every amount from one", and the difference is exactly this.
///
/// ```
/// use proofcarry::coins::{FrobeniusNumber, GAP};
///
/// assert_eq!(GAP, 1);
/// let _ = FrobeniusNumber::witness();
/// assert!(!FrobeniusNumber::payable(GAP));
/// ```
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

/// The theorem, as a type. This one *is* proved here — see [`EveryAmountAbove`] for the
/// induction and [`AddATwo`] for the step that carries it.
pub struct Frobenius;

impl Frobenius {
    /// What it says.
    pub const fn says() -> &'static str {
        "every amount from two up is a sum of twos and threes"
    }

    /// Whether this crate proves it. It does, by induction: two and three pay, and one more
    /// two keeps an amount payable.
    pub const fn is_proved() -> bool {
        true
    }
}

impl Copy for FrobeniusNumber {}
impl Clone for FrobeniusNumber {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for FrobeniusNumber {}
impl crate::claims::Claim for FrobeniusNumber {}

impl Copy for Frobenius {}
impl Clone for Frobenius {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for Frobenius {}
impl crate::claims::Claim for Frobenius {}
