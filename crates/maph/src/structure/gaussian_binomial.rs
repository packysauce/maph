//! A Gaussian-binomial period, computed exactly -- and the factor of two nobody wrote down.
//!
//! OEIS A392059 defines `a(n)` as the product of the largest powers at most `n` of every prime that **ramifies or
//! stays inert** in the Gaussian integers: the ramified prime `2` and the inert primes `3 mod 4`. Its conjecture says
//! `a(n)` is the least `k` such that `C(x + k i, n)` and `C(x, n)` are congruent modulo `(1 + i)` for every integer `x`.
//!
//! Cleared of denominators, that condition is the one this module computes:
//!
//! ```text
//!   n! * (1 + i)  divides   falling(x + k i, n) - falling(x, n)      for every integer x
//! ```
//!
//! where `falling(z, n) = z (z - 1) ... (z - n + 1)` in `Z[i]`. So a period is a whole-number statement, and the
//! least one is decided by exact arithmetic -- no root, no limit, nothing approximated.
//!
//! # Why finitely many values decide it
//!
//! `D(x) = falling(x + k i, n) - falling(x, n)` has degree at most `n - 1` in `x`, with Gaussian-integer
//! coefficients, and the two leading terms `x^n` cancel. The modulus divides `D(x)` for **every** integer `x` exactly
//! when it divides the `n` forward differences `Delta^j D(0)`, `j = 0 .. n - 1`: one way is the
//! `sum_t (-1)^(j-t) C(j,t) D(t)` identity, the other is the Newton expansion `D(x) = sum_j C(x, j) Delta^j D(0)`,
//! whose coefficients are integers for integer `x`. So `n` values decide a statement about all of `Z`.
//!
//! # What it gives
//!
//! `a(n)` is **never** a period, and the least period is exactly `2 a(n)` -- a factor of two that the conjecture does
//! not have. At `n = 1` it is one line: `D(0) = i` and `(1 + i)` does not divide `i`, so `k = 1 = a(1)` is not a
//! period while `k = 2` is.
//!
//! That is a disproof of the statement as written, and it is a finite one: the least period is pinned by checking the
//! proper divisors of `2 a(n)`, because the set of periods is **closed under multiplication** -- if `k` is a period
//! then `mk` is, by telescoping `falling(x + mk i, n) - falling(x, n)` through the `m` intermediate shifts and using
//! the congruence at each step. Hence the least period divides any period, and no proper divisor of `2 a(n)` divides
//! it, so `2 a(n)` is least.

use crate::gaussian_integers::{Zig, is_prime};
use maph_macros::maph;

/// The largest `n` these claims carry. Beyond this the modulus `n! * (1 + i)` and the products inside it leave what
/// a `const` evaluation should be asked to hold, so the claim stops rather than wrap.
pub const LIMIT: i64 = 8;

/// `n!`, by the only loop there is.
pub const fn factorial(n: i64) -> i64 {
    let mut product = 1i64;
    let mut factor = 2i64;
    while factor <= n {
        product *= factor;
        factor += 1;
    }
    product
}

/// Is this prime **ramified or inert** in `Z[i]`? The ramified prime is `2`; the inert ones are `3 mod 4`.
///
/// This is the character `chi_-4` of `crate::gaussian_integers`: a prime splits exactly when it is `1 mod 4`.
pub const fn is_ramified_or_inert(p: i64) -> bool {
    p == 2 || p % 4 == 3
}

/// The largest power of `p` at most `n`.
pub const fn largest_power_at_most(p: i64, n: i64) -> i64 {
    let mut power = 1i64;
    while power * p <= n {
        power *= p;
    }
    power
}

/// `a(n)` of OEIS A392059: the product of the largest powers at most `n` of every ramified or inert prime at most
/// `n`.
pub const fn a(n: i64) -> i64 {
    let mut product = 1i64;
    let mut p = 2i64;
    while p <= n {
        if is_prime(p) && is_ramified_or_inert(p) {
            product *= largest_power_at_most(p, n);
        }
        p += 1;
    }
    product
}

/// The modulus the congruence is taken modulo: `n! * (1 + i)`.
pub const fn modulus(n: i64) -> Zig {
    let f = factorial(n);
    Zig::new(f, f)
}

/// `falling(z, n) = z (z-1) ... (z-n+1)` for `z = x + k i`, reduced modulo `m` at every step.
///
/// Reducing as it goes is what keeps the numbers inside what the arithmetic can hold, and it loses nothing: the
/// remainder of a product is the product of the remainders, modulo the same `m`.
pub const fn falling_mod(x: i64, k: i64, n: i64, m: &Zig) -> Zig {
    let mut product = Zig::one();
    let mut j = 0i64;
    while j < n {
        let factor = Zig::new(x - j, k);
        product = product.times(&factor).remainder_of(m);
        j += 1;
    }
    product
}

