//! Arithmetic you build by *writing it*, and a statement you get by reading it back.
//!
//! A leaf has to hand a kernel a statement. Until now that statement was a string typed by
//! hand, which is the one place in this crate where the mathematics could drift from the
//! code. This module removes the string: a term is built with the ordinary operators, and
//! the Lean text is *rendered from the tree that gets built*.
//!
//! ```
//! use maph::expr::Term;
//!
//! let a = Term::var("a");
//! let b = Term::var("b");
//! assert_eq!((&a * &b).lean(), "(a * b)");
//! assert_eq!((&b * &a).lean(), "(b * a)");
//! // two different trees, and the renderer says so
//! assert_ne!((&a * &b).lean(), (&b * &a).lean());
//! ```
//!
//! # Why this is the right shape
//!
//! The alternative is a string that happens to say the right thing. A string cannot be
//! checked against the claim it stands for, and the whole point of the last few days has
//! been that strings in a parallel table drift. A tree cannot drift from itself: whatever
//! the operators recorded is what the kernel is told.

use core::fmt;
use core::ops::{Add, Mul, Rem, Sub};

/// A term: something with a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term {
    /// A literal.
    Lit(u64),
    /// A variable, by name.
    Var(&'static str),
    /// A sum.
    Add(Box<Term>, Box<Term>),
    /// A product.
    Mul(Box<Term>, Box<Term>),
    /// A difference. Lean's `-` on naturals truncates at zero, which is the same as ours.
    Sub(Box<Term>, Box<Term>),
    /// A remainder, so `a % 4` is a term rather than a string.
    Mod(Box<Term>, Box<Term>),
    /// A power, with any term as the exponent.
    Pow(Box<Term>, Box<Term>),
    /// A predicate applied to a term: `isPrime 7`.
    Pred(&'static str, Box<Term>),
    /// The boolean true, so a decision procedure's answer is a term.
    True,
}

impl Term {
    /// A literal.
    pub const fn lit(n: u64) -> Self {
        Term::Lit(n)
    }

    /// A variable.
    pub const fn var(name: &'static str) -> Self {
        Term::Var(name)
    }

    /// This term raised to a literal power.
    pub fn pow(self, n: u64) -> Self {
        Term::Pow(Box::new(self), Box::new(Term::Lit(n)))
    }

    /// This term raised to the power of another term.
    pub fn pow_term(self, exponent: Term) -> Self {
        Term::Pow(Box::new(self), Box::new(exponent))
    }

    /// A predicate applied to this term.
    pub fn is(name: &'static str, argument: Term) -> Self {
        Term::Pred(name, Box::new(argument))
    }

    /// The term, as Lean writes it.
    ///
    /// Every binary operation is parenthesised. That is not laziness: it makes the rendered
    /// text a faithful picture of the tree, so a reader comparing two statements can see the
    /// same structure the kernel sees.
    pub fn lean(&self) -> String {
        match self {
            Term::Lit(n) => n.to_string(),
            Term::Var(name) => (*name).to_string(),
            Term::Add(left, right) => format!("({} + {})", left.lean(), right.lean()),
            Term::Mul(left, right) => format!("({} * {})", left.lean(), right.lean()),
            Term::Sub(left, right) => format!("({} - {})", left.lean(), right.lean()),
            Term::Mod(left, right) => format!("({} % {})", left.lean(), right.lean()),
            Term::Pow(base, exponent) => format!("({} ^ {})", base.lean(), exponent.lean()),
            Term::Pred(name, argument) => format!("{name} {}", argument.lean()),
            Term::True => "true".to_string(),
        }
    }

    /// Every variable this term mentions, in the order it appears.
    pub fn vars(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        self.collect_vars(&mut out);
        out
    }

    fn collect_vars(&self, out: &mut Vec<&'static str>) {
        match self {
            Term::Lit(_) => {}
            Term::Var(name) => {
                if !out.contains(name) {
                    out.push(name);
                }
            }
            Term::Add(left, right)
            | Term::Mul(left, right)
            | Term::Sub(left, right)
            | Term::Mod(left, right) => {
                left.collect_vars(out);
                right.collect_vars(out);
            }
            Term::Pow(base, exponent) => {
                base.collect_vars(out);
                exponent.collect_vars(out);
            }
            Term::Pred(_, argument) => argument.collect_vars(out),
            Term::True => {}
        }
    }
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.lean())
    }
}

impl Add for Term {
    type Output = Term;
    fn add(self, rhs: Term) -> Term {
        Term::Add(Box::new(self), Box::new(rhs))
    }
}

impl Add for &Term {
    type Output = Term;
    fn add(self, rhs: &Term) -> Term {
        Term::Add(Box::new(self.clone()), Box::new(rhs.clone()))
    }
}

