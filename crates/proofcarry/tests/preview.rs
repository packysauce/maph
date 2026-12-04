//! A node previews itself, and the preview must keep what the shape is.

use proofcarry::preview::{
    APreviewKeepsWhatTheShapeNeeds, HUE, MAGNITUDE, ORDER, OnlyTheRecursiveShapeHasNoPicture,
    Preview, STRUCTURE, Shape, admissible, admissible_count, preview_for,
};

const KEEPS: APreviewKeepsWhatTheShapeNeeds = APreviewKeepsWhatTheShapeNeeds::witness();
const DRAWS: OnlyTheRecursiveShapeHasNoPicture = OnlyTheRecursiveShapeHasNoPicture::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (KEEPS, DRAWS);
}

#[test]
fn a_complex_node_may_be_polar_or_coloured_but_not_a_swatch() {
    // both keep the magnitude and the hue
    assert!(admissible(Shape::Pair, Preview::Polar));
    assert!(admissible(Shape::Pair, Preview::Wheel));
    // a swatch keeps the hue alone, so it loses the magnitude
    assert!(!admissible(Shape::Pair, Preview::Swatch));
    assert_eq!(Preview::Swatch.preserves(), HUE);
    assert_eq!(Preview::Polar.preserves(), MAGNITUDE | HUE);
}

#[test]
fn a_plane_needs_its_order_as_well() {
    assert!(admissible(Shape::Grid, Preview::Wheel));
    assert!(admissible(Shape::Grid, Preview::Texture));
    assert!(!admissible(Shape::Grid, Preview::Polar));
    assert_eq!(Shape::Grid.needs(), ORDER | MAGNITUDE | HUE);
}

#[test]
fn the_choice_comes_from_the_shape_alone() {
    // the same shape gives the same answer every time, because nothing else is an input
    for shape in Shape::ALL {
        let first = preview_for(shape);
        let second = preview_for(shape);
        assert_eq!(first, second);
        // and the answer is admissible whenever there is one
        if let Some(preview) = first {
            assert!(admissible(shape, preview));
        }
    }
    // a texture and a wheel keep the same information, so that choice is taste
    assert_eq!(Preview::Texture.preserves(), Preview::Wheel.preserves());
}

#[test]
fn a_recursive_node_has_one_honest_preview_and_it_has_no_picture() {
    // structure is all it needs, and only the graph keeps structure
    assert_eq!(Shape::Recursive.needs(), STRUCTURE);
    assert_eq!(admissible_count(Shape::Recursive), 1);
    assert_eq!(preview_for(Shape::Recursive), Some(Preview::Graph));
    // the graph is the one preview a renderer cannot draw
    assert!(!Preview::Graph.renderable());
    // so the three linear shapes draw and the recursive one does not
    assert!(OnlyTheRecursiveShapeHasNoPicture::drawable(Shape::Scalar));
    assert!(OnlyTheRecursiveShapeHasNoPicture::drawable(Shape::Pair));
    assert!(OnlyTheRecursiveShapeHasNoPicture::drawable(Shape::Grid));
    assert!(!OnlyTheRecursiveShapeHasNoPicture::drawable(
        Shape::Recursive
    ));
}
