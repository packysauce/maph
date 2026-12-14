//! Curves and crossings, taken from outside the crate.

use maph::geometry::curve::{
    A_SQUARE_HOPF_LINK, A_SQUARE_REVERSED, A_SQUARE_TWICE, AnUnlinkedPairCountsNothing, Curve,
    TheSquareHopfLinkIsCountedOnce, TheWindingIsCountedOnARay, View, crossings, misser, piercer,
    square, winding,
};

const LINKED: TheSquareHopfLinkIsCountedOnce = TheSquareHopfLinkIsCountedOnce::witness();
const UNLINKED: AnUnlinkedPairCountsNothing = AnUnlinkedPairCountsNothing::witness();

#[test]
fn the_square_hopf_link_counts_one() {
    let _ = LINKED;
    // an oblique view: axis-aligned ones put both curves in a plane and every depth ties
    let view = View::<3>::new([3, 1, 2], [1, -2, 5], [2, 3, -1]);
    let count = crossings(&view, &square(), &piercer());
    assert_eq!(count.degenerate, 0);
    // the sign is the view's handedness; the magnitude is the link's
    let magnitude = count.linking_number().unwrap().abs();
    assert_eq!(magnitude, 1);
    assert!(count.count >= 2 && count.count % 2 == 0);
}

#[test]
fn what_each_view_shows() {
    // the count varies with the view; the linking number does not. This prints the evidence.
    for (at, view) in TheSquareHopfLinkIsCountedOnce::views().iter().enumerate() {
        let linked = crossings(view, &square(), &piercer());
        let control = crossings(view, &square(), &misser());
        println!(
            "view {}: linked {:?} lk {:?} | control {:?} lk {:?}",
            at,
            (linked.count, linked.signed, linked.degenerate),
            linked.linking_number(),
            (control.count, control.signed, control.degenerate),
            control.linking_number()
        );
    }
}

#[test]
fn a_control_pair_counts_nothing() {
    let _ = UNLINKED;
    for view in TheSquareHopfLinkIsCountedOnce::views() {
        let count = crossings(&view, &square(), &misser());
        assert_eq!(count.degenerate, 0);
        assert_eq!(count.linking_number(), Some(0));
    }
}

#[test]
fn the_linking_number_survives_a_change_of_view() {
    // four views, and the same magnitude every time
    for view in TheSquareHopfLinkIsCountedOnce::views() {
        assert!(view.is_generic());
        let count = crossings(&view, &square(), &piercer());
        assert_eq!(count.degenerate, 0);
        assert!(count.count >= 2 && count.count % 2 == 0);
        let linking = count.linking_number().unwrap();
        // ±1 in every view: the sign is the view's handedness, the magnitude is the link's
        assert_eq!(linking.abs(), 1);
    }
}

#[test]
fn a_degenerate_view_is_refused_rather_than_guessed() {
    // two axes that are the same covector are not independent
    let flat = View::<3>::new([1, 0, 0], [1, 0, 0], [0, 0, 1]);
    assert!(!flat.is_generic());
    // and a view whose depth axis is parallel to a picture axis is not a view either
    let skew = View::<3>::new([1, 0, 0], [0, 1, 0], [1, 0, 0]);
    assert!(!skew.is_generic());
    // the honest one is
    assert!(View::<3>::new([1, 0, 0], [0, 1, 0], [0, 0, 1]).is_generic());
}

#[test]
fn the_winding_is_a_crossing_count() {
    let _ = TheWindingIsCountedOnARay::witness();
    let round = TheWindingIsCountedOnARay::square();
    assert_eq!(winding([0, 0], &round), 1);
    assert_eq!(winding([0, 0], &Curve::<2>::new(&A_SQUARE_REVERSED)), -1);
    assert_eq!(winding([0, 0], &Curve::<2>::new(&A_SQUARE_TWICE)), 2);
    assert_eq!(winding([3, 0], &round), 0);
    // a point just inside a corner is enclosed; one just outside is not
    assert_eq!(winding([1, 1], &round), 0); // on the vertex: no edge straddles cleanly
    assert_eq!(winding([2, 2], &round), 0);
}

#[test]
fn a_curve_closes_on_its_first_point() {
    let curve = Curve::<3>::new(&A_SQUARE_HOPF_LINK);
    assert_eq!(curve.vertex_count(), 4);
    assert_eq!(curve.segments(), 4);
    // the last segment runs from the last point back to the first
    assert_eq!(curve.segment(3), ([2, -2, 0], [2, 2, 0]));
    assert_eq!(curve.vertex(0), [2, 2, 0]);
}

#[test]
fn the_same_curve_counted_against_itself_is_degenerate_everywhere() {
    // every vertex of one curve lands on a vertex of the other, which is exactly the case the refusal is
    // for: a curve does not cross itself in a picture, it coincides with itself
    let view = View::<3>::new([1, 0, 0], [0, 1, 0], [0, 0, 1]);
    let count = crossings(&view, &square(), &square());
    assert_eq!(count.count, 0);
    assert!(count.degenerate > 0);
    assert_eq!(count.linking_number(), None);
}
