//! A run can be **outside the statement**, and that is neither true nor false.
//!
//! # The three outcomes
//!
//! ```text
//!   Held           the claim held, inside its hypotheses
//!   Broken         the claim failed, inside its hypotheses
//!   OutOfDomain    the hypotheses did not hold, so the claim was not about this run
//! ```
//!
//! A `bool` conflates the last two, and so does anything that renders first and judges afterwards. The
//! distinction is the same one [`crate::linear::Solutions`] makes against `Option`: "no solution" and
//! "infinitely many" are different answers that a single `None` cannot tell apart, and "false" and "not about
//! this" are different verdicts that a single `false` cannot.
//!
//! # Why the renderer gets a vote of zero
//!
//! A node graph generated from a typed statement encodes relationships that **hold**. What a renderer does with
//! the numbers afterwards is the renderer's business: driving a denominator to zero produces garbage, a crash,
//! or a beautiful frame, and none of those is evidence about the statement. So the verdict is a function of the
//! hypotheses and the claim alone, and [`TheRendererCannotChangeTheVerdict`] checks exactly that by giving the
//! computation the render's value and never reading it.
//!
//! ```
//! use proofcarry::domain::{Verdict, verdict};
//!
//! // a false claim inside the hypotheses is a counterexample
//! assert!(matches!(verdict(4, false), Verdict::Broken));
//! // the same claim at a zero denominator is not about this run at all
//! assert!(matches!(verdict(0, false), Verdict::OutOfDomain));
//! ```

/// What a run of a claim produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The claim held, and the hypotheses did.
    Held,
    /// The claim failed, and the hypotheses held -- so this is a counterexample.
    Broken,
    /// The hypotheses did not hold, so the claim was never about this run.
    OutOfDomain,
}

impl Verdict {
    /// A stable number for each verdict, because `==` is not const.
    ///
    /// ```
    /// use proofcarry::domain::Verdict;
    ///
    /// assert_ne!(Verdict::Broken.rank(), Verdict::OutOfDomain.rank());
    /// ```
    pub const fn rank(self) -> u8 {
        match self {
            Verdict::Held => 0,
            Verdict::Broken => 1,
            Verdict::OutOfDomain => 2,
        }
    }

    /// Whether this verdict is a counterexample to the claim.
    ///
    /// ```
    /// use proofcarry::domain::Verdict;
    ///
    /// assert!(Verdict::Broken.is_a_counterexample());
    /// // and leaving the domain is not one
    /// assert!(!Verdict::OutOfDomain.is_a_counterexample());
    /// ```
    pub const fn is_a_counterexample(self) -> bool {
        matches!(self, Verdict::Broken)
    }

    /// Every verdict there is.
    pub const ALL: [Verdict; 3] = [Verdict::Held, Verdict::Broken, Verdict::OutOfDomain];
}

/// The verdict for a run: the hypotheses decide whether the claim was even at issue.
///
/// `inside` is the hypotheses -- for a quotient, `denominator != 0`.
///
/// ```
/// use proofcarry::domain::{Verdict, verdict};
///
/// assert!(matches!(verdict(2, true), Verdict::Held));
/// assert!(matches!(verdict(2, false), Verdict::Broken));
/// assert!(matches!(verdict(0, true), Verdict::OutOfDomain));
/// ```
pub const fn verdict(denominator: i64, claim_holds: bool) -> Verdict {
    let inside = denominator != 0;
    if !inside {
        return Verdict::OutOfDomain;
    }
    if claim_holds {
        Verdict::Held
    } else {
        Verdict::Broken
    }
}

/// The same verdict, with the renderer's output offered and **ignored**.
///
/// The argument is there so the claim below has something to vary: if the verdict ever depended on the render,
/// two different renders at the same site would disagree.
pub const fn verdict_with_render(denominator: i64, claim_holds: bool, rendered: i64) -> Verdict {
    let _ = rendered;
    verdict(denominator, claim_holds)
}

