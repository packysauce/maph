//! The beano tower's depth is its number's bit length.
//!
//! `number!(n)` is a **type**: one constructor per bit, least significant bit outermost.
//! `Shape::BITS` counts the constructors. `bit_length(n)` counts the bits by shifting.
//! They are two computations of one function, which is this crate's preferred kind of check.
//!
//! The `-> bool` form states the **step** of the induction. The tower's own recursion is the
//! induction. The literals close it, because `number!` takes a token and never a value.

// The claims are read by the tests `#[maph]` writes, so a plain build sees them as unused.
#![allow(dead_code)]

use maph::binary::{Shape, Twice, Zero, bit_length, bits, number};
use maph_macros::maph;

/// Appending a bit to a binary numeral adds exactly one digit.
///
/// `2n + 1` appends a one and `2n` appends a zero. The zero case needs the premise:
/// `bit_length(0)` is zero, and doubling zero does not make a digit.
#[maph(fault("a shift doubles the length", a_shift_doubles_the_length))]
pub fn appending_a_bit_adds_one(n: usize) -> bool {
    bit_length(2 * n + 1) == bit_length(n) + 1 && (n == 0 || bit_length(2 * n) == bit_length(n) + 1)
}

/// The plausible slip: `2n` doubles the value, so it must double the length. At zero it does not.
///
/// The fault dies only at `n = 0`, so the cases must include zero. A uniform draw from
/// `usize` almost never lands there, and a survivor at zero is the honest result.
fn a_shift_doubles_the_length(n: usize) -> bool {
    bit_length(2 * n + 1) == bit_length(n) + 1 && bit_length(2 * n) == bit_length(n) + 1
}

/// The induction, closed at the literals this build spells.
///
/// `bits` walks the constructors; `bit_length` shifts the value. Neither reads the other.
#[maph]
fn every_literal_tower_has_its_bit_length() {
    assert!(bits::<number!(0)>() == bit_length(0));
    assert!(bits::<number!(1)>() == bit_length(1));
    assert!(bits::<number!(2)>() == bit_length(2));
    assert!(bits::<number!(3)>() == bit_length(3));
    assert!(bits::<number!(4)>() == bit_length(4));
    assert!(bits::<number!(5)>() == bit_length(5));
    assert!(bits::<number!(6)>() == bit_length(6));
    assert!(bits::<number!(7)>() == bit_length(7));
    assert!(bits::<number!(8)>() == bit_length(8));
    assert!(bits::<number!(15)>() == bit_length(15));
    assert!(bits::<number!(16)>() == bit_length(16));
    assert!(bits::<number!(255)>() == bit_length(255));
}

/// The premise, made visible: a leading zero bit is a legal tower and not a canonical numeral.
///
/// `Twice<Zero>` has one constructor and counts zero, so the identity is false there.
/// It is about the normal form — the tower `number!` writes, whose innermost constructor is
/// `TwicePlusOne`.
#[maph]
fn a_leading_zero_bit_is_not_a_canonical_numeral() {
    assert!(<Twice<Zero> as Shape>::BITS == 1);
    assert!(<Twice<Zero> as Shape>::COUNT == 0);
    assert!(<Twice<Zero> as Shape>::BITS != bit_length(<Twice<Zero> as Shape>::COUNT));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_statement_holds_and_the_fault_dies() {
        // index zero is the statement, the rest are the damaged siblings
        let sound = AppendingABitAddsOne::VARIANTS[0].1;
        let fault = AppendingABitAddsOne::VARIANTS[1].1;
        assert_eq!(AppendingABitAddsOne::VARIANTS.len(), 2);

        let mut n = 0usize;
        while n <= 512 {
            assert!(sound(n), "the statement failed at {n}");
            n += 1;
        }

        // the fault is true everywhere except zero, which is why zero is a case
        assert!(!fault(0), "the fault survived its only counterexample");
        assert!(fault(1) && fault(2) && fault(255));
    }
}

// An example target is a binary, so it needs a `main`. Running it reports what the build already ran:
// every `#[maph]` body above is a `const`, so a binary that exists is a proof that compiled.
fn main() {
    println!("the tower's depth is its number's bit length\n");
    println!(
        "  number!(255)   depth {}   bit_length 255 = {}",
        bits::<number!(255)>(),
        bit_length(255)
    );
    println!(
        "  number!(8)     depth {}    bit_length 8   = {}",
        bits::<number!(8)>(),
        bit_length(8)
    );
    println!("\n  this built, so the worst-case `Twice<Zero>` was evaluated too:");
    println!(
        "  Twice<Zero>    depth {}   bit_length 0   = {}",
        <Twice<Zero> as Shape>::BITS,
        bit_length(<Twice<Zero> as Shape>::COUNT)
    );
}
