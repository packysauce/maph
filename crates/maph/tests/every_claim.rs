//! Claims that nothing used to call.
//!
//! A `const fn witness()` is a definition until something evaluates it. The registry counts *registrations*, so a
//! claim whose check is wrong -- or which panics unconditionally -- looks exactly like a working one. Sixteen claims
//! had no caller at all when this file was written, eleven of them added the same evening they were checked; this is
//! the file that calls them.

/// The turn claims: the quarter table and its two symmetries.
#[test]
fn the_turn_claims_hold() {
    let _ = maph::turn::AQuarterTurnSwapsTheCoordinates::witness();
}

/// The L-series: the product is the series, and the character lands in the roots of unity.
#[test]
fn the_lseries_claims_hold() {
    let _ = (
        maph::lseries::TheEulerProductIsTheDirichletSeries::witness(),
        maph::lseries::ACharacterValueIsARootOfUnity::witness(),
        maph::lseries::TheLocalFactorIsAGeometricSeries::witness(),
    );
}

/// The two-coin theorem at its own setting.
#[test]
fn the_two_coin_gap_holds() {
    let _ = maph::coins::FrobeniusNumber::witness();
}

/// The zeta node: its rules name claims that exist, and its series converges only past one.
#[test]
fn the_zeta_node_holds() {
    let _ = maph::zeta::TheSquaresStayUnderTwo::witness();
    let _ = maph::zeta::TheRulesNameClaims::witness();
}

/// The gamma table: the factorial rule is discharged, and the half-integer one has its citation.
#[test]
fn the_gamma_rules_hold() {
    let _ = maph::symbol::GammaAtWhole::<0>::witness();
    let _ = maph::symbol::GammaAtHalf::witness();
}
