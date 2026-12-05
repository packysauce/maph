//! The period is a symbol with rules: it multiplies, and it cancels.

// A constant assertion is this crate's idiom: the check happens at compile time and the test only names it.
#![allow(clippy::assertions_on_constants)]
use proofcarry::kronecker::{ATwistOfTwoCharactersIsACharacter, D_VALUES, kronecker, twist};
use proofcarry::kronecker::{
    CoprimeModuliMultiply, TheFourAreInstances, TheTwistIsCompletelyMultiplicative,
};
use proofcarry::period::{Period, ThePeriodNeedsRulesNotAValue, cancels};

const INSTANCES: TheFourAreInstances = TheFourAreInstances::witness();
const MULTIPLICATIVE: TheTwistIsCompletelyMultiplicative =
    TheTwistIsCompletelyMultiplicative::witness();
const COPRIME: CoprimeModuliMultiply = CoprimeModuliMultiply::witness();
const TWIST: ATwistOfTwoCharactersIsACharacter = ATwistOfTwoCharactersIsACharacter::witness();
const PERIOD: ThePeriodNeedsRulesNotAValue = ThePeriodNeedsRulesNotAValue::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (INSTANCES, MULTIPLICATIVE, COPRIME, TWIST, PERIOD);
}

#[test]
fn the_period_has_a_group_law_and_no_value() {
    let omega = Period::of(-4);
    // a symbol times itself is itself, and two different symbols do not collapse
    assert!(omega.times(&omega).is_some());
    assert!(omega.times(&Period::of(5)).is_none());
    // and the only questions a caller can ask are identity, never a number
    assert!(omega.power(-3).same_symbol(&omega));
    assert_eq!(omega.discriminant(), -4);
    assert!(Period::POSITIVE);
}

#[test]
fn a_positive_symbol_cancels() {
    for a in -4..=4i64 {
        for b in -4..=4i64 {
            assert_eq!(cancels(a, b), a <= b);
        }
    }
    assert!(cancels(-1, 0));
    assert!(!cancels(0, -1));
}

#[test]
fn the_four_tables_are_instances_of_one_symbol() {
    // the general symbol reproduces every residue of every existing character
    for n in 1..=24i64 {
        assert_eq!(kronecker(-3, n), proofcarry::quadratic::Chi3::value(n));
        assert_eq!(kronecker(-4, n), proofcarry::quadratic::Chi4::value(n));
        assert_eq!(kronecker(5, n), proofcarry::quadratic::Chi5::value(n));
        assert_eq!(kronecker(8, n), proofcarry::quadratic::Chi8::value(n));
    }
}

#[test]
fn the_twist_is_an_operation_on_characters() {
    // complete multiplicativity, for every d in the window
    for d in D_VALUES {
        for m in 1..=10i64 {
            for n in 1..=10i64 {
                assert_eq!(kronecker(d, m * n), kronecker(d, m) * kronecker(d, n));
            }
        }
    }
    // coprime moduli multiply, which is the fact the four tables could not state
    let mut both = 0usize;
    for one in D_VALUES {
        for other in D_VALUES {
            if one != other
                && proofcarry::quadratic::gcd(
                    one.unsigned_abs() as usize,
                    other.unsigned_abs() as usize,
                ) == 1
            {
                both += 1;
                for n in 1..=24i64 {
                    assert_eq!(kronecker(one * other, n), twist(one, other, n));
                }
            }
        }
    }
    assert!(both > 0);
}
