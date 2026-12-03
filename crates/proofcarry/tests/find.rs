//! Discovery: the compiler runs the search and hands back the witness.

use proofcarry::binary::{Find, first_divisor, first_prime_above, is_prime};

#[test]
fn the_search_finds_the_smallest() {
    assert_eq!(first_divisor(16), 2);
    assert_eq!(first_divisor(9), 3);
    assert_eq!(first_divisor(17), 17, "a prime is its own smallest divisor");
    assert_eq!(first_divisor(1), 1);
    assert_eq!(first_prime_above(16), 17);
    assert_eq!(first_prime_above(17), 19);
}

struct DivisorOfSixteen;
impl Find for DivisorOfSixteen {
    const FIRST: usize = first_divisor(16);
}

struct PrimeAboveSeventeen;
impl Find for PrimeAboveSeventeen {
    const FIRST: usize = first_prime_above(17);
}

#[test]
fn a_finder_names_its_witness_without_being_told() {
    assert_eq!(<DivisorOfSixteen as Find>::FIRST, 2);
    assert_eq!(<PrimeAboveSeventeen as Find>::FIRST, 19);
    assert!(
        is_prime(<PrimeAboveSeventeen as Find>::FIRST),
        "the witness satisfies the property, by construction"
    );
}
