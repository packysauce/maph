//! The address claims, evaluated.

use maph::address::{
    ACellIsOneRunOfAddresses, ARunOfAddressesStaysInASmallBox, BITS_CEILING,
    TheAddressIsAnUltrametricNotAMetric, TheInterleavedOrderJumpsTheWholeSide,
    TheUnitStepOrderOnlyEverStepsOne, apart, bit_is_a_run, cell_run, interleaved, side_of,
    unit_step, visit_order, worst_span, worst_step,
};

// all four at const time, so the sweeps run in the compiler rather than in the test binary
const JUMPS: TheInterleavedOrderJumpsTheWholeSide = TheInterleavedOrderJumpsTheWholeSide::witness();
const STEPS: TheUnitStepOrderOnlyEverStepsOne = TheUnitStepOrderOnlyEverStepsOne::witness();
const RUNS: ARunOfAddressesStaysInASmallBox = ARunOfAddressesStaysInASmallBox::witness();
const TREE: TheAddressIsAnUltrametricNotAMetric = TheAddressIsAnUltrametricNotAMetric::witness();
// the pruning theorem: a cell is one run, so skipping a subtree is skipping an interval
const CELL_RUNS: ACellIsOneRunOfAddresses = ACellIsOneRunOfAddresses::witness();

#[test]
fn every_address_claim_is_evaluated() {
    let _ = (JUMPS, STEPS, RUNS, TREE, CELL_RUNS);
}

/// The two orders, on the same grid, measured the same way.
#[test]
fn the_two_orders_differ_in_exactly_one_way() {
    for bits in 2..=BITS_CEILING {
        // the interleaved order's worst step is the whole side; the unit-step order's is always one
        assert_eq!(worst_step(bits, false), side_of(bits) - 1);
        assert_eq!(worst_step(bits, true), 1);
    }
    // on a 4x4 grid the addresses 7 and 8 are corners apart: (3, 1) then (0, 2), a step of three
    let order = visit_order(2, false);
    assert_eq!(interleaved(2, 7), 1 * 4 + 3);
    assert_eq!(interleaved(2, 8), 2 * 4 + 0);
    assert_eq!(apart(2, order[7], order[8]), 3);
    // the same two cells in the unit-step order are neighbours in address, which is the whole point
    assert_eq!(unit_step(2, 7) % 4, 1);
}

/// A run of addresses: the interleaved order needs the whole grid, the unit-step order a box of side 5.
#[test]
fn a_run_of_eight_addresses() {
    let bits = BITS_CEILING;
    assert_eq!(worst_span(bits, true, 8), 5);
    assert_eq!(worst_span(bits, false, 8), side_of(bits) - 1);
}

/// The pruning theorem, on the numbers a quadtree would use.
#[test]
fn a_cell_is_one_run_of_addresses() {
    let _ = CELL_RUNS;
    let bits = BITS_CEILING; // side 16, 256 addresses
    // the four quadrants are four runs of 64
    for cell in 0..4 {
        assert_eq!(cell_run(bits, 1, cell), (cell as usize * 64, 64));
    }
    // sixteen cells of sixteen addresses, then the finest level where a cell is a single address
    assert_eq!(cell_run(bits, 2, 0), (0, 16));
    assert_eq!(cell_run(bits, 2, 15), (240, 16));
    assert_eq!(cell_run(bits, 4, 0), (0, 1));
    assert_eq!(cell_run(bits, 4, 255), (255, 1));
    // and one label bit: only the top one is a run
    assert!(bit_is_a_run(bits, 2 * bits - 1));
    for bit in 0..2 * bits - 1 {
        assert!(!bit_is_a_run(bits, bit), "bit {bit} formed a run");
    }
}
