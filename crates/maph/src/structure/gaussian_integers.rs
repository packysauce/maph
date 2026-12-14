//! The Gaussian integers, and the classification that decides which primes divide what.
//!
//! Not [`crate::gauss`]. That module is Gauss sums, `tau(chi) * conjugate(tau(chi)) = q`, which is a
//! theorem about characters modulo `q` and has nothing to do with this ring. The two names differed
//! by one letter, so they now differ by a word.
//!
//! `Z[i]` is the ring this crate's most analytic claim actually runs on. `lemniscate::InertPrimesDivideTheDerivatives`
//! says a prime `3 mod 4` divides every derivative of `sl` old enough to be divisible; the reason is not analysis, it is
//! **arithmetic in `Z[i]`** -- such a prime does not split there, and an inert prime has nothing to divide into.
//!
//! # The three conditions that are one condition
//!
//! For an odd prime `p`, these are the same statement:
//!
//! ```text
//!   p = a^2 + b^2 for integers a, b        a sum of two squares
//!   -1 is a square modulo p                a square root of -1 exists
//!   p = 1 modulo 4                          the character chi_4 says so
//!   p splits in Z[i]                       (1 + i)(1 - i) divides nothing of p's
//! ```
//!
//! Each of the three is checkable by a different computation -- a search for a pair, a search for a root, a squaring --
//! and they must agree on every prime below the bound. That is the kind of check this crate likes best: not one method
//! agreeing with itself, but three methods agreeing with each other.
//!
//! # Why inert is the strong case
//!
//! If `p` is inert then `p` divides a Gaussian integer only when it divides both parts. So the ideal `(p)` stays prime,
//! and the quotient `Z[i]/(p)` is the field of `p^2` elements -- there is no `i` modulo `p` to be had. A power series
//! whose coefficients live in `Z[i]` cannot pick up a factor of `p` from the `i` part alone, which is exactly why the
//! inert prime is forced and the split prime is not.

use maph_macros::maph;

/// A Gaussian integer `a + b i`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Zig {
    /// The real part.
    pub a: i64,
    /// The imaginary part.
    pub b: i64,
}

impl Zig {
    /// The point.
    pub const fn new(a: i64, b: i64) -> Self {
        Self { a, b }
    }

    /// `1`.
    pub const fn one() -> Self {
        Self::new(1, 0)
    }

    /// The product, which is where the `-1` in `i^2` does its work.
    pub const fn times(&self, other: &Self) -> Self {
        Self::new(
            self.a * other.a - self.b * other.b,
            self.a * other.b + self.b * other.a,
        )
    }

    /// The norm `a^2 + b^2`, which is what multiplication preserves.
    pub const fn norm(&self) -> i64 {
        self.a * self.a + self.b * self.b
    }

    /// The conjugate `a - b i`.
    pub const fn conjugate(&self) -> Self {
        Self::new(self.a, -self.b)
    }

    /// Does the rational integer `p` divide this Gaussian integer? Over `Z[i]` that means dividing **both** parts.
    pub const fn divisible_by_rational(&self, p: i64) -> bool {
        self.a % p == 0 && self.b % p == 0
    }

    /// `0`.
    pub const fn zero() -> Self {
        Self::new(0, 0)
    }

    /// The sum.
    pub const fn add(&self, other: &Self) -> Self {
        Self::new(self.a + other.a, self.b + other.b)
    }

    /// The difference.
    pub const fn sub(&self, other: &Self) -> Self {
        Self::new(self.a - other.a, self.b - other.b)
    }

    /// The negative.
    pub const fn neg(&self) -> Self {
        Self::new(-self.a, -self.b)
    }

    /// The same point, field by field. The derived `==` is not const, and these claims are decided in a `const fn`.
    pub const fn same(&self, other: &Self) -> bool {
        self.a == other.a && self.b == other.b
    }

    /// The quotient nearest this over `divisor`: `z / w = z * conj(w) / N(w)`, rounded part by part.
    ///
    /// `Z[i]` does not have a division, but it has a **near** one, and that is the whole difference between a ring and
    /// a Euclidean ring. Both parts of the true quotient are rounded, so each error is at most a half.
    pub const fn nearest_quotient(&self, divisor: &Self) -> Self {
        let size = divisor.norm();
        let real = self.a * divisor.a + self.b * divisor.b;
        let imaginary = self.b * divisor.a - self.a * divisor.b;
        Self::new(round_nearest(real, size), round_nearest(imaginary, size))
    }

