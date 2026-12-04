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
    assert!(refused.is_err(), "the builder refuses what the arithmetic refuses");
}

#[test]
fn the_bracket_comes_back_out() {
    let claim = BracketClearsHorn::<2, 1, 3, 1413, 100, 1414, 100>::witness();
    let back: AroundFirst = claim.bracket();
    assert!(back.contains(14135, 1000));
}
