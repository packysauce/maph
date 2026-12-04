//! What stands between the Euler product and a Dirichlet L-function: one coefficient.

use proofcarry::euler::{
    Coefficient, TheCharacterTelescopesLikeTheZeta, from_exponents, local_value, series_value,
};
use proofcarry::kronecker::{D_VALUES, kronecker};

const CHARACTER: TheCharacterTelescopesLikeTheZeta = TheCharacterTelescopesLikeTheZeta::witness();

#[test]
fn the_claim_evaluates_at_compile_time() {
    let _ = CHARACTER;
}

/// The character coefficient is the Kronecker symbol, so a coefficient is not a new object — it is chi.
#[test]
fn the_coefficient_is_the_character() {
    for d in D_VALUES {
        let coefficient = Coefficient::Chi(d);
        for n in 1..40usize {
            assert_eq!(
                coefficient.apply(n),
                kronecker(d, n as i64),
                "the coefficient and the Kronecker symbol disagree at d = {d}, n = {n}"
            );
        }
    }
}

/// Complete multiplicativity over the window: the product of local values equals the coefficient at the product.
#[test]
fn the_character_is_completely_multiplicative_over_the_window() {
    for d in D_VALUES {
        let coefficient = Coefficient::Chi(d);
        let mut powers = [0usize; 4];
        let mut checked = 0usize;
        loop {
            let n = from_exponents(powers);
            assert_eq!(
                series_value(coefficient, n),
                local_value(coefficient, powers),
                "d = {d}, n = {n}"
            );
            checked += 1;
            let mut index = 0usize;
            let mut carry = true;
            while index < 4 && carry {
                powers[index] += 1;
                if powers[index] > 2 {
                    powers[index] = 0;
                    index += 1;
                } else {
                    carry = false;
                }
            }
            if carry {
                break;
            }
        }
        assert_eq!(checked, 81, "the window is 3^4 numbers");
    }
}

/// A character is not the constant one, so the check above is not zeta wearing a character's name.
#[test]
fn the_character_window_is_not_vacuous() {
    let mut nonconstant = 0usize;
    for d in D_VALUES {
        let coefficient = Coefficient::Chi(d);
        if (2..20).any(|n| coefficient.apply(n) == -1) {
            nonconstant += 1;
        }
    }
    assert!(
        nonconstant > 0,
        "every discriminant gave the constant character"
    );
}

/// And the real character is distinguishable from the zeta coefficient, which the telescope must not conflate.
#[test]
fn the_character_and_the_zeta_coefficient_differ_somewhere() {
    let mut differs = 0usize;
    for d in D_VALUES {
        let character = Coefficient::Chi(d);
        if (2..20).any(|n| character.apply(n) != Coefficient::One.apply(n)) {
            differs += 1;
        }
    }
    assert_eq!(
        differs,
        D_VALUES.len(),
        "a character agreed with zeta everywhere in the window"
    );
}
