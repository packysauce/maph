//! A swirl revisits directions; a geodesic closes; the scale of the sum is the half of the height.

use proofcarry::wavelet::{
    AGeodesicClosesAndASwirlDoesNot, TheTruncationIsTheRootOfTheHeight, truncation,
};

const SWIRL: AGeodesicClosesAndASwirlDoesNot<6, 12, 2> =
    AGeodesicClosesAndASwirlDoesNot::<6, 12, 2>::witness();
const GENTLE: AGeodesicClosesAndASwirlDoesNot<3, 4, 5> =
    AGeodesicClosesAndASwirlDoesNot::<3, 4, 5>::witness();
const ONE_LAP: AGeodesicClosesAndASwirlDoesNot<1, 8, 3> =
    AGeodesicClosesAndASwirlDoesNot::<1, 8, 3>::witness();
const ROOT_NINE: TheTruncationIsTheRootOfTheHeight<9, 2> =
    TheTruncationIsTheRootOfTheHeight::<9, 2>::witness();
const ROOT_ONE: TheTruncationIsTheRootOfTheHeight<1, 1> =
    TheTruncationIsTheRootOfTheHeight::<1, 1>::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (SWIRL, GENTLE, ONE_LAP, ROOT_NINE, ROOT_ONE);
}

#[test]
fn a_spiral_never_reuses_a_radius() {
    // lap k is at radius 2^k
    assert_eq!(AGeodesicClosesAndASwirlDoesNot::<6, 12, 2>::radius(0), 1);
    assert_eq!(AGeodesicClosesAndASwirlDoesNot::<6, 12, 2>::radius(5), 32);
    // and every radius is new, which is why no point comes back
    for lap in 0..6usize {
        assert!(
            AGeodesicClosesAndASwirlDoesNot::<6, 12, 2>::radius(lap + 1)
                > AGeodesicClosesAndASwirlDoesNot::<6, 12, 2>::radius(lap)
        );
    }
}

#[test]
fn the_truncation_is_the_root_of_the_height() {
    // the length is the root, and one short is one length short
    assert_eq!(truncation(36, 1), 6);
    assert_eq!(truncation(35, 1), 5);
    assert_eq!(truncation(100, 6), 4);
    // four times the height is twice the length
    for length in 1..=20usize {
        let height = length * length * 3;
        assert_eq!(truncation(4 * height, 3), 2 * length);
        assert_eq!(truncation(9 * height, 3), 3 * length);
    }
    // and the same half the error exponent has: the scale is t^(1/2), nothing else
    for stretch in 1..=6usize {
        assert_eq!(truncation(stretch * stretch * 72, 2), stretch * 6);
    }
}