/// A quotient and its hypothesis, kept together so the hypothesis cannot be dropped.
#[derive(Clone, Copy, Debug)]
pub struct Quotient {
    /// The top.
    pub numerator: i64,
    /// The bottom, which is what the hypothesis is about.
    pub denominator: i64,
}

impl Quotient {
    /// The value, or `None` when the hypothesis fails.
    ///
    /// ```
    /// use proofcarry::domain::Quotient;
    ///
    /// assert_eq!(Quotient { numerator: 6, denominator: 3 }.value(), Some(2));
    /// assert_eq!(Quotient { numerator: 6, denominator: 0 }.value(), None);
    /// ```
    pub const fn value(self) -> Option<i64> {
        if self.denominator == 0 {
            None
        } else {
            Some(self.numerator / self.denominator)
        }
    }

    /// Whether the hypotheses hold.
    ///
    /// ```
    /// use proofcarry::domain::Quotient;
    ///
    /// assert!(Quotient { numerator: 1, denominator: 2 }.inside());
    /// assert!(!Quotient { numerator: 1, denominator: 0 }.inside());
    /// ```
    pub const fn inside(self) -> bool {
        self.denominator != 0
    }
}

/// Driving a denominator to zero leaves the statement; it does not contradict it.
///
/// ```
/// use proofcarry::domain::ADivisionByZeroIsNotACounterexample;
///
/// let _ = ADivisionByZeroIsNotACounterexample::witness();
/// ```
pub struct ADivisionByZeroIsNotACounterexample;

impl ADivisionByZeroIsNotACounterexample {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // at zero the hypotheses fail, whatever the claim says
        assert!(
            matches!(verdict(0, true), Verdict::OutOfDomain),
            "a held claim at a zero denominator was judged inside the domain"
        );
        assert!(
            matches!(verdict(0, false), Verdict::OutOfDomain),
            "a failing claim at a zero denominator was called a counterexample"
        );
        assert!(
            !matches!(verdict(0, false), Verdict::Broken),
            "leaving the domain was reported as a counterexample"
        );
        // and the value is refused rather than approximated
        let broken = Quotient {
            numerator: 6,
            denominator: 0,
        };
        assert!(!broken.inside(), "a zero denominator was inside the domain");
        assert!(
            broken.value().is_none(),
            "a zero denominator produced a value"
        );
        // while a genuine failure inside the domain is a counterexample
        assert!(
            matches!(verdict(4, false), Verdict::Broken),
            "a failure inside the domain was not a counterexample"
        );
        assert!(
            matches!(verdict(4, true), Verdict::Held),
            "a success inside the domain was not held"
        );
        // and the three outcomes are distinct, so nothing above was aliased
        let mut left = 0usize;
        while left < Verdict::ALL.len() {
            let mut right = left + 1;
            while right < Verdict::ALL.len() {
                assert!(
                    Verdict::ALL[left].rank() != Verdict::ALL[right].rank(),
                    "two verdicts had the same rank"
                );
                right += 1;
            }
            left += 1;
        }
        Self
    }
}

/// Whatever the renderer does with the number, the verdict is the same.
///
/// ```
/// use proofcarry::domain::TheRendererCannotChangeTheVerdict;
///
/// let _ = TheRendererCannotChangeTheVerdict::witness();
/// ```
pub struct TheRendererCannotChangeTheVerdict;

impl TheRendererCannotChangeTheVerdict {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let denominators = [0i64, 1, -1, 2, 7, i64::MAX, i64::MIN];
        let renders = [0i64, 1, -1, i64::MAX, i64::MIN];
        let mut index = 0usize;
        let mut varied = 0usize;
        while index < denominators.len() {
            let denominator = denominators[index];
            let mut claim = 0usize;
            while claim < 2 {
                let holds = claim == 1;
                let reference = verdict_with_render(denominator, holds, renders[0]);
                let mut render = 1usize;
                while render < renders.len() {
                    let other = verdict_with_render(denominator, holds, renders[render]);
                    assert!(
                        reference.rank() == other.rank(),
                        "two renders at the same site gave different verdicts"
                    );
                    if renders[render] != renders[0] {
                        varied += 1;
                    }
                    render += 1;
                }
                claim += 1;
            }
            index += 1;
        }
        assert!(
            varied > 0,
            "the renders never differed, so nothing was varied"
        );
        // and the verdict still tracks the hypothesis, so ignoring the render did not ignore everything
        assert!(
            matches!(verdict_with_render(0, true, 42), Verdict::OutOfDomain),
            "ignoring the render also ignored the hypothesis"
        );
        assert!(
            matches!(verdict_with_render(3, false, 42), Verdict::Broken),
            "ignoring the render also ignored the claim"
        );
        Self
    }
}

