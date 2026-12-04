//! A bit is a monomial; the coefficient is the bit, the exponent is the position.

use proofcarry::monomial::{
    ABitIsAMonomial, Monomial, TheArgumentsArePricedDifferently, TheDerivativeIsTheLinearTerm,
    cost, dense_terms, derivative, evaluate, membership,
};

const BIT: ABitIsAMonomial = ABitIsAMonomial::witness();
const PRICED: TheArgumentsArePricedDifferently = TheArgumentsArePricedDifferently::witness();
const DERIVATIVE: TheDerivativeIsTheLinearTerm = TheDerivativeIsTheLinearTerm::witness();

#[test]
fn a_mask_is_a_polynomial_in_base_two() {
    let _ = (BIT, PRICED, DERIVATIVE);
    for mask in [0u64, 1, 2, 3, 0b1011, 255, 4096, 0xFFFF] {
        assert_eq!(evaluate(&dense_terms(mask), 2), mask, "mask {mask:b}");
    }
    // and 0b1011 read in base three is a different polynomial: 1 + 3 + 27
    assert_eq!(evaluate(&dense_terms(0b1011), 3), 31);
}

#[test]
fn membership_is_a_coefficient_read() {
    assert_eq!(ABitIsAMonomial::cost_of_reading_a_bit(), 0);
    assert!(ABitIsAMonomial::membership_agrees());
    assert!(membership(0b1000, 3));
    assert!(!membership(0b1000, 2));
    assert!(membership(u64::MAX, 63));
}

#[test]
fn the_two_arguments_are_priced_differently() {
    // exponent 3 is cheap, exponent 4096 is not
    let small = [Monomial {
        coefficient: 1,
        exponent: 3,
    }];
    let large = [Monomial {
        coefficient: 1,
        exponent: 4096,
    }];
    assert_eq!(cost(&small), 2); // bits(3)+popcount(3)-2 = 2+2-2
    assert_eq!(cost(&large), 12); // 13 + 1 - 2
    // a coefficient other than one adds exactly one multiply
    let heavy = [Monomial {
        coefficient: 9,
        exponent: 3,
    }];
    assert_eq!(cost(&heavy), cost(&small) + 1);
    // and zero terms cost nothing
    let absent = [Monomial {
        coefficient: 0,
        exponent: 4096,
    }];
    assert_eq!(cost(&absent), 0);
}

#[test]
fn the_dense_store_keeps_the_slots() {
    let terms = dense_terms(0b1010);
    // dense: every position is present, absent ones at coefficient zero
    assert_eq!(
        terms[1],
        Monomial {
            coefficient: 1,
            exponent: 1
        }
    );
    assert_eq!(
        terms[3],
        Monomial {
            coefficient: 1,
            exponent: 3
        }
    );
    assert_eq!(terms[2].coefficient, 0);
    assert_eq!(terms[0].coefficient, 0);
    // and the sum is still right
    assert_eq!(evaluate(&terms, 2), 0b1010);
}

#[test]
fn the_derivative_shifts_the_exponent_down() {
    // d/dx (3x^2 + 5x + 7) = 6x + 5
    let terms = TheDerivativeIsTheLinearTerm::terms();
    let slope = derivative(&terms);
    assert_eq!(
        slope[0],
        Monomial {
            coefficient: 6,
            exponent: 1
        }
    );
    assert_eq!(
        slope[1],
        Monomial {
            coefficient: 5,
            exponent: 0
        }
    );
    // the constant term differentiated away
    assert_eq!(slope[2].coefficient, 0);
    // and at x = 2 the slope is 12 + 5 = 17
    assert_eq!(evaluate(&slope, 2), 17);
    // a constant has zero derivative
    let constant = [Monomial {
        coefficient: 9,
        exponent: 0,
    }];
    assert_eq!(evaluate(&derivative(&constant), 5), 0);
}

#[test]
fn the_leftover_is_a_multiple_of_h_squared() {
    assert!(TheDerivativeIsTheLinearTerm::leftover_is_a_multiple_of_h_squared());
    assert!(TheDerivativeIsTheLinearTerm::says().contains("linear term"));
    // spot-check one case by hand: x = 2, h = 3, p = 3x^2 + 5x + 7
    // p(5) = 107, p(2) = 29, slope(2) = 17, so 107 - 29 - 3*17 = 27 = 3 * 9
    let terms = TheDerivativeIsTheLinearTerm::terms();
    let slope = derivative(&terms);
    assert_eq!(evaluate(&terms, 5), 107);
    assert_eq!(evaluate(&terms, 2), 29);
    assert_eq!(evaluate(&slope, 2), 17);
    assert_eq!(107 - 29 - 3 * 17, 27);
    assert_eq!(27 % 9, 0);
}
