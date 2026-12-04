//! Where the zero-free region can be refused, and where it cannot.

use std::panic::{AssertUnwindSafe, catch_unwind};

use proofcarry::binary::bit_length;
use proofcarry::region::{PositiveAt, ZeroFree};

fn refuses(body: impl FnOnce()) -> bool {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let answer = catch_unwind(AssertUnwindSafe(body)).is_err();
    std::panic::set_hook(previous);
    answer
}

#[test]
fn the_region_generator_is_a_gate_not_a_verification() {
    // a margin small enough for the height is accepted
    assert!(!refuses(|| {
        ZeroFree::<1, 200, 1_000_000>::witness();
    }));
    // a tighter margin needs a correspondingly bigger height: 1/50 holds at 256
    // and fails once the height's bit length outgrows the margin
    assert!(!refuses(|| {
        ZeroFree::<1, 50, 256>::witness();
    }));
    assert!(refuses(|| {
        ZeroFree::<1, 50, 1024>::witness();
    }));
    // a margin of a tenth is far too generous anywhere real
    assert!(refuses(|| {
        ZeroFree::<1, 10, 1_000_000>::witness();
    }));
    // and GRH's half is not reachable by this argument at any height
    assert!(refuses(|| {
        ZeroFree::<1, 2, 1_000_000_000>::witness();
    }));
    // a margin that leaves nothing, or more than everything, is refused first
    assert!(refuses(|| {
        ZeroFree::<1, 1, 1_000_000>::witness();
    }));
    assert!(refuses(|| {
        ZeroFree::<2, 1, 1_000_000>::witness();
    }));
}

#[test]
fn the_constraint_tightens_as_the_height_falls() {
    // for a fixed margin, only heights past a threshold are allowed
    // For a fixed margin, only heights whose bit length fits are allowed — so the
    // region gets *narrower* as the height grows, which is the whole shape of the
    // classical statement.
    // The margin is fixed and the *height* is what runs out of room: 5 * margin *
    // bit_length(t) <= 1 means bit_length(t) <= 10, so 1023 is inside and 1024 is not.
    let margin = (1usize, 50usize);
    let mut last_allowed = 2;
    while 5 * margin.0 * bit_length(last_allowed) <= margin.1 {
        last_allowed += 1;
    }
    assert_eq!(last_allowed, 1024, "the threshold moved");
    assert!(!refuses(|| {
        ZeroFree::<1, 50, 256>::witness();
    }));
    assert!(refuses(|| {
        ZeroFree::<1, 50, 1024>::witness();
    }));
    assert!(!refuses(|| {
        ZeroFree::<1, 200, 1_000_000>::witness();
    }));

    // the boundary sits below one, and above zero
    let (numerator, denominator) = ZeroFree::<1, 200, 1_000_000>::boundary();
    assert_eq!((numerator, denominator), (199, 200));
    assert!(numerator < denominator);
}

#[test]
fn the_polynomial_is_a_square_so_it_never_changes_sign() {
    // strictly positive at every cosine but one
    for cosine in [0i64, 1, 2, -2, -3, 5, -10] {
        let value = match cosine {
            0 => PositiveAt::<0>::value(),
            1 => PositiveAt::<1>::value(),
            2 => PositiveAt::<2>::value(),
            -2 => PositiveAt::<-2>::value(),
            -3 => PositiveAt::<-3>::value(),
            5 => PositiveAt::<5>::value(),
            _ => PositiveAt::<-10>::value(),
        };
        assert!(value > 0, "not positive at cosine {cosine}");
        // and it is exactly twice a square
        let square = 2 * (cosine + 1) * (cosine + 1);
        assert_eq!(value, square, "the square form broke at {cosine}");
    }

    // the one place it vanishes is the half turn
    assert_eq!(PositiveAt::<-1>::value(), 0);
    assert!(refuses(|| {
        PositiveAt::<-1>::witness();
    }));
    let _ = PositiveAt::<0>::witness();
    let _ = PositiveAt::<-2>::witness();
}

#[test]
fn bit_length_is_the_logarithm_the_bound_needs() {
    assert_eq!(bit_length(1), 1);
    assert_eq!(bit_length(2), 2);
    assert_eq!(bit_length(1_000_000), 20);
    // it is monotone, which is all a bound needs
    let mut previous = 0;
    for n in 1..5_000usize {
        let bits = bit_length(n);
        assert!(bits >= previous, "bit length fell at {n}");
        previous = bits;
    }
}

#[test]
fn regions_can_be_made_rather_than_guessed() {
    use proofcarry::region::margin_at;

    // the generator produces exactly the margin the constraint allows
    for height in [2usize, 3, 7, 100, 255, 1000, 1_000_000, 1_000_000_000] {
        let (numerator, denominator) = margin_at(height);
        assert!(
            numerator < denominator,
            "the margin leaves nothing at {height}"
        );
        assert_eq!(
            5 * numerator * bit_length(height),
            denominator,
            "the generator is not tight at {height}"
        );
    }

    // and it shrinks as the height grows, which is the shape of the statement
    let small = margin_at(100);
    let large = margin_at(1_000_000_000);
    assert!(
        small.0 * large.1 > large.0 * small.1,
        "the margin did not shrink: {small:?} vs {large:?}"
    );

    // the margins it hands back are accepted by the gate
    assert!(!refuses(|| {
        ZeroFree::<1, 50, 256>::witness();
    }));
    assert!(!refuses(|| {
        ZeroFree::<1, 100, 1_000_000>::witness();
    }));
}
