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
    use proofcarry::registry::{ClaimSpec, inventory};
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
    println!("{called} claim(s) called, {uncallable} need parameters from their author");
}
