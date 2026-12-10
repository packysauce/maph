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
                let mut a = -32i64;
                while a <= 32 {
                    let mut b = -32i64;
                    while b <= 32 {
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
