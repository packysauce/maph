//! Evenness decided by the shape, not by a modulo.
//!
//! This is the route around `Family`'s limit: a claim's fillability can depend
//! on the *structure* of the number even when it cannot depend on the value.

#![allow(clippy::type_complexity)] // the type is the claim: spelling it out is the point
use proofcarry::binary::{Evenness, HasProperty, Oddness, Twice, TwicePlusOne, Zero};
use proofcarry::claims::{Claim, Family, ForAll};

type One = TwicePlusOne<Zero>;
type Two = Twice<One>;
type Three = TwicePlusOne<Two>;
type Four = Twice<Two>;

#[test]
fn the_shape_says_which_property_holds() {
    let _even: HasProperty<Two, Evenness> = HasProperty::<Two, Evenness>::even();
    let _odd: HasProperty<Three, Oddness> = HasProperty::<Three, Oddness>::odd();
    let _four: HasProperty<Four, Evenness> = HasProperty::<Four, Evenness>::even();
    fn is_a_claim<C: Claim>() {}
    is_a_claim::<HasProperty<Four, Evenness>>();
}

/// A family whose claim is decided by the shape of a *type*, not by a value.
struct Shapes;

impl Family for Shapes {
    type At<const K: usize> = HasProperty<Two, Evenness>;
}

#[test]
fn a_family_can_carry_a_shape_claim() {
    let all: ForAll<2, Shapes, (HasProperty<Two, Evenness>, HasProperty<Two, Evenness>)> =
        ForAll::proofs((
            HasProperty::<Two, Evenness>::even(),
            HasProperty::<Two, Evenness>::even(),
        ));
    assert_eq!(all.bound(), 2);
}
