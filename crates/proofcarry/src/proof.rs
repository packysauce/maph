//! A small symbolic proof, checked in const evaluation or on the host.
//!
//! The checker covers "and", "or", and named assumptions. A checked
//! proof is conditional on its explicitly supplied assumptions; case assumptions
//! are available only inside their own branches. It does not inspect Rust
//! functions or prove that a separately written function implements the term.
//!
//! An unbound hypothesis cannot become a checked constant:
//!
//! ```compile_fail
//! use proofcarry::proof::{check, Checked, Step, Statement, Rule};
//! const P: Statement<'static> = Statement::Atom("P");
//! const ROOT: Step<'static> = Step { conclusion: &P, rule: Rule::Given("h") };
//! const BAD: Checked<'static> = match check(&ROOT, &[]) {
//!     Ok(proof) => proof,
//!     Err(_) => panic!("invalid proof"),
//! };
//! ```

use std::fmt;

use crate::derive::{Derivation, Rule as DisplayRule, Stmt};

/// A statement understood by the checker.
#[derive(Debug)]
pub enum Statement<'a> {
    Atom(&'a str),
    And(&'a Statement<'a>, &'a Statement<'a>),
    Or(&'a Statement<'a>, &'a Statement<'a>),
}

impl Statement<'_> {
    /// Convert a checked statement to the host-side display and Lean form.
    pub fn to_stmt(&self) -> Stmt {
        match self {
            Statement::Atom(name) => Stmt::atom(name),
            Statement::And(a, b) => Stmt::and(a.to_stmt(), b.to_stmt()),
            Statement::Or(a, b) => Stmt::or(a.to_stmt(), b.to_stmt()),
        }
    }
}

/// One step. Its conclusion is checked against its rule and inputs.
#[derive(Debug)]
pub struct Step<'a> {
    pub conclusion: &'a Statement<'a>,
    pub rule: Rule<'a>,
}

/// The supported ways to take a step.
#[derive(Debug)]
pub enum Rule<'a> {
    Given(&'a str),
    TakeFirst(&'a Step<'a>),
    TakeSecond(&'a Step<'a>),
    Pair(&'a Step<'a>, &'a Step<'a>),
    ChooseLeft(&'a Step<'a>),
    ChooseRight(&'a Step<'a>),
    Cases {
        of: &'a Step<'a>,
        left_name: &'a str,
        left: &'a Step<'a>,
        right_name: &'a str,
        right: &'a Step<'a>,
    },
}

/// Something explicitly taken as given.
#[derive(Debug)]
pub struct Given<'a> {
    pub name: &'a str,
    pub statement: &'a Statement<'a>,
}

/// A proof checked against its declared givens.
#[derive(Debug)]
pub struct Checked<'a> {
    root: &'a Step<'a>,
    givens: &'a [Given<'a>],
}

impl<'a> Checked<'a> {
    pub const fn root(&self) -> &'a Step<'a> {
        self.root
    }

    pub const fn givens(&self) -> &'a [Given<'a>] {
        self.givens
    }

    /// Convert the checked term to the existing host-side tree and Lean printer.
    pub fn derivation(&self) -> Derivation {
        fn node(n: &Step<'_>) -> Derivation {
            let (rule, from) = match &n.rule {
                Rule::Given(name) => (DisplayRule::Assume((*name).into()), vec![]),
                Rule::TakeFirst(a) => (DisplayRule::AndLeft, vec![node(a)]),
                Rule::TakeSecond(a) => (DisplayRule::AndRight, vec![node(a)]),
                Rule::Pair(a, b) => (DisplayRule::AndIntro, vec![node(a), node(b)]),
                Rule::ChooseLeft(a) => (DisplayRule::OrInl, vec![node(a)]),
                Rule::ChooseRight(a) => (DisplayRule::OrInr, vec![node(a)]),
                Rule::Cases {
                    of,
                    left_name,
                    left,
                    right_name,
                    right,
                } => (
                    DisplayRule::OrElim {
                        left: (*left_name).into(),
                        right: (*right_name).into(),
                    },
                    vec![node(of), node(left), node(right)],
                ),
            };
            Derivation {
                rule,
                concludes: n.conclusion.to_stmt(),
                from,
            }
        }
        node(self.root)
    }
}

/// A reason the proof was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    UnknownGiven,
    DuplicateGiven,
    WrongConclusion,
    WrongInput,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::UnknownGiven => "a step uses an unknown assumption",
            Error::DuplicateGiven => "two assumptions have the same name",
            Error::WrongConclusion => "a step has the wrong conclusion",
            Error::WrongInput => "a step has the wrong input",
        })
    }
}

impl std::error::Error for Error {}

struct Local<'a, 'scope> {
    name: &'a str,
    statement: &'a Statement<'a>,
    parent: Option<&'scope Local<'a, 'scope>>,
}

