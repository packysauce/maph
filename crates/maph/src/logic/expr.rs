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

use crate::formula::{Domain, FunctionData, GraphBuf, Kind, Ty};

/// The predicate `isPrime`, as the graph's function data.
pub const IS_PRIME: FunctionData = FunctionData {
    name: "isPrime",
    doc: "a prime, by trial division",
    tex: "isPrime",
    typst: "isPrime",
    definition: "",
    definition_typst: "",
    arity: 1,
    return_ty: Ty::Bool,
    calls: &[],
    rules: &[],
};

/// The marker for the `isPrime` predicate.
pub struct IsPrime;

impl crate::formula::FunctionNode for IsPrime {
    const DATA: &'static FunctionData = &IS_PRIME;
}

/// The real part of a complex number, as the graph's function data.
pub const RE: FunctionData = FunctionData {
    name: "Re",
    doc: "the real part",
    tex: "\\operatorname{Re}",
    typst: "Re",
    definition: "",
    definition_typst: "",
    arity: 1,
    return_ty: Ty::Real,
    calls: &[],
    rules: &[],
};

/// The marker for the real part.
pub struct Re;

impl crate::formula::FunctionNode for Re {
    const DATA: &'static FunctionData = &RE;
}

/// The proposition `ReciprocalSumDiverges`, as the graph's function data.
pub const RECIPROCAL_SUM_DIVERGES: FunctionData = FunctionData {
    name: "ReciprocalSumDiverges",
    doc: "a reciprocal sum passes every rational bound",
    tex: "ReciprocalSumDiverges",
    typst: "ReciprocalSumDiverges",
    definition: "",
    definition_typst: "",
    arity: 1,
    return_ty: Ty::Prop,
    calls: &[],
    rules: &[],
};

/// The marker for the `ReciprocalSumDiverges` proposition.
pub struct ReciprocalSumDiverges;

