//! The base-two fragment: exact on dyadics, bracketed everywhere else.

use proofcarry::binary::bit_length;
use proofcarry::log2::{
    BelowOne, ExactLog, LogBracket, LogsAdd, LogsInvert, VERDICT, log2_of_power, power_of_two,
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
    let _ = LogsAdd::<0, 0>::witness();
    let _ = LogsAdd::<3, 5>::witness();
    let _ = LogsAdd::<10, 10>::witness();
    for k in 0..12usize {
        for j in 0..12usize {
            assert_eq!(power_of_two(k) * power_of_two(j), power_of_two(k + j));
        }
    }

    // inversion becomes a sign
    assert_eq!(
        LogsInvert::<0>::value(),
        (false, 0, 1),
        "log of one is zero"
    );
    assert_eq!(
        LogsInvert::<1>::value(),
        (true, 1, 1),
        "log of a half is minus one"
    );
    assert_eq!(LogsInvert::<6>::value(), (true, 6, 1));
    let _ = LogsInvert::<6>::witness();
}

#[test]
fn below_one_is_the_bound_the_dirichlet_argument_needs() {
    // a value below one has a logarithm at most zero
    assert_eq!(BelowOne::<3, 4>::upper_bound(), (false, 0, 1));
    assert_eq!(BelowOne::<1, 2>::upper_bound(), (false, 0, 1));
    let _ = BelowOne::<3, 4>::witness();
    let _ = BelowOne::<1, 1_000_000>::witness();
    assert!(BelowOne::<1, 2>::rule().says.contains("increasing"));

    // and the crate says plainly what the whole fragment reaches
    assert!(VERDICT.contains("never a real number"));
}

#[test]
fn a_bounded_term_cannot_carry_a_divergent_sum() {
    use proofcarry::log2::FreeTermMust;

    // the sum passes the threshold, one term is capped, so the other must carry it
    let _ = FreeTermMust::<1, 1, 0, 1>::witness();
    let _ = FreeTermMust::<1, 1, 1, 4>::witness();
    let _ = FreeTermMust::<7, 4, 1, 2>::witness();
    assert_eq!(FreeTermMust::<1, 1, 1, 4>::lower_bound(), (3, 4));
    assert_eq!(FreeTermMust::<7, 4, 1, 2>::lower_bound(), (5, 4));

    // the bound is exact: total minus cap, over a common denominator
    assert_eq!(FreeTermMust::<3, 2, 1, 2>::lower_bound(), (1, 1));
    assert_eq!(FreeTermMust::<2, 1, 1, 8>::lower_bound(), (15, 8));

    // the contract the step rests on is a rule with a source, like every other
    assert!(
        FreeTermMust::<1, 1, 0, 1>::rule()
            .status
            .contains("arithmetic")
    );
}
