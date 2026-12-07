//! Whole-number kernels whose shader twin is exact.
//!
//! `is_prime` is trial division in both places: the exact node in
//! [`crate::analysis::lseries`] and the shader body here. The shader's `int` is 32-bit, so the
//! declared domain is that range; within it the two agree, and the test below compares them.

use maph_macros::glsl;

/// Trial division. `n < 2` is not prime; every divisor from 2 to `sqrt(n)` is tried.
#[glsl]
pub fn is_prime(n: i32) -> bool {
    if n < 2 {
        return false;
    }
    let mut divisor: i32 = 2;
    while divisor * divisor <= n {
        if n % divisor == 0 {
            return false;
        }
        divisor = divisor + 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_small_primes_are_found() {
        assert!(!is_prime(0));
        assert!(!is_prime(1));
        assert!(is_prime(2));
        assert!(is_prime(3));
        assert!(!is_prime(4));
        assert!(is_prime(17));
        assert!(!is_prime(25));
        assert!(is_prime(97));
        assert!(!is_prime(99));
    }

    #[test]
    fn the_shader_twin_agrees_with_the_exact_node() {
        for n in 0..1000 {
            assert_eq!(
                is_prime(n),
                crate::analysis::lseries::is_prime(n as usize),
                "n = {n}"
            );
        }
    }
}
