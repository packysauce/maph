//! Fractions, and the critical line as a type.

use maph::claims::Claim;
use maph::ratio::{Half, IsHalf, Ratio, SameRatio, gcd, ordering, reduce};
use std::cmp::Ordering;

#[test]
fn fractions_reduce_by_euclid() {
    assert_eq!(gcd(12, 18), 6);
    assert_eq!(gcd(17, 5), 1);
    assert_eq!(reduce(2, 4), (1, 2));
    assert_eq!(reduce(6, 3), (2, 1));
    assert_eq!(reduce(0, 5), (0, 1));
}

#[test]
fn comparison_needs_no_division() {
    assert_eq!(ordering((1, 2), (1, 3)), Ordering::Greater);
    assert_eq!(ordering((1, 3), (2, 6)), Ordering::Equal);
    assert_eq!(ordering((2, 5), (1, 2)), Ordering::Less);
}

#[test]
fn the_critical_line_is_a_type() {
    let half: Half = Ratio::new();
    assert_eq!(half.numerator(), 1);
    assert_eq!(half.denominator(), 2);
    assert_eq!(half.compare::<2, 4>(), Ordering::Equal);
    assert_eq!(half.compare::<1, 3>(), Ordering::Greater);

    // 2/4 names the same quantity, and 1/2 is what the critical line asks for
    let _same = SameRatio::<1, 2, 2, 4>::witness();
    let _on_the_line = IsHalf::<2, 4>::witness();
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<SameRatio<1, 2, 2, 4>>();
}

#[test]
fn a_ratio_knows_whether_it_is_reduced() {
    assert!(Ratio::<1, 2>::new().is_reduced());
    assert!(Ratio::<3, 7>::new().is_reduced());
}

#[test]
fn the_margin_decides_the_exponent() {
    use maph::ratio::RootBound;

    let half = RootBound::<1, 2>::witness();
    assert_eq!(half.exponent(), (1, 2), "margin 1/2 leaves x^(1/2)");

    // the same margin written unlreduced is still a half
    let same = RootBound::<2, 4>::witness();
    assert_eq!(same.exponent(), (2, 4));

    // and a different margin is a different exponent: 1/4 leaves 3/4, refused
    // above by the compile_fail case, because a quarter is not a square root
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<RootBound<1, 2>>();
}

/// The margin's statement is a predicate, so it can be asked about every margin: exactly the halves pass, and the
/// "a reduced margin only" slip dies at `2/4`, which is a half written unreduced.
#[test]
fn the_margin_predicate_holds_at_a_half_and_its_fault_dies() {
    use maph::ratio::{AHalfMarginLeavesASquareRoot, a_half_margin_leaves_a_square_root};

    // one half, however it is written
    assert!(a_half_margin_leaves_a_square_root(1, 2));
    assert!(a_half_margin_leaves_a_square_root(2, 4));
    assert!(a_half_margin_leaves_a_square_root(4, 8));
    // and nothing else: a quarter, a whole and two thirds all leave another exponent
    assert!(!a_half_margin_leaves_a_square_root(1, 4));
    assert!(!a_half_margin_leaves_a_square_root(1, 1));
    assert!(!a_half_margin_leaves_a_square_root(2, 3));

    let (_, sound) = AHalfMarginLeavesASquareRoot::VARIANTS[0];
    let (label, fault) = AHalfMarginLeavesASquareRoot::VARIANTS[1];
    let mut killed = 0usize;
    for denominator in 1usize..=32 {
        for numerator in 0usize..=denominator {
            // the middle case is the first entry: every admissible margin is accepted only when it is a half
            if sound(numerator, denominator) {
                assert!(
                    2 * numerator == denominator,
                    "margin {numerator}/{denominator}"
                );
            }
            if sound(numerator, denominator) && !fault(numerator, denominator) {
                killed += 1;
            }
        }
    }
    assert!(killed > 0, "the fault `{label}` survived the window");
}

