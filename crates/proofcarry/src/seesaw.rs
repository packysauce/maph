//! The seesaw identity, stated as a type: **one constant for every lift**, not one constant per lift.
//!
//! # What the seesaw says, and why it is a statement about quantifiers
//!
//! [The outline](../docs/alpoge-claude.md) says the lifts are computable because
//!
//! > lifts along a chain of *indefinite* unitary groups equal **a fixed constant times** lifts along a chain
//! > of *definite* lattices.
//!
//! Write `I(m)` for the indefinite side at `m` lifts and `D(m)` for the definite side. Then the seesaw is
//!
//! ```text
//!   the seesaw      exists c, for every m:  I(m) = c * D(m)     <-- a theorem
//!   a triviality    for every m, exists c:  I(m) = c * D(m)     <-- true of ANY two sequences
//! ```
//!
//! **The whole content is the order of the quantifiers.** In the second line `c` may depend on `m`, so
//! choosing `c = I(m)/D(m)` proves it for any pair of sequences whatsoever and the statement says nothing. In
//! the first line `c` is fixed before `m` is chosen, and that is the seesaw.
//!
//! [`TheOrderOfQuantifiersIsTheTheorem`] is that distinction as a check: a pair of sequences with a constant
//! ratio, and a pair that is *almost* proportional and fails at one step -- which is exactly the error the
//! swapped quantifiers hide.
//!
//! # And the constant is the period
//!
//! The fixed `c` is the Chowla--Selberg period, so "fixed" means **it does not depend on `m`**, which is the
//! same statement as [`crate::bound::UniformityIsAbsence`]'s: an unknown that does not appear in the answer.
//! So the seesaw is [`crate::bound::Bound`] applied to the lift count, and the cancellation is the one
//! [`crate::bound::Bound::ratio_cancelling`] already does.
//!
//! ```
//! use proofcarry::seesaw::{TheSeesawIsAConstantRatio, has_a_single_constant};
//!
//! let _ = TheSeesawIsAConstantRatio::witness();
//! // proportional: one constant
//! assert!(has_a_single_constant([2, 4, 6, 8], [1, 2, 3, 4]).is_some());
//! // off by one step: no constant, which is the case the quantifier swap would call proved
//! assert!(has_a_single_constant([2, 4, 6], [1, 2, 4]).is_none());
//! ```

use crate::lemniscate::Frac;

/// Is there **one** constant `c` with `I(m) = c D(m)` for every `m`, and what is it?
///
/// `None` when some step disagrees, or when the definite side vanishes. Returning the constant rather than a
/// bool is deliberate: a proof of `exists c` should *produce* the `c`.
///
/// ```
/// use proofcarry::seesaw::has_a_single_constant;
///
/// let c = has_a_single_constant([3, 6, 9], [1, 2, 3]).expect("three times");
/// assert_eq!((c.numerator(), c.denominator()), (3, 1));
/// // and the vanishing case is refused rather than divided by
/// assert!(has_a_single_constant([1, 2], [1, 0]).is_none());
/// ```
pub const fn has_a_single_constant<const STEPS: usize>(
    indefinite: [i64; STEPS],
    definite: [i64; STEPS],
) -> Option<Frac> {
    assert!(STEPS >= 1, "a seesaw needs at least one lift");
    if definite[0] == 0 {
        return None;
    }
    let first = Frac::new(indefinite[0] as i128, definite[0] as i128);
    let mut step = 1usize;
    while step < STEPS {
        if definite[step] == 0 {
            return None;
        }
        let here = Frac::new(indefinite[step] as i128, definite[step] as i128);
        // compare by cross-multiplication, because a ratio reduces
        if here.numerator() * first.denominator() != first.numerator() * here.denominator() {
            return None;
        }
        step += 1;
    }
    Some(first)
}

/// A constant **per step** always exists, for any two sequences at all -- which is why the swapped
/// quantifiers are vacuous.
///
/// ```
/// use proofcarry::seesaw::has_a_constant_at;
/// use proofcarry::lemniscate::Frac;
///
/// let c = has_a_constant_at([2, 5, 11], [1, 3, 7], 1).expect("the second step");
/// assert_eq!((c.numerator(), c.denominator()), (5, 3));
/// ```
pub const fn has_a_constant_at<const STEPS: usize>(
    indefinite: [i64; STEPS],
    definite: [i64; STEPS],
    step: usize,
) -> Option<Frac> {
    assert!(step < STEPS, "there is no lift there");
    if definite[step] == 0 {
        return None;
    }
    Some(Frac::new(indefinite[step] as i128, definite[step] as i128))
}

/// Whether two fractions are the same number, by cross-multiplication.
///
/// ```
/// use proofcarry::seesaw::same;
/// use proofcarry::lemniscate::Frac;
///
/// // a ratio reduces, so the two spellings are one number
/// assert!(same(Frac::new(2, 1), Frac::new(6, 3)));
/// assert!(!same(Frac::new(2, 1), Frac::new(4, 3)));
/// ```
pub const fn same(left: Frac, right: Frac) -> bool {
    left.numerator() * right.denominator() == right.numerator() * left.denominator()
}

/// The seesaw is `has_a_single_constant` returning `Some`: **one** constant, before `m` is chosen.
///
/// The claim checks the two things that make this the theorem and not the triviality. A proportional pair
/// yields the constant. A pair that is proportional at every step but one yields nothing -- and that pair is
/// the shape of a real mistake, because with the quantifiers swapped it would have been "proved".
///
/// ```
/// use proofcarry::seesaw::TheSeesawIsAConstantRatio;
///
/// let _ = TheSeesawIsAConstantRatio::witness();
/// ```
pub struct TheSeesawIsAConstantRatio;

