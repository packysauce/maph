//! The contour integral: a winding number is a count, and the polygon is not the curve.

use proofcarry::contour::{
    Complex, ROOT_SETS, RefinementChangesNothing, ReversalFlipsTheSign,
    TheWindingNumberCountsTheZeros, roots_inside, winding_image, winding_image_reversed,
    winding_of,
};

const COUNTS: TheWindingNumberCountsTheZeros = TheWindingNumberCountsTheZeros::witness();
const REFINES: RefinementChangesNothing = RefinementChangesNothing::witness();
const REVERSES: ReversalFlipsTheSign = ReversalFlipsTheSign::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (COUNTS, REFINES, REVERSES);
}

#[test]
fn the_winding_number_equals_the_root_count_at_every_resolution() {
    for roots in ROOT_SETS {
        let inside = roots_inside(roots, 8) as i64;
        // steps one and two follow the curve; step four cuts across it, which is the next test
        for step in [1i64, 2] {
            assert_eq!(
                winding_image(roots, 8, step),
                inside,
                "step {step} with roots {roots:?}"
            );
        }
    }
}

#[test]
fn reversing_the_curve_flips_the_winding() {
    for roots in ROOT_SETS {
        let forward = winding_image(roots, 8, 2);
        assert_eq!(winding_image_reversed(roots, 8, 2), -forward);
    }
}

#[test]
fn zero_is_never_on_the_image_curve() {
    // the winding number is only defined when the image misses the origin
    for roots in ROOT_SETS {
        for size in [8i64] {
            for step in [1i64, 2, 4] {
                let (image, live) = proofcarry::contour::image_of(roots, size, step);
                for point in image.iter().take(live) {
                    assert!(
                        !(point.re == 0 && point.im == 0),
                        "the image hit the origin at step {step}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_polygon_too_coarse_to_follow_the_curve_loses_the_count() {
    // a chord between two points of the image is not the image: at four corners a side, the chord cuts
    // across the curve and the winding number drops to zero while two roots are still inside
    let roots = ROOT_SETS[1];
    assert_eq!(roots_inside(roots, 8), 2);
    assert_eq!(winding_image(roots, 8, 2), 2);
    assert_eq!(
        winding_image(roots, 8, 4),
        0,
        "the coarse polygon was fine after all, so this lesson belongs elsewhere"
    );
}

#[test]
fn the_two_winding_implementations_agree_on_every_polygon() {
    // `winding_upto` walks a fixed array and `winding_of` walks a slice: two pieces of code for one count, so
    // they have to be made to disagree before they are trusted
    for roots in ROOT_SETS {
        for step in [1i64, 2, 4] {
            let (image, live) = proofcarry::contour::image_of(roots, 8, step);
            let as_slice = winding_of(&image.iter().take(live).copied().collect::<Vec<_>>());
            let as_array = proofcarry::contour::winding_upto(&image, live);
            assert_eq!(as_slice, as_array, "step {step} with roots {roots:?}");
        }
    }
    // and on a hand-built polygon, where the origin is not enclosed
    let away = [
        Complex::new(3, 3),
        Complex::new(1, 3),
        Complex::new(1, 1),
        Complex::new(3, 1),
        Complex::new(3, 3),
    ];
    let mut padded = [Complex::new(0, 0); proofcarry::contour::CAPACITY];
    for (index, point) in away.iter().enumerate() {
        padded[index] = *point;
    }
    assert_eq!(
        winding_of(&away),
        proofcarry::contour::winding_upto(&padded, away.len())
    );
}

#[test]
fn a_walk_that_does_not_enclose_the_origin_does_not_wind() {
    let away = [
        Complex::new(3, 3),
        Complex::new(1, 3),
        Complex::new(1, 1),
        Complex::new(3, 1),
        Complex::new(3, 3),
    ];
    assert_eq!(winding_of(&away), 0);
}

#[test]
fn a_double_lap_winds_twice() {
    let once = [
        Complex::new(1, 1),
        Complex::new(-1, 1),
        Complex::new(-1, -1),
        Complex::new(1, -1),
        Complex::new(1, 1),
    ];
    let twice: Vec<Complex> = once.iter().chain(once.iter().skip(1)).copied().collect();
    assert_eq!(winding_of(&once), 1);
    assert_eq!(winding_of(&twice), 2);
}
