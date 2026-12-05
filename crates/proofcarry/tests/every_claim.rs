//! Claims that nothing used to call.
//!
//! A `const fn witness()` is a definition until something evaluates it. The registry counts *registrations*, so a
//! claim whose check is wrong -- or which panics unconditionally -- looks exactly like a working one. Sixteen claims
//! had no caller at all when this file was written, eleven of them added the same evening they were checked; this is
//! the file that calls them.

/// The turn claims: the quarter table and its two symmetries.
#[test]
fn the_turn_claims_hold() {
    let _ = (
        proofcarry::turn::TheQuarterTurnsAreExact::witness(),
        proofcarry::turn::TheHalfTurnIsAReflection::witness(),
        proofcarry::turn::AQuarterTurnSwapsTheCoordinates::witness(),
    );
}

/// The symbol claims: the roots are distinct and the sine vanishes where it should.
#[test]
fn the_symbol_claims_hold() {
    let _ = (
        proofcarry::symbol::TheNthRootsAreDistinct::witness(),
        proofcarry::symbol::TheSineVanishesAtWholeTurns::witness(),
    );
}

/// The L-series: the product is the series, and the character lands in the roots of unity.
#[test]
fn the_lseries_claims_hold() {
    let _ = (
        proofcarry::lseries::TheEulerProductIsTheDirichletSeries::witness(),
        proofcarry::lseries::ACharacterValueIsARootOfUnity::witness(),
        proofcarry::lseries::TheLocalFactorIsAGeometricSeries::witness(),
        proofcarry::lseries::TheRootNumberIsARootOfUnity::witness(),
        proofcarry::lseries::TheRootNumberOfAnOddCharacterIsAQuarterTurn::witness(),
    );
}

/// Sylvester's edge cases: one coin pays everything, and a common factor never stops leaving gaps.
#[test]
fn the_edges_of_the_two_coin_theorem() {
    let _ = proofcarry::sylvester::TheEdgesOfTheTheorem::witness();
}

/// The two-coin theorem at its own setting.
#[test]
fn the_two_coin_gap_holds() {
    let _ = proofcarry::coins::FrobeniusNumber::witness();
}

/// The zeta node: its rules name claims that exist, and its series converges only past one.
#[test]
fn the_zeta_node_holds() {
    let _ = proofcarry::zeta::TheSquaresStayUnderTwo::witness();
    let _ = proofcarry::zeta::TheRulesNameClaims::witness();
}

/// The gamma table: the factorial rule is discharged, and the half-integer one has its citation.
#[test]
fn the_gamma_rules_hold() {
    let _ = proofcarry::symbol::GammaAtWhole::<0>::witness();
    let _ = proofcarry::symbol::GammaAtHalf::witness();
}
