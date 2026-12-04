//! The principal character, and the two facts about it we can check.

use proofcarry::character::{Multiplicative, Principal, SumsToTotient, coprime};
use proofcarry::claims::Claim;

#[test]
fn the_principal_character_is_zero_off_the_coprimes() {
    let six = Principal::<6>::new();
    assert_eq!(six.value(1), 1);
    assert_eq!(six.value(5), 1);
    assert_eq!(six.value(2), 0);
    assert_eq!(six.value(3), 0);
    assert_eq!(six.modulus(), 6);
}

#[test]
fn multiplicativity_is_a_fact_about_coprimality() {
    // wherever the product is coprime, both factors are
    let _ = Multiplicative::<9, 2, 5>::witness();
    let _ = Multiplicative::<12, 5, 7>::witness();
    // and where the product is not coprime, at least one factor is not
    let _ = Multiplicative::<12, 3, 5>::witness();
    let _ = Multiplicative::<12, 2, 6>::witness();
    // it holds for every pair, because gcd(a*b, q) = 1 iff both are
    for q in 2..30usize {
        for a in 0..q {
            for b in 0..q {
                assert_eq!(
                    coprime(a * b, q),
                    coprime(a, q) && coprime(b, q),
                    "q={q} a={a} b={b}"
                );
            }
        }
    }
}

#[test]
fn the_total_is_eulers_totient() {
    // mod 1: the only residue is 0, and gcd(0,1) = 1
    let _ = SumsToTotient::<1, 1>::witness();
    // mod 2..12: totients 1, 2, 2, 4, 2, 6, 4, 6, 4, 10, 4
    let totients = [(2, 1), (3, 2), (4, 2), (5, 4), (6, 2), (7, 6), (8, 4), (9, 6), (10, 4), (11, 10), (12, 4)];
    for (q, phi) in totients {
        let mut count = 0;
        for a in 0..q {
            if coprime(a, q) {
                count += 1;
            }
        }
        assert_eq!(count, phi, "mod {q}");
    }
    let _ = SumsToTotient::<12, 4>::witness();
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<SumsToTotient<6, 2>>();
}

#[test]
fn a_wrong_total_is_refused() {
    let refused = std::panic::catch_unwind(|| SumsToTotient::<6, 3>::witness());
    assert!(refused.is_err(), "mod 6 has two coprimes, not three");
}

#[test]
fn there_is_no_character_mod_zero() {
    let refused = std::panic::catch_unwind(|| Principal::<0>::new());
    assert!(refused.is_err());
}