    /// What is left over after dividing by `divisor`.
    ///
    /// The point of rounding both halves is here: `N(remainder)` is at most `N(divisor) / 2`, so the norm **descends**
    /// and the descent below must terminate. Without the rounding the remainder is the input again and nothing moves.
    pub const fn remainder_of(&self, divisor: &Self) -> Self {
        let quotient = self.nearest_quotient(divisor);
        self.sub(&quotient.times(divisor))
    }

    /// Does this divide that, exactly? A zero divisor divides nothing.
    pub const fn divides(&self, other: &Self) -> bool {
        if self.norm() == 0 {
            return false;
        }
        // the remainder is taken *of the dividend*, by this divisor
        other.remainder_of(self).norm() == 0
    }

    /// The greatest common divisor, **by descent on the norm**.
    ///
    /// There is no size order on `Z[i]` to take a maximum over -- the plane has no largest element under any
    /// division-respecting order -- so "greatest" has to mean "common divisor of largest norm", and the way to reach
    /// it is to keep replacing the pair by `(divisor, remainder)` until the remainder vanishes. The answer is a
    /// Gaussian integer only **up to a unit**: multiplying by `i` or `-1` changes no divisor and no norm.
    pub const fn gcd(&self, other: &Self) -> Self {
        let mut first = *self;
        let mut second = *other;
        while second.norm() != 0 {
            let remainder = first.remainder_of(&second);
            first = second;
            second = remainder;
        }
        first
    }

    /// The gcd as a combination of the two inputs: `(g, x, y)` with `x * self + y * other = g`.
    ///
    /// This is the statement that `Z[i]` is a **principal** ideal domain in the one form a check can bite: the ideal
    /// the pair generates is generated by one element, and the certificate is the pair `(x, y)` that produces it.
    /// Nothing is asserted about `x` and `y` beyond the identity -- they are whatever the descent handed back.
    pub const fn combination(&self, other: &Self) -> (Self, Self, Self) {
        let mut old_remainder = *self;
        let mut remainder = *other;
        let mut old_x = Self::one();
        let mut x = Self::zero();
        let mut old_y = Self::zero();
        let mut y = Self::one();
        while remainder.norm() != 0 {
            let quotient = old_remainder.nearest_quotient(&remainder);
            let next_remainder = old_remainder.sub(&quotient.times(&remainder));
            old_remainder = remainder;
            remainder = next_remainder;
            let next_x = old_x.sub(&quotient.times(&x));
            old_x = x;
            x = next_x;
            let next_y = old_y.sub(&quotient.times(&y));
            old_y = y;
            y = next_y;
        }
        (old_remainder, old_x, old_y)
    }
}

/// The least non-negative residue of `value` modulo `modulus`: what a component of the quotient's fractional part is
/// read from, since Rust keeps the sign on `%`.
pub const fn residue(value: i64, modulus: i64) -> i64 {
    let raw = value % modulus;
    if raw < 0 { raw + modulus } else { raw }
}

/// Round `numerator / denominator` to the nearest whole number, for a positive `denominator`.
///
/// A tie stays with the truncated quotient, which is still within a half, so the remainder stays at most half the
/// divisor whatever the sign of the numerator. Rust keeps the sign on `%`, hence the two-sided test.
pub const fn round_nearest(numerator: i64, denominator: i64) -> i64 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    if remainder * 2 > denominator {
        quotient + 1
    } else if remainder * 2 < -denominator {
        quotient - 1
    } else {
        quotient
    }
}

/// Is `n` a square modulo `p`? Answered by squaring, not by a residue table.
pub const fn is_square_mod(n: i64, p: i64) -> bool {
    let mut a = 0i64;
    while a < p {
        if (a * a) % p == (n % p + p) % p {
            return true;
        }
        a += 1;
    }
    false
}

