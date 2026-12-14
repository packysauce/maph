//! The knot of transcendentals, taken from outside the crate: the circle's order, its two distinguished
//! points, and the identity that ties additive to multiplicative.

use maph::exp::{
    TheExponentialReturnsAtWholeTurns, TheReadsComposeLikeTheAngleAdds,
    every_turn_returns_at_whole_turns,
};
use maph::symbol::{
    APointTimesItsReflectionIsTheIdentity, EulerIdentity, ExpTurn, HalfTurn, TheOrderIsTheQuotient,
    TwoTorsion, every_point_and_its_reflection_meet_at_the_identity,
    every_turn_returns_at_its_multiples,
};

const ORDER: TheOrderIsTheQuotient<12, 8> = TheOrderIsTheQuotient::<12, 8>::witness();
const HALF: HalfTurn<10> = HalfTurn::<10>::witness();
const IDENTITY: EulerIdentity = EulerIdentity::witness();
// the magnitude squared: a point times its reflection is one, and squaring does not move it
const MAGNITUDE: APointTimesItsReflectionIsTheIdentity<4, 1> =
    APointTimesItsReflectionIsTheIdentity::<4, 1>::witness();
// the knot: a whole turn is the identity, a quarter is not, an eighth is not even exact
const WHOLE: TheExponentialReturnsAtWholeTurns<2, 1> =
    TheExponentialReturnsAtWholeTurns::<2, 1>::witness();
// the two readings of the point compose the way the angles add
const READS: TheReadsComposeLikeTheAngleAdds = TheReadsComposeLikeTheAngleAdds::witness();
const QUARTER: TheExponentialReturnsAtWholeTurns<1, 4> =
    TheExponentialReturnsAtWholeTurns::<1, 4>::witness();
const EIGHTH_UNREADABLE: TheExponentialReturnsAtWholeTurns<1, 8> =
    TheExponentialReturnsAtWholeTurns::<1, 8>::witness();

#[test]
fn the_order_is_the_quotient() {
    let _ = ORDER;
    // two thirds of a turn comes back after three steps, and not before
    assert_eq!(TheOrderIsTheQuotient::<12, 8>::order(), 3);
    assert!(!TheOrderIsTheQuotient::<12, 8>::returns_after(1));
    assert!(!TheOrderIsTheQuotient::<12, 8>::returns_after(2));
    assert!(TheOrderIsTheQuotient::<12, 8>::returns_after(3));
    assert!(TheOrderIsTheQuotient::<12, 8>::returns_after(6));
    // a quarter turn takes four, a sixth takes three, standing still takes one
    assert_eq!(TheOrderIsTheQuotient::<4, 1>::order(), 4);
    assert_eq!(TheOrderIsTheQuotient::<6, 4>::order(), 3);
    assert_eq!(TheOrderIsTheQuotient::<1, 0>::order(), 1);
}

#[test]
fn the_sweep_holds_over_every_turn() {
    assert!(every_turn_returns_at_its_multiples(16));
    assert!(every_turn_returns_at_its_multiples(1));
}

#[test]
fn the_half_turn_is_the_only_order_two_point() {
    let _ = HALF;
    assert_eq!(HalfTurn::<10>::point(), (5, 10));
    // ten steps: standing still and the fifth step, and nothing else
    assert_eq!(TwoTorsion::<10>::order_two(), [0, 5]);
}

#[test]
fn eulers_identity_has_three_spellings() {
    let _ = IDENTITY;
    // half a turn, minus one, and the same point as a turn that closes
    assert_eq!(IDENTITY.turn(), (1, 2));
    assert_eq!(IDENTITY.signed(), (true, 1, 1));
    let _ = ExpTurn::<2, 1>::witness();
    assert_eq!(TheOrderIsTheQuotient::<2, 1>::order(), 2);
}

#[test]
fn the_exponential_returns_at_whole_turns() {
    let _ = (WHOLE, QUARTER, EIGHTH_UNREADABLE);
    // two whole turns is one; a quarter turn is i, not one
    assert_eq!(
        TheExponentialReturnsAtWholeTurns::<2, 1>::reads_one(),
        Some(true)
    );
    assert_eq!(
        TheExponentialReturnsAtWholeTurns::<1, 4>::reads_one(),
        Some(false)
    );
    assert_eq!(
        TheExponentialReturnsAtWholeTurns::<1, 2>::reads_one(),
        Some(false)
    );
    // and an eighth of a turn is a point the crate names and cannot evaluate
    assert_eq!(TheExponentialReturnsAtWholeTurns::<1, 8>::reads_one(), None);
    // a whole turn reduces to standing still, which is where the period lives
    assert_eq!(TheExponentialReturnsAtWholeTurns::<2, 1>::point(), (0, 1));
    assert_eq!(TheExponentialReturnsAtWholeTurns::<1, 1>::point(), (0, 1));
    assert!(every_turn_returns_at_whole_turns(12));
    // and the half turn is minus one, so the period is a whole turn and not a half
    assert_eq!(TheOrderIsTheQuotient::<2, 1>::order(), 2);
}

#[test]
fn a_point_times_its_reflection_is_one() {
    let _ = MAGNITUDE;
    // a quarter turn and three quarters meet at one: the magnitude squared, exactly
    // one, in multiply's spelling: a whole turn is (1, 1) there and (0, 1) in power's
    assert_eq!(
        APointTimesItsReflectionIsTheIdentity::<4, 1>::times_its_reflection(),
        (1, 1)
    );
    // squaring doubles the angle to the half turn, and the magnitude does not move
    assert_eq!(
        APointTimesItsReflectionIsTheIdentity::<4, 1>::square(),
        (1, 2)
    );
    assert_eq!(
        APointTimesItsReflectionIsTheIdentity::<4, 1>::square_times_its_reflection(),
        (1, 1)
    );
    // the half turn is its own reflection, so its magnitude squared is itself twice
    assert_eq!(
        APointTimesItsReflectionIsTheIdentity::<2, 1>::times_its_reflection(),
        (1, 1)
    );
    // and every point on every circle up to twelve agrees
    assert!(every_point_and_its_reflection_meet_at_the_identity(12));
}

/// The projections, read from outside: the exponential at a quarter turn has cosine 0 and sine 1.
#[test]
fn the_two_reads_are_the_two_axes() {
    let _ = READS;
    use maph::turn::{CosineAt, SineAt};
    // the quarter turn, whose pair is (0, 1)
    assert_eq!(CosineAt::<1, 4>::exact(), Some(0));
    assert_eq!(SineAt::<1, 4>::exact(), Some(1));
    // no turn at all, whose pair is (1, 0)
    assert_eq!(CosineAt::<0, 4>::exact(), Some(1));
    assert_eq!(SineAt::<0, 4>::exact(), Some(0));
    // and an eighth of a turn has no exact value, which is where the knot stops
    assert_eq!(CosineAt::<1, 8>::exact(), None);
}