impl TheSeesawIsAConstantRatio {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // a chain that really is proportional, at every lift
        let indefinite = [6, 12, 18, 24, 30];
        let definite = [2, 4, 6, 8, 10];
        let constant = match has_a_single_constant(indefinite, definite) {
            Some(value) => value,
            None => panic!("a proportional chain had no constant"),
        };
        assert!(
            constant.numerator() == 3 && constant.denominator() == 1,
            "the constant was not three"
        );
        // and the constant is the same one at every step, which is what "fixed" means
        let mut step = 0usize;
        while step < indefinite.len() {
            match has_a_constant_at(indefinite, definite, step) {
                Some(here) => assert!(
                    here.numerator() == constant.numerator()
                        && here.denominator() == constant.denominator(),
                    "the per-step constant drifted, so it was not fixed"
                ),
                None => panic!("a step had no constant"),
            }
            step += 1;
        }
        Self
    }
}

/// **`for every m, exists c`** is true of any two sequences; **`exists c, for every m`** is the theorem.
///
/// This is the Curry--Howard point made checkable. The proposition is a type; the two quantifier orders are
/// two different types; and one of them is inhabited by a two-line function while the other is not inhabited
/// until the sequences are proportional. A pair that fails at exactly one step is the sharpest demonstration,
/// because every argument short of checking all of them would call it proved.
///
/// ```
/// use proofcarry::seesaw::TheOrderOfQuantifiersIsTheTheorem;
///
/// let _ = TheOrderOfQuantifiersIsTheTheorem::witness();
/// ```
pub struct TheOrderOfQuantifiersIsTheTheorem;

impl TheOrderOfQuantifiersIsTheTheorem {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // a pair that is proportional at the first two steps and not at the third
        let indefinite = [2, 4, 6];
        let definite = [1, 2, 4];
        // `for every m, exists c`: true, and the witnesses are right there -- so keep them instead of
        // discarding them, because *which* constants they are is the whole reason the two forms differ
        let mut constants = [Frac::zero(); 3];
        let mut step = 0usize;
        while step < indefinite.len() {
            let Some(constant) = has_a_constant_at(indefinite, definite, step) else {
                panic!("a per-step constant did not exist, so the weak form failed too");
            };
            constants[step] = constant;
            step += 1;
        }
        // the first two steps agree on one constant, so every check short of the last one would call this
        // proved -- and the last step is where the constant that worked stops working
        assert!(
            same(constants[0], constants[1]),
            "the first two per-step constants disagreed, so the example is not the sharp one"
        );
        assert!(
            !same(constants[1], constants[2]),
            "the last step agreed too, so the strong form should have succeeded"
        );
        // `exists c, for every m`: false, and the failure is because the constants disagree
        match has_a_single_constant(indefinite, definite) {
            Some(_) => panic!("a pair that is not proportional was reported proportional"),
            None => {}
        }
        // and the pair that *is* proportional passes the strong form, with the constant handed back
        match has_a_single_constant([2, 4, 6], [1, 2, 3]) {
            Some(constant) => assert!(
                same(constant, Frac::new(2, 1)),
                "a proportional pair was accepted with the wrong constant"
            ),
            None => panic!("a proportional pair was refused"),
        }
        Self
    }
}

/// The constant does not depend on the lift, so it cancels -- which is the seesaw's *fixed* and the period's
/// *absent* being the same sentence.
///
/// With the constant carried as an unknown (`omega`), the ratio at every lift cancels to the same plain
/// number, and the number has no symbol in it. That is [`crate::bound::Bound::ratio_cancelling`] applied to
/// the lift count, and it is what makes the identity usable: nothing has to be evaluated.
///
/// ```
/// use proofcarry::seesaw::TheConstantCancels;
///
/// let _ = TheConstantCancels::witness();
/// ```
pub struct TheConstantCancels;

impl TheConstantCancels {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let omega = crate::bound::Unknown::named("omega");
        let mut step = 1i128;
        let mut first: Option<Frac> = None;
        while step <= 5 {
            // BOTH sides are the period times a small integer -- that is what the outline says, the period
            // supplying the constant on either side -- so the period has something to cancel against
            let definite = crate::bound::Bound::times(Frac::new(step, 1), omega);
            let indefinite = crate::bound::Bound::times(Frac::new(3 * step, 1), omega);
            match indefinite.ratio_cancelling(&definite) {
                Some(ratio) => {
                    // three, with no omega anywhere in it
                    assert!(
                        ratio.numerator() == 3 && ratio.denominator() == 1,
                        "the ratio was not three after cancelling"
                    );
                    match first {
                        None => first = Some(ratio),
                        Some(before) => assert!(
                            before.numerator() == ratio.numerator()
                                && before.denominator() == ratio.denominator(),
                            "the cancelled ratio changed with the lift"
                        ),
                    }
                }
                None => panic!("the constant did not cancel"),
            }
            step += 1;
        }
        match first {
            Some(_) => Self,
            None => panic!("the sweep checked no lift at all"),
        }
    }
}

impl Copy for TheSeesawIsAConstantRatio {}
impl Clone for TheSeesawIsAConstantRatio {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheSeesawIsAConstantRatio {}
impl crate::claims::Claim for TheSeesawIsAConstantRatio {}

impl Copy for TheOrderOfQuantifiersIsTheTheorem {}
impl Clone for TheOrderOfQuantifiersIsTheTheorem {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheOrderOfQuantifiersIsTheTheorem {}
impl crate::claims::Claim for TheOrderOfQuantifiersIsTheTheorem {}

impl Copy for TheConstantCancels {}
impl Clone for TheConstantCancels {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheConstantCancels {}
impl crate::claims::Claim for TheConstantCancels {}