impl Mul for Term {
    type Output = Term;
    fn mul(self, rhs: Term) -> Term {
        Term::Mul(Box::new(self), Box::new(rhs))
    }
}

impl Sub for Term {
    type Output = Term;
    fn sub(self, rhs: Term) -> Term {
        Term::Sub(Box::new(self), Box::new(rhs))
    }
}

impl Sub for &Term {
    type Output = Term;
    fn sub(self, rhs: &Term) -> Term {
        Term::Sub(Box::new(self.clone()), Box::new(rhs.clone()))
    }
}

impl Rem for Term {
    type Output = Term;
    fn rem(self, rhs: Term) -> Term {
        Term::Mod(Box::new(self), Box::new(rhs))
    }
}

impl Rem for &Term {
    type Output = Term;
    fn rem(self, rhs: &Term) -> Term {
        Term::Mod(Box::new(self.clone()), Box::new(rhs.clone()))
    }
}

impl Mul for &Term {
    type Output = Term;
    fn mul(self, rhs: &Term) -> Term {
        Term::Mul(Box::new(self.clone()), Box::new(rhs.clone()))
    }
}

/// A relation between two terms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rel {
    /// `left = right`
    Eq(Term, Term),
    /// `left < right`
    Lt(Term, Term),
    /// `left <= right`
    Le(Term, Term),
    /// `left > right`
    Gt(Term, Term),
}

impl Rel {
    /// The relation, as Lean writes it.
    pub fn lean(&self) -> String {
        match self {
            Rel::Eq(left, right) => format!("{} = {}", left.lean(), right.lean()),
            Rel::Lt(left, right) => format!("{} < {}", left.lean(), right.lean()),
            Rel::Le(left, right) => format!("{} ≤ {}", left.lean(), right.lean()),
            Rel::Gt(left, right) => format!("{} > {}", left.lean(), right.lean()),
        }
    }
}

/// A statement: relations, combined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Formula {
    /// One relation.
    Rel(Rel),
    /// A predicate applied to a term, as a proposition: `ReciprocalSumDiverges 1`.
    Pred(&'static str, Box<Term>),
    /// A two-place predicate applied to two terms: `LogBelowOne n d`.
    Pred2(&'static str, Box<Term>, Box<Term>),
    /// Both at once.
    And(Box<Formula>, Box<Formula>),
    /// For every natural, this holds.
    Forall(&'static str, Box<Formula>),
    /// If the first, then the second.
    Implies(Box<Formula>, Box<Formula>),
}

impl Formula {
    /// A bare relation.
    pub const fn rel(rel: Rel) -> Self {
        Formula::Rel(rel)
    }

    /// A predicate's application, used as a proposition.
    pub fn pred(name: &'static str, argument: Term) -> Self {
        Formula::Pred(name, Box::new(argument))
    }

    /// A two-place predicate's application, used as a proposition.
    pub fn pred2(name: &'static str, first: Term, second: Term) -> Self {
        Formula::Pred2(name, Box::new(first), Box::new(second))
    }

    /// If this, then that.
    pub fn implies(self, consequent: Formula) -> Self {
        Formula::Implies(Box::new(self), Box::new(consequent))
    }

    /// Both at once.
    pub fn and(self, other: Formula) -> Self {
        Formula::And(Box::new(self), Box::new(other))
    }

    /// For every natural named `var`, this holds.
    pub fn forall(var: &'static str, body: Formula) -> Self {
        Formula::Forall(var, Box::new(body))
    }

    /// The statement, as Lean writes it.
    pub fn lean(&self) -> String {
        match self {
            Formula::Rel(rel) => rel.lean(),
            Formula::Pred(name, argument) => format!("{name} {}", argument.lean()),
            Formula::Pred2(name, first, second) => {
                format!("{name} {} {}", first.lean(), second.lean())
            }
            Formula::And(left, right) => format!("({} ∧ {})", left.lean(), right.lean()),
            Formula::Forall(var, body) => format!("∀ {var} : Nat, {}", body.lean()),
            Formula::Implies(antecedent, consequent) => {
                format!("({} → {})", antecedent.lean(), consequent.lean())
            }
        }
    }

    /// Every variable bound by a `forall` here, in order.
    pub fn bound(&self) -> Vec<&'static str> {
        match self {
            Formula::Rel(_) => Vec::new(),
            // a predicate's arguments are free variables; only a `forall` binds
            Formula::Pred(_, _) => Vec::new(),
            Formula::Pred2(_, _, _) => Vec::new(),
            Formula::And(left, right) => {
                let mut out = left.bound();
                out.extend(right.bound());
                out
            }
            Formula::Forall(var, body) => {
                let mut out = vec![*var];
                out.extend(body.bound());
                out
            }
            Formula::Implies(antecedent, consequent) => {
                let mut out = antecedent.bound();
                out.extend(consequent.bound());
                out
            }
        }
    }
}