#[test]
fn a_half_rate_pins_the_line() {
    use maph::ratio::{Rate, TheRatePinsTheLine};

    // the witness builds only when the rate is one half and the two bounds meet
    let _ = TheRatePinsTheLine::<1, 2, 1, 2>::witness();

    let line = Rate::<1, 2>::new();
    assert!(line.is_half());
    assert_eq!(line.complement(), (1, 2), "one half is its own complement");
    assert!(!line.at_most(1, 3), "one half is not at most one third");
    assert!(line.at_most(2, 3));
}

/// The pinning step is a predicate over a zero and a rate, so every case can be asked: the line is the only zero a
/// half rate admits, and the strict-inequality slip is killed at the line itself.
#[test]
fn the_two_bounds_meet_only_on_the_line_and_the_one_sided_fault_dies() {
    use maph::ratio::{TheTwoBoundsMeetOnTheLine, the_two_bounds_meet_on_the_line};

    assert!(the_two_bounds_meet_on_the_line(1, 2, 1, 2));
    // a zero off the line has a mirror above the rate
    assert!(!the_two_bounds_meet_on_the_line(1, 3, 1, 2));
    assert!(!the_two_bounds_meet_on_the_line(2, 3, 1, 2));
    // a rate below a half admits nothing, and a rate above it leaves an interval
    assert!(!the_two_bounds_meet_on_the_line(1, 4, 1, 4));
    assert!(!the_two_bounds_meet_on_the_line(1, 2, 3, 4));

    let (_, sound) = TheTwoBoundsMeetOnTheLine::VARIANTS[0];
    let (label, fault) = TheTwoBoundsMeetOnTheLine::VARIANTS[1];
    let mut killed = 0usize;
    for rn in 0usize..=8 {
        for rd in 1usize..=8 {
            for en in 0usize..=8 {
                for ed in 1usize..=8 {
                    // wherever the statement holds, the zero really is on the line
                    if sound(rn, rd, en, ed) {
                        assert!(2 * rn == rd && 2 * en == ed, "the rate pinned {rn}/{rd}");
                    }
                    if sound(rn, rd, en, ed) && !fault(rn, rd, en, ed) {
                        killed += 1;
                    }
                }
            }
        }
    }
    assert!(killed > 0, "the fault `{label}` survived the window");
}

/// The solution set, not the algebraic identity: none below a half, exactly the line on it, an interval above — over
/// the **full** window (`1 ..= 64`, the lemma's own bound), with the count itself compared against the case.
#[test]
fn the_solution_set_has_the_size_the_rate_names_over_the_full_window() {
    use maph::ratio::{
        TheSolutionSetHasTheSizeTheRateNames, admissible_zeros,
        the_solution_set_has_the_size_the_rate_names,
    };

    for denominator in 1usize..=64 {
        for numerator in 0..=denominator {
            assert!(
                the_solution_set_has_the_size_the_rate_names(numerator, denominator),
                "the solution set of {numerator}/{denominator} did not have the size the rate names"
            );
            let count = admissible_zeros(numerator, denominator);
            if 2 * numerator < denominator {
                assert_eq!(count, 0, "{numerator}/{denominator} is below a half");
            } else if 2 * numerator == denominator {
                assert_eq!(count, 1, "{numerator}/{denominator} is the line");
            } else {
                assert!(count > 1, "{numerator}/{denominator} leaves an interval");
            }
        }
    }

    // the line is **one** value however many spellings the window has room for: this is why the count is over
    // reduced fractions and not over pairs
    assert_eq!(admissible_zeros(2, 4), 1);
    assert_eq!(admissible_zeros(32, 64), 1);

    // and the damaged sibling, with the mirror bound left out, dies below a half
    let (_, sound) = TheSolutionSetHasTheSizeTheRateNames::VARIANTS[0];
    let (label, fault) = TheSolutionSetHasTheSizeTheRateNames::VARIANTS[1];
    let mut killed = 0usize;
    for denominator in 1usize..=32 {
        for numerator in 0..=denominator {
            if sound(numerator, denominator) && !fault(numerator, denominator) {
                killed += 1;
            }
        }
    }
    assert!(killed > 0, "the fault `{label}` survived the window");
}
