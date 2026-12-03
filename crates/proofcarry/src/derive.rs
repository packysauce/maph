//! Derivations: a proof you can look at.
//!
//! A receipt is a value, and a value has no shape to print. A derivation is built
//! by the same steps, typed by the same claims, and keeps the tree of steps it took
//! so the proof can be shown as a tree or written back out as a Lean term.
//!
//! Not part of the one-sitting core. Nothing here can make a claim true: the
//! step functions are typed on [`Claim`]s, so the compiler refuses a step that does
//! not follow, but the printed [`Stmt`]s are text supplied by the caller. Read the
//! tree as a report of the proof, and the types as the proof.
//!
//! A step that does not follow does not compile:
//!
//! ```compile_fail
//! use proofcarry::claims::*;
//! use proofcarry::derive::*;
//!
//! fn bad<P: Claim, Q: Claim>(h: Proved<Or<P, Q>>) -> Proved<P> {
//!     and_left(h)
//! }
//! ```

use std::fmt;
use std::marker::PhantomData;

use crate::claims::{And, Claim, Or};

/// A statement, as text with structure. Mirrors the claim's type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    Atom(String),
    And(Box<Stmt>, Box<Stmt>),
    Or(Box<Stmt>, Box<Stmt>),
}

impl Stmt {
    pub fn atom(name: &str) -> Stmt {
        Stmt::Atom(name.to_string())
    }

    pub fn and(left: Stmt, right: Stmt) -> Stmt {
        Stmt::And(Box::new(left), Box::new(right))
    }

    pub fn or(left: Stmt, right: Stmt) -> Stmt {
        Stmt::Or(Box::new(left), Box::new(right))
    }

    fn operand(&self) -> String {
        match self {
            Stmt::Atom(_) => self.to_string(),
            _ => format!("({self})"),
        }
    }
}

impl fmt::Display for Stmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Stmt::Atom(name) => write!(f, "{name}"),
            Stmt::And(a, b) => write!(f, "{} ∧ {}", a.operand(), b.operand()),
            Stmt::Or(a, b) => write!(f, "{} ∨ {}", a.operand(), b.operand()),
        }
    }
}

/// One inference step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule {
    /// Taken as given, by name.
    Assume(String),
    AndLeft,
    AndRight,
    AndIntro,
    OrInl,
    OrInr,
    /// Split on a disjunction; each branch names the hypothesis it gets.
    OrElim {
        left: String,
        right: String,
    },
}

impl Rule {
    pub(crate) fn label(&self) -> String {
        use crate::render::{
            CASES, CHOOSE_LEFT, CHOOSE_RIGHT, GIVEN, PAIR, TAKE_FIRST, TAKE_SECOND,
        };
        match self {
            Rule::Assume(name) => format!("{GIVEN}{name}"),
            Rule::AndLeft => TAKE_FIRST.into(),
            Rule::AndRight => TAKE_SECOND.into(),
            Rule::AndIntro => PAIR.into(),
            Rule::OrInl => CHOOSE_LEFT.into(),
            Rule::OrInr => CHOOSE_RIGHT.into(),
            Rule::OrElim { left, right } => format!("{CASES}{left} | {right})"),
        }
    }
}

/// The tree of steps: a rule, what it concluded, and what it stood on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derivation {
    pub rule: Rule,
    pub concludes: Stmt,
    pub from: Vec<Derivation>,
}

impl Derivation {
    /// The tree, one step per line, conclusion first.
    pub fn tree(&self) -> String {
        crate::render::derivation(self)
    }

    /// The Lean term this derivation stands for.
    pub fn lean(&self) -> String {
        let arg = |d: &Derivation| d.lean_arg();
        match &self.rule {
            Rule::Assume(name) => name.clone(),
            Rule::AndLeft => format!("{}.1", arg(&self.from[0])),
            Rule::AndRight => format!("{}.2", arg(&self.from[0])),
            Rule::AndIntro => format!("⟨{}, {}⟩", self.from[0].lean(), self.from[1].lean()),
            Rule::OrInl => format!("Or.inl {}", arg(&self.from[0])),
            Rule::OrInr => format!("Or.inr {}", arg(&self.from[0])),
            Rule::OrElim { left, right } => format!(
                "Or.elim {} (fun {left} => {}) (fun {right} => {})",
                arg(&self.from[0]),
                self.from[1].lean(),
                self.from[2].lean()
            ),
        }
    }

