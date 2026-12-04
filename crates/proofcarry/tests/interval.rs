//! Brackets, and what they let us say about a number we cannot name.

use proofcarry::claims::Claim;
use proofcarry::interval::{Bracket, BracketClearsHorn};

/// The first zero's height, bracketed to two decimal places.
type AroundFirst = Bracket<1413, 100, 1414, 100>;

#[test]
fn a_bracket_traps_what_we_cannot_write() {
    let around = AroundFirst::new();
    assert_eq!(around.low(), (1413, 100));
    assert_eq!(around.high(), (1414, 100));

    // anything inside it is contained; anything outside is not
    assert!(around.contains(14135, 1000)); // 14.135
    assert!(around.contains(1413, 100)); // the low end, included
    assert!(around.contains(1414, 100)); // the high end, included
    assert!(!around.contains(1412, 100));
    assert!(!around.contains(1415, 100));
}

#[test]
fn the_horn_test_only_needs_the_bottom_of_the_bracket() {
    // x = 1/3 leaves 2/3, and 2/3 * 14.13 is far above 1/2
    let _gentle = BracketClearsHorn::<2, 1, 3, 1413, 100, 1414, 100>::witness();
    // the same bracket clears a much sharper horn because it is high up
    let _sharp = BracketClearsHorn::<900, 1, 3, 1413, 100, 1414, 100>::witness();
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<BracketClearsHorn<2, 1, 3, 1413, 100, 1414, 100>>();
}

#[test]
fn hugging_the_pole_needs_a_gentler_horn() {
    // x = 999/1000 leaves only 1/1000, so the same height 14.13 clears a far
    // gentler horn than it did at x = 1/3. The condition is
    //     (XD - XN) * LN * K >= XD * LD
    // and with these numbers it flips between K = 70 and K = 71.
    let clears = |k: usize| (1 * 1413 * k) >= 1000 * 100;
    assert!(!clears(70), "70 barely fails: 98910 < 100000");
    assert!(clears(71), "71 barely clears: 100323 >= 100000");

    // and the claim agrees with the arithmetic, in both directions
    let _ = BracketClearsHorn::<71, 999, 1000, 1413, 100, 1414, 100>::witness();
    let refused = std::panic::catch_unwind(|| {
        BracketClearsHorn::<70, 999, 1000, 1413, 100, 1414, 100>::witness()
    });
    assert!(
        refused.is_err(),
        "the builder refuses what the arithmetic refuses"
    );
}

#[test]
fn the_bracket_comes_back_out() {
    let claim = BracketClearsHorn::<2, 1, 3, 1413, 100, 1414, 100>::witness();
    let back: AroundFirst = claim.bracket();
    assert!(back.contains(14135, 1000));
}

#[test]
fn a_sign_change_brackets_adjacent_whole_numbers() {
    use proofcarry::interval::SignChange;

    // the first zero lies between 14 and 15
    let first = SignChange::<14, 15>::cited();
    assert_eq!(first.below(), 14);
    assert_eq!(first.above(), 15);
    let bracket = first.bracket();
    assert_eq!(bracket.low(), (14, 1));
    assert_eq!(bracket.high(), (15, 1));
    assert!(bracket.contains(14, 1) && bracket.contains(15, 1));
    assert!(!bracket.contains(16, 1));
}

#[test]
fn non_adjacent_whole_numbers_are_refused() {
    use proofcarry::interval::SignChange;
    // a sign change between 14 and 16 says nothing precise: it could hide two
    // zeros, or none if the function crossed twice
    let refused = std::panic::catch_unwind(|| SignChange::<14, 16>::cited());
    assert!(refused.is_err(), "the builder refuses a width of two");
}

#[test]
fn the_certificate_is_three_parts() {
    use proofcarry::interval::CERTIFICATE_PARTS;
    assert_eq!(CERTIFICATE_PARTS.len(), 3);
    assert!(
        CERTIFICATE_PARTS[2].contains("count"),
        "the count is what makes it a certificate"
    );
}

#[test]
fn a_bracket_of_whole_numbers_still_clears_the_horn() {
    use proofcarry::interval::{BracketClearsHorn, SignChange};
    // the bracket from the sign change, at x = 1/3, against a K = 500 horn:
    // (2/3) * 14 = 9.33, which is far above 1/500
    let sign = SignChange::<14, 15>::cited();
    assert_eq!(sign.bracket().low(), (14, 1));
    let _clears = BracketClearsHorn::<500, 1, 3, 14, 1, 15, 1>::witness();
}

#[test]
fn a_real_carried_as_a_ratio_keeps_its_error() {
    use proofcarry::interval::{Bracket, BracketSum, WidthsAdd};

    // sums are exact at the ends
    let left = Bracket::<1, 1, 3, 2>::new();
    let right = Bracket::<1, 4, 1, 2>::new();
    assert_eq!(left.plus(&right), (5, 4, 2, 1));
    let _ = BracketSum::<1, 1, 3, 2, 1, 4, 1, 2, 5, 4, 2, 1>::witness();

    // The law of the fudge: widths add, so nothing ever sharpens.
    let (sn, sd, tn, td) = left.plus(&right);
    // width of the sum, as fractions
    let width_sum_numerator = tn * sd - sn * td;
    let width_sum_denominator = td * sd;
    let (wn, wd) = left.width();
    let (vn, vd) = right.width();
    let width_parts_numerator = wn * vd + vn * wd;
    let width_parts_denominator = wd * vd;
    assert_eq!(
        width_sum_numerator * width_parts_denominator,
        width_parts_numerator * width_sum_denominator,
        "the widths did not add"
    );

    let _ = WidthsAdd::<1, 100, 1, 100>::witness();
    assert_eq!(WidthsAdd::<1, 100, 1, 100>::total(), (1, 50));
    assert_eq!(WidthsAdd::<1, 3, 2, 3>::total(), (1, 1));

    // A bracket that already spans the answer cannot sharpen it, and a claim that
    // falls outside it is refused outright.
    let wide = Bracket::<1413, 100, 1414, 100>::new();
    assert_eq!(wide.width(), (1, 100));
    assert!(wide.contains(14135, 1000), "the midpoint is inside");
    assert!(
        wide.contains(1414, 100),
        "the high end is inside: brackets are closed"
    );
    assert!(
        !wide.contains(141401, 10000),
        "a point above the bracket is refused"
    );
    assert!(
        !wide.contains(141299, 10000),
        "a point below the bracket is refused"
    );
}