impl Copy for ADivisionByZeroIsNotACounterexample {}
impl Clone for ADivisionByZeroIsNotACounterexample {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ADivisionByZeroIsNotACounterexample {}
impl crate::claims::Claim for ADivisionByZeroIsNotACounterexample {}

impl Copy for TheRendererCannotChangeTheVerdict {}
impl Clone for TheRendererCannotChangeTheVerdict {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheRendererCannotChangeTheVerdict {}
impl crate::claims::Claim for TheRendererCannotChangeTheVerdict {}

// ---------------------------------------------------------------------------
// Not a number: a symbol, carrying what it has and naming who says so
// ---------------------------------------------------------------------------
//
// The oldest way to say "no answer" is to return `-1`, and it is wrong twice over. It is **answerable** --
// `-3/3` is a legitimate `-1`, so no caller can tell a refusal from a result -- and it is **lossy**, because
// three different facts collapse onto one number.
//
// But the fix is not a bigger number. This crate has a better idiom for a thing that has no value and does have
// rules: [`crate::symbol`]'s markers with a stated status, and [`crate::period::Period`]'s "no value is not no
// object". So a refusal here is a **symbol that carries what it actually has** and names who vouches for it.

/// Which dimension an answer went into when it left the reals.
///
/// The point of naming an **axis** rather than carrying a value is that the sentinel `-1` is not a null: it is
/// where the exit lands when you square it. Every axis squares to the same `-1`, so `-1` is a *shadow* -- it
/// tells you the answer left the line, and it does not tell you which way.
///
/// ```
/// use proofcarry::domain::Axis;
///
/// // every axis squares to the same number, which is why -1 cannot say which one
/// assert_eq!(Axis::I.squared(), -1);
/// assert_eq!(Axis::J.squared(), -1);
/// assert_eq!(Axis::K.squared(), -1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// The first axis beyond the line.
    I,
    /// The second.
    J,
    /// The third.
    K,
}

impl Axis {
    /// What the axis squares to: the sentinel, for every axis.
    ///
    /// ```
    /// use proofcarry::domain::Axis;
    ///
    /// assert_eq!(Axis::I.squared(), -1);
    /// ```
    pub const fn squared(self) -> i64 {
        match self {
            Axis::I | Axis::J | Axis::K => -1,
        }
    }

    /// A number for the axis, because `-1` cannot carry one.
    ///
    /// ```
    /// use proofcarry::domain::Axis;
    ///
    /// // the axis is recoverable from the axis, and from nothing else
    /// assert_ne!(Axis::I.rank(), Axis::J.rank());
    /// assert_eq!(Axis::I.rank(), 0);
    /// ```
    pub const fn rank(self) -> u8 {
        match self {
            Axis::I => 0,
            Axis::J => 1,
            Axis::K => 2,
        }
    }
}

/// One kind of no-answer, with what it carries and who says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoAnswer {
    /// The answer exists, in another dimension: the **axis** is carried, so the shadow is not mistaken for the
    /// thing itself.
    Elsewhere {
        /// Which axis the answer went out along.
        axis: Axis,
    },
    /// The question lies outside the model, which is named rather than implied.
    OutOfModel {
        /// Which model the question left.
        model: &'static str,
    },
    /// The operation is not defined here, and there is nothing to carry -- which is itself the information.
    Forbidden,
}

