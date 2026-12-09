//! The zeta function as a shape.
//!
//! The interesting thing to test is not that a function exists -- it is that the **node** agrees with the `fn`. The
//! macro reads the signature out of the `syn` tree, so every assertion here compares the registry against something
//! the source says in a different place; if any of them were typed twice, one of these would disagree.

use maph::complex::Complex;
use maph::zeta::{CEILING, Zeta, ZetaAt, squares_below};

#[test]
fn the_node_is_generated_from_the_signature() {
    assert_eq!(Zeta::NAME, "zeta");
    assert_eq!(Zeta::ARITY, 1);
    assert_eq!(Zeta::ARGS, ["s"]);
    // the return type mentions the argument's parameters, which is the contract the macro enforces
    assert!(
        Zeta::RETURNS.contains("RN"),
        "the node's return type lost the parameters: {}",
        Zeta::RETURNS
    );
    assert!(
        Zeta::SIGNATURE.contains("const fn zeta<const RN: usize"),
        "the signature is not the one at the fn: {}",
        Zeta::SIGNATURE
    );
}

#[test]
fn the_node_prints_as_the_function() {
    assert_eq!(Zeta::TEX, r"\zeta(s)");
    assert_eq!(Zeta::TYPST, "zeta(s)");
    // the defining equation is the function, and it names the series rather than the letter
    assert!(
        Zeta::DEFINITION.contains(r"\sum"),
        "the definition does not print the series: {}",
        Zeta::DEFINITION
    );
    assert!(
        Zeta::DEFINITION_TYPST.contains("sum_("),
        "the Typst definition does not print the series: {}",
        Zeta::DEFINITION_TYPST
    );
}

#[test]
fn the_rules_are_the_ones_that_define_it() {
    // seven: series, Euler product, local factor, the pole's order, its residue, the reflection's arithmetic, and
    // the equation itself. The last two rules came from splitting what used to be one rule that said "not checked
    // here" over a claim that existed: the arithmetic half is now checked beside the analytic half, and the table
    // says which is which rather than crediting the pair to one sentence.
    assert_eq!(Zeta::RULES.len(), 8);
    // two are prose, and both are limits rather than arithmetic: the naming of the unit (a doubling adds log 2) and
    // the equation itself. Everything else about the pole and the reflection is checked beside them
    let prose: Vec<&str> = Zeta::RULES
        .iter()
        .filter(|rule| rule.claim.is_empty())
        .map(|rule| rule.says)
        .collect();
    assert_eq!(prose.len(), 2, "the prose count moved: {prose:?}");
    assert!(
        prose.iter().any(|says| says.contains("adds log 2")),
        "the unit of the residue is no longer prose: {prose:?}"
    );
    assert!(
        prose
            .iter()
            .any(|says| says.contains("functional equation itself")),
        "the functional equation is no longer prose: {prose:?}"
    );
    // and each prose rule has a checked companion beside it, or the split was a way of hiding a citation behind an
    // arithmetic check that does not say the same thing
    let checked: Vec<&str> = Zeta::RULES
        .iter()
        .filter(|rule| !rule.claim.is_empty())
        .map(|rule| rule.claim)
        .collect();
    assert_eq!(checked.len(), 6, "the checked count moved: {checked:?}");
    // the residue is stated in the unit a doubling supplies, so it is checked rather than cited; the unit's *name*
    // is the one thing left cited about it
    assert!(
        Zeta::RULES
            .iter()
            .any(|rule| rule.says.contains("residue one") && !rule.claim.is_empty()),
        "the residue went back to being cited outright: {checked:?}"
    );
    for needed in ["the_pole_at_one_is_simple", "the_functional_equation_holds"] {
        assert!(
            checked.contains(&needed),
            "`{needed}` is not credited by any rule: {checked:?}"
        );
    }
    // and nothing credits the quarter-turn identity for it: that identity is geometry, not the equation
    assert!(
        Zeta::RULES
            .iter()
            .all(|rule| rule.claim != "the_half_turn_is_a_reflection"),
        "a rule still credits the trig identity for the functional equation"
    );
}

#[test]
fn the_point_is_the_one_the_type_names() {
    let s: Complex<2, 1, 0, 1> = ZetaAt::<2, 1, 0, 1>::at();
    assert_eq!(s.re().numerator(), 2);
}

/// The negative assertion: the predicate the statement rests on **can fail**, and the constant is what stops it.
///
/// A check that cannot fail is decoration, so the same `squares_below` is asked twice -- once at the ceiling the
/// statement uses, once one notch lower. The first holds through the window; the second is already false at the
/// second term. If the `2` were slack, both would pass and this test would go red.
#[test]
fn the_squares_bound_is_load_bearing() {
    // the statement's own predicate, on the ceiling it uses
    assert!(
        squares_below(CEILING, 12),
        "the statement's ceiling does not hold"
    );
    // one notch tighter and the sum leaves the ceiling at the second term: 1 + 1/4 > 1 - 1/2
    assert!(
        !squares_below(CEILING - 1, 12),
        "the bound was never broken, so the check would pass for any constant"
    );
    assert!(
        !squares_below(CEILING - 1, 2),
        "the break is not where this test says it is"
    );
    // and the tighter ceiling is broken at the first term too: 1 <= 1 - 1 is false
    assert!(
        !squares_below(CEILING - 1, 1),
        "one did not exceed its own ceiling"
    );
}
