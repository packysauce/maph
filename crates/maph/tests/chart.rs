//! The `Chart` trait: one interleaved word for a site on the torus, two
//! charts over it (square and hex), and the 3-colouring that knows both.

use maph::address::interleaved;
use maph::pipeline::link::Links;
use maph::structure::chart::Chart;
use maph::structure::color_lattice::ColorLinks;
use maph::structure::su2_lattice::Su2Links;
use maph::structure::triangular::{Coil, Triangular};

#[test]
fn the_word_is_one_object_across_every_chart() {
    // the same pair has the same word in the square and the hex chart
    for (x, y) in [(0usize, 0usize), (1, 2), (37, 91), (255, 254)] {
        let w = Triangular::<256>::word(x, y);
        assert_eq!(Coil::<256, 1, 1>::word(x, y), w);
        assert_eq!(Su2Links::<256>::word(x, y), w);
        assert_eq!(ColorLinks::<256>::word(x, y), w);
        assert_eq!(Links::word(x, y), w);
        // the round trip
        assert_eq!(Triangular::<256>::site(w), (x, y));
        assert_eq!(Links::site(w), (x, y));
        // the whole number and the word name the same site
        assert_eq!(
            Triangular::<256>::unat(Triangular::<256>::at(x, y)),
            (x, y),
            "at/unat did not round trip at ({x},{y})"
        );
    }
}

#[test]
fn the_word_is_the_address_module_index() {
    // `address::interleaved(bits, index)` is the cell `index` names, and
    // the word of that cell is `index` itself: one coding, two names.
    // bits = 2, side 4: every cell
    for index in 0..16u64 {
        let cell = interleaved(2, index) as usize;
        let (x, y) = (cell % 4, cell / 4);
        assert_eq!(Triangular::<4>::word(x, y), index, "bits 2, index {index}");
        assert_eq!(
            Triangular::<4>::site(index),
            (x, y),
            "bits 2, index {index}"
        );
    }
    // bits = 8: the 256 torus of the U(1) 2-grid
    for index in (0..65536u64).step_by(97) {
        let cell = interleaved(8, index) as usize;
        let (x, y) = (cell % 256, cell / 256);
        assert_eq!(Links::word(x, y), index, "bits 8, index {index}");
        assert_eq!(Links::site(index), (x, y), "bits 8, index {index}");
    }
}

#[test]
fn the_two_charts_are_the_same_graph() {
    const N: usize = 9;
    // to_square (the relabelling (x, y) -> (x, -y)) takes the six axial
    // neighbours of a site to the six neighbours of the square-chart site
    for x in 0..N {
        for y in 0..N {
            let sq = Triangular::<N>::to_square(x, y);
            let mut hex = Vec::new();
            let mut coil = Vec::new();
            for d in 0..6 {
                let n = Triangular::<N>::neighbour(x, y, d);
                hex.push(Triangular::<N>::to_square(n.0, n.1));
                coil.push(Coil::<N, 1, 1>::neighbour(sq.0, sq.1, d));
            }
            hex.sort();
            coil.sort();
            assert_eq!(hex, coil, "neighbours differ at ({x},{y})");
            // the colourings agree under the relabelling
            assert_eq!(
                Triangular::<N>::colour_at(x, y),
                Coil::<N, 1, 1>::colour_at(sq.0, sq.1)
            );
            // and the square chart's own colouring is the coil's in the
            // square coordinates
            assert_eq!(
                Su2Links::<N>::colour_at(sq.0, sq.1),
                Coil::<N, 1, 1>::colour_at(sq.0, sq.1)
            );
        }
    }
}

#[test]
fn the_colour_holonomy_is_the_side_mod_three() {
    assert!(Triangular::<9>::colour_closes());
    assert!(!Triangular::<8>::colour_closes());
    assert_eq!(Triangular::<8>::twist(), 2);
    assert_eq!(ColorLinks::<8>::twist(), 2);
    assert_eq!(Coil::<8, 1, 1>::twist(), 2);
    assert_eq!(Su2Links::<8>::twist(), 2);
    assert_eq!(Coil::<9, 1, 1>::twist(), 0);
    // the fixed 256 torus of the U(1) 2-grid
    assert_eq!(Links::SIDE, 256);
    assert_eq!(Links::twist(), 1);
    assert!(!Links::colour_closes());
    assert!(!Coil::<9, 0, 0>::colourable());
    assert!(Triangular::<9>::colourable());
    assert!(Su2Links::<9>::colourable());
    assert_eq!(Triangular::<9>::DIRECTIONS, 6);
    assert_eq!(Su2Links::<9>::DIRECTIONS, 4);
    assert_eq!(Links::DIRECTIONS, 4);
    assert_eq!(ColorLinks::<9>::DIRECTIONS, 6);
}

#[test]
fn a_word_step_walks_the_chart() {
    // one step in the word domain is the neighbour's word
    for (x, y) in [(0usize, 0usize), (3, 5)] {
        let w = Triangular::<8>::word(x, y);
        for d in 0..6 {
            let n = Triangular::<8>::neighbour(x, y, d);
            assert_eq!(
                Triangular::<8>::step(w, d),
                Triangular::<8>::word(n.0, n.1),
                "hex step {d} at ({x},{y})"
            );
        }
        let w = Su2Links::<8>::word(x, y);
        for d in 0..4 {
            let n = Su2Links::<8>::neighbour(x, y, d);
            assert_eq!(
                Su2Links::<8>::step(w, d),
                Su2Links::<8>::word(n.0, n.1),
                "square step {d} at ({x},{y})"
            );
        }
    }
    // walking the side in any direction returns to the start word
    for d in 0..6 {
        let mut w = Triangular::<8>::word(2, 3);
        for _ in 0..8 {
            w = Triangular::<8>::step(w, d);
        }
        assert_eq!(w, Triangular::<8>::word(2, 3), "hex side walk dir {d}");
    }
    for d in 0..4 {
        let mut w = Su2Links::<8>::word(5, 1);
        for _ in 0..8 {
            w = Su2Links::<8>::step(w, d);
        }
        assert_eq!(w, Su2Links::<8>::word(5, 1), "square side walk dir {d}");
    }
}
