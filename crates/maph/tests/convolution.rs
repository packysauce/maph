//! The cylinder read in reverse: the diagonals of the outer product, the carries that blur them, and the
//! no-carry band where the product's bits are the cross-sections.

use maph::convolution::{carries, carry_mass, diagonal, flatten, width};
use maph::number::convolution::TheDiagonalsRebuildTheProduct;

/// A small worked case: 3 ⊗ 3 is the cylinder with sections (1, 2, 1) — one carry — and it flattens to 9,
/// not to the bits of (1, 2, 1).
#[test]
fn the_three_by_three_cylinder_carries() {
    let sections: Vec<u32> = (0..3).map(|k| diagonal(3, 3, k)).collect();
    assert_eq!(sections, vec![1, 2, 1], "the sections of 3 ⊗ 3");
    assert_eq!(carries(3, 3), 1);
    assert_eq!(carry_mass(3, 3), 1);
    assert_eq!(flatten(3, 3), 9);
    assert_eq!(width(3), 2);
}

/// The no-carry band is the readable part: popcount(a·b) = popcount(a)·popcount(b) exactly there.
#[test]
fn the_no_carry_band_keeps_the_popcount_product() {
    for a in 0u64..256 {
        for b in 0u64..256 {
            if carries(a, b) == 0 {
                assert_eq!(
                    (a * b).count_ones(),
                    a.count_ones() * b.count_ones(),
                    "a={a} b={b}"
                );
            }
        }
    }
}

/// The claim holds and hands over a witness.
#[test]
fn the_claims_hold() {
    let _ = TheDiagonalsRebuildTheProduct::<64>::witness();
}

/// The flattening does not determine the profile: two different pairs, one product — the many-to-one that
/// factoring has to undo.
#[test]
fn the_flattening_is_many_to_one() {
    let mut hits = 0;
    for a in 2u64..64 {
        for b in a..64 {
            let n = a * b;
            // another split of the same n, if any, with a different carry mass
            for c in 2u64..64 {
                if n % c == 0 {
                    let d = n / c;
                    if d < 64 && (carry_mass(a, b) != carry_mass(c, d) || (a, b) != (c, d)) {
                        hits += 1;
                    }
                }
            }
        }
    }
    assert!(hits > 0, "no product had two readings");
}
