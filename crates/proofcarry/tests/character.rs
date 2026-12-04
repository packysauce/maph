//! The principal character, and the two facts about it we can check.

use proofcarry::character::{ModFour, ModFourMultiplicative, Multiplicative, Principal, SumsToTotient, coprime};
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

#[test]
fn the_sign_exists_and_the_mod_four_character_uses_it() {
    let chi = ModFour::new();
    assert_eq!(chi.value(1), (false, 1, 1));
    assert_eq!(chi.value(3), (true, 1, 1));
    assert_eq!(chi.value(2), (false, 0, 1));
    assert_eq!(chi.value(0), (false, 0, 1));
}

#[test]
fn mod_four_is_multiplicative_everywhere() {
    // a verification, not a gate: no pair can make it refuse
    for a in 0..40usize {
        for b in 0..40usize {
            let chi = ModFour::new();
            let left = chi.value(a * b);
            let right = proofcarry::signed::multiply(chi.value(a), chi.value(b));
            assert_eq!(left, right, "a={a} b={b}");
        }
    }
    let _ = ModFourMultiplicative::<3, 3>::witness();
    let _ = ModFourMultiplicative::<2, 3>::witness();
    let _ = ModFourMultiplicative::<2, 2>::witness();
}

#[test]
fn the_leibniz_pairs_shrink_and_the_partial_sums_close_in() {
    // pairs shrink: the reason the series converges, entirely in integers
    let _ = proofcarry::leibniz::ShrinkingPair::<1>::witness();
    let _ = proofcarry::leibniz::ShrinkingPair::<7>::witness();
    for k in 1..64usize {
        let (n, d) = proofcarry::leibniz::pair(k);
        let (pn, pd) = proofcarry::leibniz::pair(k - 1);
        assert!(n * pd < pn * d, "pair {k} did not shrink");
    }

    // Exact rationals, so we can only walk so far before the denominator outgrows
    // the tower. Twenty terms reaches ten nonzero ones, which is plenty.
    let sums: Vec<(bool, usize, usize)> =
        (1..=20).map(proofcarry::leibniz::partial_sum).collect();

    // Even n contributes nothing (chi is zero there), so those counts repeat.
    for terms in (2..=20).step_by(2) {
        assert_eq!(sums[terms - 1], sums[terms - 2], "term {terms} was not zero");
    }

    // The squeeze runs on the count of *nonzero* terms, not on n: n = 1, 3, 5, ...
    // add one term each. Odd term-counts are upper bounds, even ones lower.
    fn less(a: (bool, usize, usize), b: (bool, usize, usize)) -> bool {
        (a.1 as u128) * (b.2 as u128) < (b.1 as u128) * (a.2 as u128)
    }
    let at = |nonzero: usize| sums[2 * nonzero - 1]; // n = 2m-1
    let upper: Vec<_> = (0..5).map(|k| at(2 * k + 1)).collect();
    let lower: Vec<_> = (0..5).map(|k| at(2 * k + 2)).collect();
    for pair in upper.windows(2) {
        assert!(less(pair[1], pair[0]), "upper bounds are not decreasing");
    }
    for pair in lower.windows(2) {
        assert!(less(pair[0], pair[1]), "lower bounds are not increasing");
    }
    for high in &upper {
        for low in &lower {
            assert!(less(*low, *high), "the bounds crossed");
        }
    }
    // The squeeze says the limit lies inside. Arithmetic cannot say *which* point;
    // the citation names it. Here the two halves meet: the bracket is checked, and
    // the point in it is pi/4, computed rather than typed.
    let as_float = |value: (bool, usize, usize)| {
        let size = value.1 as f64 / value.2 as f64;
        if value.0 { -size } else { size }
    };
    let pi_over_four = (1.0f64).atan(); // atan(1) is exactly pi/4
    assert!(
        as_float(*lower.last().unwrap()) < pi_over_four && pi_over_four < as_float(upper[0]),
        "pi/4 should be inside the bracket"
    );
    assert!(proofcarry::leibniz::LeibnizAtOne::rule().status.contains("Madhava"));
}
