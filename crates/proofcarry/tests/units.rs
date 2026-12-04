//! Units: a marker type at the outer layer, and an exponent group for the renderer.

use proofcarry::units::{
    ACCELERATION, AREA, Acceleration, Area, DIMENSIONLESS, Dimensionless, Kilograms, METRE, Metres,
    Multiply as _, Multiply, PER_SECOND, PerSecond, RADIAN, SECOND, Seconds,
    TheDimensionsAreAFreeAbelianGroup, TheRadianIsDimensionless, TheTableAgreesWithTheExponents,
    VELOCITY, Velocity, dim, invert, is_dimensionless, multiply, same, times,
};

const GROUP: TheDimensionsAreAFreeAbelianGroup = TheDimensionsAreAFreeAbelianGroup::witness();
const TABLE: TheTableAgreesWithTheExponents = TheTableAgreesWithTheExponents::witness();
const RADIANS: TheRadianIsDimensionless = TheRadianIsDimensionless::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (GROUP, TABLE, RADIANS);
}

#[test]
fn the_markers_project_to_the_exponents_they_claim() {
    assert!(same(dim::<Metres>(), METRE));
    assert!(same(dim::<Seconds>(), SECOND));
    assert!(same(dim::<PerSecond>(), PER_SECOND));
    assert!(same(dim::<Velocity>(), VELOCITY));
    assert!(same(dim::<Acceleration>(), ACCELERATION));
    assert!(same(dim::<Area>(), AREA));
    assert!(same(dim::<Dimensionless>(), DIMENSIONLESS));
    // and the inverse is the negation of its partner, which is the whole reason it is a separate marker
    assert!(same(dim::<PerSecond>(), invert(dim::<Seconds>())));
}

#[test]
fn a_declared_product_returns_the_unit_the_arithmetic_says() {
    let _: Area = times(Metres, Metres);
    let _: Velocity = times(Metres, PerSecond);
    let _: Velocity = times(PerSecond, Metres);
    let _: Metres = times(Velocity, Seconds);
    let _: Velocity = times(Acceleration, Seconds);
    let _: Acceleration = times(Velocity, PerSecond);
    let _: Dimensionless = times(PerSecond, Seconds);
    // and the pair that is *not* a velocity really is not
    assert!(!same(multiply(dim::<Metres>(), dim::<Seconds>()), VELOCITY));
}

#[test]
fn the_identity_works_on_both_sides_but_has_to_be_declared_per_unit() {
    // enumerated rather than generic on purpose: the declared table gives no free theorems, so
    // `Dimensionless * U = U` is one impl per U and a generic `fn check<U>()` will not compile
    let _: Metres = times(Dimensionless, Metres);
    let _: Metres = times(Metres, Dimensionless);
    let _: Seconds = times(Dimensionless, Seconds);
    let _: Seconds = times(Seconds, Dimensionless);
    let _: PerSecond = times(PerSecond, Dimensionless);
    let _: Velocity = times(Dimensionless, Velocity);
    let _: Velocity = times(Velocity, Dimensionless);
    let _: Acceleration = times(Acceleration, Dimensionless);
    let _: Area = times(Area, Dimensionless);
    // and kilograms has no product beyond the identity, which is the point of a generator
    let _: Kilograms = times(Kilograms, Dimensionless);
}

#[test]
fn kilograms_is_a_generator_with_no_products_at_all() {
    // it is a base dimension that appears in no declared product, so nothing can reach it by multiplication
    assert!(!same(dim::<Kilograms>(), DIMENSIONLESS));
    assert!(!same(dim::<Kilograms>(), METRE));
    assert!(!same(dim::<Kilograms>(), SECOND));
    assert!(same(
        dim::<<Kilograms as Multiply<Dimensionless>>::Output>(),
        dim::<Kilograms>()
    ));
}

#[test]
fn the_radian_is_the_identity_which_is_why_no_arithmetic_catches_it() {
    let _: Metres = times(Metres, RADIAN_ONE);
    assert!(is_dimensionless(RADIAN));
    assert!(same(multiply(RADIAN, VELOCITY), VELOCITY));
}

use proofcarry::units::Radian as RADIAN_ONE;