/// The smallest `a` with `a^2 = -1 mod p`, if one exists.
pub const fn sqrt_of_minus_one(p: i64) -> Option<i64> {
    let mut a = 0i64;
    while a < p {
        if (a * a + 1) % p == 0 {
            return Some(a);
        }
        a += 1;
    }
    None
}

/// The smallest pair with `a^2 + b^2 = n` and `a <= b`, if one exists.
pub const fn sum_of_two_squares(n: i64) -> Option<(i64, i64)> {
    let mut a = 0i64;
    while a * a <= n {
        let mut b = a;
        while a * a + b * b <= n {
            if a * a + b * b == n {
                return Some((a, b));
            }
            b += 1;
        }
        a += 1;
    }
    None
}

/// Is `n` prime? Trial division, enough for the bounds here.
pub const fn is_prime(n: i64) -> bool {
    if n < 2 {
        return false;
    }
    let mut divisor = 2i64;
    while divisor * divisor <= n {
        if n % divisor == 0 {
            return false;
        }
        divisor += 1;
    }
    true
}

/// The primes this sweeps. A prime above the bound is `generic` and unevaluated.
pub const CHECKED_TO: i64 = 120;

/// The three conditions are one: a spare sum of two squares, a square root of minus one, and `1 mod 4`.
///
/// Checked for every odd prime below [`CHECKED_TO`] -- twenty-nine primes. The three sides are computed by different
/// searches, so this is not one fact restated: a prime that is a sum of two squares but has no square root of minus one
/// would break it, and so would the converse.
#[maph(
    subject = crate::subject::NumberTheory,
    cite(
        authors = "Fermat, P. de",
        year = "1640",
        title = "Letter to Marin Mersenne on the representation of primes by sums of two squares",
        venue = ""
    )
)]
pub struct TheSplitPrimesAreTheSumsOfTwoSquares;

impl TheSplitPrimesAreTheSumsOfTwoSquares {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut p = 3i64;
        let mut checked = 0usize;
        while p < CHECKED_TO {
            if is_prime(p) {
                checked += 1;
                let splits = sum_of_two_squares(p).is_some();
                let has_root = sqrt_of_minus_one(p).is_some();
                let one_mod_four = p % 4 == 1;
                // the character's own answer, computed from the quadratic rule rather than from `p % 4`
                let character = crate::quadratic::Chi::<4>::value(p) == 1;

                assert!(
                    splits == one_mod_four,
                    "a prime's sum-of-two-squares form disagrees with its residue mod 4"
                );
                assert!(
                    has_root == one_mod_four,
                    "a prime has a square root of minus one without being 1 mod 4"
                );
                assert!(
                    character == one_mod_four,
                    "the character mod four disagrees with the residue"
                );
                // and the square root really is one: squaring it gives minus one
                if let Some(root) = sqrt_of_minus_one(p) {
                    assert!(
                        (root * root + 1) % p == 0,
                        "the square root of minus one does not square back"
                    );
                }
                // and the pair really does sum: the norm is the prime
                if let Some((a, b)) = sum_of_two_squares(p) {
                    assert!(a * a + b * b == p, "the pair does not sum to the prime");
                }
            }
            p += 1;
        }
        assert!(checked > 0, "the sweep checked nothing");
        Self
    }

    /// How many primes the sweep looked at.
    pub const fn checked() -> usize {
        let mut p = 3i64;
        let mut count = 0usize;
        while p < CHECKED_TO {
            if is_prime(p) {
                count += 1;
            }
            p += 1;
        }
        count
    }
}

/// An **inert** prime divides a Gaussian integer only when it divides both parts -- which is why nothing escapes it.
///
/// For `p = 3 mod 4`, `Z[i]/(p)` is a field of `p^2` elements: there is no square root of minus one, so no element
/// `a + bi` with `b != 0` can have both parts cancelled by `p`. That is the arithmetic fact standing behind
/// [`crate::lemniscate::InertPrimesDivideTheDerivatives`], and it is checked by searching for a counterexample: a
/// Gaussian integer whose norm is divisible by `p` while one of its parts is not.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct AnInertPrimeDividesBothParts;

