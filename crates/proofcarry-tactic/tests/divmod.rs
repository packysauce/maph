//! The first user of the tactic: division's quotient and remainder.
//!
//! Every variant is a body, not a struct with a fault enum. That is the whole
//! point of `claim!`: the statement is written once, the siblings are written
//! once, and the plumbing is generated.

#![allow(clippy::manual_checked_ops)] // the zero guard is the case under test, not a missed helper
use proofcarry::binary::divide;
use proofcarry_tactic::{Case, Mutation, Seed, claim, fuzz, shrink};

/// Where the "only when large" sibling goes wrong. Nothing in the first sweep
/// reaches it, which is the point.
const LARGE: usize = 1000;

claim! {
    /// "Division leaves a quotient and a remainder: `q·d + r = n` and `r < d`."
    QuotientAndRemainder(n: usize, d: usize) -> bool {
        if d == 0 {
            // The claim is about non-zero divisors; say nothing about the rest.
            true
        } else {
            // The same kernel the compile-time sweep checks the tower against.
            match divide(n, d) {
                Some((q, r)) => q * d + r == n && r < d,
                None => false,
            }
        }
    }

    /// `q + 1` — the sum stops adding up, everywhere.
    fault off_by_one "quotient off by one" (n: usize, d: usize) {
        if d == 0 { true } else { (n / d + 1) * d + n % d == n }
    }

    /// Correct for small numbers, wrong past [`LARGE`].
    fault only_when_large "only when large" (n: usize, d: usize) {
        if d == 0 {
            true
        } else {
            let q = if n > LARGE { n / d + 1 } else { n / d };
            let r = n % d;
            q * d + r == n && r < d
        }
    }
}

/// Cases shaped by the claim, not by the dice: boundaries are where statements
/// break, and uniform sampling walks straight past them.
fn shaped() -> Vec<Case> {
    let mut cases = Vec::new();
    for d in 1..=8usize {
        for n in [0, 1, d.saturating_sub(1), d, d + 1, 2 * d, d * d] {
            cases.push(Case::new([n, d]));
        }
    }
    cases
}

fn swept(count: usize) -> Vec<Case> {
    let mut seed = Seed::new(0x5eed);
    (0..count)
        .map(|_| Case::new([seed.below(500) as usize, 1 + seed.below(37) as usize]))
        .collect()
}

fn swept_large(count: usize) -> Vec<Case> {
    let mut seed = Seed::new(0x1a2b);
    (0..count)
        .map(|_| {
            Case::new([
                LARGE + 1 + seed.below(400) as usize,
                1 + seed.below(37) as usize,
            ])
        })
        .collect()
}

#[test]
fn a_narrow_sweep_leaves_one_sibling_alive() {
    let mut cases = shaped();
    cases.extend(swept(200));
    let verdict = fuzz(&QuotientAndRemainder::SOUND, &cases);
    println!(
        "\n{} cases, survivors {:?}",
        verdict.checked, verdict.survivors
    );

    assert!(verdict.held());
    assert_eq!(verdict.killed(), (1, 2));
    assert_eq!(verdict.survivors, vec!["only when large"]);
}

#[test]
fn widening_the_cases_kills_the_survivor() {
    let mut cases = shaped();
    cases.extend(swept(200));
    cases.extend(swept_large(200));
    let verdict = fuzz(&QuotientAndRemainder::SOUND, &cases);

    assert!(verdict.held());
    assert_eq!(verdict.killed(), (2, 2));

    let large = verdict
        .witnesses
        .iter()
        .find(|w| w.sibling == "only when large")
        .expect("the sibling should have died once the cases reached it");
    let small = shrink(&QuotientAndRemainder::SOUND, large.sibling, &large.case);
    assert_eq!(
        small.at(0),
        LARGE + 1,
        "the smallest witness is the boundary"
    );
}

#[test]
fn the_declaration_is_the_interface() {
    assert_eq!(QuotientAndRemainder::VARIANTS.len(), 3);
    assert_eq!(QuotientAndRemainder::VARIANTS[0].0, "sound");
    let claim = QuotientAndRemainder::SOUND;
    assert_eq!(claim.siblings().len(), 2);
    assert_eq!(claim.variant(), 0);
}
