//! Curry-Howard, read backwards: a proof term is a **record of what it depends on**.
//!
//! The correspondence says a proof *is* a term and a proposition *is* its type. The useful half of
//! that, for anybody staring at a machine-checked development they cannot read, is not the term's
//! shape -- a tactic-produced term of a million lines is a search result, not an argument -- but its
//! **type** and its **axioms**:
//!
//! ```text
//!   the type    what was proved, exactly
//!   the axioms  what it was proved from
//! ```
//!
//! Both are checkable, both are finite, and both are what a reader actually needs. Rubenstein's
//! verification of the 2026 development reports exactly this: the five theorems "depend only on
//! Lean's three standard axioms", and their statements are compared against a challenge file by
//! `lake comparator --paranoid`.
//!
//! # The three standard axioms are a commitment, not a formality
//!
//! Every classical Lean proof rests on some subset of
//!
//! ```text
//!   propext           two propositions that imply each other are equal
//!   Quot.sound        quotient equality is what it looks like
//!   Classical.choice  a choice function exists
//! ```
//!
//! A proof that needs a **fourth** axiom is a proof of something else, and the audit is the only
//! thing that tells you which. That is why this module exists as a type rather than a sentence: the
//! count is a refusal.

/// One of the three axioms a classical Lean proof may rest on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Axiom {
    /// Two propositions that imply each other are equal.
    Propext,
    /// Quotient equality is what it looks like.
    QuotSound,
    /// A choice function exists.
    Choice,
}

impl Axiom {
    /// The three, in the order `#print axioms` reports them.
    pub const ALL: [Axiom; 3] = [Axiom::Propext, Axiom::QuotSound, Axiom::Choice];

    /// How many there are.
    pub const fn count() -> usize {
        3
    }

    /// What this axiom says.
    pub const fn says(&self) -> &'static str {
        match self {
            Axiom::Propext => "propositions that imply each other are equal",
            Axiom::QuotSound => "quotient equality is what it looks like",
            Axiom::Choice => "a choice function exists",
        }
    }

    /// Is this one of the three? Anything else is not among them by construction, which is the
    /// point of the enum.
    pub const fn is_standard(&self) -> bool {
        matches!(self, Axiom::Propext | Axiom::QuotSound | Axiom::Choice)
    }

    /// The rank used to name an axiom as a number, for the audit count.
    pub const fn rank(&self) -> usize {
        match self {
            Axiom::Propext => 0,
            Axiom::QuotSound => 1,
            Axiom::Choice => 2,
        }
    }
}

/// The claim that a proof depends on **no more than the three standard axioms**.
///
/// ```
/// use proofcarry::provenance::{Axiom, DependsOnlyOnTheStandardThree};
///
/// let _ = DependsOnlyOnTheStandardThree::<3>::witness();
/// assert_eq!(DependsOnlyOnTheStandardThree::<3>::names().len(), 3);
/// // one axiom is also fine: a proof may use fewer
/// let _ = DependsOnlyOnTheStandardThree::<1>::witness();
/// ```
///
/// A fourth is a refusal, because it would be a proof of something else:
///
/// ```compile_fail
/// use proofcarry::provenance::DependsOnlyOnTheStandardThree;
///
/// const FOUR: DependsOnlyOnTheStandardThree<4> = DependsOnlyOnTheStandardThree::<4>::witness();
/// ```
pub struct DependsOnlyOnTheStandardThree<const USED: usize>;

impl<const USED: usize> DependsOnlyOnTheStandardThree<USED> {
    /// Hand over the audit, or refuse.
    pub const fn witness() -> Self {
        assert!(
            USED <= Axiom::count(),
            "a proof resting on a fourth axiom is a proof of something else"
        );
        Self
    }

    /// The names of the axioms this proof rests on, taken from the front of the standard list.
    pub const fn names() -> [&'static str; 3] {
        [
            Axiom::ALL[0].says(),
            Axiom::ALL[1].says(),
            Axiom::ALL[2].says(),
        ]
    }

    /// How many of them were actually used.
    pub const fn used() -> usize {
        USED
    }

    /// Is this proof classical at all, or does it use no axioms?
    pub const fn is_classical() -> bool {
        USED > 0
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a proof depends on at most three axioms, and the audit says which"
    }
}

/// The claim that the **statement** is the part of a formal proof worth mirroring.
///
/// It is the type, not the term: a proposition this repository can restate, refuse, and check, where
/// a million-line term cannot be read by anyone. The extraction is one-way and stays that way --
/// Lean is read for its statements here, never written into.
///
/// ```
/// use proofcarry::provenance::TheStatementIsTheArtefact;
///
/// let _ = TheStatementIsTheArtefact::witness();
/// assert_eq!(TheStatementIsTheArtefact::what_a_reader_needs().len(), 2);
/// ```
pub struct TheStatementIsTheArtefact;

impl TheStatementIsTheArtefact {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // a statement and an axiom list are finite; a proof term of a million lines is not something
        // a reader extracts anything from
        assert!(
            Self::what_a_reader_needs().len() == 2,
            "a reader needs exactly the type and the axioms"
        );
        Self
    }

    /// The two things a reader can actually use.
    pub const fn what_a_reader_needs() -> [&'static str; 2] {
        [
            "the type: what was proved",
            "the axioms: what it was proved from",
        ]
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "mirror the statement, audit the axioms, and do not try to read the term"
    }
}

impl<const USED: usize> Copy for DependsOnlyOnTheStandardThree<USED> {}
impl<const USED: usize> Clone for DependsOnlyOnTheStandardThree<USED> {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for TheStatementIsTheArtefact {}
impl Clone for TheStatementIsTheArtefact {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const USED: usize> crate::claims::sealed::Sealed for DependsOnlyOnTheStandardThree<USED> {}
impl<const USED: usize> crate::claims::Claim for DependsOnlyOnTheStandardThree<USED> {}
impl crate::claims::sealed::Sealed for TheStatementIsTheArtefact {}
impl crate::claims::Claim for TheStatementIsTheArtefact {}