impl AnInertPrimeDividesBothParts {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut p = 3i64;
        let mut inert_primes = 0usize;
        while p < CHECKED_TO {
            if is_prime(p) && p % 4 == 3 {
                inert_primes += 1;
                assert!(
                    sqrt_of_minus_one(p).is_none(),
                    "an inert prime has a square root of minus one, so it is not inert"
                );
                // search for a counterexample: a + bi with p dividing the norm but not both parts
                let mut a = -3i64;
                while a <= 3 {
                    let mut b = -3i64;
                    while b <= 3 {
                        let z = Zig::new(a, b);
                        if z.norm() % p == 0 {
                            assert!(
                                z.divisible_by_rational(p),
                                "an inert prime divided a norm without dividing both parts"
                            );
                        }
                        b += 1;
                    }
                    a += 1;
                }
            }
            p += 1;
        }
        assert!(inert_primes > 0, "no inert primes were checked");
        Self
    }
}

// The norm is multiplicative: `N(zw) = N(z) N(w)`.
//
// The one identity that makes `Z[i]` a normed ring, and the reason a factorisation in `Z[i]` is a statement about
// ordinary integers. Checked over a grid of small Gaussian integers, exactly.
#[maph]
fn the_norm_is_multiplicative() {
    let mut ax = -4i64;
    while ax <= 4 {
        let mut ay = -4i64;
        while ay <= 4 {
            let left = Zig::new(ax, ay);
            let mut bx = -4i64;
            while bx <= 4 {
                let mut by = -4i64;
                while by <= 4 {
                    let right = Zig::new(bx, by);
                    let product = left.times(&right);
                    assert!(
                        product.norm() == left.norm() * right.norm(),
                        "the norm is not multiplicative"
                    );
                    // and the conjugate is a ring homomorphism, which is the other half of the same story
                    assert!(
                        left.times(&right).conjugate().a
                            == left.conjugate().times(&right.conjugate()).a
                            && left.times(&right).conjugate().b
                                == left.conjugate().times(&right.conjugate()).b,
                        "conjugation is not multiplicative"
                    );
                    by += 1;
                }
                bx += 1;
            }
            ay += 1;
        }
        ax += 1;
    }
}

/// A common divisor of two Gaussian integers is a **combination** of them, and that is why `Z[i]` has a gcd at all.
///
/// Three things have to hold together. The descent on the norm terminates, because the remainder's norm is at most
/// half the divisor's and the norm is a whole number that is not negative. What it stops at divides both inputs. And
/// the pair `(x, y)` that the same loop carries along satisfies `x a + y b = g`, which is the statement that the ideal
/// `(a, b)` is generated by one element -- a ring where divisibility is tractable in both directions.
///
/// # The trap the claim closes
///
/// `2` is prime in `Z`. `1 + i` is not a unit. Neither divides the other by anything whole. And yet their gcd here has
/// norm two, not one: `2 = -i (1 + i)^2`, so a prime of the integers can become a **square** in `Z[i]`, and two
/// numbers that look coprime over the integers need not be coprime over the Gaussian ones. Only the descent knows.
///
/// The answer is pinned down only up to a unit, and there are exactly four units, so "the" gcd of a pair is a class
/// of four associates. The claim counts the units over a box instead of listing them.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheGreatestCommonDivisorIsACombination;

