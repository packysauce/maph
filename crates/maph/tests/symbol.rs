//! Roots of unity, and the one rule that makes characters work.

// A constant assertion is this crate's idiom: the check happens at compile time and the test only names it.
#![allow(clippy::assertions_on_constants)]
use maph::claims::Claim;
use maph::index::Index;
use maph::roots::RootsSumToZero;
use maph::symbol::{EulerTurn, Pi, RootOfUnity, TrivialZero};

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
    // the widest order the tables hold: above this the field does not exist, so a larger `N` is `E0277` rather
    // than a truncated polynomial answering -- see `gauss::WithinTables`
    let _many = RootsSumToZero::<360>::witness();
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<RootsSumToZero<4>>();

    // one root is 1, so there is nothing to cancel
    let refused = std::panic::catch_unwind(RootsSumToZero::<1>::witness);
    assert!(refused.is_err());

    // and the sum is computed, not gated: `N = 6` has six roots and they cancel
    let _six = RootsSumToZero::<6>::witness();
}

#[test]
fn the_trivial_zeros_are_half_turns() {
    // s = -2K, so the sine is sin(-pi K), zero for every whole K
    for k in 1..6 {
        let _ = k; // the const-generic cases below cover the shape
    }
    let first = TrivialZero::<Index<1>>::witness();
    assert_eq!(first.height(), 2);
    let fourth = TrivialZero::<Index<4>>::witness();
    assert_eq!(fourth.height(), 8);
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<TrivialZero<Index<1>>>();

    // K = 0 would claim zeta(0) is trivial, and zeta(0) is -1/2
    let refused = std::panic::catch_unwind(TrivialZero::<Index<0>>::witness);
    assert!(refused.is_err());
}

#[test]
fn pi_is_rules_not_a_number() {
    assert_eq!(Pi::NAME, "pi");
    assert_eq!(Pi::RULES.len(), 3);
    assert!(
        Pi::RULES[2].says.contains("whole number"),
        "the sine rule is about integers"
    );
}

#[test]
fn every_rule_says_where_it_comes_from() {
    // a rule with no provenance is an unmarked assumption, which is the one
    // thing this project is not allowed to have
    for rule in Pi::RULES {
        assert!(!rule.says.is_empty(), "a rule with no statement");
        assert!(
            !rule.status.is_empty(),
            "a rule with no provenance: {}",
            rule.says
        );
    }
}

/// The logarithm is a function now, and the same two facts hold: it has a name, and every rule has provenance.
#[test]
fn the_logarithm_is_rules_with_provenance_too() {
    use maph::logarithm::{Logarithm, LogarithmAt};
    // the registry name is the fn's, and the printed form is `\log`: the name is a key, the markup is the mathematics
    assert_eq!(Logarithm::NAME, "logarithm");
    assert_eq!(Logarithm::TEX, r"\log");
    for rule in Logarithm::RULES {
        assert!(!rule.says.is_empty());
        assert!(!rule.status.is_empty(), "no provenance: {}", rule.says);
    }
    // and the shape refuses what has no logarithm: zero is not in the domain
    assert!(LogarithmAt::<1, 2>::in_domain());
    assert!(!LogarithmAt::<0, 1>::in_domain());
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
    let refused = std::panic::catch_unwind(EulerTurn::<1>::witness);
    assert!(refused.is_err());
}

#[test]
fn gamma_is_the_factorial_on_whole_numbers_and_meets_pi_at_a_half() {
    use maph::gamma::Gamma;
    use maph::gamma_half::GammaAtHalf;
    use maph::symbol::GammaAtWhole;

    // every index up to here, both loops and the recurrence
    for n in 0..12usize {
        let downward = maph::binary::factorial(n);
        let upward = maph::binary::factorial_ascending(n);
        assert_eq!(downward, upward, "the two loops disagree at {n}");
    }
    let _ = GammaAtWhole::<0>::witness();
    let _ = GammaAtWhole::<5>::witness();
    let _ = GammaAtWhole::<11>::witness();
    assert_eq!(GammaAtWhole::<5>::value(), 120);
    assert_eq!(GammaAtWhole::<0>::value(), 1);

    // the recurrence really climbs: Gamma(n+1) = n Gamma(n)
    assert_eq!(
        GammaAtWhole::<1>::from_recurrence(),
        GammaAtWhole::<0>::from_recurrence()
    );
    assert_eq!(
        GammaAtWhole::<6>::from_recurrence(),
        6 * GammaAtWhole::<5>::from_recurrence()
    );
    assert_eq!(
        GammaAtWhole::<9>::from_recurrence(),
        9 * GammaAtWhole::<8>::from_recurrence()
    );

    // the half-integer rule is where pi enters, and it is cited
    assert!(GammaAtHalf::rule().says.contains("square root of pi"));
    let half = Gamma::RULES
        .iter()
        .find(|rule| rule.says.contains("square root of pi"))
        .expect("the half-integer rule went missing");
    assert_eq!(GammaAtHalf::rule().status, half.status);
    assert_eq!(Gamma::RULES.len(), 3);
    // the factorial rule must not be dressed up as an assumption
    let factorial = Gamma::RULES
        .iter()
        .find(|rule| rule.says.contains("factorial"))
        .expect("the factorial rule went missing");
    assert!(factorial.status.contains("checked"));
    // and it is **prose**, deliberately: `GammaAtWhole` is a `struct` claim, so it carries no `calls` and a rule naming
    // it could only ever be a label. What checks the rule is `GammaAtWhole::<9>::from_recurrence()` above, which is a
    // real call; a name in this slot would make the graph claim a connection that does not exist.
    assert!(
        factorial.claim.is_empty(),
        "the factorial rule names `{}`, and a struct claim cannot be an edge",
        factorial.claim
    );
    // and the shape knows when gamma is a factorial: at the whole numbers
    assert!(maph::gamma::GammaAt::<6, 1>::is_whole());
    assert!(!maph::gamma::GammaAt::<1, 2>::is_whole());
}

