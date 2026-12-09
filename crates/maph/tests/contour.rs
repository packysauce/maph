//! The contour integral: a winding number is a count, and the polygon is not the curve.

use maph::contour::{
    Complex, ROOT_SETS, ReversalFlipsTheSign, every_step_smaller_than_the_value,
    every_step_under_a_half_turn, refinement_changes_nothing, refining_never_loses_a_zero,
    roots_inside, the_cosine_law_gives_the_step_rule, the_half_turn_test_certifies_the_count,
    the_half_turn_test_is_also_necessary, the_step_tests_accept_the_same_walks, winding_image,
    winding_image_reversed, winding_of,
};

const REVERSES: ReversalFlipsTheSign = ReversalFlipsTheSign::witness();

/// The vertices a square from the origin to eight needs at its finest step: `4 * 8 + 1`.
///
/// The count is a type parameter now, so a walk that does not fit is a build error instead of a silently shorter
/// loop -- which is what `CAPACITY = 48` used to hide.
const FINE: usize = 33;

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = REVERSES;
}

#[test]
fn the_winding_number_equals_the_root_count_at_full_resolution() {
    for roots in ROOT_SETS {
        let inside = roots_inside(roots, 8) as i64;
        // step one and no coarser: the table now holds crowded sets, and step two walks past their crossings
        assert_eq!(
            winding_image::<FINE>(roots, 8, 1),
            inside,
            "roots {roots:?}"
        );
    }
}

/// The argument principle's mechanism, checked from outside the claim: the product's winding is the sum of its
/// factors', and a factor winds once or not at all.
#[test]
fn turns_add_and_a_factor_winds_once() {
    for roots in ROOT_SETS {
        let whole = winding_image::<FINE>(roots, 8, 1);
        let mut sum = 0i64;
        for root in roots {
            let alone = winding_image::<FINE>(&[*root], 8, 1);
            assert!(
                alone == 0 || alone == 1,
                "a single factor wound {alone} times"
            );
            sum += alone;
        }
        assert_eq!(whole, sum, "the turns did not add for {roots:?}");
    }
}

/// The resolution a contour needs scales with the degree, and this is the evidence: the same coarse polygon that
/// loses crossings for a degree-five product is still exact for every single factor.
#[test]
fn coarsening_loses_the_product_and_keeps_the_factor() {
    let mut products_lost = 0usize;
    let mut factors_lost = 0usize;
    for roots in ROOT_SETS {
        if winding_image::<FINE>(roots, 8, 2) != winding_image::<FINE>(roots, 8, 1) {
            products_lost += 1;
        }
        for root in roots {
            if winding_image::<FINE>(&[*root], 8, 2) != winding_image::<FINE>(&[*root], 8, 1) {
                factors_lost += 1;
            }
        }
    }
    assert!(
        products_lost > 0,
        "no product was lost, so this test is not comparing anything"
    );
    assert_eq!(
        factors_lost, 0,
        "a single factor was lost to the coarse polygon"
    );
}

/// The coarse walk is one-sided, and the shortfall is real -- the two halves of the verdict, checked as the verdict
/// checks them but from the outside.
#[test]
fn refinement_finds_crossings_and_never_invents_one() {
    assert!(refining_never_loses_a_zero(8), "the one-sided claim failed");
    assert!(
        !refinement_changes_nothing(8),
        "the strong claim survived the crowded sets, so the fault is toothless"
    );
    let mut undercounted = 0usize;
    for roots in ROOT_SETS {
        let coarse = winding_image::<FINE>(roots, 8, 2);
        let fine = winding_image::<FINE>(roots, 8, 1);
        assert!(coarse <= fine, "coarse {coarse} exceeded fine {fine}");
        if coarse < fine {
            undercounted += 1;
        }
    }
    assert!(
        undercounted >= 3,
        "only {undercounted} sets were undercounted, so the family lost its crowded cases"
    );
}

#[test]
fn reversing_the_curve_flips_the_winding() {
    for roots in ROOT_SETS {
        let forward = winding_image::<FINE>(roots, 8, 2);
        assert_eq!(winding_image_reversed::<FINE>(roots, 8, 2), -forward);
    }
}