/// Who vouches for a kind of no-answer being that kind.
///
/// The [`crate::symbol::Rule`] idiom: a claim written in English is an assumption until something checks it, so
/// the assumption says which side of the line it is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// A theorem: the refusal is forced.
    Forced,
    /// A choice: this crate decided the question is outside the model.
    Chosen,
}

impl NoAnswer {
    /// What a kind of no-answer is allowed to do, and where that permission comes from.
    ///
    /// ```
    /// use proofcarry::domain::{NoAnswer, Status};
    ///
    /// // a real root of a negative number is forced out of the reals, and the axis is right there
    /// let elsewhere = NoAnswer::Elsewhere { axis: proofcarry::domain::Axis::I };
    /// assert_eq!(elsewhere.status(), Status::Forced);
    /// // but calling a zero denominator "outside the model" is our choice, not a theorem
    /// let out = NoAnswer::OutOfModel { model: "rationals" };
    /// assert_eq!(out.status(), Status::Chosen);
    /// ```
    pub const fn status(self) -> Status {
        match self {
            NoAnswer::Elsewhere { .. } => Status::Forced,
            NoAnswer::OutOfModel { .. } => Status::Chosen,
            NoAnswer::Forbidden => Status::Forced,
        }
    }

    /// Whether this kind of no-answer carries something.
    ///
    /// ```
    /// use proofcarry::domain::{Axis, NoAnswer};
    ///
    /// // "elsewhere" has the axis in hand: refusing the line is not refusing everything
    /// assert!(NoAnswer::Elsewhere { axis: Axis::I }.carries_something());
    /// // and "forbidden" has nothing at all
    /// assert!(!NoAnswer::Forbidden.carries_something());
    /// ```
    pub const fn carries_something(self) -> bool {
        match self {
            NoAnswer::Elsewhere { .. } | NoAnswer::OutOfModel { .. } => true,
            NoAnswer::Forbidden => false,
        }
    }

    /// The squared modulus of the carried value, when there is one -- which is how a refusal keeps its object.
    ///
    /// ```
    /// use proofcarry::domain::{Axis, NoAnswer};
    ///
    /// // the shadow of an axis is the unit in the reals, so refusing the line is not losing the answer
    /// assert_eq!(NoAnswer::Elsewhere { axis: Axis::I }.modulus_squared(), Some(1));
    /// assert_eq!(NoAnswer::Forbidden.modulus_squared(), None);
    /// ```
    pub const fn modulus_squared(self) -> Option<i64> {
        match self {
            // the shadow of every axis is the unit in the reals, so the modulus cannot separate them
            NoAnswer::Elsewhere { axis } => {
                let shadow = axis.squared();
                Some(shadow * shadow)
            }
            NoAnswer::OutOfModel { .. } => None,
            NoAnswer::Forbidden => None,
        }
    }
}

/// A stable number for each kind of no-answer, because `==` on the enum is not const.
const fn rank_of(kind: NoAnswer) -> u8 {
    match kind {
        NoAnswer::Elsewhere { .. } => 0,
        NoAnswer::OutOfModel { .. } => 1,
        NoAnswer::Forbidden => 2,
    }
}

/// Every kind of no-answer this crate names.
pub const KINDS: [NoAnswer; 3] = [
    NoAnswer::Elsewhere { axis: Axis::I },
    NoAnswer::OutOfModel {
        model: "the rationals",
    },
    NoAnswer::Forbidden,
];

/// Refusing a real is not refusing a thing: the other plane keeps the value.
///
/// ```
/// use proofcarry::domain::ARefusalIsNotAnAbsence;
///
/// let _ = ARefusalIsNotAnAbsence::witness();
/// ```
pub struct ARefusalIsNotAnAbsence;

