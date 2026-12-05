//! The explicit formula: the two index sets are dual, and the band is not the ordering.

use proofcarry::explicit::{
    APrefixIsNotAnOrdering, NARROW, OneBelowTheBandLoses, TheSumOverTheDualIndexIsTheMainTerm,
    TruncationAtTheBandLosesNothing, dft, dft_band, irreducibles, irreducibles_by_division, mobius,
    population, power, prime_side, support, truncate_to_mask,
};

const DUAL_IS_MAIN: TheSumOverTheDualIndexIsTheMainTerm =
    TheSumOverTheDualIndexIsTheMainTerm::witness();
const BAND_KEEPS: TruncationAtTheBandLosesNothing = TruncationAtTheBandLosesNothing::witness();
const CUT_LOSES: OneBelowTheBandLoses = OneBelowTheBandLoses::witness();
const PREFIX_IS_NOT_ORDER: APrefixIsNotAnOrdering = APrefixIsNotAnOrdering::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (DUAL_IS_MAIN, BAND_KEEPS, CUT_LOSES, PREFIX_IS_NOT_ORDER);
}

#[test]
fn the_finite_explicit_formula_has_no_error_term() {
    for q in [2i64, 3, 5, 7] {
        for n in 1..=12usize {
            assert_eq!(
                prime_side(q, n),
                power(q, n),
                "the prime side missed the main term at q={q} n={n}"
            );
        }
    }
}

#[test]
fn the_irreducible_count_has_two_agreeing_algorithms() {
    for degree in 1..=8usize {
        assert_eq!(
            irreducibles_by_division(degree),
            irreducibles(2, degree),
            "the two counts disagreed at degree {degree}"
        );
    }
}

#[test]
fn the_mobius_function_is_zero_on_squares() {
    // from two: mu(1) is one by convention, and one is everybody's square
    for n in 2..=40usize {
        let square = n * n;
        assert_eq!(mobius(square), 0, "mobius({square}) was not zero");
    }
}

#[test]
fn every_narrow_sequence_has_a_band_below_the_length() {
    for values in NARROW {
        let band = dft_band(values);
        assert!(band >= 1, "{values:?} had no frequencies");
        assert!(band < 8, "{values:?} was not narrow");
        let live = support(dft::<proofcarry::gauss::Root<8>, 8>(values));
        assert_eq!(
            band,
            population(live),
            "{values:?} counted twice differently"
        );
    }
}

#[test]
fn keeping_the_live_frequencies_is_the_whole_signal() {
    for values in NARROW {
        let spectrum = dft::<proofcarry::gauss::Root<8>, 8>(values);
        let kept = truncate_to_mask(spectrum, support(spectrum));
        let rebuilt =
            proofcarry::explicit::inverse_dft_scaled::<proofcarry::gauss::Root<8>, 8>(kept);
        for (j, expected) in values.iter().enumerate() {
            // the inverse transform hands back N times the sequence
            assert_eq!(rebuilt[j].coefficient(0), expected * 8, "{values:?} at {j}");
        }
    }
}

#[test]
fn a_prefix_of_the_right_length_can_still_be_the_wrong_prefix() {
    let values = [2, 0, 2, 0, 2, 0, 2, 0];
    let live = support(dft::<proofcarry::gauss::Root<8>, 8>(values));
    assert_eq!(population(live), 2);
    assert!(live[0] && live[4], "the live pair moved");
}
