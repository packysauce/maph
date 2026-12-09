//! The base-two fragment: exact on dyadics, bracketed everywhere else.

use maph::binary::bit_length;
use maph::log2::{
    BelowOne, ExactLog, LogBracket, VERDICT, log2_of_power, power_of_two, the_logs_add,
    the_logs_invert, the_logs_inverted_value,
};

#[test]
fn powers_of_two_and_their_logs_agree_both_ways() {
    // doubling up, halving down: the same exponent counted from each side
    for k in 0..20usize {
        let value = power_of_two(k);
        assert_eq!(value, 1 << k, "the doubling loop disagrees with a shift");
        assert_eq!(log2_of_power(k), k);
        assert_eq!(bit_length(value), k + 1, "a power of two is one bit longer");
        let _ = ExactLog::<1>::witness();
    }
    let _ = ExactLog::<0>::witness();
    let _ = ExactLog::<15>::witness();
    assert_eq!(ExactLog::<10>::value(), 1024);
}

#[test]
fn the_bracket_holds_for_every_integer() {
    // 2^(b-1) <= N < 2^b, checked directly for a sweep and structurally for large N
    for n in 1..4_000usize {
        let b = bit_length(n);
        assert!(power_of_two(b - 1) <= n, "lower bound failed at {n}");
        assert!(n < power_of_two(b), "upper bound failed at {n}");
    }
    assert_eq!(LogBracket::<1>::floor(), 0);
    assert_eq!(LogBracket::<1>::ceiling(), 1);
    assert_eq!(LogBracket::<1_000_000>::floor(), 19);
    assert_eq!(LogBracket::<1_000_000>::ceiling(), 20);
    let _ = LogBracket::<1>::witness();
    let _ = LogBracket::<1_000_000>::witness();
    let _ = LogBracket::<4_294_967_295>::witness();
}

#[test]
fn the_laws_are_exponent_arithmetic_not_logarithm_rules() {
    // multiplication becomes addition
    the_logs_add::<0, 0>();
    the_logs_add::<3, 5>();
    the_logs_add::<10, 10>();
    for k in 0..12usize {
        for j in 0..12usize {
            assert_eq!(power_of_two(k) * power_of_two(j), power_of_two(k + j));
        }
    }

    // inversion becomes a sign
    assert_eq!(
        the_logs_inverted_value::<0>(),
        (false, 0, 1),
        "log of one is zero"
    );
    assert_eq!(
        the_logs_inverted_value::<1>(),
        (true, 1, 1),
        "log of a half is minus one"
    );
    assert_eq!(the_logs_inverted_value::<6>(), (true, 6, 1));
    the_logs_invert::<6>();
}

#[test]
fn below_one_checks_the_hypothesis_and_the_rule_supplies_the_bound() {
    // what is checked is the fraction: strictly between zero and one
    assert_eq!(BelowOne::<3, 4>::upper_bound(), (false, 0, 1));
    assert_eq!(BelowOne::<1, 2>::upper_bound(), (false, 0, 1));
    let _ = BelowOne::<3, 4>::witness();
    let _ = BelowOne::<1, 1_000_000>::witness();
    // and log's monotonicity is the rule, not a computation in the claim
    assert!(BelowOne::<1, 2>::rule().says.contains("increasing"));
    assert!(BelowOne::<1, 2>::rule().claim.is_empty());

    // and the crate says plainly what the whole fragment reaches
    assert!(VERDICT.contains("never a real number"));
}

#[test]
fn a_bounded_term_cannot_carry_a_divergent_sum() {
    use maph::log2::FreeTermMust;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn refuses(body: impl FnOnce()) -> bool {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let answer = catch_unwind(AssertUnwindSafe(body)).is_err();
        std::panic::set_hook(previous);
        answer
    }

    // the sum passes the threshold, one term is capped, and the free term is an input
    let _ = FreeTermMust::<1, 1, 0, 1, 2, 1>::witness();
    let _ = FreeTermMust::<1, 1, 1, 4, 1, 1>::witness();
    let _ = FreeTermMust::<7, 4, 1, 2, 2, 1>::witness();
    assert_eq!(FreeTermMust::<1, 1, 1, 4, 1, 1>::lower_bound(), (3, 4));
    assert_eq!(FreeTermMust::<7, 4, 1, 2, 2, 1>::lower_bound(), (5, 4));

    // the bound is exact: total minus cap, over a common denominator
    assert_eq!(FreeTermMust::<3, 2, 1, 2, 2, 1>::lower_bound(), (1, 1));
    assert_eq!(FreeTermMust::<2, 1, 1, 8, 2, 1>::lower_bound(), (15, 8));

    // the free term is checked: one that does not clear the total with the bound is refused
    assert!(!refuses(|| {
        FreeTermMust::<1, 1, 1, 4, 1, 1>::witness();
    }));
    assert!(refuses(|| {
        FreeTermMust::<1, 1, 1, 4, 1, 2>::witness();
    }));
    // and so is a total that does not exceed the bound
    assert!(refuses(|| {
        FreeTermMust::<1, 2, 3, 4, 1, 1>::witness();
    }));

    // the contract the step rests on is a rule with a source, like every other
    assert!(
        FreeTermMust::<1, 1, 0, 1, 2, 1>::rule()
            .status
            .contains("arithmetic")
    );
}