    fn lean_arg(&self) -> String {
        match self.rule {
            Rule::Assume(_) | Rule::AndLeft | Rule::AndRight | Rule::AndIntro => self.lean(),
            _ => format!("({})", self.lean()),
        }
    }

    /// A whole theorem, ready to hand to Lean.
    pub fn lean_theorem(&self, name: &str, atoms: &[&str], hyp: &str, given: &Stmt) -> String {
        format!(
            "theorem {name} {{{} : Prop}} ({hyp} : {given}) : {} :=\n  {}\n",
            atoms.join(" "),
            self.concludes,
            self.lean()
        )
    }
}

/// A claim together with how it was reached.
pub struct Proved<C: Claim> {
    pub derivation: Derivation,
    claim: PhantomData<C>,
}

fn step<C: Claim>(rule: Rule, concludes: Stmt, from: Vec<Derivation>) -> Proved<C> {
    Proved {
        derivation: Derivation {
            rule,
            concludes,
            from,
        },
        claim: PhantomData,
    }
}

const MISMATCH: &str = "the statement given does not match the claim's type";

/// Take a claim as given.
pub fn assume<C: Claim>(name: &str, stmt: Stmt) -> Proved<C> {
    step(Rule::Assume(name.to_string()), stmt, vec![])
}

pub fn and_left<P: Claim, Q: Claim>(of: Proved<And<P, Q>>) -> Proved<P> {
    let Stmt::And(left, _) = of.derivation.concludes.clone() else {
        panic!("{MISMATCH}")
    };
    step(Rule::AndLeft, *left, vec![of.derivation])
}

pub fn and_right<P: Claim, Q: Claim>(of: Proved<And<P, Q>>) -> Proved<Q> {
    let Stmt::And(_, right) = of.derivation.concludes.clone() else {
        panic!("{MISMATCH}")
    };
    step(Rule::AndRight, *right, vec![of.derivation])
}

pub fn and_intro<P: Claim, Q: Claim>(left: Proved<P>, right: Proved<Q>) -> Proved<And<P, Q>> {
    let stmt = Stmt::and(
        left.derivation.concludes.clone(),
        right.derivation.concludes.clone(),
    );
    step(
        Rule::AndIntro,
        stmt,
        vec![left.derivation, right.derivation],
    )
}

/// `other` is the right-hand side that was not proved.
pub fn or_inl<P: Claim, Q: Claim>(of: Proved<P>, other: Stmt) -> Proved<Or<P, Q>> {
    let stmt = Stmt::or(of.derivation.concludes.clone(), other);
    step(Rule::OrInl, stmt, vec![of.derivation])
}

/// `other` is the left-hand side that was not proved.
pub fn or_inr<P: Claim, Q: Claim>(other: Stmt, of: Proved<Q>) -> Proved<Or<P, Q>> {
    let stmt = Stmt::or(other, of.derivation.concludes.clone());
    step(Rule::OrInr, stmt, vec![of.derivation])
}

/// Split on a disjunction. Both branches must reach the same claim.
pub fn or_elim<P: Claim, Q: Claim, R: Claim>(
    of: Proved<Or<P, Q>>,
    left: &str,
    on_left: impl FnOnce(Proved<P>) -> Proved<R>,
    right: &str,
    on_right: impl FnOnce(Proved<Q>) -> Proved<R>,
) -> Proved<R> {
    let Stmt::Or(p, q) = of.derivation.concludes.clone() else {
        panic!("{MISMATCH}")
    };
    let l = on_left(assume(left, *p));
    let r = on_right(assume(right, *q));
    let concludes = l.derivation.concludes.clone();
    step(
        Rule::OrElim {
            left: left.to_string(),
            right: right.to_string(),
        },
        concludes,
        vec![of.derivation, l.derivation, r.derivation],
    )
}
