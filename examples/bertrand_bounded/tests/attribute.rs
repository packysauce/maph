//! The same mirror, written as an attribute instead of a bespoke form.
//!
//! `#[fuzzable]` takes an ordinary function and leaves it an ordinary function;
//! the siblings stay ordinary functions too, named once in `#[fault]`.

use proofcarry::binary::is_prime;
use proofcarry_macros::fuzzable;
use proofcarry_tactic::{Case, Mutation, Seed, fuzz};

#[fuzzable]
#[fault("narrows the window to n+2", narrow_window)]
fn has_prime_between(n: usize) -> bool {
    n >= 2 && {
        let mut p = n + 1;
        let mut found = false;
        while p < 2 * n {
            if is_prime(p) {
                found = true;
                break;
            }
            p += 1;
        }
        found
    }
}

fn narrow_window(n: usize) -> bool {
    n >= 2 && {
        let mut p = n + 1;
        let mut found = false;
        while p < n + 2 {
            if is_prime(p) {
                found = true;
                break;
            }
            p += 1;
        }
        found
    }
}

fn shaped() -> Vec<Case> {
    let mut cases: Vec<Case> = (2..40).map(|n| Case::new([n])).collect();
    let mut seed = Seed::new(0xbeef);
    for _ in 0..200 {
        cases.push(Case::new([2 + seed.below(398) as usize]));
    }
    cases
}

#[test]
fn the_attribute_form_says_the_same_thing() {
    // the function is still callable: the attribute adds, it does not replace
    assert!(has_prime_between(10));
    assert!(!narrow_window(5), "the fault is a real function too");

    let verdict = fuzz(&HAS_PRIME_BETWEEN::SOUND, &shaped());
    let run = proofcarry::fuzz::ClaimRun {
        claim: "has_prime_between (attribute)".into(),
        checked: verdict.checked,
        killed: verdict
            .witnesses
            .iter()
            .map(|w| (w.sibling.to_string(), format!("n = {}", w.case.at(0))))
            .collect(),
        survivors: verdict.survivors.iter().map(|s| s.to_string()).collect(),
    };
    println!(
        "{}{}",
        proofcarry::fuzz::MARKER,
        serde_json::to_string(&run).unwrap()
    );
    assert!(verdict.held());
    assert_eq!(verdict.killed(), (1, 1), "the fault dies at n = 3");
    assert!(verdict.survivors.is_empty());
    assert_eq!(HAS_PRIME_BETWEEN::VARIANTS[0].0, "sound");
    assert_eq!(
        HAS_PRIME_BETWEEN::VARIANTS[1].0,
        "narrows the window to n+2"
    );
    assert_eq!(HAS_PRIME_BETWEEN::SOUND.siblings().len(), 1);
}