impl ARefusalIsNotAnAbsence {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the square root of minus one is refused as a real and carried as a unit complex number
        let root = NoAnswer::Elsewhere { axis: Axis::I };
        assert!(
            root.carries_something(),
            "the other-dimension answer was discarded instead of carried"
        );
        assert!(
            matches!(root.modulus_squared(), Some(1)),
            "the shadow of the axis was not a unit"
        );
        // while a genuine absence carries nothing, and the type says which is which
        assert!(
            !NoAnswer::Forbidden.carries_something(),
            "an absence claimed to carry something"
        );
        assert!(
            matches!(NoAnswer::Forbidden.modulus_squared(), None),
            "an absence produced a modulus"
        );
        // so the two are different shapes of answer, not one shape with a flag
        assert!(
            root.carries_something() != NoAnswer::Forbidden.carries_something(),
            "a carried answer and an absence were the same shape"
        );
        Self
    }
}

/// Three sentences need three carriers, so no single number can hold them.
///
/// The `-1` convention fails by pigeonhole: `Elsewhere` carries a value, `OutOfModel` carries a name, and
/// `Forbidden` carries nothing, so a projection onto one fixed carrier must either drop the payload or invent
/// one. This claim states that arithmetically rather than by appeal.
///
/// ```
/// use proofcarry::domain::ThreeSentencesNeedThreeCarriers;
///
/// let _ = ThreeSentencesNeedThreeCarriers::witness();
/// ```
pub struct ThreeSentencesNeedThreeCarriers;

impl ThreeSentencesNeedThreeCarriers {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // two kinds carry and one does not, so the carrier is not uniform
        let mut carrying = 0usize;
        let mut empty = 0usize;
        let mut index = 0usize;
        while index < KINDS.len() {
            if KINDS[index].carries_something() {
                carrying += 1;
            } else {
                empty += 1;
            }
            index += 1;
        }
        assert!(carrying > 0 && empty > 0, "every kind had the same carrier");
        // and the kinds are distinguishable, so nothing above is an alias
        let mut left = 0usize;
        while left < KINDS.len() {
            let mut right = left + 1;
            while right < KINDS.len() {
                // the kinds are told apart by a rank, because `==` on the enum is not const
                assert!(
                    rank_of(KINDS[left]) != rank_of(KINDS[right]),
                    "two kinds of no-answer were the same value"
                );
                right += 1;
            }
            left += 1;
        }
        // and the statuses are not uniform either: one of these is our choice, not a theorem
        let mut forced = 0usize;
        let mut chosen = 0usize;
        // and every axis squares to the same shadow, so the sentinel cannot say which dimension it was
        let axes = [Axis::I, Axis::J, Axis::K];
        let mut seen = 0usize;
        let mut index = 0usize;
        while index < axes.len() {
            assert!(
                axes[index].squared() == axes[0].squared(),
                "two axes squared to different things, so -1 would distinguish them"
            );
            let mut earlier = 0usize;
            let mut first = true;
            while earlier < index {
                if axes[earlier].rank() == axes[index].rank() {
                    first = false;
                }
                earlier += 1;
            }
            if first {
                seen += 1;
            }
            index += 1;
        }
        assert!(
            seen == 3,
            "the axes were not three distinct directions, so carrying one would mean nothing"
        );
        let mut index = 0usize;
        while index < KINDS.len() {
            match KINDS[index].status() {
                Status::Forced => forced += 1,
                Status::Chosen => chosen += 1,
            }
            index += 1;
        }
        assert!(
            forced > 0 && chosen > 0,
            "the refusals were all of one status, so the label carried no information"
        );
        // and the verdict type is the same lesson at another altitude: three outcomes, not two
        assert!(Verdict::ALL.len() == 3, "the verdict type lost an outcome");
        assert!(
            !matches!(verdict(0, false), Verdict::Broken),
            "the verdict type collapsed 'not about this' back into 'false'"
        );
        Self
    }
}

impl Copy for ARefusalIsNotAnAbsence {}
impl Clone for ARefusalIsNotAnAbsence {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ARefusalIsNotAnAbsence {}
impl crate::claims::Claim for ARefusalIsNotAnAbsence {}

impl Copy for ThreeSentencesNeedThreeCarriers {}
impl Clone for ThreeSentencesNeedThreeCarriers {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ThreeSentencesNeedThreeCarriers {}
impl crate::claims::Claim for ThreeSentencesNeedThreeCarriers {}
