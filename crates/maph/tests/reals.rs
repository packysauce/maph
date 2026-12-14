//! The reals, taken from outside the crate: a bracket always sharpens, and never becomes a value.

use maph::gauss::ATurnSquaredModulusIsOne;
use maph::interval::{
    ABracketCanBeNarrowed, ACellAndItsBracketAgreeOnTheMidpoint, ACellHalvesByAppendingABit,
    ATurnFallsInOneCellAtMost, Bracket, Cell, NoBracketEverBecomesAPoint, cell_holding_a_boundary,
    dyadic_cells_are_laminar, halving_below_every_bound, halving_outruns_the_turns, laminar,
    midpoint_of, narrowing_halves_every_bracket, the_two_representations_agree, two_to,
    width_is_less,
};

const NARROWED: ABracketCanBeNarrowed<1413, 100, 1414, 100> =
    ABracketCanBeNarrowed::<1413, 100, 1414, 100>::witness();
const NEVER_A_POINT: NoBracketEverBecomesAPoint<1, 1000, 2, 1000> =
    NoBracketEverBecomesAPoint::<1, 1000, 2, 1000>::witness();
// the dyadic grid: depth is the denominator, cell number is the numerator, halving appends a bit
const CELL: ACellHalvesByAppendingABit<3, 2> = ACellHalvesByAppendingABit::<3, 2>::witness();
// the bridge: the bracket's midpoint and the cell's shared boundary are the same point
const BRIDGE: ACellAndItsBracketAgreeOnTheMidpoint<3, 2> =
    ACellAndItsBracketAgreeOnTheMidpoint::<3, 2>::witness();
// the circle: a turn boundary lands in one cell at most, and on a seam when it is already dyadic
const TURN: ATurnFallsInOneCellAtMost<3, 4> = ATurnFallsInOneCellAtMost::<3, 4>::witness();
// the modulus, in the ring: zeta^k * conj(zeta^k) = 1, an integer
const MODULUS: ATurnSquaredModulusIsOne<5> = ATurnSquaredModulusIsOne::<5>::witness();

#[test]
fn a_bracket_can_be_narrowed() {
    let _ = NARROWED;
    let around = Bracket::<1413, 100, 1414, 100>::new();
    // the midpoint is a fraction, exactly: 14.135 as 2827/200
    assert_eq!(around.midpoint(), (2827, 200));
    assert!(around.contains(2827, 200));
    // and it really is between the ends
    assert!(!around.contains(142, 10));
    // halves of [1, 2] are [1, 3/2] and [3/2, 2]
    assert_eq!(Bracket::<1, 1, 2, 1>::new().lower_half(), (1, 1, 3, 2));
    assert_eq!(Bracket::<1, 1, 2, 1>::new().upper_half(), (3, 2, 2, 1));
}

#[test]
fn each_half_is_narrower_than_the_whole() {
    let _ = NARROWED;
    // [1, 2] is one wide; each half is a half wide
    let (wn, wd) = (1usize, 1usize);
    assert!(width_is_less(1, 1, 3, 2, wn, wd));
    assert!(width_is_less(3, 2, 2, 1, wn, wd));
    // and the whole is not narrower than itself
    assert!(!width_is_less(1, 1, 2, 1, wn, wd));
}

#[test]
fn no_bracket_ever_becomes_a_point() {
    let _ = NEVER_A_POINT;
    // a thousandth, halved forty times, still has width
    for n in 0..=40 {
        assert_ne!(
            NoBracketEverBecomesAPoint::<1, 1000, 2, 1000>::width_after(n).0,
            0
        );
    }
    // the numerator never changes; the denominator doubles
    assert_eq!(
        NoBracketEverBecomesAPoint::<1, 1000, 2, 1000>::width_after(10),
        (1, 1000 * 1024)
    );
    // and it does fall below every bound asked of it
    assert!(halving_below_every_bound(1, 1000, 999));
    // and a bound beyond forty halvings is not reachable, which is why the window is stated
    assert!(!halving_below_every_bound(1, 1, 1_000_000_000_000_000));
}

#[test]
fn the_sweeps_hold() {
    assert!(narrowing_halves_every_bracket(8));
    assert_eq!(two_to(0), 1);
    assert_eq!(two_to(10), 1024);
    assert_eq!(two_to(40), 1024 * 1024 * 1024 * 1024);
}

