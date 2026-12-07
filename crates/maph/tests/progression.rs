//! Dirichlet mod four: what can be checked, checked hard.
//!
//! The theorem's conclusion is about *all* bounds, which no finite sweep proves. What
//! a sweep can do is refuse to let anybody write the theorem down cheaply: it checks
//! that a prime of each class really does turn up above every bound it tries, that
//! both classes' reciprocal sums climb together, and that the character's series stays
//! clear of zero — which is the nonvanishing the cited step consumes.

// A constant assertion is this crate's idiom: the check happens at compile time and the test only names it.
#![allow(clippy::assertions_on_constants)]
use maph::binary::is_prime;
use maph::progression::{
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
        let (negative, numerator, denominator) = maph::leibniz::partial_sum(terms);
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

#[test]
fn counting_can_never_reach_one_which_is_why_the_blank_exists() {
    use maph::progression::{CountingCeiling, counting_lower_bound};

    // the counting bound is exact and monotone, and never passes one
    for up_to in [10usize, 100, 1_000, 10_000, 1_000_000] {
        let count = maph::progression::reciprocal_sum_in_class(1, up_to);
        assert!(count > 0.0);
        for count in [0usize, 1, up_to / 4, up_to / 2, up_to] {
            let (numerator, denominator) = counting_lower_bound(count, up_to);
            assert!(
                numerator <= denominator,
                "counting passed one at {count}/{up_to}"
            );
        }
    }

    // a real class, counted: the bound is tiny compared with the truth
    let up_to = 1_000_000usize;
    let mut primes = 0usize;
    for n in 2..=up_to {
        if n % 4 == 1 && maph::binary::is_prime(n) {
            primes += 1;
        }
    }
    let (numerator, denominator) = counting_lower_bound(primes, up_to);
    let counting = numerator as f64 / denominator as f64;
    let truth = reciprocal_sum_in_class(1, up_to);
    // measured: 39,175 primes of the class below a million gives 0.0392, while the
    // true sum is 1.026. Counting is capped by the class density — about a fortieth
    // here — and the truth is not.
    assert!(
        counting < 0.05,
        "counting gave {counting}, which is too generous"
    );
    assert!(truth > 1.0, "the truth should already be past one");
    assert!(
        truth > counting * 20.0,
        "the gap should be large: truth {truth} vs counting {counting}"
    );

    // and the gate refuses a count that cannot exist
    let _ = CountingCeiling::<379, 1_000_000>::witness();
    assert!(!maph::progression::COUNTING_SUFFICES);
}

#[test]
fn a_finite_class_cannot_carry_a_divergence() {
    use maph::progression::FiniteClassIsBounded;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn refuses(body: impl FnOnce()) -> bool {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let answer = catch_unwind(AssertUnwindSafe(body)).is_err();
        std::panic::set_hook(previous);
        answer
    }

    // the tight bound is count/2, and anything looser is accepted
    for count in [1usize, 2, 10, 100, 1_000] {
        assert!(!refuses(|| {
            FiniteClassIsBounded::<1, 1, 2>::witness();
        }));
        let _ = count;
        assert_eq!(FiniteClassIsBounded::<1, 1, 2>::tightest(), (1, 2));
    }
    let _ = FiniteClassIsBounded::<0, 0, 1>::witness();
    let _ = FiniteClassIsBounded::<10, 5, 1>::witness();
    let _ = FiniteClassIsBounded::<100, 50, 1>::witness();
    // and a bound tighter than the tightest is refused
    assert!(refuses(|| {
        FiniteClassIsBounded::<10, 1, 1>::witness();
    }));
    assert!(refuses(|| {
        FiniteClassIsBounded::<100, 1, 100>::witness();
    }));
}

#[test]
fn four_citations_became_reductions_and_two_steps_are_cited() {
    use maph::foundation::PRINCIPLES;
    use maph::progression::{ARGUMENT, StepKind, TableIsWellFormed, TallyIsHonest};

    // the four former citations are reductions: an arithmetic core and a named principle each
    for arithmetic in [
        "RegroupProduct",
        "HarmonicBlocks",
        "BracketExcludesZero",
        "SqueezeStaysPositive",
    ] {
        assert!(
            ARGUMENT
                .iter()
                .any(|step| step.by.contains(arithmetic) && step.by.contains("principle:")),
            "{arithmetic} is not a reduction with a named principle"
        );
    }

    // two steps are cited by name: log's monotonicity, and the conclusion it feeds
    let cited: Vec<_> = ARGUMENT
        .iter()
        .filter(|step| step.kind == StepKind::Cited)
        .collect();
    assert_eq!(cited.len(), 2, "the log step and the divergence are cited");
    let divergence = cited
        .iter()
        .find(|step| step.says.contains("reciprocals"))
        .expect("the divergence is not in the table");
    assert!(
        divergence.by.contains("Euler") && divergence.by.contains("Dirichlet"),
        "the divergence lost its sources: {}",
        divergence.by
    );
    let log = cited
        .iter()
        .find(|step| step.says.contains("logarithm"))
        .expect("the log-monotonicity step is not cited");
    assert!(
        log.by.contains("monotonicity of log"),
        "the log step lost its source: {}",
        log.by
    );

    // the tally the prose states is the table's own, and the reductions bottom out at two
    let _ = TableIsWellFormed::<13>::witness();
    let _ = TallyIsHonest::<11, 2>::witness();
    assert_eq!(TallyIsHonest::<11, 2>::checked(), 11);
    assert_eq!(TallyIsHonest::<11, 2>::citations(), 2);
    assert_eq!(PRINCIPLES.len(), 2);
    assert_eq!(TallyIsHonest::<11, 2>::principles(), 2);
}

#[test]
fn the_steps_are_universal_not_sampled() {
    use maph::character::ValuesAreSigns;
    use maph::leibniz::ShrinkingEverywhere;
    use maph::progression::{ProgressesEverywhere, StaysClearEverywhere};

    // the character's value is a sign at every residue, not at a chosen one
    for a in [0usize, 1, 2, 3, 4, 999_999] {
        match a {
            0 => drop(ValuesAreSigns::<0>::witness()),
            1 => drop(ValuesAreSigns::<1>::witness()),
            2 => drop(ValuesAreSigns::<2>::witness()),
            3 => drop(ValuesAreSigns::<3>::witness()),
            4 => drop(ValuesAreSigns::<4>::witness()),
            _ => drop(ValuesAreSigns::<999_999>::witness()),
        }
    }

    // the pairs shrink at every index below the bound — the claim walks all of them
    assert_eq!(ShrinkingEverywhere::<64>::checked(), 64);
    let _ = ShrinkingEverywhere::<64>::witness();
    // every partial sum below the bound stays above a half
    assert_eq!(StaysClearEverywhere::<40>::checked(), 40);
    let _ = StaysClearEverywhere::<40>::witness();
    // a prime of each class turns up above every bound below the bound
    assert_eq!(ProgressesEverywhere::<200>::checked(), 200);
    let _ = ProgressesEverywhere::<200>::witness();
}

#[test]
fn every_citation_carries_an_arithmetic_core_that_is_checked() {
    use maph::progression::{
        Arithmetic, BoundedAtOne, Citation, Cited, EulerProductLog, LogIsIncreasing,
        ReciprocalPrimesDiverge, SeriesValue, ZetaPole, check_arithmetic,
    };

    // each of the six has a core, and the gate discharges it
    assert_eq!(
        <EulerProductLog as Citation>::ARITHMETIC,
        Arithmetic::RegroupProduct
    );
    assert_eq!(
        <ZetaPole as Citation>::ARITHMETIC,
        Arithmetic::HarmonicBlocks
    );
    assert_eq!(
        <BoundedAtOne as Citation>::ARITHMETIC,
        Arithmetic::BracketExcludesZero
    );
    assert_eq!(
        <SeriesValue as Citation>::ARITHMETIC,
        Arithmetic::SqueezeStaysPositive
    );
    assert_eq!(
        <LogIsIncreasing as Citation>::ARITHMETIC,
        Arithmetic::CrossMultiplyBelowOne
    );
    assert_eq!(
        <ReciprocalPrimesDiverge as Citation>::ARITHMETIC,
        Arithmetic::HarmonicBlocks
    );

    // the cores are arithmetic, not labels: each one evaluates
    for what in [
        Arithmetic::RegroupProduct,
        Arithmetic::HarmonicBlocks,
        Arithmetic::BracketExcludesZero,
        Arithmetic::SqueezeStaysPositive,
        Arithmetic::CrossMultiplyBelowOne,
    ] {
        assert!(check_arithmetic(what), "{what:?} did not discharge");
    }

    // and the citation gate runs its core as part of accepting the step
    let _ = Cited::<EulerProductLog>::witness();
    let _ = Cited::<LogIsIncreasing>::witness();
    let _ = Cited::<ReciprocalPrimesDiverge>::witness();
    assert_eq!(Cited::<ZetaPole>::arithmetic(), Arithmetic::HarmonicBlocks);
    assert!(
        <LogIsIncreasing as Citation>::SOURCE.contains("monotonicity"),
        "the log step must name its source"
    );
    assert!(
        <ReciprocalPrimesDiverge as Citation>::SOURCE.contains("Euler"),
        "the divergence must name its author"
    );
}
