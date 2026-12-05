//! Poisson summation: periodising samples, decimating folds, and the factor of two is not free.

use proofcarry::gauss::Root;
use proofcarry::poisson::{
    BLOCKS, DecimationAliasesTheSpectrum, SEQUENCES, ThePeriodisationSamplesTheSpectrum, decimate,
    embed, periodise,
};
use proofcarry::unitary::dft;

const SAMPLES: ThePeriodisationSamplesTheSpectrum = ThePeriodisationSamplesTheSpectrum::witness();
const FOLDS: DecimationAliasesTheSpectrum = DecimationAliasesTheSpectrum::witness();

/// Every coefficient of two eighth-root elements, compared one at a time.
fn agree(
    left: &proofcarry::gauss::Elem<Root<8>>,
    right: &proofcarry::gauss::Elem<Root<8>>,
) -> bool {
    (0..4).all(|index| left.coefficient(index) == right.coefficient(index))
}

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (SAMPLES, FOLDS);
}

#[test]
fn the_surviving_frequency_is_twice_the_block_and_without_the_two_it_is_not() {
    let mut doubled_somewhere = false;
    for block in BLOCKS {
        let long = dft::<Root<8>, 8>(periodise(block));
        let short = dft::<Root<4>, 4>(block);
        for m in 0..4 {
            let doubled = embed(short[m]).scale(2);
            assert!(
                agree(&long[m * 2], &doubled),
                "block {block:?} frequency {m}"
            );
            // without the factor of two the identity fails, so the two is load-bearing
            if !agree(&long[m * 2], &embed(short[m])) {
                doubled_somewhere = true;
            }
        }
    }
    assert!(
        doubled_somewhere,
        "the factor of two was never load-bearing"
    );
}

#[test]
fn every_frequency_between_the_samples_is_exactly_zero() {
    for block in BLOCKS {
        let spectrum = dft::<Root<8>, 8>(periodise(block));
        for m in 0..4 {
            let between = &spectrum[m * 2 + 1];
            for index in 0..4 {
                assert_eq!(
                    between.coefficient(index),
                    0,
                    "block {block:?} frequency {} coefficient {index}",
                    m * 2 + 1
                );
            }
        }
    }
}

#[test]
fn folding_really_sums_two_different_translates() {
    let mut a_fold_differed = false;
    for values in SEQUENCES {
        let long = dft::<Root<8>, 8>(values);
        let short = dft::<Root<4>, 4>(decimate(values));
        for k in 0..4 {
            let pair = long[k].add(&long[k + 4]);
            assert!(agree(&pair, &embed(short[k]).scale(2)), "{values:?} k={k}");
            // the two translates are not equal in general, so summing them is real work
            if !agree(&long[k], &long[k + 4]) {
                a_fold_differed = true;
            }
        }
    }
    assert!(a_fold_differed, "the two translates were always equal");
}
