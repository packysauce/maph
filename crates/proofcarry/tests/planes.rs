//! `i`, `j`, `k` are planes: the product is the third one, and the sign is the order.

// A constant assertion is this crate's idiom: the check happens at compile time and the test only names it.
#![allow(clippy::assertions_on_constants)]
use proofcarry::planes::{
    Minus, MinusOne, NoRelabellingFlattensTheSign, Plane, Signed, TheProductChains,
    TheProductIsTheThirdPlane, TheSignIsTheOrder, Xy, Yz, Zx,
};
use proofcarry::quaternion::Quaternion;

const THIRD: TheProductIsTheThirdPlane = TheProductIsTheThirdPlane::witness();
const SIGN: TheSignIsTheOrder = TheSignIsTheOrder::witness();
const CHAIN: TheProductChains = TheProductChains::witness();
const NO_RELABEL: NoRelabellingFlattensTheSign = NoRelabellingFlattensTheSign::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (THIRD, SIGN, CHAIN, NO_RELABEL);
}

#[test]
fn the_units_are_planes_and_the_names_say_which() {
    // i is the yz plane, and the axis it does not move is x
    assert_eq!(Yz::NAME, "yz");
    assert_eq!(Yz::NORMAL, "x");
    assert_eq!(Zx::NAME, "zx");
    assert_eq!(Zx::NORMAL, "y");
    assert_eq!(Xy::NAME, "xy");
    assert_eq!(Xy::NORMAL, "z");

    // and each one is the quaternion the crate already had
    assert!(Yz::UNIT.same_value(&Quaternion::i()));
    assert!(Zx::UNIT.same_value(&Quaternion::j()));
    assert!(Xy::UNIT.same_value(&Quaternion::k()));
}

#[test]
fn the_direction_of_a_product_is_the_xor() {
    assert_eq!(Yz::BITS ^ Zx::BITS, Xy::BITS);
    assert_eq!(Zx::BITS ^ Xy::BITS, Yz::BITS);
    assert_eq!(Xy::BITS ^ Yz::BITS, Zx::BITS);
    // and equality is the case where no plane is left
    assert_eq!(Xy::BITS ^ Xy::BITS, 0);

    // the compiler's own answer for the same rows, read off the output types
    assert!(<Xy as Signed>::BITS == 3);
    assert!(<<Xy as core::ops::Mul<Yz>>::Output as Signed>::UNIT.same_value(&Quaternion::j()));
    assert!(<<Zx as core::ops::Mul<Xy>>::Output as Signed>::UNIT.same_value(&Quaternion::i()));
    assert!(<<Yz as core::ops::Mul<Zx>>::Output as Signed>::UNIT.same_value(&Quaternion::k()));
}

#[test]
fn the_sign_is_the_order_and_the_planes_are_only_one_direction() {
    // i * j = k, but j * i = -k
    assert!(<<Yz as core::ops::Mul<Zx>>::Output as Signed>::UNIT.same_value(&Quaternion::k()));
    assert!(
        <<Zx as core::ops::Mul<Yz>>::Output as Signed>::UNIT
            .same_value(&Quaternion::k().negate_all())
    );

    // and the cycle, all three ways
    assert!(TheSignIsTheOrder::follows(Yz::BITS, Zx::BITS));
    assert!(TheSignIsTheOrder::follows(Zx::BITS, Xy::BITS));
    assert!(TheSignIsTheOrder::follows(Xy::BITS, Yz::BITS));

    // the minus that lands on a plane is a plane's minus, not the line's
    assert!(<MinusOne as Signed>::FLIP.is_from_the_line());
    assert!(<Minus<Xy> as Signed>::FLIP.is_from_a_plane());
}

#[test]
fn one_plane_with_itself_is_the_real_minus_one() {
    assert!(
        Quaternion::k()
            .mul(&Quaternion::k())
            .same_value(&<MinusOne as Signed>::UNIT)
    );
    assert_eq!(<MinusOne as Signed>::BITS, 0);
    // three of them, one per plane
    assert!(<MinusOne as Signed>::UNIT.same_value(&Quaternion::i().mul(&Quaternion::i())));
    assert!(<MinusOne as Signed>::UNIT.same_value(&Quaternion::j().mul(&Quaternion::j())));
}

#[test]
fn chains_keep_their_sign() {
    // i * k = -j, then times i, then times i, which is j again
    type Step1 = <Yz as core::ops::Mul<Xy>>::Output;
    type Step2 = <Step1 as core::ops::Mul<Yz>>::Output;
    type Step3 = <Step2 as core::ops::Mul<Yz>>::Output;
    let algebra = Yz::UNIT.mul(&Xy::UNIT).mul(&Yz::UNIT).mul(&Yz::UNIT);
    assert!(<Step3 as Signed>::UNIT.same_value(&algebra));
    assert!(<Step3 as Signed>::BITS == Zx::BITS);
    assert!(!<Step3 as Signed>::FLIP.is_negative());
}

#[test]
fn the_sweep_of_labellings_finds_none() {
    // sixteen candidates, all rejected
    let mut bits = 0usize;
    let mut accepted = 0usize;
    while bits < 16 {
        let f = [
            0,
            (bits & 1) as u8,
            ((bits >> 1) & 1) as u8,
            ((bits >> 2) & 1) as u8,
        ];
        if NoRelabellingFlattensTheSign::reproduces(f, ((bits >> 3) & 1) as u8) {
            accepted += 1;
        }
        bits += 1;
    }
    assert_eq!(accepted, 0);

    // and the six signs really are split three and three
    let negatives = NoRelabellingFlattensTheSign::PAIRS
        .iter()
        .filter(|(a, b)| NoRelabellingFlattensTheSign::is_negative(*a, *b))
        .count();
    assert_eq!(negatives, 3);
}