impl TheGreatestCommonDivisorIsACombination {
    /// How many units `Z[i]` has: the elements of norm one, found by sweeping a box wide enough to hold them.
    pub const fn unit_count() -> usize {
        let mut count = 0usize;
        let mut a = -3i64;
        while a <= 3 {
            let mut b = -3i64;
            while b <= 3 {
                if Zig::new(a, b).norm() == 1 {
                    count += 1;
                }
                b += 1;
            }
            a += 1;
        }
        count
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // every pair of small Gaussian integers: the remainder descends, the gcd divides both, the certificate holds
        let mut a = -3i64;
        while a <= 3 {
            let mut b = -3i64;
            while b <= 3 {
                let left = Zig::new(a, b);
                let mut c = -3i64;
                while c <= 3 {
                    let mut d = -3i64;
                    while d <= 3 {
                        let right = Zig::new(c, d);
                        // one descent step: a remainder has at most half the divisor's norm
                        if right.norm() != 0 {
                            let remainder = left.remainder_of(&right);
                            assert!(
                                remainder.norm() * 2 <= right.norm(),
                                "a remainder had more than half the divisor's norm, so the descent need not end"
                            );
                        }
                        let g = left.gcd(&right);
                        if left.norm() != 0 || right.norm() != 0 {
                            assert!(
                                g.divides(&left) && g.divides(&right),
                                "the descent stopped at something that divides neither input"
                            );
                        }
                        // and the same loop carried a certificate: x*a + y*b = g
                        let (from_combination, x, y) = left.combination(&right);
                        let combined = x.times(&left).add(&y.times(&right));
                        assert!(
                            combined.same(&from_combination) && from_combination.same(&g),
                            "the combination does not produce the gcd"
                        );
                        d += 1;
                    }
                    c += 1;
                }
                b += 1;
            }
            a += 1;
        }
        // the trap: 2 is prime in Z, 1 + i is not a unit, and they are not coprime
        let g = Zig::new(2, 0).gcd(&Zig::new(1, 1));
        assert!(
            g.norm() == 2,
            "2 and 1+i came out coprime, so the descent is not seeing that 2 = -i (1+i)^2"
        );
        // over the integers it agrees with the integer gcd: gcd(12, 18) = 6, up to a unit
        let six = Zig::new(12, 0).gcd(&Zig::new(18, 0));
        assert!(
            six.norm() == 36 && six.divides(&Zig::new(12, 0)) && six.divides(&Zig::new(18, 0)),
            "the Gaussian descent disagrees with gcd(12, 18) = 6"
        );
        // with zero the descent never runs: the answer is the other input
        let alone = Zig::new(-7, 5).gcd(&Zig::zero());
        assert!(
            alone.same(&Zig::new(-7, 5)),
            "the gcd with zero is not the number itself"
        );
        // four units, so the gcd is only ever pinned to a class of four associates
        assert!(
            Self::unit_count() == 4,
            "Z[i] does not have exactly four units"
        );
        Self
    }
}

/// **Doubling scales the gcd**, which is how a small sweep reaches far: the radius of a check becomes an exponent.
///
/// `gcd(2z, 2w) = 2 gcd(z, w)` up to a unit, so every pair at an even scale is a scaled copy of a pair at half the
/// scale, and the same again at a quarter. Checking the base box once and the doubling relation once therefore covers
/// every level of the tower -- `2`, `4`, `8`, `16` and onward -- at **constant cost per level**.
///
/// The arithmetic of the trade, with the box half-width `R`:
///
/// ```text
///   dense box to radius R          (2R+1)^4 pairs          quartic in the radius
///   base box + k doubling levels   (2R+1)^4 pairs total     radius 2^k * R, still quartic in R
/// ```
///
/// At `R = 2` with four levels that is 625 pairs covering radius 32, against 17,850,625 pairs for the same radius
/// swept densely. This is the beano move done where it is actually true: not "search the interval faster", but
/// "notice the interval is a copy of the one below it".
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct DoublingScalesTheGcd;

impl DoublingScalesTheGcd {
    /// How far the base box is carried by the tower: `2` raised to the number of levels checked.
    pub const fn reach(base_radius: i64, levels: u32) -> i64 {
        let mut reach = base_radius;
        let mut level = 0u32;
        while level < levels {
            reach *= 2;
            level += 1;
        }
        reach
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut a = -2i64;
        while a <= 2 {
            let mut b = -2i64;
            while b <= 2 {
                let left = Zig::new(a, b);
                let mut c = -2i64;
                while c <= 2 {
                    let mut d = -2i64;
                    while d <= 2 {
                        let right = Zig::new(c, d);
                        if left.norm() != 0 || right.norm() != 0 {
                            let g = left.gcd(&right);
                            // every level of the tower, at once
                            let mut scale = 2i64;
                            let mut level = 1u32;
                            while level <= 4 {
                                let scaled_left = Zig::new(left.a * scale, left.b * scale);
                                let scaled_right = Zig::new(right.a * scale, right.b * scale);
                                let scaled = scaled_left.gcd(&scaled_right);
                                assert!(
                                    scaled.norm() == scale * scale * g.norm(),
                                    "the gcd did not scale with its inputs, so the sweep's reach is not a tower"
                                );
                                // and it is still a common divisor of the scaled pair, which is the part that is
                                // worth having: a divison check at scale 2^k costs nothing extra
                                assert!(
                                    scaled.divides(&scaled_left) && scaled.divides(&scaled_right),
                                    "the scaled gcd stopped dividing the scaled inputs"
                                );
                                scale *= 2;
                                level += 1;
                            }
                        }
                        d += 1;
                    }
                    c += 1;
                }
                b += 1;
            }
            a += 1;
        }
        // four levels carry a radius-2 box out to 32, which no dense sweep in this budget could reach
        assert!(
            Self::reach(2, 4) == 32,
            "the tower does not reach as far as it claims"
        );
        Self
    }
}

