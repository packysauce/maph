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
    let mut skipped: Vec<&str> = Vec::new();
    for spec in inventory::iter::<ClaimSpec>() {
        if !spec.is_claim {
            continue;
        }
        match spec.evaluate {
            Some(evaluate) => {
                called += 1;
                // a panic is the claim's own report; catch it so one failure names the rest.
                // The skip channel: a witness whose evidence is a machine-local banked
                // checkpoint refuses with a `skipped:` payload — reported by name, never a
                // silent pass.
                if let Err(payload) = std::panic::catch_unwind(evaluate) {
                    let msg = payload
                        .downcast_ref::<String>()
                        .map(|s| s.as_str())
                        .or_else(|| payload.downcast_ref::<&str>().copied())
                        .unwrap_or("");
                    if msg.starts_with("skipped:") {
                        skipped.push(spec.name);
                    } else {
                        failures.push(spec.name);
                    }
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
    if !skipped.is_empty() {
        println!(
            "{} claim(s) skipped on this machine (their banked-checkpoint evidence is machine-local): {:?}",
            skipped.len(),
            skipped
        );
    }
}

/// The four populations are exhaustive, a callable row is a `Claim`, and a verdict is not vocabulary.
///
/// `maph claims` reports `callable`, `generic`, `verdict` and `vocabulary` as four numbers that add up to the
/// registry; this is the invariant behind that report, and it reads the same [`maph::registry::verdict_names`] the
/// verb does. The arm that can fail is `false` with `evaluate`: `evaluate` is a witness the harness calls, so a row
/// that is not a `Claim` type must not carry one. A verdict mirror is a `fn(args) -> bool` with a `fault(..)` -- a
/// damaged sibling to fuzz -- so a plain bool-returning helper is not one. A model has no fault row and is the only
/// vocabulary. The generic bucket is where "never instantiated" lives, and the registry can name the bucket, not
/// whether anybody filled it.
#[test]
fn the_populations_are_four() {
    use maph::registry::{ClaimSpec, inventory};
    let verdicts = maph::registry::verdict_names();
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
        "no verdict (a boolean claim with a fault) was found; the fault registry or its join to the claim rows broke"
    );
    let census = maph::registry::claim_census();
    assert_eq!(
        (callable, generic, verdict, vocabulary),
        (
            census.callable,
            census.generic,
            census.verdict,
            census.vocabulary
        ),
        "the hand-count and `claim_census` disagree"
    );
    println!("{callable} callable, {generic} generic, {verdict} verdict, {vocabulary} vocabulary");
}

/// The JSON view and the verb publish one census.
///
/// `maph claims` prints a table and the MCP resource serves JSON, but both read
/// [`maph::registry::claim_census`]; a second `checked` count is how the two came to say 100 and 216.
#[test]
fn the_json_view_publishes_the_census() {
    let census = maph::registry::claim_census();
    let view = maph::query::claims(None);
    assert_eq!(view["checked"].as_u64(), Some(census.callable as u64));
    assert_eq!(view["callable"].as_u64(), Some(census.callable as u64));
    assert_eq!(view["generic"].as_u64(), Some(census.generic as u64));
    assert_eq!(view["verdict"].as_u64(), Some(census.verdict as u64));
    assert_eq!(view["vocabulary"].as_u64(), Some(census.vocabulary as u64));
    assert_eq!(
        view["count"].as_u64().unwrap(),
        (census.callable + census.generic + census.verdict + census.vocabulary) as u64,
        "the census buckets and the registry total disagree"
    );
    for claim in view["claims"].as_array().expect("claims is an array") {
        assert_eq!(
            claim["kind"].as_str(),
            Some(
                maph::registry::ClaimKind::of(
                    maph::registry::inventory::iter::<maph::registry::ClaimSpec>()
                        .find(|spec| spec.name == claim["name"].as_str().unwrap_or_default())
                        .expect("a claim in the view is in the registry"),
                    &maph::registry::verdict_names(),
                )
                .key()
            ),
            "`{}` disagrees with the census",
            claim["name"]
        );
    }
}
