//! Linear systems, exactly: multiplicative determinants, the adjugate identity, Cramer's rule.

use proofcarry::lemniscate::Frac;
use proofcarry::linear::{
    ASystemHasOneSolutionExactlyWhenTheObstructionVanishes, RIGHT_HAND_SIDES, THREE_BY_THREE,
    TWO_BY_TWO, TheAdjugateIsTheInverseTimesTheDeterminant, TheDeterminantIsMultiplicative,
    adjugate2, determinant2, determinant3, multiply2, multiply3, solve2,
};

const MULTIPLICATIVE: TheDeterminantIsMultiplicative = TheDeterminantIsMultiplicative::witness();
const ADJUGATE: TheAdjugateIsTheInverseTimesTheDeterminant =
    TheAdjugateIsTheInverseTimesTheDeterminant::witness();
const SYSTEMS: ASystemHasOneSolutionExactlyWhenTheObstructionVanishes =
    ASystemHasOneSolutionExactlyWhenTheObstructionVanishes::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (MULTIPLICATIVE, ADJUGATE, SYSTEMS);
}

#[test]
fn the_adjugate_identity_holds_on_every_matrix_in_the_sweep() {
    for a in TWO_BY_TWO {
        let det = determinant2(a);
        let product = multiply2(a, adjugate2(a));
        assert_eq!(
            (product[0][0], product[0][1], product[1][0], product[1][1]),
            (det, 0, 0, det)
        );
    }
}

#[test]
fn a_system_is_solved_and_the_answer_substitutes_back() {
    // 2x + y = 5, x + 3y = 10  ->  x = 1, y = 3
    let x = solve2([[2, 1], [1, 3]], [5, 10]).expect("nonsingular");
    assert_eq!((x[0].numerator(), x[0].denominator()), (1, 1));
    assert_eq!((x[1].numerator(), x[1].denominator()), (3, 1));
    // the substitution, as a reader would do it
    let left = Frac::new(2, 1).mul(&x[0]).add(&Frac::new(1, 1).mul(&x[1]));
    assert_eq!((left.numerator(), left.denominator()), (5, 1));
}

#[test]
fn every_singular_system_is_refused() {
    for a in TWO_BY_TWO {
        if determinant2(a) == 0 {
            for b in RIGHT_HAND_SIDES {
                assert!(solve2(a, b).is_none(), "a singular system was solved");
            }
        }
    }
    // and a singular one is not merely refused: two rows are dependent
    assert_eq!(determinant2([[1, 2], [2, 4]]), 0);
}

#[test]
fn the_determinant_is_multiplicative_at_both_sizes() {
    for a in TWO_BY_TWO {
        for b in TWO_BY_TWO {
            assert_eq!(
                determinant2(multiply2(a, b)),
                determinant2(a) * determinant2(b)
            );
        }
    }
    for a in THREE_BY_THREE {
        for b in THREE_BY_THREE {
            assert_eq!(
                determinant3(multiply3(a, b)),
                determinant3(a) * determinant3(b)
            );
        }
    }
    // including the singular cases, where both sides are zero
    let singular = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    assert_eq!(determinant3(singular), 0);
}

// --- the three answers, and the generator -------------------------------------------------------

use proofcarry::linear::{
    SINGULAR_CASES, Solutions, TheKernelGeneratesTheSolutions,
    TheThreeAnswersAreToldApartByTwoRanks, solutions_of,
};

const KERNEL: TheKernelGeneratesTheSolutions = TheKernelGeneratesTheSolutions::witness();
const RANKS: TheThreeAnswersAreToldApartByTwoRanks =
    TheThreeAnswersAreToldApartByTwoRanks::witness();

#[test]
fn the_three_answer_claims_evaluate_at_compile_time() {
    let _ = (KERNEL, RANKS);
}

#[test]
fn a_consistent_singular_system_hands_over_a_line_not_a_none() {
    // x + y = 3 with the second equation saying the same thing
    match solutions_of([[1, 1], [2, 2]], [3, 6]) {
        Solutions::Along(base, direction) => {
            // the base point satisfies it
            let sum = base[0].add(&base[1]);
            assert_eq!((sum.numerator(), sum.denominator()), (3, 1));
            // and the direction is in the kernel: it is why there are many
            let null = direction[0].add(&direction[1]);
            assert_eq!(null.numerator(), 0);
        }
        other => panic!("expected a line, got {other:?}"),
    }
}

#[test]
fn an_inconsistent_singular_system_says_none() {
    // x + y = 3 and x + y = 3.5: the obstruction does not vanish
    assert!(matches!(
        solutions_of([[1, 1], [2, 2]], [3, 7]),
        Solutions::None
    ));
    // and the zero matrix is the plane, or nothing
    assert!(matches!(
        solutions_of([[0, 0], [0, 0]], [0, 0]),
        Solutions::Everywhere
    ));
    assert!(matches!(
        solutions_of([[0, 0], [0, 0]], [0, 1]),
        Solutions::None
    ));
}

#[test]
fn every_point_on_the_line_is_a_solution() {
    for (a, b) in SINGULAR_CASES {
        if let Solutions::Along(base, direction) = solutions_of(a, b) {
            for t in -5..=5i128 {
                let x = base[0].add(&direction[0].mul(&Frac::new(t, 1)));
                let y = base[1].add(&direction[1].mul(&Frac::new(t, 1)));
                for row in 0..2usize {
                    let left = Frac::new(a[row][0] as i128, 1)
                        .mul(&x)
                        .add(&Frac::new(a[row][1] as i128, 1).mul(&y));
                    let right = Frac::new(b[row] as i128, 1);
                    assert_eq!(
                        left.numerator() * right.denominator(),
                        right.numerator() * left.denominator(),
                        "t = {t}, row {row}"
                    );
                }
            }
        }
    }
}

#[test]
fn option_is_the_wrong_type_and_this_one_is_not() {
    // the two cases an Option cannot tell apart are different variants here
    let consistent = solutions_of([[1, 1], [2, 2]], [3, 6]);
    let inconsistent = solutions_of([[1, 1], [2, 2]], [3, 7]);
    assert!(matches!(consistent, Solutions::Along(_, _)));
    assert!(matches!(inconsistent, Solutions::None));
    // and solve2's None means "not exactly one", which is now said precisely
    assert!(solve2([[1, 1], [2, 2]], [3, 6]).is_none());
    assert!(matches!(
        solutions_of([[1, 1], [2, 2]], [3, 6]),
        Solutions::Along(_, _)
    ));
}
