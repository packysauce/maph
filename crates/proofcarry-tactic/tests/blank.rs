//! A shape declared before its body exists.

use proofcarry_tactic::{Case, Mirror, claim, fuzz};

claim! {
    /// "Every number above two is the sum of two primes." — the shape, not the
    /// mathematics. Written now so the holes are visible in the ledger.
    SumOfTwoPrimes(n: usize) -> bool blank
}

#[test]
fn a_blank_shape_can_be_declared() {
    let verdict = fuzz(&SumOfTwoPrimes::SOUND, &[Case::new([4]), Case::new([6])]);
    assert!(!verdict.held(), "a blank sweep has proved nothing");
    assert_eq!(verdict.undecided.len(), 2);
    assert!(verdict.false_alarms.is_empty(), "a blank is not a failure");
    assert_eq!(
        SumOfTwoPrimes::SOUND.answer(&Case::new([4])),
        proofcarry_tactic::Answer::Unknown
    );
}
