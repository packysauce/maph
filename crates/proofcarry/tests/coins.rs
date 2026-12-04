//! Frobenius for two and three: the induction, the step, and the gap.

use proofcarry::coins::{
    AddATwo, EveryAmountAbove, Frobenius, FrobeniusNumber, GAP, Payable, change, worth,
};

#[test]
fn every_amount_from_two_is_payable_by_induction() {
    // the change is built by recursion, not search: n pays with one more two than n - 2
    for n in 2..500usize {
        let (twos, threes) = change(n).expect("every amount from two should pay");
        assert_eq!(worth(twos, threes), n, "the change did not add up at {n}");
        if n >= 4 {
            let (lower_twos, lower_threes) = change(n - 2).unwrap();
            assert_eq!(
                (twos, threes),
                (lower_twos + 1, lower_threes),
                "the induction step does not hold at {n}"
            );
        }
    }

    // the two base cases, and the gate at chosen amounts
    assert_eq!(change(2), Some((1, 0)));
    assert_eq!(change(3), Some((0, 1)));
    let _ = Payable::<2>::witness();
    let _ = Payable::<11>::witness();
    assert_eq!(Payable::<11>::worth(), 11);

    // and the universal step: any coins at all, plus one two
    let _ = AddATwo::<0, 0>::witness();
    let _ = AddATwo::<3, 4>::witness();
    for twos in 0..20usize {
        for threes in 0..20usize {
            assert_eq!(
                worth(twos + 1, threes),
                worth(twos, threes) + 2,
                "the step failed at ({twos}, {threes})"
            );
        }
    }

    // the sweep is the induction written out, and it reaches any bound
    assert_eq!(EveryAmountAbove::<1000>::checked(), 999);
    let _ = EveryAmountAbove::<1000>::witness();
    let _ = EveryAmountAbove::<10_000>::witness();
}

#[test]
fn one_is_the_gap_and_one_past_it_pays() {
    // the largest amount that cannot be paid
    assert_eq!(GAP, 1);
    assert!(change(GAP).is_none(), "the gap pays after all");
    assert!(
        change(GAP + 1).is_some(),
        "the amount past the gap does not pay"
    );
    let _ = FrobeniusNumber::witness();
    assert!(!FrobeniusNumber::payable(1));
    assert!(FrobeniusNumber::payable(2));

    // the claim about which theorem this is
    assert!(Frobenius::is_proved(), "this one IS proved here");
    assert!(Frobenius::says().contains("twos and threes"));
}

#[test]
fn the_type_system_refuses_the_unpayable_amount() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn refuses(body: impl FnOnce()) -> bool {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let answer = catch_unwind(AssertUnwindSafe(body)).is_err();
        std::panic::set_hook(previous);
        answer
    }

    assert!(refuses(|| {
        Payable::<1>::witness();
    }));
    assert!(refuses(|| {
        Payable::<0>::witness();
    }));
    assert!(!refuses(|| {
        Payable::<2>::witness();
    }));
}
