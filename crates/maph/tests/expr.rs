//! Statements recorded with the operators, and rendered from the tree they built.
//!
//! The claim being tested is that a leaf can no longer *say* one thing and *mean* another:
//! the Lean text is a picture of the tree, so whatever the code recorded is what the kernel
//! is told.

use maph::expr::{Formula, Rel, Term};
use maph::lean::{Lean, LeanVisitor};

/// A visitor that just hands back the statement each leaf reports.
struct Statements(Vec<String>);

impl LeanVisitor for Statements {
    type Output = String;
    type Final = ();
    type Error = core::convert::Infallible;

    fn leaf(&mut self, _name: &str, statement: &str, _proof: &str) -> Result<String, Self::Error> {
        self.0.push(statement.to_string());
        Ok(statement.to_string())
    }

    fn axiom(
        &mut self,
        _name: &str,
        statement: &str,
        _source: &str,
    ) -> Result<String, Self::Error> {
        self.0.push(statement.to_string());
        Ok(statement.to_string())
    }

    fn node(
        &mut self,
        _name: &str,
        _fields: &'static [&'static str],
        children: Vec<String>,
    ) -> Result<String, Self::Error> {
        Ok(children.join("\n"))
    }

    fn finish(&mut self, _root: String) -> Result<(), Self::Error> {
        Ok(())
    }
}

#[test]
fn the_operators_record_the_tree_that_was_written() {
    let a = Term::var("a");
    let b = Term::var("b");

    // the same two trees a person would write, and the renderer tells them apart
    assert_eq!((&a * &b).lean(), "(a * b)");
    assert_eq!((&b * &a).lean(), "(b * a)");
    assert_ne!((&a * &b).lean(), (&b * &a).lean());

    // nesting is preserved, not flattened
    assert_eq!(
        ((&a + &b) * Term::lit(3)).lean(),
        "((a + b) * 3)",
        "the tree keeps its shape"
    );
    // and a power is its own node
    assert_eq!(Term::var("k").pow(2).lean(), "(k ^ 2)");

    // variables are collected in the order they appear
    assert_eq!(
        ((Term::var("x") + Term::var("y")) * Term::var("z")).vars(),
        vec!["x", "y", "z"]
    );
}

#[test]
fn a_formula_records_its_binders_and_relations() {
    let formula = Formula::forall(
        "k",
        Formula::rel(Rel::Lt(
            Term::lit(2) * Term::var("k") + Term::lit(1),
            Term::lit(2) * Term::var("k") + Term::lit(5),
        )),
    );
    assert_eq!(formula.lean(), "∀ k : Nat, ((2 * k) + 1) < ((2 * k) + 5)");
    assert_eq!(formula.bound(), vec!["k"]);

    let both = Formula::rel(Rel::Eq(Term::lit(1), Term::lit(1)))
        .and(Formula::rel(Rel::Le(Term::lit(0), Term::lit(1))));
    assert!(both.lean().contains("∧"));
}

#[test]
fn the_recorded_leaves_say_exactly_what_their_trees_say() {
    use maph::argument::{DirichletArgument, PairsShrink, SqueezeStaysPositive};

    // each leaf renders from its own formula, so the text is derived, not typed
    let mut pairs = Statements(Vec::new());
    PairsShrink.walk(&mut pairs).unwrap();
    assert_eq!(
        pairs.0[0],
        "∀ k : Nat, ((0 < ((2 * k) + 1) ∧ 0 < ((2 * k) + 3)) ∧ ((2 * k) + 1) < ((2 * k) + 3))"
    );

    let mut squeeze = Statements(Vec::new());
    SqueezeStaysPositive.walk(&mut squeeze).unwrap();
    assert_eq!(squeeze.0[0], "∀ n : Nat, 0 < (n + 1)");

    // and the whole argument renders thirteen statements: twelve checked and one cited
    let mut all = Statements(Vec::new());
    DirichletArgument::new().walk(&mut all).unwrap();
    assert_eq!(all.0.len(), 13);
    assert!(
        all.0
            .contains(&"(ReciprocalSumDiverges 1 ∧ ReciprocalSumDiverges 3)".to_string()),
        "the cited divergence is not among the statements"
    );
    for statement in &all.0 {
        assert!(!statement.is_empty(), "a leaf rendered nothing");
    }
}

