//! The zeta function as a shape.
//!
//! The interesting thing to test is not that a function exists -- it is that the **node** agrees with the `fn`. The
//! macro reads the signature out of the `syn` tree, so every assertion here compares the registry against something
//! the source says in a different place; if any of them were typed twice, one of these would disagree.

use proofcarry::complex::Complex;
use proofcarry::zeta::{Zeta, ZetaAt};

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
    // five: series, Euler product, local factor, the pole, the functional equation
    assert_eq!(Zeta::RULES.len(), 5);
    // the definitions are checked by claims; the pole is prose, and that is a fact worth asserting
    let prose: Vec<&str> = Zeta::RULES
        .iter()
        .filter(|rule| rule.claim.is_empty())
        .map(|rule| rule.says)
        .collect();
    assert_eq!(prose.len(), 1, "the prose count moved: {prose:?}");
    assert!(
        prose[0].contains("pole"),
        "the prose rule is not the pole: {prose:?}"
    );
}

#[test]
fn the_series_needs_a_real_part_past_one() {
    // 2 is past one, 1/2 is not, and 1 itself is the boundary: the series is the harmonic series there
    assert!(ZetaAt::<2, 1, 0, 1>::series_converges());
    assert!(!ZetaAt::<1, 2, 0, 1>::series_converges());
    assert!(!ZetaAt::<1, 1, 0, 1>::series_converges());
    // and the point is the one the type names
    let s: Complex<2, 1, 0, 1> = ZetaAt::<2, 1, 0, 1>::at();
    assert_eq!(s.re().numerator(), 2);
}
