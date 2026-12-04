//! Dirichlet mod four: what can be checked, checked hard.
//!
//! The theorem's conclusion is about *all* bounds, which no finite sweep proves. What
//! a sweep can do is refuse to let anybody write the theorem down cheaply: it checks
//! that a prime of each class really does turn up above every bound it tries, that
//! both classes' reciprocal sums climb together, and that the character's series stays
//! clear of zero — which is the nonvanishing the cited step consumes.

use proofcarry::binary::is_prime;
use proofcarry::progression::{
    Progresses, STATEMENT, StaysClearOfZero, next_prime_in_class, reciprocal_sum_in_class, sign_at,
};

#[test]
fn a_prime_of_each_odd_class_turns_up_above_every_bound() {
    // the search never fails inside the range anybody writes down
    for n in 1..600usize {
        let one = next_prime_in_class::<1>(n);
        let three = next_prime_in_class::<3>(n);
        assert!(one > n && three > n, "bound {n} was not passed");
        assert!(
            is_prime(one) && is_prime(three),
            "a composite slipped through at {n}"
        );
        assert_eq!(one % 4, 1, "wrong class at {n}");
        assert_eq!(three % 4, 3, "wrong class at {n}");
        // and the found primes are the *least* ones in their class
        for candidate in (n + 1)..one {
            if candidate % 4 == 1 {
                assert!(
                    !is_prime(candidate),
                    "skipped a smaller 1-mod-4 prime at {n}"
                );
            }
        }
        for candidate in (n + 1)..three {
            if candidate % 4 == 3 {
                assert!(
                    !is_prime(candidate),
                    "skipped a smaller 3-mod-4 prime at {n}"
                );
            }
        }
    }

    // the gate itself, at the bounds a person would write down
    let _ = Progresses::<1, 3>::witness();
    let _ = Progresses::<100, 1>::witness();
    let _ = Progresses::<1000, 3>::witness();
    let _ = Progresses::<10_000, 1>::witness();
    assert!(Progresses::<10_000, 1>::prime() > 10_000);
    assert!(Progresses::<10_000, 3>::sibling() > 10_000);
}

#[test]
fn both_classes_reciprocals_climb_together() {
    // The engine, watched numerically. Both classes climb, and neither runs away —
    // but they are slow: each is about half of log log x, so a million is where the
    // lagging class finally passes one.
    let mut previous = (0.0, 0.0);
    for up_to in [100usize, 1_000, 10_000, 100_000, 1_000_000] {
        let one = reciprocal_sum_in_class(1, up_to);
        let three = reciprocal_sum_in_class(3, up_to);
        assert!(one > previous.0, "class 1 stopped growing by {up_to}");
        assert!(three > previous.1, "class 3 stopped growing by {up_to}");
        // they interleave rather than one running away with it
        assert!(
            (one - three).abs() < 0.5,
            "the classes diverged by {up_to}: {one} vs {three}"
        );
        previous = (one, three);
    }
    assert!(
        previous.0 > 1.0 && previous.1 > 1.0,
        "both sums should pass one by a million"
    );
    // and by a hundred thousand the lagging class is still short of one, which is why
    // the theorem needs the citation rather than a sweep
    assert!(reciprocal_sum_in_class(1, 100_000) < 1.0);
}

#[test]
fn the_series_stays_clear_of_zero_which_is_the_nonvanishing() {
    // every partial sum is at least a half, so the limit pi/4 is not zero
    let _ = StaysClearOfZero::<1>::witness();
    let _ = StaysClearOfZero::<2>::witness();
    let _ = StaysClearOfZero::<48>::witness();
    let _ = StaysClearOfZero::<11>::witness();
    let _ = StaysClearOfZero::<33>::witness();

    // The values themselves, as directed fractions, all positive and above a half.
    // Exact arithmetic in `usize` survives 48 terms, so the sweep stops there.
    for terms in 1..=48usize {
        let (negative, numerator, denominator) = proofcarry::leibniz::partial_sum(terms);
        assert!(!negative, "a partial sum went negative at {terms}");
        // denominator - numerator <= numerator, so nothing overflows
        assert!(
            denominator - numerator <= numerator,
            "dropped below a half at {terms}"
        );
    }
}

#[test]
fn the_character_is_the_thing_that_separates_the_classes() {
    // 1 for one class, -1 for the other, and 0 wherever a factor of two lives
    for prime in [3usize, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41] {
        let expected = if prime % 4 == 1 { 1 } else { -1 };
        assert_eq!(sign_at(prime), expected, "wrong sign at {prime}");
    }
    assert_eq!(sign_at(2), 0, "the character vanishes at two");
    assert!(STATEMENT.contains("infinitely many"));
}