#[test]
fn a_cell_halves_by_appending_a_bit() {
    let _ = CELL;
    // the cell [3/4, 1] at depth two
    let last = Cell::<3, 2>::new();
    assert_eq!(last.low(), (3, 4));
    assert_eq!(last.high(), (4, 4)); // unreduced: the depth is the denominator
    assert_eq!(last.width(), (1, 4));
    // halving is (N, D) -> (2N, D+1) and (2N+1, D+1)
    assert_eq!(last.lower_cell(), (6, 3));
    assert_eq!(last.upper_cell(), (7, 3));
    // the halves meet exactly, and both are inside the parent
    assert_eq!(Cell::<6, 3>::new().high(), Cell::<7, 3>::new().low());
    assert!(last.contains(6, 8));
    assert!(last.contains(7, 8));
    assert!(!last.contains(1, 2));
    // depth is the count: depth three names eight cells
    assert_eq!(two_to(3), 8);
}

#[test]
fn the_dyadic_grid_is_a_tree() {
    let _ = CELL;
    // [0, 1/2] and [0, 1/4] are nested
    assert!(laminar(0, 1, 0, 2));
    // [0, 1/2] and [1/2, 1] touch but do not overlap
    assert!(laminar(0, 1, 1, 1));
    // and the whole grid up to depth six is laminar
    assert!(dyadic_cells_are_laminar(6));
}

#[test]
fn a_cell_and_its_bracket_agree_on_the_midpoint() {
    let _ = BRIDGE;
    // the cell [3/4, 1] halves at 7/8, by either route
    assert_eq!(
        ACellAndItsBracketAgreeOnTheMidpoint::<3, 2>::from_the_bracket(),
        (7, 8)
    );
    assert_eq!(
        ACellAndItsBracketAgreeOnTheMidpoint::<3, 2>::from_the_cell(),
        (7, 8)
    );
    // and the bracket's own midpoint on the same ends agrees too
    assert_eq!(midpoint_of(3, 4, 4, 4), (7, 8));
    // the whole dyadic grid up to depth six, both routes
    assert!(the_two_representations_agree(6));
    // the two children meet exactly at that point
    assert_eq!(Cell::<6, 3>::new().high(), Cell::<7, 3>::new().low());
}

#[test]
fn a_turn_falls_in_one_cell_at_most() {
    let _ = TURN;
    // thirds at depth four: 1/3 lands inside a cell, 1/2 is on a seam at this depth? no — 1/3 is not dyadic
    assert_eq!(cell_holding_a_boundary(3, 4, 1), Some(5));
    assert!(ATurnFallsInOneCellAtMost::<3, 4>::where_it_lands(1).is_some());
    // and a dyadic boundary falls on an edge, so no interior holds it
    assert!(ATurnFallsInOneCellAtMost::<4, 2>::is_on_the_grid(1));
    assert_eq!(ATurnFallsInOneCellAtMost::<4, 2>::where_it_lands(1), None);
    // the origin is always a seam
    assert_eq!(ATurnFallsInOneCellAtMost::<3, 4>::where_it_lands(0), None);
    // and the whole window of turns and depths agrees
    assert!(halving_outruns_the_turns(12, 8));
}

#[test]
fn a_turn_has_squared_modulus_one_in_the_ring() {
    let _ = MODULUS;
    // every fifth root has squared modulus one, as a whole number
    for k in 0..5 {
        assert_eq!(
            ATurnSquaredModulusIsOne::<5>::squared_modulus_at(k),
            Some(1)
        );
    }
    // the conjugate is the inverse
    assert_eq!(ATurnSquaredModulusIsOne::<5>::reflected_exponent(1), 4);
    assert_eq!(ATurnSquaredModulusIsOne::<5>::reflected_exponent(2), 3);
    // and the fourth roots are the Gaussian units, the case the crate already had
    let _ = ATurnSquaredModulusIsOne::<4>::witness();
    assert_eq!(
        ATurnSquaredModulusIsOne::<4>::squared_modulus_at(1),
        Some(1)
    );
    assert_eq!(ATurnSquaredModulusIsOne::<4>::reflected_exponent(1), 3);
}
