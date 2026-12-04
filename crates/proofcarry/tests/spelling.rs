//! The table is the contract: one row per shape, and every dialect agrees on arity.

use proofcarry::claims::Written;
use proofcarry::spelling::{Dialect, SPELLINGS, render, render_rust_source, spelling};

#[test]
fn every_shape_in_the_written_form_has_a_row() {
    // the six names the Lean reader can emit; a shape it cannot emit is not here and
    // that is the point — the table is the enum, and the enum is the coverage
    let names = ["var", "nat", "same", "and", "or", "refutes"];
    assert_eq!(SPELLINGS.len(), names.len(), "a row was added or lost");
    for name in names {
        assert!(spelling(name).is_some(), "no row for `{name}`");
    }
}

#[test]
fn dialects_agree_and_disagree_where_they_should() {
    let leaf = |s: &str| s.to_string();

    // the canonical column is the fingerprint: it never changes spelling
    assert_eq!(
        render(Dialect::Canonical, "and", &[leaf("P"), leaf("Q")]).as_deref(),
        Some("and(P, Q)")
    );
    assert_eq!(
        render(Dialect::Canonical, "refutes", &[leaf("P")]).as_deref(),
        Some("not(P)")
    );

    // Rust and Lean name the same structure differently, and both are pinned
    assert_eq!(
        render(Dialect::Rust, "and", &[leaf("P"), leaf("Q")]).as_deref(),
        Some("And<P, Q>")
    );
    assert_eq!(
        render(Dialect::Lean, "and", &[leaf("P"), leaf("Q")]).as_deref(),
        Some("(P ∧ Q)")
    );
    assert_eq!(
        render(Dialect::Lean, "same", &[leaf("x"), leaf("y")]).as_deref(),
        Some("(x = y)")
    );
    assert_eq!(
        render(Dialect::Rust, "same", &[leaf("x"), leaf("y")]).as_deref(),
        Some("SameNumber<x, y>")
    );

    // a bare number is a value, so there is no claim spelling in either language
    assert!(render(Dialect::Rust, "nat", &[leaf("4")]).is_none());
    assert!(render(Dialect::Lean, "nat", &[leaf("4")]).is_none());
    // and negation has no Rust receipt yet, though Lean can write it
    assert!(render(Dialect::Rust, "refutes", &[leaf("P")]).is_none());
    assert_eq!(
        render(Dialect::Lean, "refutes", &[leaf("P")]).as_deref(),
        Some("(P → False)")
    );
}

#[test]
fn the_rust_column_comes_from_the_type_and_cannot_drift() {
    // The names are not literals in the table: they are `Written::NAME` on the types.
    // A rename breaks the reference and the build, instead of leaving a stale string.
    assert_eq!(
        <proofcarry::claims::And<proofcarry::claims::True, proofcarry::claims::True> as Written>::NAME,
        "And"
    );
    assert_eq!(
        <proofcarry::claims::Or<proofcarry::claims::True, proofcarry::claims::True> as Written>::NAME,
        "Or"
    );
    assert_eq!(
        <proofcarry::claims::SameNumber<1, 2> as Written>::NAME,
        "SameNumber"
    );
    assert_eq!(<proofcarry::claims::True>::NAME, "True");
    assert_eq!(<proofcarry::claims::False>::NAME, "False");

    // and the rendered shapes agree with those names
    assert_eq!(
        render(Dialect::Rust, "and", &["P".into(), "Q".into()]).as_deref(),
        Some(
            format!(
                "{}<P, Q>",
                <proofcarry::claims::And<proofcarry::claims::True, proofcarry::claims::True> as Written>::NAME
            )
            .as_str()
        )
    );
    assert_eq!(
        render(Dialect::Rust, "same", &["x".into(), "y".into()]).as_deref(),
        Some("SameNumber<x, y>")
    );

    // every row that has a Rust form can produce source
    for name in ["var", "same", "and", "or"] {
        let row = spelling(name).expect("row");
        assert!(row.rust.is_some(), "`{name}` lost its Rust form");
    }
    assert!(
        render_rust_source("and", &["P".into()]).is_none(),
        "arity is still enforced"
    );
}

#[test]
fn arity_is_enforced_rather_than_guessed() {
    // too few and too many children are both refusals, not partial strings
    assert!(render(Dialect::Lean, "and", &["P".into()]).is_none());
    assert!(render(Dialect::Lean, "and", &["P".into(), "Q".into(), "R".into()]).is_none());
    assert!(render(Dialect::Lean, "var", &[]).is_none());
    assert!(render(Dialect::Canonical, "nonesuch", &[]).is_none());
}

#[test]
fn the_round_trip_of_the_fixture_sheet_still_matches() {
    // the machinery this table replaced must produce the same text as before
    use proofcarry::lean::{ToLean, sheet_to_lean};
    use proofcarry::sheet::Sheet;

    let path = format!("{}/../../lean/proofsheet.json", env!("CARGO_MANIFEST_DIR"));
    let sheet = Sheet::load(&path).expect("the fixture sheet");
    let (text, refused) = sheet_to_lean(&sheet);
    assert_eq!(refused.len(), 1);
    assert!(text.contains("theorem and_symm {P Q : Prop} (h : (Q ∧ P)) : (P ∧ Q) :="));
    assert!(text.contains("((x + y) = (y + x))"));

    // and a single shape still renders on its own
    let shape = &sheet.claims[1].goal;
    assert!(shape.to_lean().unwrap().contains("="));
}
