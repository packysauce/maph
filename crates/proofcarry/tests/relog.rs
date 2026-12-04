//! Re log: a size, not an argument, and the split that keeps two tools apart.

use proofcarry::relog::{
    AUnitCarriesNoSize, Complex, FACTORS, TheModulusForgetsThePhase,
    TheRealPartOfALogIsTheLogOfAModulus, is_a_unit, product_modulus, rotated_modulus,
    sum_of_moduli,
};

const MULTIPLICATIVE: TheRealPartOfALogIsTheLogOfAModulus =
    TheRealPartOfALogIsTheLogOfAModulus::witness();
const NO_SIZE: AUnitCarriesNoSize = AUnitCarriesNoSize::witness();
const BLIND: TheModulusForgetsThePhase = TheModulusForgetsThePhase::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (MULTIPLICATIVE, NO_SIZE, BLIND);
}

#[test]
fn the_identity_holds_for_every_pair_not_just_the_whole_product() {
    for a in FACTORS {
        for b in FACTORS {
            assert_eq!(
                product_modulus(&[a, b]),
                sum_of_moduli(&[a, b]),
                "pair {a:?} and {b:?}"
            );
        }
    }
}

#[test]
fn a_product_of_units_is_a_unit_and_carries_no_size() {
    let units = [
        Complex::new(1, 0),
        Complex::new(0, 1),
        Complex::new(-1, 0),
        Complex::new(0, -1),
    ];
    for a in units {
        for b in units {
            assert!(is_a_unit(a.mul(&b)));
            assert_eq!(product_modulus(&[a, b]), 1);
        }
    }
}

#[test]
fn rotating_by_a_unit_never_changes_a_modulus() {
    let units = [
        Complex::new(1, 0),
        Complex::new(0, 1),
        Complex::new(-1, 0),
        Complex::new(0, -1),
    ];
    for a in FACTORS {
        let plain = a.norm_squared();
        for turn in units {
            assert_eq!(rotated_modulus(a, turn), plain);
        }
    }
}

#[test]
fn the_level_set_of_a_modulus_has_more_than_one_point() {
    // 25 is hit by (3,4), (4,3), (-3,4), and so on: four distinct points on one circle
    let on_the_circle = [
        Complex::new(3, 4),
        Complex::new(4, 3),
        Complex::new(-3, 4),
        Complex::new(-4, -3),
    ];
    let mut seen = Vec::new();
    for point in on_the_circle {
        assert_eq!(point.norm_squared(), 25);
        seen.push((point.re, point.im));
    }
    seen.sort();
    seen.dedup();
    assert_eq!(
        seen.len(),
        4,
        "the circle collapsed to fewer than four points"
    );
}

#[test]
fn a_log_of_a_product_is_a_sum_of_logs_numerically() {
    // the identity is about Re log, so check the logs themselves agree where they are exact
    for a in FACTORS {
        for b in FACTORS {
            let product = a.mul(&b);
            // log|ab| = log|a| + log|b|, and |z|^2 is what we hold, so halve the log
            let left = 0.5 * (product.norm_squared() as f64).ln();
            let right = 0.5 * (a.norm_squared() as f64).ln() + 0.5 * (b.norm_squared() as f64).ln();
            assert!((left - right).abs() < 1e-12, "{a:?} {b:?}");
        }
    }
}