const fn same_text(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn same(a: &Statement<'_>, b: &Statement<'_>) -> bool {
    match (a, b) {
        (Statement::Atom(a), Statement::Atom(b)) => same_text(a, b),
        (Statement::And(a, b), Statement::And(c, d))
        | (Statement::Or(a, b), Statement::Or(c, d)) => same(a, c) && same(b, d),
        _ => false,
    }
}

const fn lookup<'a>(
    name: &str,
    given: &'a [Given<'a>],
    mut local: Option<&Local<'a, '_>>,
) -> Option<&'a Statement<'a>> {
    while let Some(binding) = local {
        if same_text(name, binding.name) {
            return Some(binding.statement);
        }
        local = binding.parent;
    }
    let mut i = 0;
    while i < given.len() {
        if same_text(name, given[i].name) {
            return Some(given[i].statement);
        }
        i += 1;
    }
    None
}

const fn check_node<'a>(
    node: &'a Step<'a>,
    given: &'a [Given<'a>],
    local: Option<&Local<'a, '_>>,
) -> Result<(), Error> {
    macro_rules! checked {
        ($node:expr, $local:expr) => {
            match check_node($node, given, $local) {
                Ok(()) => {}
                Err(error) => return Err(error),
            }
        };
    }
    match &node.rule {
        Rule::Given(name) => match lookup(name, given, local) {
            Some(p) if same(node.conclusion, p) => Ok(()),
            Some(_) => Err(Error::WrongConclusion),
            None => Err(Error::UnknownGiven),
        },
        Rule::TakeFirst(input) | Rule::TakeSecond(input) => {
            checked!(input, local);
            match (&node.rule, input.conclusion) {
                (Rule::TakeFirst(_), Statement::And(left, _)) if same(node.conclusion, left) => {
                    Ok(())
                }
                (Rule::TakeSecond(_), Statement::And(_, right)) if same(node.conclusion, right) => {
                    Ok(())
                }
                (_, Statement::And(_, _)) => Err(Error::WrongConclusion),
                _ => Err(Error::WrongInput),
            }
        }
        Rule::Pair(left, right) => {
            checked!(left, local);
            checked!(right, local);
            match node.conclusion {
                Statement::And(a, b) if same(a, left.conclusion) && same(b, right.conclusion) => {
                    Ok(())
                }
                _ => Err(Error::WrongConclusion),
            }
        }
        Rule::ChooseLeft(input) | Rule::ChooseRight(input) => {
            checked!(input, local);
            match (&node.rule, node.conclusion) {
                (Rule::ChooseLeft(_), Statement::Or(left, _)) if same(left, input.conclusion) => {
                    Ok(())
                }
                (Rule::ChooseRight(_), Statement::Or(_, right))
                    if same(right, input.conclusion) =>
                {
                    Ok(())
                }
                _ => Err(Error::WrongConclusion),
            }
        }
        Rule::Cases {
            of,
            left_name,
            left,
            right_name,
            right,
        } => {
            checked!(of, local);
            let (p, q) = match of.conclusion {
                Statement::Or(p, q) => (p, q),
                _ => return Err(Error::WrongInput),
            };
            let left_local = Local {
                name: left_name,
                statement: p,
                parent: local,
            };
            checked!(left, Some(&left_local));
            let right_local = Local {
                name: right_name,
                statement: q,
                parent: local,
            };
            checked!(right, Some(&right_local));
            if same(node.conclusion, left.conclusion) && same(node.conclusion, right.conclusion) {
                Ok(())
            } else {
                Err(Error::WrongConclusion)
            }
        }
    }
}

