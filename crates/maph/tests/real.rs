//! What the crate takes from the reals, and what it refuses.

use maph::real::{
    ARITHMETIC_ROWS, AnsweredBy, CITATION_ROWS, DEMANDS, Demand, NEVER_ROWS, Supplier,
    TheLimitIsNotAmongTheRationals, depth_excluding, reason, report, root_two_ladder, supplier,
};

#[test]
fn only_limits_are_irreducibly_real() {
    // ordering and density are ours, in integers
    assert_eq!(supplier(Demand::OrderedField), Supplier::Arithmetic);
    assert_eq!(supplier(Demand::Density), Supplier::Arithmetic);

    // the limit rows are the only cited ones, and they are the same fact twice
    assert_eq!(supplier(Demand::Completeness), Supplier::Citation);
    assert_eq!(supplier(Demand::InfiniteSum), Supplier::Citation);
    assert!(reason(Demand::InfiniteSum).contains("completeness"));

    // and the two things that must never be assumed
    assert_eq!(supplier(Demand::DecimalTabulation), Supplier::Never);
    assert_eq!(supplier(Demand::DecidableEquality), Supplier::Never);
    assert!(reason(Demand::DecidableEquality).contains("substitutes"));

    // the tallies agree with the table
    let arithmetic = DEMANDS
        .iter()
        .filter(|d| supplier(**d) == Supplier::Arithmetic)
        .count();
    let citations = DEMANDS
        .iter()
        .filter(|d| supplier(**d) == Supplier::Citation)
        .count();
    let never = DEMANDS
        .iter()
        .filter(|d| supplier(**d) == Supplier::Never)
        .count();
    assert_eq!(arithmetic, ARITHMETIC_ROWS);
    assert_eq!(citations, CITATION_ROWS);
    assert_eq!(never, NEVER_ROWS);
    assert_eq!(arithmetic + citations + never, DEMANDS.len());
}

#[test]
fn the_table_refuses_a_wrong_supplier() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn refuses(body: impl FnOnce()) -> bool {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let answer = catch_unwind(AssertUnwindSafe(body)).is_err();
        std::panic::set_hook(previous);
        answer
    }

    // ordering is arithmetic (row 0, supplier 0) and completeness is a citation (2, 1)
    assert!(!refuses(|| {
        AnsweredBy::<0, 0>::witness();
    }));
    assert!(!refuses(|| {
        AnsweredBy::<2, 1>::witness();
    }));
    // claiming completeness is arithmetic is refused
    assert!(refuses(|| {
        AnsweredBy::<2, 0>::witness();
    }));
    // and so is claiming decimal tabulation is anything but refused
    assert!(refuses(|| {
        AnsweredBy::<4, 0>::witness();
    }));
    assert!(!refuses(|| {
        AnsweredBy::<4, 2>::witness();
    }));
    // a row that does not exist
    assert!(refuses(|| {
        AnsweredBy::<6, 0>::witness();
    }));
}

#[test]
fn the_report_prints_the_table() {
    let text = report();
    assert!(text.contains("demand"));
    assert!(text.contains("that a limit exists"));
    assert!(text.contains("citation"));
    assert!(text.contains("decidable equality"));
    // six rows, plus the header
    assert_eq!(text.lines().count(), 7, "the table should have six rows");
}

// the row the crate cites, and the proof that it cannot be paid: the ladder around sqrt 2 closes on nothing
const GAP: TheLimitIsNotAmongTheRationals = TheLimitIsNotAmongTheRationals::witness();

/// The ladder, on the numbers: `floor(sqrt 2 * 2^d)` narrows around the root and never lands on it.
#[test]
fn the_ladder_closes_on_nothing() {
    let _ = GAP;
    let ladder = root_two_ladder();
    // floor(sqrt 2 * 2^d) for d = 1..=4 is 2, 5, 11, 22
    assert_eq!((ladder[1], ladder[2], ladder[3], ladder[4]), (2, 5, 11, 22));
    // the bracket at depth d is [low, low + 1] / 2^d, so squaring brackets the root exactly:
    // 2 * 4^d lies between low^2 and (low + 1)^2
    for depth in 1..=8u32 {
        let low = ladder[depth as usize];
        let scale = 1i64 << (2 * depth);
        assert!(
            low * low <= 2 * scale && 2 * scale < (low + 1) * (low + 1),
            "depth {depth}"
        );
    }
    // 1 and 3/2 fall out early; a closer rational needs longer, so the depth is bounded by the denominator
    assert_eq!(depth_excluding(&ladder, 1, 1), Some(2));
    assert_eq!(depth_excluding(&ladder, 3, 2), Some(4));
    assert!(depth_excluding(&ladder, 7, 5).unwrap() > depth_excluding(&ladder, 3, 2).unwrap());
    assert!(depth_excluding(&ladder, 99, 70).unwrap() > depth_excluding(&ladder, 7, 5).unwrap());
}
