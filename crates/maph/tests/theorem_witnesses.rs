//! The theorems' witnesses, invoked: the const ones proved at compile time
//! (the binary's existence is the proof), the runtime ones executed here.

#[test]
fn the_theorem_witnesses_hand_over() {
    let _ = maph::search::theorems::TheClassCensusFollowsFamilies::witness();
    let _ = maph::search::theorems::TheRydbergLinesAreSquares::witness();
    let _ = maph::search::theorems::TheGrowthRatiosHold::witness();
    let _ = maph::search::theorems::TheClassCountStartsAtTheReservedPair::witness();
    let _ = maph::search::theorems::TheCharacteristicPolynomialMatchesWhitney::witness();
    let _ = maph::de_bruijn::TheBipartitionBlockHasAtMostFourCounts::witness();
    let _ = maph::search::theorems::TheTierHeightFollowsThePrimeOperators::witness();
}

/// A census-backed witness refuses with a `skipped:` payload when its
/// banked checkpoint is not on this machine — the same skip channel
/// `generated_harness.rs` runs: the skip is reported by name, never a
/// silent pass, and never a red gate on a box that never had the file.
fn census_backed(name: &str, witness: impl FnOnce()) {
    if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(witness)) {
        let msg = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("");
        if msg.starts_with("skipped:") {
            println!("{name}: {msg}");
            return;
        }
        std::panic::resume_unwind(payload);
    }
}

#[test]
fn the_census_backed_witnesses_hand_over() {
    census_backed("TheTowerSpectrumIsAxial", || {
        let _ = maph::search::theorems::TheTowerSpectrumIsAxial::witness();
    });
    census_backed("TheTowerEnergiesLiveInTheRealSubfield", || {
        let _ = maph::search::theorems::TheTowerEnergiesLiveInTheRealSubfield::witness();
    });
    census_backed("TheMarginalSignatureNamesTheOrbit", || {
        let _ = maph::search::theorems::TheMarginalSignatureNamesTheOrbit::witness();
    });
    census_backed("TheOutcomeQuotientCarriesTheClassCensus", || {
        let _ = maph::search::theorems::TheOutcomeQuotientCarriesTheClassCensus::witness();
    });
}

#[test]
fn the_orbit_arithmetic_witnesses_hand_over() {
    let _ = maph::search::theorems::TheFacetStabilisersAreSmooth::witness();
    let _ = maph::search::theorems::TheTemplateStabiliserIsTheLadderBase::witness();
    let _ = maph::search::theorems::TheDualSidesShareTheOrbitArithmetic::witness();
    let _ = maph::search::theorems::TheLegalModesAreSixQminusThree::witness();
    let _ = maph::search::theorems::TheShellCapacityFollowsGauss::witness();
    let _ = maph::search::theorems::TheStabilisersAreSubscenarioGroupOrders::witness();
    let _ = maph::search::theorems::TheModeEnergyNeedsAnIntegerRadius::witness();
}
