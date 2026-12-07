//! Fuzzing a claim's callable twin.
//!
//! A claim here is a type, and a type cannot be called. To push data through an
//! argument you need a [`Mirror`]: the same statement written as a function of
//! values. Nothing guarantees a mirror says what its type says — that is what
//! this crate is for, and why a mirror is never evidence on its own.
//!
//! Two experiments run over one set of cases, and they are not the same
//! experiment:
//!
//! - **property** — the mirror must *hold* on every case. This guards
//!   completeness: a claim too strict rejects what it should accept.
//! - **mutation** — a damage d [`Sibling`] must *fail* on at least one case.
//!   This guards soundness: a statement too weak accepts what it should reject.
//!
//! A sibling that no case can kill is a [`survivor`](Verdict::survivors), and it
//! is the interesting result. It means the statement does not separate two
//! different things — the claim is under-specified, not proved.
//!
//! Writing a mirror by hand means a struct, an enum of faults, a `Mirror` impl
//! and a `Mutation` impl for every statement. [`claim!`] writes all four from one
//! declaration, so the only thing a person types is the mathematics.
//!
//! The case that kills a sibling is a [`Witness`]. It belongs to neither side:
//! the claim cannot produce it (it only says what holds), and the sibling cannot
//! either (it only fails). It exists only in the exchange, and what it leaves
//! behind is a smaller question.

#![forbid(unsafe_code)]

use core::task::Poll;

mod macros;

/// One concrete input, handed to a claim.
///
/// Values, not types: this is the whole reason the crate exists. A `Case` is
/// what the two experiments share, and therefore the only thing that can carry
/// information from one to the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case(pub Vec<usize>);

impl Case {
    /// A case from any list of numbers.
    pub fn new(values: impl Into<Vec<usize>>) -> Self {
        Self(values.into())
    }

    /// The `i`th value, or zero if the case is shorter. Mirrors are written to
    /// be total: a short case is a wrong case, not a panic.
    pub fn at(&self, i: usize) -> usize {
        self.0.get(i).copied().unwrap_or(0)
    }
}

/// A definite refutation.
///
/// Today it is a marker: the answer "no" and nothing else. It is a type rather
/// than a `bool` because the useful version carries evidence — the case that
/// broke the statement — and that is a receipt for the negation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refuted;

/// What a mirror says about one case.
///
/// Two dimensions, kept apart, because they are not the same question:
///
/// - the **outer** one is `Poll`: is there an answer yet?
/// - the **inner** one is `Result`: and if so, does the statement stand?
///
/// A `bool` collapses both, and a statement whose body is not written yet is
/// neither yes nor no — it is *not ready*. Building it this way means the
/// failure lives inside the finished value, exactly as a future's error lives
/// inside `Ready`, and it leaves room for a pending case that some worker will
/// eventually answer (a `Waker`) versus one that nothing will (our blank).
///
/// The three constants read as sentences: [`HOLDS`], [`REFUTED`], [`UNKNOWN`].
pub type Answer = core::task::Poll<Result<(), Refuted>>;

/// The statement holds for this case.
pub const HOLDS: Answer = Answer::Ready(Ok(()));

/// The statement is false for this case.
pub const REFUTED: Answer = Answer::Ready(Err(Refuted));

/// Nothing has been said yet: the body is not written.
pub const UNKNOWN: Answer = Answer::Pending;

/// A statement whose body is not written yet./// A statement whose body is not written yet.
///
/// Passing this where a body would go is how a shape gets declared before it can
/// be answered: the mirror says [`Answer::Unknown`], the sweep reports an
/// undecided case, and nothing is recorded as proved.
#[derive(Clone, Copy, Debug)]
pub struct Blank;

/// What a body may be: a yes/no, or an admission that it is not written yet.
pub trait IntoAnswer {
    /// The answer this body stands for.
    fn into_answer(self) -> Answer;
}

impl IntoAnswer for bool {
    fn into_answer(self) -> Answer {
        if self { HOLDS } else { REFUTED }
    }
}

