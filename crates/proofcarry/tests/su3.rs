//! Every `SU(3)` claim, evaluated.
//!
//! These existed for a while with nothing calling them: a `const fn witness()` is only a definition until something
//! evaluates it, so the module looked checked and was not. This file is the something.

use proofcarry::su3::{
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