impl crate::formula::FunctionNode for ReciprocalSumDiverges {
    const DATA: &'static FunctionData = &RECIPROCAL_SUM_DIVERGES;
}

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
    /// A quotient. A node of type `Rat`, so the renderer writes field division rather than Lean's truncating
    /// `Nat` division: `1 / (2*k + 1)` in an unannotated goal is a floor, and a floor would silently make the
    /// alternating series' pair differences zero.
    Div(Box<Term>, Box<Term>),
    /// A power, with any term as the exponent.
    Pow(Box<Term>, Box<Term>),
    /// A predicate applied to a term: `isPrime 7`.
    Pred(&'static FunctionData, Box<Term>),
    /// A definition the emitted file writes itself, applied: `chi4 a`.
    ///
    /// [`Term::Pred`] needs a Rust marker, so the IR could only mention functions the crate has a `FunctionNode`
    /// for. A `def` that exists **only** in the generated Lean — `chi4`, a table rendered from a Rust constant —
    /// had no way in, which is why the statements about a character had to be about counting instead.
    Named(&'static str, Box<Term>),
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
    pub fn is(data: &'static FunctionData, argument: Term) -> Self {
        Term::Pred(data, Box::new(argument))
    }

    /// A quotient, as a rational.
    pub fn ratio(numerator: Term, denominator: Term) -> Self {
        Term::Div(Box::new(numerator), Box::new(denominator))
    }

    /// A definition the emitted file writes, applied: `chi4 a`.
    ///
    /// The name is checked by the kernel, not here: an undefined one fails `lake` with Lean's own message, which is
    /// a better error than a second symbol table could give.
    pub fn named(name: &'static str, argument: Term) -> Self {
        Term::Named(name, Box::new(argument))
    }

    /// The term as a syntax graph.
    pub fn to_graph(&self) -> GraphBuf<'static> {
        let mut builder = GraphBuf::new();
        let mut scope = Vec::new();
        let root = self.lower(&mut builder, &mut scope);
        builder.finish(root)
    }

    fn lower<'a>(&self, builder: &mut GraphBuf<'a>, scope: &mut Vec<&'a str>) -> u32 {
        match self {
            Term::Lit(n) => builder.push(Kind::Lit(*n as i128), Ty::Nat, &[]),
            Term::Var(name) => {
                let mut index = None;
                let mut depth = 0u32;
                for binding in scope.iter().rev() {
                    if *binding == *name {
                        index = Some(depth);
                        break;
                    }
                    depth += 1;
                }
                match index {
                    Some(index) => builder.push(Kind::Bound(index), Ty::Nat, &[]),
                    None => builder.push(Kind::Free(*name), Ty::Nat, &[]),
                }
            }
            Term::Add(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::Add, Ty::Nat, &[left, right])
            }
            Term::Mul(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::Mul, Ty::Nat, &[left, right])
            }
            Term::Sub(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::Sub, Ty::Nat, &[left, right])
            }
            Term::Mod(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::Mod, Ty::Nat, &[left, right])
            }
            Term::Div(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::Div, Ty::Rat, &[left, right])
            }
            Term::Pow(base, exponent) => {
                let base = base.lower(builder, scope);
                let exponent = exponent.lower(builder, scope);
                builder.push(Kind::Pow, Ty::Nat, &[base, exponent])
            }
            Term::Pred(data, argument) => {
                let argument = argument.lower(builder, scope);
                builder.push(Kind::Call(*data), Ty::Bool, &[argument])
            }
            Term::Named(name, argument) => {
                let argument = argument.lower(builder, scope);
                builder.push(Kind::Named(name), Ty::Nat, &[argument])
            }
            Term::True => builder.push(Kind::True, Ty::Bool, &[]),
        }
    }

    /// The term, as Lean writes it.
    ///
    /// Every binary operation is parenthesised. That is not laziness: it makes the rendered
    /// text a faithful picture of the tree, so a reader comparing two statements can see the
    /// same structure the kernel sees. The text is rendered from the graph, not from a second
    /// `match` beside it.
    pub fn lean(&self) -> String {
        match self.to_graph().render(&mut crate::formula::Lean::term()) {
            Ok(text) => text,
            Err(error) => panic!("a term is Lean-renderable: {error}"),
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
            | Term::Mod(left, right)
            | Term::Div(left, right) => {
                left.collect_vars(out);
                right.collect_vars(out);
            }
            Term::Pow(base, exponent) => {
                base.collect_vars(out);
                exponent.collect_vars(out);
            }
            Term::Pred(_, argument) | Term::Named(_, argument) => argument.collect_vars(out),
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
    /// The relation as a syntax graph.
    pub fn to_graph(&self) -> GraphBuf<'static> {
        let mut builder = GraphBuf::new();
        let mut scope = Vec::new();
        let root = self.lower(&mut builder, &mut scope);
        builder.finish(root)
    }

    fn lower<'a>(&self, builder: &mut GraphBuf<'a>, scope: &mut Vec<&'a str>) -> u32 {
        match self {
            Rel::Eq(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::Eq, Ty::Prop, &[left, right])
            }
            Rel::Lt(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::Lt, Ty::Prop, &[left, right])
            }
            Rel::Le(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::Le, Ty::Prop, &[left, right])
            }
            Rel::Gt(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::Gt, Ty::Prop, &[left, right])
            }
        }
    }

    /// The relation, as Lean writes it.
    pub fn lean(&self) -> String {
        match self.to_graph().render(&mut crate::formula::Lean::claim()) {
            Ok(text) => text,
            Err(error) => panic!("a relation is Lean-renderable: {error}"),
        }
    }
}