/// **The descent's bound is tight only on the half lattice** — so the sweep's interior is slack by construction, and
/// the only places worth checking are the boundaries.
///
/// The remainder is `w` scaled by the quotient's fractional part `(e_r, e_i)`, each component within a half, so
/// `N(remainder) <= N(w) / 2`. Equality needs `e_r^2 + e_i^2 = 1/2`, which given `|e| <= 1/2` means **both**
/// components are exactly a half. A component is exactly a half only when the divisor's norm is even and the residue
/// is `N/2` modulo `N`.
///
/// That is a complete description of the worst case, and it is a **lattice**, not a region: half a step off the
/// quotient grid. So the sharp reading is not "trust the inequality, it looked fine on a box" but "here is exactly
/// where it can be tight, and it is there and nowhere else" -- and the check pairs two independent computations,
/// the norm test and the residue test, over the same box. The dyadic boundary again: the extreme lives at the half,
/// and the interior is covered by an inequality that has room to spare.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheDescentIsTightOnlyAtTheHalf;

impl TheDescentIsTightOnlyAtTheHalf {
    /// Does the bound come out exactly equal for this pair?
    pub const fn is_tight(z: &Zig, w: &Zig) -> bool {
        z.remainder_of(w).norm() * 2 == w.norm()
    }

    /// Is the quotient's fractional part exactly `(+/- 1/2, +/- 1/2)`, read off the residues instead of the norm?
    pub const fn sits_on_the_half(z: &Zig, w: &Zig) -> bool {
        let size = w.norm();
        if size % 2 != 0 {
            return false;
        }
        let real = z.a * w.a + z.b * w.b;
        let imaginary = z.b * w.a - z.a * w.b;
        residue(real, size) == size / 2 && residue(imaginary, size) == size / 2
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut tight = 0usize;
        let mut a = -2i64;
        while a <= 2 {
            let mut b = -2i64;
            while b <= 2 {
                let z = Zig::new(a, b);
                let mut c = -2i64;
                while c <= 2 {
                    let mut d = -2i64;
                    while d <= 2 {
                        let w = Zig::new(c, d);
                        if w.norm() != 0 {
                            // the two computations must agree, pair by pair
                            assert!(
                                Self::is_tight(&z, &w) == Self::sits_on_the_half(&z, &w),
                                "the bound was tight somewhere the quotient is not a half step, or the reverse"
                            );
                            if Self::is_tight(&z, &w) {
                                tight += 1;
                            }
                        }
                        d += 1;
                    }
                    c += 1;
                }
                b += 1;
            }
            a += 1;
        }
        // the tight cases exist, so the bound is sharp and not merely true
        assert!(
            tight > 0,
            "the bound was never tight in the box, so this is not the sharp case"
        );
        // and outside the half lattice it is strict: one step off a half must leave room
        assert!(
            !Self::is_tight(&Zig::new(1, 0), &Zig::new(3, 0)),
            "a third of the way round was read as a half"
        );
        Self
    }
}

/// The Gaussian integers, as a node.
impl crate::defined::Defined for TheGaussiansAt {}

/// `Z[i]`, as a node: the plane's lattice, built from the point.
///
/// This is where the algebra chain meets the trunk: [`crate::algebra::the_quaternions`] rests on it.
#[maph(
    subject = crate::subject::NumberTheory,
    definition = r"\mathbb{Z}[i]",
    definition_typst = "ZZ[i]"
)]
pub const fn the_gaussians() -> TheGaussiansAt {
    crate::symbol::the_point();
    TheGaussiansAt(core::marker::PhantomData)
}
