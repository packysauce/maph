//! Accumulator width: how many bits a dot product of `k` products needs.
//!
//! A signed `B`-bit and a signed `C`-bit factor multiply to at most `2^(B + C - 1)` in magnitude, because the
//! extreme is the most negative value squared, not the most positive squared. For `int8` that is
//! `(-128) * (-128) = 16384`, one bit above `2^14`, and summing `k` of them needs `ceil(log2(k))` more.
//!
//! This is the arithmetic a quantised matmul rests on and that a hardware description does not check. A 32-bit
//! accumulator is exact up to 131,071 terms and wraps silently from 131,072; the toolchain will not tell you
//! which side of that line a layer sits on.

use maph_macros::maph;

/// The largest magnitude an `int8 * int8` product reaches: `(-128) * (-128)`.
pub const LARGEST_INT8_PRODUCT: u64 = 128 * 128;

/// The smallest signed width that holds a `terms`-term `int8` dot product.
///
/// The beano on the extreme: the answer is the smallest `b` with `2^(b - 1) > terms * 16384`. An unsigned
/// bit-length plus one, which is the sign bit, and no slack in it -- one bit fewer wraps.
pub const fn signed_bits_for(terms: u32) -> u32 {
    let magnitude = terms as u64 * LARGEST_INT8_PRODUCT;
    64 - magnitude.leading_zeros() + 1
}

/// The claim that **the dot width is the smallest that holds, not a bound with slack**.
///
/// At every case, one bit fewer would not hold the extreme sum. That is what makes this the beano rather than a
/// guess: the width is a consequence of `2^(b - 1) > terms * 16384` and not a table someone padded.
#[maph(subject = crate::subject::Numbers)]
fn the_dot_width_is_the_smallest_that_holds() {
    let cases = [1u32, 2, 3, 4, 7, 64, 4096, 65_536, 131_071];
    let mut index = 0usize;
    while index < cases.len() {
        let terms = cases[index];
        let bits = signed_bits_for(terms);
        let magnitude = terms as u64 * LARGEST_INT8_PRODUCT;
        assert!(
            magnitude < 1u64 << (bits - 1),
            "the width did not hold the sum"
        );
        assert!(
            magnitude >= 1u64 << (bits - 2),
            "the width had slack: one bit fewer would have held"
        );
        index += 1;
    }
}

/// The claim that **a 32-bit accumulator holds 131,071 `int8` products and not 131,072**.
///
/// `131_071 * 16384 = 2^31 - 16384` fits; `131_072 * 16384 = 2^31` does not, because a signed 32-bit field tops
/// out at `2^31 - 1`. Deeper than that and the accumulator must widen or the sum must be split.
#[maph(subject = crate::subject::Numbers)]
fn a_thirty_two_bit_accumulator_holds_this_many_int8_products() {
    assert!(LARGEST_INT8_PRODUCT == 16_384);
    assert!(
        signed_bits_for(131_071) == 32,
        "the last 32-bit term did not fit"
    );
    assert!(
        signed_bits_for(131_072) == 33,
        "the first 33-bit term fit in 32"
    );
    // the two widths a transformer's layers actually ask for
    assert!(
        signed_bits_for(4) == 18,
        "a four-lane dot is not an 18-bit sum"
    );
    assert!(
        signed_bits_for(4096) == 28,
        "a 4096-term dot is not a 28-bit sum"
    );
}