impl IntoAnswer for Blank {
    fn into_answer(self) -> Answer {
        UNKNOWN
    }
}

/// Lift a body into an answer, whichever kind of body it is.
pub fn answer_of(body: impl IntoAnswer) -> Answer {
    body.into_answer()
}

/// The callable twin of a claim.
///
/// A claim is a type; a type cannot be called. A mirror is the same statement
/// written as a function of values, so a machine can push [`Case`]s through it.
///
/// Two honest warnings:
///
/// - A mirror can encode the same mistake as its type. Property testing alone
///   would then confirm the mirror agrees with itself, which proves nothing.
///   This is why [`Mutation`] exists and why a surviving sibling matters more
///   than a passing case.
/// - A mirror is sampling, so it can only ever refute. It kills claims. It
///   cannot establish one — the finite sweep and the citation keep that job.
pub trait Mirror {
    /// What the statement says about this case.
    ///
    /// Required, because `Unknown` is a real answer and a trait that cannot
    /// express it will quietly turn blanks into failures or into passes.
    fn answer(&self, case: &Case) -> Answer;

    /// A definite yes, for the places that only care about the ordinary case.
    fn holds(&self, case: &Case) -> bool {
        self.answer(case) == HOLDS
    }
}

/// A deliberately damaged copy of a claim, with a name to blame.
///
/// A sibling is a *different value* of the same type, never the same value
/// mutated in place. A thing that could both hold and be broken at once would
/// be grading itself.
pub struct Sibling<M> {
    /// What was broken, in words.
    pub name: &'static str,
    /// The broken thing itself.
    pub mirror: M,
}

impl<M> Sibling<M> {
    /// Name a damaged copy.
    pub const fn new(name: &'static str, mirror: M) -> Self {
        Self { name, mirror }
    }
}

/// A claim that knows how to damage itself.
///
/// Implementors return siblings that *should* be caught. If one is not, the
/// claim is not wrong — the statement is too weak to tell the two apart, which
/// is a different and more useful finding.
pub trait Mutation: Mirror + Sized {
    /// The damaged copies that a good statement should reject.
    fn siblings(&self) -> Vec<Sibling<Self>>;
}

/// The case that separates a claim from one of its damaged siblings.
///
/// The claim cannot produce one (it only says what holds), and the sibling
/// cannot either (it only fails). A witness exists only while both are being
/// run against the same data, which is why it is the thing worth printing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    /// Which sibling this case kills.
    pub sibling: &'static str,
    /// The smallest case found, after shrinking.
    pub case: Case,
}

/// What one run found.
#[derive(Debug, Default)]
pub struct Verdict {
    /// How many cases were pushed through the claim itself.
    pub checked: usize,
    /// Cases the claim itself rejected. Any entry here is a bug in the claim or
    /// in the shaping of the cases — never a result to build on.
    pub false_alarms: Vec<Case>,
    /// Cases the claim itself could not answer. A blank sweep proves nothing,
    /// and saying so is the whole point of having the third answer.
    pub undecided: Vec<Case>,
    /// One killing case per sibling that died.
    pub witnesses: Vec<Witness>,
    /// Siblings no case could kill. The statement does not separate them.
    pub survivors: Vec<&'static str>,
}

impl Verdict {
    /// Did the claim hold everywhere it was asked to, and answer everywhere?
    pub const fn held(&self) -> bool {
        self.false_alarms.is_empty() && self.undecided.is_empty()
    }

    /// Did every damaged sibling die?
    pub const fn killed(&self) -> (usize, usize) {
        (
            self.witnesses.len(),
            self.witnesses.len() + self.survivors.len(),
        )
    }
}

