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

/// What a mirror says about one case.
///
/// `bool` forces every statement into yes or no, and a statement whose body is
/// not written yet is neither. A blank has to be *sayable*, or the honest thing
/// — not knowing — gets recorded as a pass.
///
/// The shape is `std::task::Poll`'s: one arm means finished, one means not yet,
/// and the caller cannot fold the second into the first by accident. It has a
/// third arm because a statement can also be *wrong*, which is a definite answer
/// and not the same as unfinished.
///
/// `Poll::Pending` carries a `Waker` — a promise that the runtime will come
/// back. `Unknown` carries nothing, and that is the honest difference: nothing
/// will complete a blank unless a person writes the body, which is why a blank
/// belongs in a list of holes rather than in a queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The statement holds for this case.
    Holds,
    /// It does not.
    Fails,
    /// The body is not written yet. Not a pass, not a failure.
    Unknown,
}

impl Answer {
    /// Lift an ordinary yes/no into an answer.
    pub const fn of(holds: bool) -> Self {
        if holds { Self::Holds } else { Self::Fails }
    }

    /// Is this a definite yes?
    pub const fn is_holds(self) -> bool {
        matches!(self, Self::Holds)
    }
}

/// A statement whose body is not written yet.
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
        Answer::of(self)
    }
}

impl IntoAnswer for Blank {
    fn into_answer(self) -> Answer {
        Answer::Unknown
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
        self.answer(case).is_holds()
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
    pub fn new(name: &'static str, mirror: M) -> Self {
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
    pub fn held(&self) -> bool {
        self.false_alarms.is_empty() && self.undecided.is_empty()
    }

    /// Did every damaged sibling die?
    pub fn killed(&self) -> (usize, usize) {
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
    let mut verdict = Verdict::default();
    verdict.checked = cases.len();

    for case in cases {
        match claim.answer(case) {
            Answer::Holds => {}
            Answer::Fails => verdict.false_alarms.push(case.clone()),
            Answer::Unknown => verdict.undecided.push(case.clone()),
        }
    }

    for sibling in claim.siblings() {
        let mut killed_by: Option<&Case> = None;
        for case in cases {
            // A sibling only dies on a definite difference. If either side does
            // not know, nothing has been learned.
            let claim_says = claim.answer(case);
            let sibling_says = sibling.mirror.answer(case);
            if claim_says != Answer::Unknown
                && sibling_says != Answer::Unknown
                && claim_says != sibling_says
            {
                killed_by = Some(case);
                break;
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
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    /// The next pseudo-random number.
    pub fn next(&mut self) -> u64 {
        // xorshift64*: small, deterministic, good enough to spread cases out.
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A value in `0..bound`, or 0 when the bound is 0.
    pub fn below(&mut self, bound: u64) -> u64 {
        if bound == 0 { 0 } else { self.next() % bound }
    }
}