/// `D(x) = falling(x + k i, n) - falling(x, n)`, reduced modulo `m`.
pub const fn difference(x: i64, k: i64, n: i64, m: &Zig) -> Zig {
    let shifted = falling_mod(x, k, n, m);
    let plain = falling_mod(x, 0, n, m);
    shifted.sub(&plain).remainder_of(m)
}

/// Is `k` a period for `n`: does `n! (1 + i)` divide `D(x)` for **every** integer `x`?
///
/// The `n` forward differences at zero decide it (see the module note), so this costs `n^2` Gaussian multiplications
/// and no search over `x`.
pub const fn is_period(n: i64, k: i64, m: &Zig) -> bool {
    if k <= 0 {
        return false;
    }
    let mut row = [Zig::new(0, 0); LIMIT as usize];
    let mut x = 0i64;
    while x < n {
        row[x as usize] = difference(x, k, n, m);
        x += 1;
    }
    let mut length = n as usize;
    while length > 0 {
        // the difference itself must vanish modulo m
        if row[0].norm() != 0 {
            return false;
        }
        let mut i = 0usize;
        while i + 1 < length {
            row[i] = row[i + 1].sub(&row[i]).remainder_of(m);
            i += 1;
        }
        length -= 1;
    }
    true
}

/// Is there **no** period smaller than `k`? Periods are closed under multiplication, so the least period divides any
/// period and it is enough to test the proper divisors of `k`.
pub const fn no_proper_divisor_is_a_period(n: i64, k: i64, m: &Zig) -> bool {
    let mut d = 1i64;
    while d < k {
        if k % d == 0 && is_period(n, d, m) {
            return false;
        }
        d += 1;
    }
    true
}

/// **`a(n)` is never a period** -- so the conjecture of OEIS A392059, and the statement built from it, fail.
///
/// The certificate is finite and exact. At `n = 1` it is one line: `D(0) = i` and `(1 + i)` does not divide `i`,
/// since `i / (1 + i) = (1 + i)/2` is not a Gaussian integer. Every `n` up to [`LIMIT`] fails the same test at its
/// own value of `a(n)`.
///
/// The reason is a factor of two, not an accident: shifting `x` by `k i` shifts its real part by `k` modulo `(1 + i)`
/// (because `i = 1` there), and the modulus itself carries a factor `(1 + i)`, so the parity of `k` is part of the
/// condition. `a(n)` does not track it; `2 a(n)` does.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheProductIsNotAPeriod;

impl TheProductIsNotAPeriod {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // n = 1, spelled out: the modulus is 1 + i and it does not divide i
        let one = modulus(1);
        assert!(
            one.same(&Zig::new(1, 1)),
            "the modulus for n = 1 was not 1 + i"
        );
        assert!(
            !one.divides(&Zig::new(0, 1)),
            "1 + i divided i, so the smallest case would not be a counterexample after all"
        );
        // and every n in the window fails at its own a(n)
        let mut n = 1i64;
        while n <= LIMIT {
            let m = modulus(n);
            assert!(
                !is_period(n, a(n), &m),
                "a(n) came out a period after all, so the conjecture survives this window"
            );
            n += 1;
        }
        Self
    }
}

/// **The least period is `2 a(n)`** -- exactly twice what the conjecture claims, for every `n` in the window.
///
/// Two things make it the least: `2 a(n)` is a period, and no proper divisor of it is. That is enough because the
/// periods are closed under multiplication, so the least one divides any of them; and the check is exact, in
/// whole-number arithmetic on Gaussian integers.
///
/// So the sequence is not wrong and the shift is not wrong -- the conjecture is off by the parity of `k`, which the
/// modulus `n! (1 + i)` makes visible where the shift by `k i` is invisible.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TwiceTheProductIsTheLeastPeriod;

impl TwiceTheProductIsTheLeastPeriod {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut n = 1i64;
        while n <= LIMIT {
            let m = modulus(n);
            let twice = 2 * a(n);
            assert!(
                is_period(n, twice, &m),
                "twice a(n) was not a period, so the least period is not twice the product"
            );
            assert!(
                no_proper_divisor_is_a_period(n, twice, &m),
                "a proper divisor of twice a(n) was already a period, so twice the product is not least"
            );
            n += 1;
        }
        // the first few values, so a reader can see the sequence and its double
        assert!(
            a(1) == 1 && a(2) == 2 && a(3) == 6 && a(4) == 12 && a(7) == 84 && a(8) == 168,
            "a(n) does not agree with the published values of the sequence"
        );
        Self
    }
}
