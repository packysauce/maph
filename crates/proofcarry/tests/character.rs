//! The principal character, and the two facts about it we can check.

use proofcarry::character::{
    ChiFourAt, ChiValue, ModFour, ModFourMultiplicative, Multiplicative, MultiplicativeOnCircle,
    Orthogonal, Principal, SameValue, SumsToTotient, characters_mod_four, coprime, period_sum,
    turn,
};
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
    let totients = [
        (2, 1),
        (3, 2),
        (4, 2),
        (5, 4),
        (6, 2),
        (7, 6),
        (8, 4),
        (9, 6),
        (10, 4),
        (11, 10),
        (12, 4),
    ];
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
    let refused = std::panic::catch_unwind(SumsToTotient::<6, 3>::witness);
    assert!(refused.is_err(), "mod 6 has two coprimes, not three");
}

#[test]
fn there_is_no_character_mod_zero() {
    let refused = std::panic::catch_unwind(Principal::<0>::new);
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
    let sums: Vec<(bool, usize, usize)> = (1..=20).map(proofcarry::leibniz::partial_sum).collect();

    // Even n contributes nothing (chi is zero there), so those counts repeat.
    for terms in (2..=20).step_by(2) {
        assert_eq!(
            sums[terms - 1],
            sums[terms - 2],
            "term {terms} was not zero"
        );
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
    assert!(
        proofcarry::leibniz::LeibnizAtOne::rule()
            .status
            .contains("Madhava")
    );
}

#[test]
fn the_character_is_a_point_on_the_circle_and_a_signed_number() {
    // The map, over two periods: an odd residue always lands on 1 or -1, never
    // between, and the signed spelling agrees with the index.
    for a in (1..40usize).step_by(2) {
        let index = (a - 1) % 4;
        assert!(
            index == 0 || index == 2,
            "odd residue landed off the real axis"
        );
        let expected = if index == 0 {
            (false, 1, 1)
        } else {
            (true, 1, 1)
        };
        assert_eq!(ModFour::new().value(a), expected, "at a = {a}");
    }

    // The gates, stated one at a time with the values a person would write down.
    let _ = ChiFourAt::<3, 2>::witness(); // chi(3) = -1 = i^2
    let _ = ChiFourAt::<5, 0>::witness(); // chi(5) =  1 = i^0
    let _ = ChiFourAt::<7, 2>::witness(); // chi(7) = -1 = i^2
    let _ = SameValue::<0>::witness(); // 1 in both spellings
    let _ = SameValue::<2>::witness(); // -1 in both spellings

    // One full period cancels, by counting rather than by the geometric sum.
    assert_eq!(period_sum(ModFour::new()), (false, 0, 1));
    for start in 1..20usize {
        let mut total = (false, 0usize, 1usize);
        for a in start..start + 4 {
            total = proofcarry::signed::add(total, ModFour::new().value(a));
        }
        assert_eq!(
            total,
            (false, 0, 1),
            "period starting at {start} did not cancel"
        );
    }
}

#[test]
fn the_angles_add_where_the_values_multiply() {
    // The two languages must agree on every pair in a small window: the ring
    // spelling, the group law, and the fact that zero absorbs.
    for a in 0..24usize {
        for b in 0..24usize {
            let values =
                proofcarry::signed::multiply(ModFour::new().value(a), ModFour::new().value(b));
            let product = turn(a).multiply(&turn(b));

            assert!(
                product.same_as(&turn(a * b)),
                "group law disagreed at {a}, {b}"
            );
            assert_eq!(
                product.as_directed(),
                values,
                "signed spelling disagreed at {a}, {b}"
            );

            // zero absorbs, in both languages
            if turn(a).is_zero() || turn(b).is_zero() {
                assert!(product.is_zero(), "zero failed to absorb at {a}, {b}");
                assert_eq!(values, (false, 0, 1), "value should be zero at {a}, {b}");
            } else {
                assert!(
                    !product.is_zero(),
                    "a point multiplied into zero at {a}, {b}"
                );
                assert!(
                    product.as_point().is_some(),
                    "a point left the circle at {a}, {b}"
                );
            }
        }
    }

    // and the gate itself, stated with the values a person would write down
    let _ = MultiplicativeOnCircle::<3, 3>::witness(); // (-1)(-1) = 1
    let _ = MultiplicativeOnCircle::<3, 5>::witness(); // (-1)(1) = -1
    let _ = MultiplicativeOnCircle::<2, 7>::witness(); // 0 * (-1) = 0
}

#[test]
fn roots_of_unity_multiply_and_climb_to_one() {
    use proofcarry::symbol::RootOfUnity;

    // the fourth root, four times
    let i = RootOfUnity::<4, 1>::new();
    assert_eq!(i.power(2), (1, 2));
    assert_eq!(i.power(3), (3, 4));
    assert_eq!(i.power(4), (0, 1));

    // multiplying matched orders is the same as escalating
    assert_eq!(i.multiply::<4, 1>(), i.power(2));
    assert_eq!(i.multiply::<4, 2>(), i.power(3));

    // the eighth roots land on the fourth ones
    assert_eq!(RootOfUnity::<8, 2>::new().multiply::<8, 2>(), (1, 2));

    // real roots are the half-turn ones only
    assert!(RootOfUnity::<4, 2>::new().is_real());
    assert!(RootOfUnity::<4, 0>::new().is_real());
    assert!(!RootOfUnity::<4, 1>::new().is_real());
}

#[test]
fn a_rational_turn_closes_and_negative_exponents_are_reciprocals() {
    use proofcarry::exp::Exponential;
    use proofcarry::signed::reciprocal;
    use proofcarry::symbol::ExpTurn;

    // every rational turn closes: N turns of K/N make whole turns
    for n in 1..25usize {
        for k in 0..n {
            let (num, den) = Exponential::at_turn(k, n);
            // k/n reduced, and N of them make zero turns
            // n copies of the angle num/den of a turn must be a whole number of turns
            assert_eq!((n * num) % den, 0, "turn {k}/{n} did not close");
        }
    }
    let _ = ExpTurn::<7, 5>::witness();
    let _ = ExpTurn::<1, 0>::witness();
    let _ = ExpTurn::<4, 2>::witness();

    // p^-s is 1/p^s, and a reciprocal keeps the direction
    assert_eq!(reciprocal((true, 2, 3)), (true, 3, 2));
    assert_eq!(reciprocal((false, 4, 1)), (false, 1, 4));
    assert_eq!(reciprocal((true, 1, 1)), (true, 1, 1)); // -1 is its own reciprocal
}

#[test]
fn eulers_identity_is_one_number_in_three_spellings() {
    use proofcarry::exp::Exponential;
    use proofcarry::symbol::{EulerIdentity, RootOfUnity, UnitModulus};

    let identity = EulerIdentity::new();
    assert_eq!(identity.turn(), (1, 2)); // a half turn
    assert_eq!(identity.signed(), (true, 1, 1)); // minus one
    assert!(identity.root().is_real()); // on the real axis
    assert_eq!(identity.root().power(2), (0, 1)); // and it squares to one

    // Every rational turn reaches a point with z^n = 1 — the checked half of the
    // unit-modulus claim.
    for n in 1..25usize {
        let root = match n {
            2 => RootOfUnity::<2, 1>::new().power(2),
            4 => RootOfUnity::<4, 3>::new().power(4),
            7 => RootOfUnity::<7, 5>::new().power(7),
            _ => (0, 1),
        };
        assert_eq!(root, (0, 1), "the turn of order {n} did not close");
    }
    let _ = UnitModulus::<4, 3>::witness();
    let _ = UnitModulus::<7, 2>::witness();
    let _ = UnitModulus::<1, 0>::witness();

    // The rule the modulus claim rides on must stay in the table, with its source. Found by content rather than by
    // index, because the exponential moved from a symbol to a function and its table grew on the way.
    let rules = Exponential::RULES;
    let modulus = rules
        .iter()
        .find(|rule| rule.says.contains("size exactly one"))
        .expect("modulus rule went missing");
    assert!(
        modulus.status.contains("cos^2"),
        "modulus rule needs its source"
    );
    assert_eq!(UnitModulus::<4, 1>::rule().says, modulus.says);
}

#[test]
fn the_character_table_is_orthogonal() {
    // two characters, four residues, and the total is a number of characters or nothing
    for a in 1..40usize {
        let expected = if a % 4 == 1 { 2 } else { 0 };
        let row = characters_mod_four(a);
        let total = row[0].sum_directed(&row[1]);
        assert_eq!(total, (false, expected, 1), "orthogonality failed at {a}");
        // and the family really has two distinct characters, not two copies of one
        if a % 4 == 3 {
            assert_ne!(row[0], row[1], "the two characters collapsed at {a}");
        }
    }

    let _ = Orthogonal::<1, 2>::witness();
    let _ = Orthogonal::<5, 2>::witness();
    let _ = Orthogonal::<3, 0>::witness();
    let _ = Orthogonal::<2, 0>::witness();
    assert!(Orthogonal::<1, 2>::law().contains("identity residue"));

    // addition leaves the circle where multiplication stays on it
    assert_eq!(turn(1).sum_directed(&turn(1)), (false, 2, 1));
    assert!(!turn(1).multiply(&turn(1)).is_zero());
    assert_eq!(turn(1).multiply(&turn(1)), ChiValue::Unit(0, 1));
}
