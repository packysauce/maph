//! The rules of calculus on the term representation: exact, or refused.

use proofcarry::calculus::{
    IntegrationLosesTheConstant, PowerRulePeelsOne, TheChainRule, TheProductRule, antiderivative,
    compose, product, sum,
};
use proofcarry::monomial::{Monomial, derivative, evaluate};

const POWER: PowerRulePeelsOne = PowerRulePeelsOne::witness();
const PRODUCT: TheProductRule = TheProductRule::witness();
const CHAIN: TheChainRule = TheChainRule::witness();
const LOSS: IntegrationLosesTheConstant = IntegrationLosesTheConstant::witness();

#[test]
fn the_power_rule_peels_one_exponent() {
    let _ = (POWER, PRODUCT, CHAIN, LOSS);
    for exponent in 1u32..=8 {
        let terms = [Monomial {
            coefficient: 1,
            exponent,
        }];
        let slope = derivative(&terms);
        // one constructor peeled, and the coefficient carries the old exponent
        assert_eq!(slope[0].exponent, exponent - 1);
        assert_eq!(slope[0].coefficient, exponent as u64);
    }
}

#[test]
fn the_product_rule_holds_at_every_integer() {
    assert!(TheProductRule::holds());
    // f = 3x^2 + 5x + 7, g = 2x + 1
    let f = TheProductRule::f();
    let g = TheProductRule::g();
    for x in 0..10u64 {
        let left = evaluate(&derivative(&product(&f, &g)), x);
        let right =
            evaluate(&product(&derivative(&f), &g), x) + evaluate(&product(&f, &derivative(&g)), x);
        assert_eq!(left, right, "x = {x}");
    }
}

#[test]
fn the_chain_rule_holds_at_every_integer() {
    assert!(TheChainRule::holds());
    // f o g at x = 1: f(y) = 3y^2 + 5y + 7 with y = 3, which is 27 + 15 + 7 = 49
    let composed = compose(&TheProductRule::f(), &TheProductRule::g());
    assert_eq!(evaluate(&composed, 1), 49);
    // and its slope at x = 1 is f'(3) * g'(1) = (6*3 + 5) * 2 = 46
    assert_eq!(evaluate(&derivative(&composed), 1), 46);
}

#[test]
fn integration_is_a_relation_not_a_function() {
    // 6x^2 + 4x integrates to 2x^3 + 2x^2, and to that plus any constant
    let terms = IntegrationLosesTheConstant::terms();
    let up = antiderivative(&terms).unwrap();
    assert_eq!(up[0].coefficient, 2);
    assert_eq!(up[0].exponent, 3);
    assert_eq!(up[1].coefficient, 2);
    assert_eq!(up[1].exponent, 2);

    // a coefficient the exponent cannot divide is refused outright
    let stubborn = [Monomial {
        coefficient: 7,
        exponent: 2,
    }];
    assert!(antiderivative(&stubborn).is_none());
    // but 9x^2 is fine, because 3 divides 9
    let fine = [Monomial {
        coefficient: 9,
        exponent: 2,
    }];
    assert_eq!(antiderivative(&fine).unwrap()[0].coefficient, 3);
}

#[test]
fn sums_fold_equal_exponents() {
    let first = [Monomial {
        coefficient: 3,
        exponent: 2,
    }];
    let second = [
        Monomial {
            coefficient: 4,
            exponent: 2,
        },
        Monomial {
            coefficient: 1,
            exponent: 0,
        },
    ];
    let total = sum(&first, &second);
    // 3x^2 + 4x^2 = 7x^2, and the constant stays
    assert_eq!(
        total[0],
        Monomial {
            coefficient: 7,
            exponent: 2
        }
    );
    let nonzero = total.iter().filter(|t| t.coefficient != 0).count();
    assert_eq!(nonzero, 2);
}
