//! The theorem at runtime, over a domain the compiler cannot afford.

use maph::sylvester::{
    TheGapIsTheProductLessTheSum, coprime, first_disagreement, pairs_below, payable,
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
    let _ = TheGapIsTheProductLessTheSum::witness();
}

/// The search ceiling is justified over the runtime sweep's own domain: a payable amount stays payable one product
/// later, so an unpayable amount above `a * b` has an unpayable one below it and the largest gap is inside the window.
///
/// This is the runtime counterpart of `a_payable_amount_is_payable_one_product_later`, which the build runs to twelve;
/// without it, `first_disagreement(40)` would be trusting the theorem it is checking.
#[test]
fn the_search_ceiling_holds_past_what_the_build_can_pay() {
    for a in 2..=40usize {
        for b in (a + 1)..=40usize {
            if !coprime(a, b) {
                continue;
            }
            let step = a * b;
            for n in 0..step {
                if payable(a, b, n) {
                    assert!(
                        payable(a, b, n + step),
                        "a payable amount stopped being payable one product later at a = {a}, b = {b}, n = {n}"
                    );
                }
            }
        }
    }
}
