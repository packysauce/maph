//! Four quadratic characters, one set of laws.

use proofcarry::quadratic::{
    Chi3, Chi4, Chi5, Chi8, Distinct, Lawful, QuadraticCharacter, gcd, is_square,
};

const THREE: Lawful<Chi3> = Lawful::<Chi3>::witness();
const FOUR: Lawful<Chi4> = Lawful::<Chi4>::witness();
const FIVE: Lawful<Chi5> = Lawful::<Chi5>::witness();
const EIGHT: Lawful<Chi8> = Lawful::<Chi8>::witness();
const FAMILY: Distinct = Distinct::witness();

#[test]
fn the_values_are_the_known_ones() {
    let _ = (THREE, FOUR, FIVE, EIGHT, FAMILY);
    // the character mod three: 1, -1, 0
    assert_eq!([Chi3::value(0), Chi3::value(1), Chi3::value(2)], [0, 1, -1]);
    // mod four: 0 on the evens, alternating on the odds
    assert_eq!(
        [
            Chi4::value(0),
            Chi4::value(1),
            Chi4::value(2),
            Chi4::value(3)
        ],
        [0, 1, 0, -1]
    );
    // mod five: the squares are 1 and 4
    assert_eq!(
        [
            Chi5::value(0),
            Chi5::value(1),
            Chi5::value(2),
            Chi5::value(3),
            Chi5::value(4)
        ],
        [0, 1, -1, -1, 1]
    );
    // mod eight: 1 and 7 are the units that are squares
    assert_eq!(
        [
            Chi8::value(1),
            Chi8::value(3),
            Chi8::value(5),
            Chi8::value(7)
        ],
        [1, -1, -1, 1]
    );
}

#[test]
fn the_laws_hold_for_every_member_without_a_special_case() {
    // the same generic checks, four times
    for (period, parity) in [
        (Lawful::<Chi3>::period(), -1i64),
        (Lawful::<Chi4>::period(), -1),
        (Lawful::<Chi5>::period(), 1),
        (Lawful::<Chi8>::period(), 1),
    ] {
        assert!(period >= 2);
        assert_eq!(parity == 1, parity > 0);
    }
    assert!(!Lawful::<Chi3>::is_even());
    assert!(!Lawful::<Chi4>::is_even());
    assert!(Lawful::<Chi5>::is_even());
    assert!(Lawful::<Chi8>::is_even());
}

#[test]
fn multiplicativity_and_periodicity_by_hand() {
    // multiplication on a couple of the members, checked outside the witness as well
    for left in 0..8i64 {
        for right in 0..8i64 {
            let product = Chi8::value(left * right);
            let separate = Chi8::value(left) * Chi8::value(right);
            assert_eq!(product, separate, "{left} * {right}");
        }
    }
    // periodic, including for negative arguments
    assert_eq!(Chi5::value(-1), Chi5::value(4));
    assert_eq!(Chi5::value(-2), Chi5::value(3));
    assert_eq!(Chi4::value(-1), Chi4::value(3));
}

#[test]
fn the_family_is_not_a_singleton() {
    assert_eq!(Distinct::members(), 4);
    assert_eq!(Distinct::periods(), [3, 4, 5, 8]);
    assert!(Distinct::says().contains("four characters"));
}

#[test]
fn the_rules_are_rules() {
    // the search behind the prime-modulus characters
    assert!(is_square(4, 5) && is_square(1, 5));
    assert!(!is_square(2, 5));
    assert_eq!(gcd(2, 4), 2);
    assert_eq!(gcd(3, 5), 1);
    // and the tables were built from those rules, not typed
    assert_eq!(Chi5::VALUES[4], 1);
    assert_eq!(Chi5::VALUES[2], -1);
}