/// Run both experiments over one set of cases.
///
/// Property first, then mutation: a claim that rejects its own data cannot be
/// judged by what its siblings do.
pub fn fuzz<M: Mutation>(claim: &M, cases: &[Case]) -> Verdict {
    let mut verdict = Verdict {
        checked: cases.len(),
        ..Verdict::default()
    };

    for case in cases {
        match claim.answer(case) {
            Poll::Ready(Ok(())) => {}
            Poll::Ready(Err(Refuted)) => verdict.false_alarms.push(case.clone()),
            Poll::Pending => verdict.undecided.push(case.clone()),
        }
    }

    for sibling in claim.siblings() {
        let mut killed_by: Option<&Case> = None;
        for case in cases {
            // A sibling only dies on a definite difference. If either side does
            // not know, nothing has been learned.
            let claim_says = claim.answer(case);
            let sibling_says = sibling.mirror.answer(case);
            match (claim_says, sibling_says) {
                // Both finished, and they disagree: the sibling is dead.
                (Poll::Ready(a), Poll::Ready(b)) if a != b => {
                    killed_by = Some(case);
                    break;
                }
                _ => {}
            }
        }
        match killed_by {
            Some(case) => verdict.witnesses.push(Witness {
                sibling: sibling.name,
                case: case.clone(),
            }),
            None => verdict.survivors.push(sibling.name),
        }
    }

    verdict
}

/// Shrink a killing case by halving its values, keeping only the moves that
/// still kill.
///
/// The result is the smallest witness this search can find, and a smaller
/// witness is a smaller question: "why does it fail at 3?" beats "why does it
/// fail at 8417?".
pub fn shrink<M: Mutation>(claim: &M, sibling: &str, case: &Case) -> Case {
    let Some(target) = claim.siblings().into_iter().find(|s| s.name == sibling) else {
        return case.clone();
    };
    let mut best = case.clone();
    let mut step = 1usize;
    while step < 64 {
        let mut improved = false;
        for i in 0..best.0.len() {
            let value = best.0[i];
            if value < step {
                continue;
            }
            let mut candidate = best.clone();
            candidate.0[i] = value - step;
            if claim.holds(&candidate) != target.mirror.holds(&candidate) {
                best = candidate;
                improved = true;
            }
        }
        if !improved {
            step *= 2;
        }
    }
    best
}

/// A deterministic source of cases, so a failure reproduces from a seed.
///
/// No dependency, no entropy: the same seed gives the same run on every machine,
/// which is the only property a fuzzer needs to be trustworthy.
pub struct Seed(u64);