#[test]
fn a_node_states_itself_as_the_conjunction_of_its_fields() {
    use maph::argument::DirichletArgument;
    use maph::lean::Emitter;

    let mut emitter = Emitter::default();
    DirichletArgument::new().walk(&mut emitter).unwrap();

    // the tree is a declaration of its own, not a blank line between its leaves
    assert!(
        emitter.text.contains("theorem DirichletArgument :"),
        "the node wrote no theorem:\n{}",
        emitter.text
    );
    // and it names the fields it was derived from, so it can be compared against the struct
    for field in ["values", "orthogonal", "pairs_shrink", "divergence"] {
        assert!(
            emitter.text.contains(field),
            "`{field}` is not named in the node"
        );
    }
    // thirteen leaves, and the node is not one of them
    assert_eq!(emitter.leaves.len(), 13);
    assert!(
        !emitter
            .leaves
            .iter()
            .any(|(name, _)| name == "DirichletArgument")
    );
}

#[test]
fn a_binder_says_which_numbers_it_ranges_over() {
    use maph::expr::{Formula, Rel, Term};
    use maph::formula::Domain;

    let body = || Formula::rel(Rel::Eq(Term::var("n"), Term::var("n")));

    // every natural: `Winding<TURNS>`, a count
    assert_eq!(
        Formula::forall_in("n", Domain::Unbounded, body()).lean(),
        "∀ n : Nat, n = n"
    );

    // a `usize` is a natural **below the machine's width**, and the bound is generated as a premise:
    // without it the statement would be stronger than the code the compiler evaluated
    assert_eq!(
        Formula::forall_in("n", Domain::Bounded(1 << 64), body()).lean(),
        "∀ n : Nat, (n < 18446744073709551616 → n = n)"
    );

    // the bound as the subject: `Fin`, and no premise
    assert_eq!(
        Formula::forall_in("n", Domain::Finite(12), body()).lean(),
        "∀ n : Fin 12, n = n"
    );

    // a signed integer: `Directed<NEG, N, D>`, where the sign is in the type
    assert_eq!(
        Formula::forall_in("n", Domain::Directed, body()).lean(),
        "∀ n : Int, n = n"
    );

    // the body's type follows the binder, so a term under `Int` is not a term under `Nat`
    assert_eq!(Domain::Directed.ty(), maph::formula::Ty::Int);
    assert_eq!(Domain::Unbounded.ty(), maph::formula::Ty::Nat);
}

#[test]
fn the_primitive_widths_are_one_table() {
    use maph::formula::Domain;

    // a width is a number, and it travels with the domain rather than being remembered at each call site
    assert_eq!(
        Domain::of_primitive("usize"),
        Some(Domain::Bounded(1 << 64))
    );
    assert_eq!(Domain::of_primitive("u32"), Some(Domain::Bounded(1 << 32)));
    assert_eq!(Domain::of_primitive("i64"), Some(Domain::Directed));
    assert_eq!(Domain::of_primitive("Nat"), Some(Domain::Unbounded));

    // and a type that names no number is not a domain a statement can quantify over
    assert_eq!(Domain::of_primitive("f32"), None);
    assert_eq!(Domain::of_primitive("String"), None);
}

#[test]
fn a_quotient_is_a_rational_and_says_so() {
    use maph::expr::Term;

    // `1 / 3` in an unannotated goal is `Nat` division, which truncates to zero. The renderer annotates the
    // numerator, so the quotient the kernel sees is the field one.
    assert_eq!(
        Term::ratio(Term::lit(1), Term::lit(3)).lean(),
        "((1 : Rat) / 3)"
    );

    // and the shape is the tree's: the denominator keeps its own structure
    assert_eq!(
        Term::ratio(Term::lit(1), Term::var("k") * Term::lit(2) + Term::lit(1)).lean(),
        "((1 : Rat) / ((k * 2) + 1))"
    );
}
