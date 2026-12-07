//! The proofs, as the tests.
//!
//! `every_claim.rs` names its claims by hand, which means it falls behind the moment a claim is added. This file names
//! none: it walks the registry and calls every claim that carries an `evaluate` entry, so the population under test is
//! the population that exists.
//!
//! What it cannot call is a generic claim — `ZeroFree<1, 2, 100>` needs parameters only its author knows. Those are
//! `evaluate: None` and are counted here so the gap stays visible rather than becoming a quiet absence.

#[test]
fn every_callable_claim_holds() {
    use maph::registry::{ClaimSpec, inventory};
    let mut called = 0usize;
    let mut uncallable = 0usize;
    let mut failures: Vec<&str> = Vec::new();
    for spec in inventory::iter::<ClaimSpec>() {
        if !spec.is_claim {
            continue;
        }
        match spec.evaluate {
            Some(evaluate) => {
                called += 1;
                // a panic is the claim's own report; catch it so one failure names the rest
                if std::panic::catch_unwind(evaluate).is_err() {
                    failures.push(spec.name);
                }
            }
            None => uncallable += 1,
        }
    }
    assert!(
        called > 0,
        "no claim carried an `evaluate` entry, so this test checked nothing"
    );
    assert!(
        failures.is_empty(),
        "{} claim(s) refused when called: {:?}",
        failures.len(),
        failures
    );
    // the uncallable ones are generic by construction; print the count so the gap is a number, not a silence
    println!(
        "{called} claim(s) called, {uncallable} generic claim(s) -- each is checked only where its author \
         instantiates it, which the linker cannot see"
    );
}

/// The four populations are exhaustive, a callable row is a `Claim`, and a verdict is not vocabulary.
///
/// `carry claims` reports `callable`, `generic`, `verdict` and `vocabulary` as four numbers that add up to the
/// registry; this is the invariant behind that report. The arm that can fail is `false` with `evaluate`: `evaluate`
/// is a witness the harness calls, so a row that is not a `Claim` type must not carry one. A verdict mirror
/// (`fn(args) -> bool`) is a check, and the `-> bool` function node is what says so; a model has no such node and is
/// the only vocabulary. The generic bucket is where "never instantiated" lives, and the registry can name the
/// bucket, not whether anybody filled it.
#[test]
fn the_populations_are_four() {
    use maph::registry::{ClaimSpec, inventory};
    let verdicts: std::collections::HashSet<&str> = maph::registry::functions()
        .filter(|function| function.returns == "bool")
        .map(|function| function.name)
        .collect();
    let mut callable = 0usize;
    let mut generic = 0usize;
    let mut verdict = 0usize;
    let mut vocabulary = 0usize;
    let mut total = 0usize;
    for spec in inventory::iter::<ClaimSpec>() {
        total += 1;
        if spec.evaluate.is_some() {
            assert!(
                spec.is_claim,
                "`{}` is not a claim, yet the harness was handed a witness to call",
                spec.name
            );
        }
        if spec.is_claim {
            if spec.evaluate.is_some() {
                callable += 1;
            } else {
                generic += 1;
            }
        } else if verdicts.contains(spec.name) {
            verdict += 1;
        } else {
            vocabulary += 1;
        }
    }
    assert_eq!(
        callable + generic + verdict + vocabulary,
        total,
        "the four populations do not add up to the registry"
    );
    assert!(
        callable > 0,
        "no claim is callable, so the harness evaluated nothing"
    );
    assert!(
        verdict > 0,
        "no verdict mirror was found; the join between the claim rows and the `-> bool` function nodes broke"
    );
    println!("{callable} callable, {generic} generic, {verdict} verdict, {vocabulary} vocabulary");
}
