//! The statement of the hypothesis is mathlib's, and this test is the tie.
//!
//! Mathlib publishes `RiemannHypothesis` as a `def : Prop` -- the statement without the proof -- and `lake update`
//! fetches it into `lean/.lake/packages/mathlib` (gitignored; the first fetch needs the network). Reading it here
//! costs nothing (no Mathlib build) and fails the moment the statement moves, is renamed, or loses one of its three
//! clauses. The crate's own text is read out of the registry and held to the same clauses, so the two cannot drift
//! apart silently.

use maph::registry::functions;

/// Mathlib's file, relative to the crate manifest, which is where a test's working directory starts.
const STATEMENT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../lean/.lake/packages/mathlib/Mathlib/NumberTheory/LSeries/RiemannZeta.lean"
);

#[test]
fn the_hypothesis_is_the_statement_mathlib_publishes() {
    let source = std::fs::read_to_string(STATEMENT).unwrap_or_else(|why| {
        panic!(
            "{STATEMENT}: {why}\n\
             Mathlib is not vendored: fetch it once with `cd lean && lake update` (that first step needs the network)"
        )
    });
    let at = source
        .find("def RiemannHypothesis : Prop :=")
        .expect("mathlib no longer publishes `def RiemannHypothesis : Prop :=`");
    // the definition runs to the next blank line; that is the whole statement
    let statement: String = source[at..]
        .lines()
        .take_while(|line| !line.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n");

    // the three clauses: a zero, not trivial, not the pole, and then the line
    for clause in [
        "riemannZeta s = 0",
        "¬∃ n : ℕ, s = -2 * (n + 1)",
        "s ≠ 1",
        "s.re = 1 / 2",
    ] {
        assert!(
            statement.contains(clause),
            "mathlib's statement lost `{clause}`:\n{statement}"
        );
    }

    // and this crate's text carries the same three exclusions, so a reader of `carry function` sees the true
    // statement rather than the `zeta(rho) = 0 => Re rho = 1/2` that is false at every trivial zero
    let node = functions()
        .find(|function| function.name == "the_zeros_are_on_the_critical_line")
        .expect("the hypothesis node is not registered");
    let ours = node.definition;
    for clause in [r"\rho \ne 1", r"-2", r"\Re \rho = \tfrac{1}{2}"] {
        assert!(
            ours.contains(clause),
            "the crate's statement lost `{clause}`: {ours}"
        );
    }
}