#[test]
fn zero_is_never_on_the_image_curve() {
    // the winding number is only defined when the image misses the origin
    for roots in ROOT_SETS {
        for size in [8i64] {
            for step in [1i64, 2, 4] {
                let image = maph::contour::image_of::<FINE>(roots, size, step);
                for point in image.vertices().iter().take(image.live()) {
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
    assert_eq!(winding_image::<FINE>(roots, 8, 2), 2);
    assert_eq!(
        winding_image::<FINE>(roots, 8, 4),
        0,
        "the coarse polygon was fine after all, so this lesson belongs elsewhere"
    );
}

#[test]
fn the_two_winding_implementations_agree_on_every_polygon() {
    // `Image::winding` walks a type-level array and `winding_of` walks a slice: two pieces of code for one count, so
    // they have to be made to disagree before they are trusted
    for roots in ROOT_SETS {
        for step in [1i64, 2, 4] {
            let image = maph::contour::image_of::<FINE>(roots, 8, step);
            let as_slice = winding_of(
                &image
                    .vertices()
                    .iter()
                    .take(image.live())
                    .copied()
                    .collect::<Vec<_>>(),
            );
            assert_eq!(
                as_slice,
                image.winding(),
                "step {step} with roots {roots:?}"
            );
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
    let mut padded = [Complex::new(0, 0); 5];
    for (index, point) in away.iter().enumerate() {
        padded[index] = *point;
    }
    assert_eq!(winding_of(&away), winding_of(&padded));
}

/// The nest, checked from outside: cosine law ⊂ half turn ⊂ agreement, each strictly.
///
/// Every walk the strict test accepts, the half-turn test accepts; every walk the half-turn test accepts, the count
/// agrees with. And each inclusion is proper, which is the part that makes the three claims three and not one: the
/// strict test refuses walks the weaker one allows, and the weaker one allows walks that are right for no reason
/// anybody has established.
#[test]
fn the_three_tests_nest_strictly() {
    let mut strict = 0usize;
    let mut lenient = 0usize;
    let mut agreeing = 0usize;
    for roots in ROOT_SETS {
        let inside = roots_inside(roots, 8) as i64;
        for step in [1i64, 2, 3, 4] {
            let small = every_step_smaller_than_the_value::<FINE>(roots, 8, step);
            let half = every_step_under_a_half_turn::<FINE>(roots, 8, step);
            let right = winding_image::<FINE>(roots, 8, step) == inside;
            if small {
                strict += 1;
                assert!(
                    half,
                    "the cosine-law test accepted a walk the half turn refuses"
                );
            }
            if half {
                lenient += 1;
                assert!(right, "a certified walk was wrong at step {step}");
            }
            if right {
                agreeing += 1;
            }
        }
    }
    assert!(strict > 0, "the strong test accepted nothing");
    assert!(
        lenient > strict,
        "the half-turn test is no weaker than the cosine law"
    );
    assert!(
        agreeing > lenient,
        "agreement is no commoner than certification"
    );
    // and the verdicts agree with the walk-level checks
    assert!(the_cosine_law_gives_the_step_rule());
    assert!(!the_step_tests_accept_the_same_walks());
}

/// The contour's skirt, checked from outside the claim: growth in room never certifies a crowded set, and the count
/// stays right throughout.
///
/// This is the same shape as `sphere::the_skirt_is_short_by_the_levels_of_the_levels` -- a shortfall that grows
/// faster than the room you can buy -- with the room measured in vertices instead of levels.
#[test]
fn no_amount_of_room_certifies_a_crowded_set() {
    let mut certified_nowhere = 0usize;
    for roots in &ROOT_SETS[5..] {
        for size in [8i64, 12, 16, 20, 24] {
            let image = maph::contour::Polygon::<97>::of(size, 1).image_of(roots);
            assert!(
                !image.every_step_under_a_half_turn(),
                "a crowded set certified at size {size}"
            );
            assert_eq!(
                image.winding(),
                roots_inside(roots, size) as i64,
                "the count moved at size {size}"
            );
            certified_nowhere += 1;
        }
    }
    assert!(certified_nowhere >= 15, "the sizes were not walked");
    // the comfortable sets are certified at the smallest square, so this is about crowding
    assert!(
        maph::contour::Polygon::<33>::of(8, 1)
            .image_of(ROOT_SETS[0])
            .every_step_under_a_half_turn()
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

/// The certificate and the answer, and the gap between them.
///
/// `every_step_under_a_half_turn` is **sufficient**: no walk it certifies is ever wrong. It is not necessary, and the
/// crowded sets are where that shows -- their count comes out right at every resolution this square can express and
/// no resolution certifies them. A count that merely matches is not evidence; a certificate is.
#[test]
fn the_half_turn_certificate_implies_the_count_and_is_not_its_converse() {
    let mut certified = 0usize;
    let mut agreeing = 0usize;
    let mut right_but_uncertified = 0usize;
    for roots in ROOT_SETS {
        let inside = roots_inside(roots, 8) as i64;
        for step in [1i64, 2, 4] {
            let ok = every_step_under_a_half_turn::<FINE>(roots, 8, step);
            let agrees = winding_image::<FINE>(roots, 8, step) == inside;
            if ok {
                certified += 1;
                assert!(agrees, "a certified walk was wrong at step {step}");
            }
            if agrees {
                agreeing += 1;
                if !ok {
                    right_but_uncertified += 1;
                }
            }
        }
    }
    assert!(
        certified > 0,
        "nothing was certified, so sufficiency is vacuous"
    );
    assert!(
        right_but_uncertified > 0,
        "every agreeing walk was certified, so the converse was never tried"
    );
    assert!(agreeing > certified, "the two counts are the same number");
    // and the verdict says the same thing, from inside the claim
    assert!(the_half_turn_test_certifies_the_count());
    assert!(!the_half_turn_test_is_also_necessary());
}