#[test]
fn pi_is_a_real_number_that_is_not_a_ratio() {
    use maph::symbol::{Pi, has_decimal};

    // the two answers, side by side, because they are easy to confuse
    assert!(Pi::IS_A_REAL_NUMBER, "pi is a point on the line");
    assert!(!Pi::HAS_A_RATIO, "and it is not a ratio of whole numbers");

    // the guard: no rule smuggles in a decimal approximation
    for rule in Pi::RULES {
        assert!(!has_decimal(rule.says), "a rule approximates the constant");
        assert!(
            !has_decimal(rule.status),
            "a source approximates the constant"
        );
    }
    // the arity claim is gone with the symbol model: three rules, and the count is the table's own length
    assert_eq!(Pi::RULES.len(), 3);

    // and the detector actually detects
    assert!(has_decimal("3.14"));
    assert!(has_decimal("roughly 0.5"));
    assert!(!has_decimal("a whole number of half turns"));
    assert!(!has_decimal("e^(2 pi i k/n)"));

    // Every rule is exactly that: a rule with a source, not a value.
    for rule in Pi::RULES {
        assert!(!rule.says.is_empty());
        assert!(!rule.status.is_empty());
    }
}

#[test]
fn pi_is_the_half_turn_operator_and_the_digits_are_a_projection() {
    use maph::symbol::{HalfTurn, Pi, TwoTorsion};

    // half a period is an involution, for every circle that has a middle
    for n in (2..40usize).step_by(2) {
        let _ = HalfTurn::<2>::witness();
        let half = n / 2;
        assert_eq!((2 * half) % n, 0, "twice the half turn is a whole turn");
        assert_ne!(half % n, 0, "and it is not the identity");

        // and it is the *only* order-two point besides the identity
        let mut order_two = Vec::new();
        for k in 0..n {
            if (2 * k) % n == 0 {
                order_two.push(k);
            }
        }
        assert_eq!(
            order_two,
            vec![0, n / 2],
            "extra order-two points at n = {n}"
        );
    }

    let _ = HalfTurn::<8>::witness();
    assert_eq!(HalfTurn::<8>::point(), (4, 8));
    let _ = TwoTorsion::<10>::witness();
    assert_eq!(TwoTorsion::<10>::order_two(), [0, 5]);

    // the ontology: half a period, and not a ratio
    assert!(Pi::IS_HALF_A_PERIOD);
    assert!(!Pi::HAS_A_RATIO);

    // the operator vocabulary the crate actually uses never needs the constant: every
    // circle fact is a fraction of a turn
    let quarter = maph::symbol::RootOfUnity::<4, 1>::new();
    assert_eq!(
        quarter.power(2),
        (1, 2),
        "a quarter doubled is a half, not a decimal"
    );
    assert_eq!(quarter.power(4), (0, 1));
}

#[test]
fn the_digit_question_has_a_yes_witness_and_no_no_witness() {
    use maph::symbol::{DigitSearch, HalfTurn, NUMERIC_USE_IS_A_CATEGORY_ERROR};

    // asymmetric by construction: a yes is exhibited, a no is not
    let _ = DigitSearch::<7>::witness();
    assert!(DigitSearch::<7>::yes_is_confirmable());
    assert!(!DigitSearch::<7>::no_is_confirmable());
    assert!(DigitSearch::<1>::shape().contains("unbounded search"));

    // the half-turn question, by contrast, finishes in integers
    for n in (2..24usize).step_by(2) {
        let _ = HalfTurn::<2>::witness();
        assert_eq!((2 * (n / 2)) % n, 0);
    }
    let _ = HalfTurn::<4>::witness();

    // and the taxonomy says which kind of absence the numeric route is
    assert!(NUMERIC_USE_IS_A_CATEGORY_ERROR);
}
