//! One fact, every field; and the check that the family is not one type wearing a plural.

// A constant assertion is this crate's idiom: the check happens at compile time and the test only names it.
#![allow(clippy::assertions_on_constants)]
use proofcarry::algebra::{
    Field, Field5, Field7, InversesExist, Ring6, TwoHonestMembers, add, commutative, distributes,
    every_nonzero_has_an_inverse, find_inverse, multiply,
};

const SEVEN: InversesExist<Field7> = InversesExist::<Field7>::witness();
const FIVE: InversesExist<Field5> = InversesExist::<Field5>::witness();
const HONEST: TwoHonestMembers = TwoHonestMembers::witness();

#[test]
fn the_laws_are_searched_not_asserted() {
    let _ = (SEVEN, FIVE, HONEST);
    assert!(every_nonzero_has_an_inverse(5));
    assert!(every_nonzero_has_an_inverse(7));
    assert!(!every_nonzero_has_an_inverse(6));
    assert!(distributes(7) && commutative(7));
    // and the failing case fails for a nameable reason: two has no inverse mod six
    assert_eq!(find_inverse(2, 6), None);
    assert_eq!(find_inverse(2, 5), Some(3));
}

#[test]
fn one_impl_serves_every_member_of_the_family() {
    // the same const fn, two different fields
    assert_eq!(InversesExist::<Field7>::inverse_of(3), 5);
    assert_eq!(InversesExist::<Field5>::inverse_of(3), 2);
    assert_eq!(InversesExist::<Field7>::modulus(), 7);
    assert_eq!(InversesExist::<Field5>::modulus(), 5);
    // in every field, a times its inverse is one
    for a in 1..7usize {
        let inverse = InversesExist::<Field7>::inverse_of(a);
        assert_eq!(multiply(a, inverse, 7), 1, "a = {a}");
    }
}

#[test]
fn the_family_is_not_a_singleton() {
    assert_eq!(TwoHonestMembers::members(), 2);
    assert_ne!(Field5::MODULUS, Field7::MODULUS);
    assert!(TwoHonestMembers::says().contains("two different"));
    // and the ring that is not a field really does fail
    assert!(!Ring6::INVERSES);
    assert!(Ring6::DISTRIBUTES && Ring6::COMMUTATIVE);
}

#[test]
fn the_arithmetic_is_the_arithmetic() {
    assert_eq!(add(5, 4, 7), 2);
    assert_eq!(multiply(5, 4, 7), 6);
}
