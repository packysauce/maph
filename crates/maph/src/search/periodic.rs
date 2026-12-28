//! The periodic table's O(1) skeleton — the binary-row tower's shell
//! capacities, legal-mode count, and family onsets, every cell closed-form,
//! nothing searched.
//!
//! The wheel, cited: the circle's lattice-point count is Gauss's
//! representation number r₂(n) = 4·(d₁(n) − d₃(n)) — the two-square theorem's
//! counting form (Fermat 1640, Gauss 1801, Disquisitiones Arithmeticae).
//! The measured context (2026-12-27): the Bell classes' Fourier energy lives
//! exactly on the integer-radius shells of the (Z/2)²×(Z/q)² torus, within
//! the Nyquist radius — the Pythagorean rule — and the class families switch
//! on per the threshold law (p + 1 ≤ q), the accumulator
//! `classes(q) = 2 + Σ (p+1)/2`.

/// Divisors of `n` congruent to 1 mod 4, minus those congruent to 3 mod 4 —
/// the two-square counting difference (Gauss).
pub const fn d1_minus_d3(n: usize) -> i64 {
    let mut diff = 0i64;
    let mut d = 1usize;
    while d * d <= n {
        if n % d == 0 {
            let d2 = n / d;
            if d % 4 == 1 {
                diff += 1;
            } else if d % 4 == 3 {
                diff -= 1;
            }
            if d2 != d {
                if d2 % 4 == 1 {
                    diff += 1;
                } else if d2 % 4 == 3 {
                    diff -= 1;
                }
            }
        }
        d += 1;
    }
    diff
}

/// Lattice points (x, y) with x² + y² = r² — the radius-`r` circle's
/// population, 4·(d₁(r²) − d₃(r²)) (Gauss). The torus shell's capacity
/// before the (Z/q)² wrap and the (Z/2)² spin factor.
pub const fn circle_points(r: usize) -> i64 {
    if r == 0 {
        return 1; // the degenerate circle: the single point (0, 0)
    }
    4 * d1_minus_d3(r * r)
}

/// The (Z/q)² torus shell's capacity at centered radius `r`: the distinct
/// frequency points at exact distance `r`. The wrap matters at the Nyquist
/// radius: a point with 2r ≡ 0 (mod q) is its own negative, and the ± pairs
/// collapse — capacity halves there. Beyond the Nyquist radius: unreachable.
pub const fn torus_shell_capacity(q: usize, r: usize) -> i64 {
    if r == 0 {
        return 1;
    }
    if 2 * r > q {
        return 0;
    }
    let base = circle_points(r);
    if 2 * r == q {
        return base / 2;
    }
    base
}

/// The legal-mode count of the binary-row walk's lift: the width law
/// 6q − 3 (walked at q = 2..8: 9, 15, 21, ..., 45).
pub const fn legal_modes(q: usize) -> usize {
    6 * q - 3
}

/// Odd-prime test by trial division — const, small inputs only.
const fn is_odd_prime(n: usize) -> bool {
    if n < 3 || n % 2 == 0 {
        return false;
    }
    let mut d = 3usize;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 2;
    }
    true
}

/// The accumulator: `classes(q) = 2 + Σ (p+1)/2` over odd primes p with
/// p + 1 ≤ q (the threshold law). Walked at q = 2..8: 2, 2, 4, 4, 7, 7, 11.
pub const fn families(q: usize) -> usize {
    let mut total = 2usize;
    let mut p = 3usize;
    while p + 1 <= q {
        if is_odd_prime(p) {
            total += (p + 1) / 2;
        }
        p += 2;
    }
    total
}

/// `n!` in `u128` (const; exact for `n <= 12`).
pub const fn factorial(n: usize) -> u128 {
    let mut f = 1u128;
    let mut i = 2usize;
    while i <= n {
        f *= i as u128;
        i += 1;
    }
    f
}

/// The affine dimension of the balanced rung `(2, q, 2, q)`:
/// `sa(oa-1) + sb(ob-1) + sa*sb*(oa-1)*(ob-1) = 4 q (q - 1)`.
/// `q = 4`: 48 = 2^4 * 3 (the primes 2, 3); `q = 5`: 80 = 2^4 * 5 (the primes 2, 5).
pub const fn balanced_dimension(q: usize) -> usize {
    4 * q * (q - 1)
}

/// The symmetry-group order of the balanced rung `(2, q, 2, q)`:
/// `2 * (2! * (q!)^2)^2 = 8 (q!)^4`. `q = 4`: 2,654,208 = 2^15 * 3^4;
/// `q = 5`: 2^15 * 3^4 * 5^4.
pub const fn balanced_group_order(q: usize) -> u128 {
    let f = factorial(q);
    8 * f * f * f * f
}

/// The `k`-th prime, `p_1 = 2`, by trial division (const, small `k`).
pub const fn nth_prime(k: usize) -> usize {
    if k == 0 {
        return 0;
    }
    let mut found = 0usize;
    let mut cand = 2usize;
    while found < k {
        let mut prime = true;
        let mut d = 2usize;
        while d * d <= cand {
            if cand % d == 0 {
                prime = false;
                break;
            }
            d += 1;
        }
        if prime {
            found += 1;
            if found == k {
                return cand;
            }
        }
        cand += 1;
    }
    0
}

/// The tier-height prediction: the number of distinct row-vocabulary tiers on the balanced rung
/// `(2, q, 2, q)` is the `(q - 1)`-th prime — `2, 3, 5, 7, 11, 13` for `q = 2, 3, 4, 5, 6, 7`.
///
/// Measured: `q = 2` -> `{2, 4}` (2 levels), `q = 3` -> `{2, 4, 9}` (3 levels),
/// `q = 4` -> `{2, 4, 9, 12, 16}` (5 levels). The prime reading says each new rung adds a prime
/// operator's storage rather than summing the previous two counts; Fibonacci would give 8 at `q = 5`,
/// the partition reading agrees through `q = 6` (7, 11) and splits from the primes at `q = 7`
/// (partition 15 vs prime 13).
pub const fn tier_height_prediction(q: usize) -> usize {
    if q < 2 { 0 } else { nth_prime(q - 1) }
}