impl Seed {
    /// Start from a number. Any number.
    pub const fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    /// The next pseudo-random number. Not `Iterator::next`: this generator has no `Item` and no end.
    pub const fn take(&mut self) -> u64 {
        // xorshift64*: small, deterministic, good enough to spread cases out.
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A value in `0..bound`, or 0 when the bound is 0.
    pub const fn below(&mut self, bound: u64) -> u64 {
        if bound == 0 { 0 } else { self.take() % bound }
    }
}

/// A case read off a byte tape, which is what a coverage-guided fuzzer produces.
///
/// [`Case`] is a hand-rolled version of exactly this idea: a short list of numbers that a mirror reads positionally.
/// [`arbitrary::Unstructured`] is the same idea with the rest of the world's blessing -- `cargo fuzz`, libFuzzer and
/// any other engine that speaks the `Arbitrary` trait can produce one. So the tape is read into a case here, once,
/// rather than every mirror learning a byte format.
///
/// The width is deliberately small: a mirror's arguments are lengths, indices and small counts, and a full 64-bit
/// value per argument would make a fuzzer spend its budget on numbers no statement can distinguish. Each argument
/// is **one byte**, so a 16-byte input is a 16-argument case and small inputs stay meaningful.
///
/// ```
/// use maph_tactic::{Case, from_bytes};
///
/// // three bytes, three arguments, read in order
/// let case = from_bytes(&[1, 2, 3]);
/// assert_eq!(case.at(0), 1);
/// assert_eq!(case.at(1), 2);
/// // and a short tape is a short case, not a panic: `at` is total by design
/// assert_eq!(case.at(9), 0);
/// ```
#[cfg(feature = "arbitrary")]
pub fn from_bytes(tape: &[u8]) -> Case {
    Case(tape.iter().map(|byte| usize::from(*byte)).collect())
}

/// The same reading, from the `arbitrary` crate's own view of a byte tape.
///
/// **The read is bounded by the tape, not by the read succeeding.** `arbitrary::<u8>()` is total: an exhausted
/// `Unstructured` answers `Ok(0)` forever, so a `while let Ok(..)` loop never ends -- a real infinite loop that
/// pushes a value per iteration. The count comes from `len()` before the tape is touched, and the loop runs that
/// many times.
///
/// ```
/// use maph_tactic::{Case, from_unstructured};
///
/// let mut bytes = arbitrary::Unstructured::new(&[4, 5, 6]);
/// let case = from_unstructured(&mut bytes);
/// assert_eq!(case.at(0), 4);
/// // and the tape is exhausted, so the case is three values and not an unbounded run
/// assert_eq!(case.0.len(), 3);
/// ```
///
/// Running it twice on the same tape is the case that used to hang:
///
/// ```
/// use maph_tactic::from_unstructured;
///
/// let empty: &[u8] = &[];
/// let mut tape = arbitrary::Unstructured::new(empty);
/// // an exhausted tape is an empty case, immediately -- not a loop
/// assert!(from_unstructured(&mut tape).0.is_empty());
/// assert!(tape.is_empty());
/// ```
#[cfg(feature = "arbitrary")]
pub fn from_unstructured(bytes: &mut arbitrary::Unstructured<'_>) -> Case {
    // Bounded by the tape's own length, never by the read succeeding. `arbitrary::<u8>()` is **total**: on an
    // exhausted tape it returns `Ok(0)` rather than `Err`, so `while let Ok(byte)` never terminates and pushes a
    // value per iteration until memory runs out. That is a genuine infinite loop, and it is why the count is
    // taken from `len()` before the loop instead of being discovered by it.
    let count = bytes.len();
    let mut values = Vec::with_capacity(count);
    let mut taken = 0usize;
    while taken < count {
        match bytes.arbitrary::<u8>() {
            Ok(byte) => values.push(usize::from(byte)),
            Err(_) => break,
        }
        taken += 1;
    }
    Case(values)
}

#[cfg(feature = "arbitrary")]
impl<'a> arbitrary::Arbitrary<'a> for Case {
    fn arbitrary(bytes: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(from_unstructured(bytes))
    }
}

/// A strategy that produces cases, so a failing case can be **shrunk** to a minimal one.
///
/// The fuzz target in `fuzz/` finds a tape that breaks a claim. A raw tape is not a witness: it is usually forty
/// bytes where two would do, and the person reading it has to do the minimisation by hand. `proptest` does that
/// minimisation, and it needs a strategy rather than a tape -- so this is the bridge, and the widths match
/// [`from_bytes`] exactly: one byte per argument, at most [`MAX_ARGUMENTS`].
///
/// ```
/// use maph_tactic::{MAX_ARGUMENTS, case_strategy};
/// use proptest::prelude::*;
/// use proptest::strategy::ValueTree;
///
/// let mut runner = proptest::test_runner::TestRunner::deterministic();
/// let case = case_strategy().new_tree(&mut runner).unwrap().current();
/// assert!(case.0.len() <= MAX_ARGUMENTS);
/// ```
#[cfg(feature = "proptest")]
pub fn case_strategy() -> impl proptest::strategy::Strategy<Value = Case> {
    use proptest::prelude::*;
    proptest::collection::vec(any::<u8>(), 0..=MAX_ARGUMENTS)
        .prop_map(|bytes| Case(bytes.into_iter().map(usize::from).collect()))
}

/// The most arguments a generated case carries.
///
/// A mirror reads its arguments positionally out of a case, so a case longer than any mirror's arity is bytes the
/// shrinker would have to remove before it could report a minimal witness. Sixteen is above every mirror here and
/// far below a tape that is tedious to read.
pub const MAX_ARGUMENTS: usize = 16;
