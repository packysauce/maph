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
///
/// `a_character_value_is_a_root_of_unity` is a `#[maph] fn`, so the build already ran it as `const _: () = name();`
/// — the test is the second evaluation. The other two are `struct` claims whose arithmetic is not `const`
/// (`euler_product` walks a convolution), so `cargo test` is the only place they run.
#[test]
fn the_lseries_claims_hold() {
    maph::lseries::a_character_value_is_a_root_of_unity();
    let _ = (
        maph::lseries::TheEulerProductIsTheDirichletSeries::witness(),
        maph::lseries::TheLocalFactorIsAGeometricSeries::witness(),
    );
}

/// The two-coin theorem at its own setting.
#[test]
fn the_two_coin_gap_holds() {
    let _ = maph::coins::FrobeniusNumber::witness();
}

/// The gamma table: the factorial rule is discharged, and the half-integer one has its citation.
#[test]
fn the_gamma_rules_hold() {
    let _ = maph::symbol::GammaAtWhole::<0>::witness();
    let _ = maph::gamma_half::GammaAtHalf::witness();
}
