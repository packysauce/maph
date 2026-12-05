//! The theorem at runtime, over a domain the compiler cannot afford.

use proofcarry::sylvester::{
    TheGapIsTheProductLessTheSum, TheUnpayableCountIsHalfTheProduct, first_disagreement,
    pairs_below,
};

/// The compile-time claim covers every coprime pair to twelve; this covers every pair to forty, at runtime.
///
/// The same two functions, the same two formulas, and the only difference is the bound -- which is the whole point of
/// expressing the bound as data: **a proof is a prefix of a fuzz run**, and the prefix is whatever the compiler can pay
/// for.
#[test]
fn the_sweep_agrees_far_past_what_the_build_can_pay() {
    assert_eq!(
        TheGapIsTheProductLessTheSum::pairs_checked(),
        pairs_below(12),
        "the compile-time and runtime pair counts disagree, so one of them is counting the wrong thing"
    );
    assert_eq!(
        first_disagreement(40),
        None,
        "a coprime pair under forty broke Sylvester's formula"
    );
    // and the two claims are still doing their work at compile time
    let _ = (
        TheGapIsTheProductLessTheSum::witness(),
        TheUnpayableCountIsHalfTheProduct::witness(),
    );
}
