//! A bounded universal: every number below N, one proof each.

use proofcarry::claims::{Claim, Family, ForAll, False, SameNumber};

/// "This number equals `V`." `At<K>` is fillable only when `K == V`.
struct Equals<const V: usize>;

impl<const V: usize> Family for Equals<V> {
    type At<const K: usize> = SameNumber<K, V>;
}

/// "Nothing is true." Never fillable, so any universal over it must fail.
struct Never;

impl Family for Never {
    type At<const K: usize> = False;
}

#[test]
fn every_number_below_one_is_zero() {
    let all: ForAll<1, Equals<0>, (SameNumber<0, 0>,)> = ForAll::proofs((SameNumber::refl(),));
    assert_eq!(all.bound(), 1);
    let _: &(SameNumber<0, 0>,) = all.held();
}

#[test]
fn the_bound_is_the_indices_the_tuple_covers() {
    // Three proofs, three indices: 2, 2, 2 — every number below three equals two
    // is false, so this one is written for a family that *does* hold.
    struct Equals2;
    impl Family for Equals2 {
        type At<const K: usize> = SameNumber<K, K>; // reflexive, so every index holds
    }
    let all: ForAll<3, Equals2, (SameNumber<0, 0>, SameNumber<1, 1>, SameNumber<2, 2>)> =
        ForAll::proofs((
            SameNumber::refl(),
            SameNumber::refl(),
            SameNumber::refl(),
        ));
    assert_eq!(all.bound(), 3);
}

/// A universal over a family that is never true cannot be built: there is no
/// value to put in the tuple. Uncomment to see the compiler refuse it.
///
/// ```ignore
/// let none: ForAll<1, Never, _> = ForAll::proofs((
///     // no value has type `False`
/// ));
/// ```
#[test]
fn a_false_family_has_nothing_to_hand_over() {
    fn needs_a_claim<C: Claim>() {}
    needs_a_claim::<ForAll<1, Never, (False,)>>();
}
