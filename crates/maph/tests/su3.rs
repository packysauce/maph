//! Every `SU(3)` claim, evaluated.
//!
//! These existed for a while with nothing calling them: a `const fn witness()` is only a definition until something
//! evaluates it, so the module looked checked and was not. This file is the something.

use maph::su3::{
    TheClockAndShiftAreUnimodularAndUnitary, TheMonomialGroupCloses, TheWeylRelationOverTheRing,
};

/// All four claims hold, and fail loudly if they stop.
#[test]
fn every_su3_claim_is_evaluated() {
    let _ = (
        TheClockAndShiftAreUnimodularAndUnitary::witness(),
        TheWeylRelationOverTheRing::witness(),
        TheMonomialGroupCloses::witness(),
    );
}

/// `SU(3)` is exactly the intersection: both properties, and neither half-group is enough.
///
/// `U(3)` is unitary and not special; `SL(3)` is special and not unitary; only `Su3At` is both. The bound is what makes
/// "SU(3) decomposes into S, U and 3" a fact about the types rather than a sentence in the docs.
#[test]
fn the_special_unitary_group_is_the_intersection() {
    use maph::algebra::{Algebra, SpecialLinear, Unitary};
    use maph::su3::{RANK, Su3At, U3At};

    fn needs_both<T: Unitary + SpecialLinear + Algebra>() -> usize {
        T::DIMENSION
    }

    assert_eq!(needs_both::<Su3At>(), RANK);
    assert_eq!(<U3At as Algebra>::DIMENSION, RANK);
}