/// A statement: relations, combined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Formula {
    /// One relation.
    Rel(Rel),
    /// A predicate applied to a term, as a proposition: `ReciprocalSumDiverges 1`.
    Pred(&'static FunctionData, Box<Term>),
    /// Both at once.
    And(Box<Formula>, Box<Formula>),
    /// Either side. A sign is a disjunction of values, so the character's values need it.
    Or(Box<Formula>, Box<Formula>),
    /// For every natural, this holds.
    Forall(&'static str, Domain, Box<Formula>),
    /// If the first, then the second.
    Implies(Box<Formula>, Box<Formula>),
}

impl Formula {
    /// A bare relation.
    pub const fn rel(rel: Rel) -> Self {
        Formula::Rel(rel)
    }

    /// A predicate's application, used as a proposition.
    pub fn pred(data: &'static FunctionData, argument: Term) -> Self {
        Formula::Pred(data, Box::new(argument))
    }

    /// If this, then that.
    pub fn implies(self, consequent: Formula) -> Self {
        Formula::Implies(Box::new(self), Box::new(consequent))
    }

    /// Either side.
    pub fn or(self, other: Formula) -> Self {
        Formula::Or(Box::new(self), Box::new(other))
    }

    /// Both at once.
    pub fn and(self, other: Formula) -> Self {
        Formula::And(Box::new(self), Box::new(other))
    }

    /// For every natural named `var`, this holds.
    pub fn forall(var: &'static str, body: Formula) -> Self {
        // Every existing binder is a natural. A narrower or signed domain has to say so, because a `Nat` standing
        // in for a `usize` is a statement stronger than the one Rust evaluated.
        Formula::Forall(var, Domain::Unbounded, Box::new(body))
    }

    /// For every number in `domain`, this holds.
    pub fn forall_in(var: &'static str, domain: Domain, body: Formula) -> Self {
        Formula::Forall(var, domain, Box::new(body))
    }

    /// The statement as a syntax graph.
    pub fn to_graph(&self) -> GraphBuf<'static> {
        let mut builder = GraphBuf::new();
        let mut scope = Vec::new();
        let root = self.lower(&mut builder, &mut scope);
        builder.finish(root)
    }

    fn lower<'a>(&self, builder: &mut GraphBuf<'a>, scope: &mut Vec<&'a str>) -> u32 {
        match self {
            Formula::Rel(rel) => rel.lower(builder, scope),
            Formula::Pred(data, argument) => {
                let argument = argument.lower(builder, scope);
                builder.push(Kind::Call(*data), Ty::Prop, &[argument])
            }
            Formula::And(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::And, Ty::Prop, &[left, right])
            }
            Formula::Forall(var, domain, body) => {
                scope.push(*var);
                let body = body.lower(builder, scope);
                scope.pop();
                builder.push(
                    Kind::Forall {
                        name: *var,
                        domain: *domain,
                    },
                    Ty::Prop,
                    &[body],
                )
            }
            Formula::Or(left, right) => {
                let left = left.lower(builder, scope);
                let right = right.lower(builder, scope);
                builder.push(Kind::Or, Ty::Prop, &[left, right])
            }
            Formula::Implies(antecedent, consequent) => {
                let antecedent = antecedent.lower(builder, scope);
                let consequent = consequent.lower(builder, scope);
                builder.push(Kind::Implies, Ty::Prop, &[antecedent, consequent])
            }
        }
    }

    /// The statement, as Lean writes it.
    pub fn lean(&self) -> String {
        match self.to_graph().render(&mut crate::formula::Lean::claim()) {
            Ok(text) => text,
            Err(error) => panic!("a statement is Lean-renderable: {error}"),
        }
    }

    /// Every variable bound by a `forall` here, in order.
    pub fn bound(&self) -> Vec<&'static str> {
        match self {
            Formula::Rel(_) => Vec::new(),
            // a predicate's argument is a free variable; only a `forall` binds
            Formula::Pred(_, _) => Vec::new(),
            Formula::And(left, right) | Formula::Or(left, right) => {
                let mut out = left.bound();
                out.extend(right.bound());
                out
            }
            Formula::Forall(var, _, body) => {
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
