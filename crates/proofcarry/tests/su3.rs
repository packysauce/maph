//! Every `SU(3)` claim, evaluated.
//!
//! These existed for a while with nothing calling them: a `const fn witness()` is only a definition until something
//! evaluates it, so the module looked checked and was not. This file is the something.

use proofcarry::su3::{
    TheClockAndShiftAreUnimodularAndUnitary, TheClockAndShiftMatricesAreInSU3,
    TheMonomialGroupCloses, TheNumbersComeFromN, TheWeylRelationHasAPhaseOfOrderThree,
    TheWeylRelationOverTheRing,
};

/// All four claims hold, and fail loudly if they stop.
#[test]
fn every_su3_claim_is_evaluated() {
    let _ = (
        // the ring: U and S computed over Z[w] on real matrices, and the Weyl relation as two products
        TheClockAndShiftAreUnimodularAndUnitary::witness(),
        TheWeylRelationOverTheRing::witness(),
        // the compressed model: 27 elements, closed, all in SU(3)
        TheClockAndShiftMatricesAreInSU3::witness(),
        TheWeylRelationHasAPhaseOfOrderThree::witness(),
        TheMonomialGroupCloses::witness(),
        TheNumbersComeFromN::witness(),
    );
}