/// Check a term against its explicit givens. Works identically in a const or runtime context.
pub const fn check<'a>(root: &'a Step<'a>, given: &'a [Given<'a>]) -> Result<Checked<'a>, Error> {
    let mut i = 0;
    while i < given.len() {
        let mut j = 0;
        while j < i {
            if same_text(given[i].name, given[j].name) {
                return Err(Error::DuplicateGiven);
            }
            j += 1;
        }
        i += 1;
    }
    match check_node(root, given, None) {
        Ok(()) => Ok(Checked {
            root,
            givens: given,
        }),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: Statement<'static> = Statement::Atom("P");
    const Q: Statement<'static> = Statement::Atom("Q");
    const PQ: Statement<'static> = Statement::And(&P, &Q);
    const P_OR_Q: Statement<'static> = Statement::Or(&P, &Q);
    const H: Step<'static> = Step {
        conclusion: &PQ,
        rule: Rule::Given("h"),
    };
    const GIVEN: &[Given<'static>] = &[Given {
        name: "h",
        statement: &PQ,
    }];

    #[test]
    fn refuses_unbound_and_mislabeled_hypotheses() {
        assert!(matches!(check(&H, &[]), Err(Error::UnknownGiven)));
        let mislabeled = Step {
            conclusion: &P,
            rule: Rule::Given("h"),
        };
        assert!(matches!(
            check(&mislabeled, GIVEN),
            Err(Error::WrongConclusion)
        ));
        let duplicate = [
            Given {
                name: "h",
                statement: &P,
            },
            Given {
                name: "h",
                statement: &Q,
            },
        ];
        assert!(matches!(check(&H, &duplicate), Err(Error::DuplicateGiven)));
    }

    #[test]
    fn checks_conjunction_and_disjunction_rules() {
        let left = Step {
            conclusion: &P,
            rule: Rule::TakeFirst(&H),
        };
        let right = Step {
            conclusion: &Q,
            rule: Rule::TakeSecond(&H),
        };
        let pair = Step {
            conclusion: &PQ,
            rule: Rule::Pair(&left, &right),
        };
        let or_left = Step {
            conclusion: &P_OR_Q,
            rule: Rule::ChooseLeft(&left),
        };
        let or_right = Step {
            conclusion: &P_OR_Q,
            rule: Rule::ChooseRight(&right),
        };
        for node in [&left, &right, &pair, &or_left, &or_right] {
            assert!(check(node, GIVEN).is_ok());
        }
        let wrong_side = Step {
            conclusion: &Q,
            rule: Rule::TakeFirst(&H),
        };
        assert!(matches!(
            check(&wrong_side, GIVEN),
            Err(Error::WrongConclusion)
        ));
        let wrong_pair = Step {
            conclusion: &PQ,
            rule: Rule::Pair(&right, &left),
        };
        assert!(matches!(
            check(&wrong_pair, GIVEN),
            Err(Error::WrongConclusion)
        ));
        let wrong_injection = Step {
            conclusion: &P_OR_Q,
            rule: Rule::ChooseLeft(&right),
        };
        assert!(matches!(
            check(&wrong_injection, GIVEN),
            Err(Error::WrongConclusion)
        ));
        let not_a_pair = Step {
            conclusion: &P,
            rule: Rule::TakeFirst(&left),
        };
        assert!(matches!(check(&not_a_pair, GIVEN), Err(Error::WrongInput)));
    }

    #[test]
    fn case_assumptions_are_scoped_and_branches_must_agree() {
        let disjunction = Step {
            conclusion: &P_OR_Q,
            rule: Rule::Given("choice"),
        };
        let left = Step {
            conclusion: &P,
            rule: Rule::Given("p"),
        };
        let leaked = Step {
            conclusion: &P,
            rule: Rule::Given("p"),
        };
        let right = Step {
            conclusion: &Q,
            rule: Rule::Given("q"),
        };
        let given = [Given {
            name: "choice",
            statement: &P_OR_Q,
        }];
        let cases = |right| Step {
            conclusion: &P,
            rule: Rule::Cases {
                of: &disjunction,
                left_name: "p",
                left: &left,
                right_name: "q",
                right,
            },
        };
        assert!(matches!(
            check(&cases(&leaked), &given),
            Err(Error::UnknownGiven)
        ));
        assert!(matches!(
            check(&cases(&right), &given),
            Err(Error::WrongConclusion)
        ));
        assert!(matches!(check(&left, &given), Err(Error::UnknownGiven)));
    }

    #[test]
    fn rendering_tracks_the_checked_term() {
        const LEFT: Step<'static> = Step {
            conclusion: &P,
            rule: Rule::TakeFirst(&H),
        };
        const RIGHT: Step<'static> = Step {
            conclusion: &Q,
            rule: Rule::TakeSecond(&H),
        };
        const CHECKED: Checked<'static> = match check(&LEFT, GIVEN) {
            Ok(proof) => proof,
            Err(_) => panic!("invalid proof"),
        };
        const CHECKED_RIGHT: Checked<'static> = match check(&RIGHT, GIVEN) {
            Ok(proof) => proof,
            Err(_) => panic!("invalid proof"),
        };
        const TEXT: crate::render::Rendered<128> = crate::render::const_proof(&CHECKED);
        const RIGHT_TEXT: crate::render::Rendered<128> = crate::render::const_proof(&CHECKED_RIGHT);
        assert_eq!(TEXT.as_str(), "take first ⊢ P\n└─ given h ⊢ P ∧ Q\n");
        assert_eq!(
            TEXT.as_str(),
            crate::render::proof(&check(&LEFT, GIVEN).unwrap())
        );
        assert_eq!(RIGHT_TEXT.as_str(), "take second ⊢ Q\n└─ given h ⊢ P ∧ Q\n");
        assert_eq!(
            RIGHT_TEXT.as_str(),
            crate::render::proof(&check(&RIGHT, GIVEN).unwrap())
        );
        assert_eq!(CHECKED.givens()[0].name, "h");
    }
}
