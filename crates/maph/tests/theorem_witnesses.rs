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

#[test]
fn the_census_backed_witnesses_hand_over() {
    let _ = maph::search::theorems::TheTowerSpectrumIsAxial::witness();
    let _ = maph::search::theorems::TheTowerEnergiesLiveInTheRealSubfield::witness();
    let _ = maph::search::theorems::TheMarginalSignatureNamesTheOrbit::witness();
    let _ = maph::search::theorems::TheOutcomeQuotientCarriesTheClassCensus::witness();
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
