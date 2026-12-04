//! Roots of unity, and the one rule that makes characters work.

use proofcarry::claims::Claim;
use proofcarry::symbol::{EulerTurn, Log, Pi, RootOfUnity, RootsSumToZero, TrivialZero};

#[test]
fn two_names_for_one_point_of_the_circle() {
    // a quarter turn is the same as two eighths
    assert!(RootOfUnity::<4, 1>::new().same_as::<8, 2>());
    // and the same as four sixteenths
    assert!(RootOfUnity::<4, 1>::new().same_as::<16, 4>());
    // but not the same as the opposite quarter
    assert!(!RootOfUnity::<4, 1>::new().same_as::<4, 3>());
    // and a full turn is the identity, whichever way you write it
    assert!(RootOfUnity::<4, 4>::new().same_as::<7, 0>());
}

#[test]
fn conjugation_is_reflection_in_the_real_axis() {
    let quarter = RootOfUnity::<4, 1>::new();
    assert_eq!(quarter.conjugate(), (3, 4)); // i reflects to -i
    let real = RootOfUnity::<4, 0>::new();
    assert_eq!(real.conjugate(), (4, 4)); // 1 is its own reflection
    assert_eq!(quarter.order(), 4);
}

#[test]
fn the_roots_cancel() {
    let _two = RootsSumToZero::<2>::witness();
    let _four = RootsSumToZero::<4>::witness();
    let _many = RootsSumToZero::<360>::witness();
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<RootsSumToZero<4>>();

    // one root is 1, so there is nothing to cancel
    let refused = std::panic::catch_unwind(|| RootsSumToZero::<1>::witness());
    assert!(refused.is_err());
}

#[test]
fn the_trivial_zeros_are_half_turns() {
    // s = -2K, so the sine is sin(-pi K), zero for every whole K
    for k in 1..6 {
        let _ = k; // the const-generic cases below cover the shape
    }
    let first = TrivialZero::<1>::witness();
    assert_eq!(first.height(), 2);
    let fourth = TrivialZero::<4>::witness();
    assert_eq!(fourth.height(), 8);
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<TrivialZero<1>>();

    // K = 0 would claim zeta(0) is trivial, and zeta(0) is -1/2
    let refused = std::panic::catch_unwind(|| TrivialZero::<0>::witness());
    assert!(refused.is_err());
}

#[test]
fn pi_is_rules_not_a_number() {
    assert_eq!(Pi::NAME, "pi");
    assert_eq!(Pi::RULES.len(), 3);
    assert!(Pi::RULES[2].says.contains("whole number"), "the sine rule is about integers");
}

#[test]
fn every_rule_says_where_it_comes_from() {
    // a rule with no provenance is an unmarked assumption, which is the one
    // thing this project is not allowed to have
    for rule in Pi::RULES {
        assert!(!rule.says.is_empty(), "a rule with no statement");
        assert!(!rule.status.is_empty(), "a rule with no provenance: {}", rule.says);
    }
}

#[test]
fn log_is_rules_with_provenance_too() {
    assert_eq!(Log::NAME, "log");
    for rule in Log::RULES {
        assert!(!rule.says.is_empty());
        assert!(!rule.status.is_empty(), "no provenance: {}", rule.says);
    }
}

#[test]
fn every_prime_has_its_lattice() {
    let two = EulerTurn::<2>::witness();
    assert_eq!(two.prime(), 2);
    assert_eq!(two.turns().0, 1, "one turn per log p");
    let _big = EulerTurn::<7919>::witness();
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<EulerTurn<2>>();

    // 1^-s is 1 for every s: no factor, no turning point
    let refused = std::panic::catch_unwind(|| EulerTurn::<1>::witness());
    assert!(refused.is_err());
}
