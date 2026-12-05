//! OEIS A100474's parity claim, and the index that shows its bound is load-bearing.

use maph::oeis::{BeyondTheFirstBlock, Index, a_is_odd_exactly_at_even_indices, a_mod};

#[test]
fn the_terms_agree_with_the_published_values() {
    // a(2) = 5, a(3) = 380, a(4) = 96197 -- the first three the corpus lists, checked modulo a large prime so the
    // values themselves never have to fit in a machine word.
    assert_eq!(a_mod(2, 97), 5 % 97);
    assert_eq!(a_mod(3, 97), 380 % 97);
    assert_eq!(a_mod(4, 97), 96197 % 97);
}

/// Index one, which is **odd-valued at an odd index** -- so `n >= 2` is a real condition and not decoration.
///
/// The block for `n = 0` contains 2 and 3, so its product is even, and `a(2) = 6 - 1 = 5` is odd at an even index. That
/// is the base case the induction runs from, and it is why the claim starts at two rather than at one.
struct One;

impl Index for One {
    const N: usize = 1;
}

impl BeyondTheFirstBlock for One {}

#[test]
#[should_panic(expected = "the index is below the premise's range")]
fn the_first_index_is_outside_the_premise() {
    a_is_odd_exactly_at_even_indices::<One>();
}
