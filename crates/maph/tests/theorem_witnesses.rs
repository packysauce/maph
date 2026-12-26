//! The theorems' witnesses, invoked: the const ones proved at compile time
//! (the binary's existence is the proof), the runtime one executed here.

#[test]
fn the_theorem_witnesses_hand_over() {
    let _ = maph::search::theorems::TheClassCensusFollowsFamilies::witness();
    let _ = maph::search::theorems::TheRydbergLinesAreSquares::witness();
    let _ = maph::search::theorems::TheGrowthRatiosHold::witness();
}
