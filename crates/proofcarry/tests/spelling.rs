//! Three dialects, one traversal.
//!
//! The shape owns the walking and the writer owns the spelling — `serde`'s split. These
//! tests pin the traversal (every shape reaches a writer rule, in the right order) and
//! each dialect's output, so a change has to be deliberate.

use proofcarry::claims::Written;
use proofcarry::sheet::{Nat, Shape};
use proofcarry::spelling::{Canonical, ShapeRenderer};

fn var(name: &str) -> Shape {
    Shape::Var(name.to_string())
}

#[test]
fn the_canonical_dialect_is_the_fingerprint_and_never_refuses() {
    // every shape has a canonical spelling, including the bare number that other
    // dialects refuse
    let and = Shape::And(Box::new(var("P")), Box::new(var("Q")));
    assert_eq!(Canonical::write(&and), "and(var(P), var(Q))");

    let same = Shape::Same(
        Nat::Lit(2),
        Nat::Add(Box::new(Nat::Lit(1)), Box::new(Nat::Lit(1))),
    );
    assert_eq!(Canonical::write(&same), "same(lit(2), add(lit(1), lit(1)))");

    let refutes = Shape::Refutes(Box::new(var("P")));
    assert_eq!(Canonical::write(&refutes), "not(var(P))");

    // a number on its own is a value, and a fingerprint can say that
    assert_eq!(Canonical::write(&Shape::Nat(Nat::Lit(4))), "lit(4)");
}

#[test]
fn the_lean_dialect_refuses_a_bare_number_but_writes_the_rest() {
    use proofcarry::lean::ToLean;

    let and = Shape::And(Box::new(var("P")), Box::new(var("Q")));
    assert_eq!(and.to_lean().unwrap(), "(P ∧ Q)");

    let or = Shape::Or(Box::new(var("P")), Box::new(var("Q")));
    assert_eq!(or.to_lean().unwrap(), "(P ∨ Q)");

    let refutes = Shape::Refutes(Box::new(var("P")));
    assert_eq!(refutes.to_lean().unwrap(), "(P → False)");

    let same = Shape::Same(Nat::Var("x".into()), Nat::Var("y".into()));
    assert_eq!(same.to_lean().unwrap(), "(x = y)");

    // a value is not a proposition
    let refused = Shape::Nat(Nat::Lit(4)).to_lean().unwrap_err();
    assert!(refused.why.contains("not a claim"), "got {refused}");
}

#[test]
fn a_writer_sees_every_shape_once_and_in_order() {
    // A writer that records the calls proves the traversal is the shape's, not the
    // writer's: nesting order shows up in the recording.
    #[derive(Default)]
    struct Trace {
        calls: Vec<String>,
    }

    impl ShapeRenderer for Trace {
        type Output = String;
        type Error = core::convert::Infallible;

        fn atom(&mut self, name: &str) -> Result<String, Self::Error> {
            self.calls.push(format!("atom({name})"));
            Ok(name.to_string())
        }
        fn number(&mut self, value: &Nat) -> Result<String, Self::Error> {
            self.calls.push(format!(
                "number({})",
                proofcarry::spelling::canonical_nat(value)
            ));
            Ok("n".to_string())
        }
        fn bare_number(&mut self, value: &Nat) -> Result<String, Self::Error> {
            self.calls.push(format!(
                "bare({})",
                proofcarry::spelling::canonical_nat(value)
            ));
            Ok("n".to_string())
        }
        fn equal(&mut self, _l: String, _r: String) -> Result<String, Self::Error> {
            self.calls.push("equal".into());
            Ok("eq".into())
        }
        fn both(&mut self, _l: String, _r: String) -> Result<String, Self::Error> {
            self.calls.push("both".into());
            Ok("and".into())
        }
        fn either(&mut self, _l: String, _r: String) -> Result<String, Self::Error> {
            self.calls.push("either".into());
            Ok("or".into())
        }
        fn refutes(&mut self, _inner: String) -> Result<String, Self::Error> {
            self.calls.push("refutes".into());
            Ok("not".into())
        }
    }

    let nested = Shape::And(
        Box::new(Shape::Or(Box::new(var("P")), Box::new(var("Q")))),
        Box::new(Shape::Refutes(Box::new(var("R")))),
    );
    let mut trace = Trace::default();
    let out = nested.render(&mut trace).unwrap();
    assert_eq!(out, "and");
    assert_eq!(
        trace.calls,
        vec!["atom(P)", "atom(Q)", "either", "atom(R)", "refutes", "both"]
    );
}

#[test]
fn the_rust_type_names_match_the_types_they_claim_to_be() {
    use proofcarry::claims::{And, Or, SameNumber, True};

    // `Written::NAME` is a string attached to a type, and a hand-typed string can still
    // be wrong. `type_name` cannot: it is the compiler's own spelling of the type. So
    // this is the test that stops the constant from lying.
    fn agrees(name: &str, compiler_says: &str) -> bool {
        compiler_says.contains(&format!("::{name}<"))
            || compiler_says.ends_with(&format!("::{name}"))
    }

    assert!(
        agrees(
            <And<True, True> as Written>::NAME,
            core::any::type_name::<And<True, True>>()
        ),
        "And is called {} by the compiler",
        core::any::type_name::<And<True, True>>()
    );
    assert!(
        agrees(
            <Or<True, True> as Written>::NAME,
            core::any::type_name::<Or<True, True>>()
        ),
        "Or is called {} by the compiler",
        core::any::type_name::<Or<True, True>>()
    );
    assert!(
        agrees(
            <SameNumber<1, 2> as Written>::NAME,
            core::any::type_name::<SameNumber<1, 2>>()
        ),
        "SameNumber is called {} by the compiler",
        core::any::type_name::<SameNumber<1, 2>>()
    );
}
