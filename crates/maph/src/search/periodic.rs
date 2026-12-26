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
