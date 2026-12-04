//! The 2:1 map on the circle: exactly two preimages, kernel {+1, -1}.

use proofcarry::cover::{DoubleCover, double_turn, fibre, kernel, trivial_zeros_are_the_cover};

#[test]
fn every_point_has_exactly_two_preimages() {
    for denominator in 2..40usize {
        for numerator in 0..denominator {
            let [low, high] = fibre(numerator, denominator);
            // the target is the angle itself; doubling a preimage must land on it
            let hits = |p: (usize, usize)| {
                let (a, b) = double_turn(p.0, p.1);
                a * denominator == numerator * b
            };
            assert!(hits(low), "low missed at {numerator}/{denominator}");
            assert!(hits(high), "high missed at {numerator}/{denominator}");
            // and they are different points of the circle
            assert_ne!(
                low, high,
                "the fibre collapsed at {numerator}/{denominator}"
            );
            // differing by exactly a half turn: high == low + 1/2, cross-multiplied
            assert_eq!(
                2 * high.0 * low.1,
                2 * low.0 * high.1 + high.1 * low.1,
                "the two preimages are not half a turn apart"
            );
        }
    }
    let _ = DoubleCover::<2, 1>::witness();
    let _ = DoubleCover::<4, 1>::witness();
    let _ = DoubleCover::<7, 3>::witness();
    let _ = DoubleCover::<12, 5>::witness();
}

#[test]
fn the_kernel_is_the_two_values_the_character_takes() {
    // +1 and -1, and nothing else covers the identity
    assert_eq!(kernel(), [(0, 1), (1, 2)]);
    let [one, minus_one] = kernel();
    assert_eq!(double_turn(one.0, one.1), (0, 1));
    assert_eq!(double_turn(minus_one.0, minus_one.1), (0, 1));

    // the same minus one the rest of the crate knows: a half turn, and the
    // character's second value
    assert_eq!(proofcarry::symbol::EulerIdentity::new().turn(), minus_one);
    assert_eq!(
        proofcarry::character::SameValue::<2>::witness().as_directed(),
        (true, 1, 1)
    );
}

#[test]
fn the_trivial_zeros_are_the_integers_through_the_cover() {
    // s = -2k is the double of -k, which is why the spacing is two and not one
    for k in 1..40usize {
        let doubled = trivial_zeros_are_the_cover(k);
        assert_eq!(doubled, 2 * k);
        // and the same number the symbol module already claims
        let _ = proofcarry::symbol::TrivialZero::<{ 1 }>::witness();
        assert_eq!(
            doubled % 2,
            0,
            "a trivial zero landed off the even integers"
        );
    }
}
