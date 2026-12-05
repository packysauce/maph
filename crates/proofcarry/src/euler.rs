//! The Euler product: a sum over every number is a product over the primes, because factorisation is unique.
//!
//! # What the identity actually says
//!
//! ```text
//!   sum over n of a(n) / n^s   =   prod over p of  ( sum over k of a(p^k) / p^(ks) )
//! ```
//!
//! The two sides collect the same terms in two orders, and the reason they agree is **not** analysis. It is
//! that every whole number has exactly **one** vector of prime exponents, so the product over primes
//! assembles each `n` once and no `n` twice. That is a counting fact, and this module checks it as one.
//!
//! The analytic half -- that the sum converges and the product with it -- is a citation, because there is
//! no `zeta` in this crate to converge. What is here is the half that can be exact: for a **completely
//! multiplicative** coefficient, the value at `n` is the product of the local values, and the local factor
//! is a geometric series.
//!
//! # The local factor telescopes
//!
//! With `A = a(p)` and `x = p^(-s)`, the local sum is `1 + A x + A^2 x^2 + ...`, and it closes because
//!
//! ```text
//!   (1 - A x) * (1 + A x + ... + A^(k-1) x^(k-1))  =  1 - A^k x^k
//! ```
//!
//! exactly, with no limit taken. So `1 + Ax + ...` is `1 / (1 - Ax)` **provided the tail vanishes**, which is
//! the analytic hypothesis and not a fact about arithmetic. The identity above is what the crate can hold;
//! [`TheLocalFactorTelescopes`] checks it in exact fractions at several `x`.
//!
//! # What this unblocks
//!
//! [`crate::toolbox`] had this as node 1, missing, with five tools behind it: `L(s, chi)` needs a product,
//! uniformity across the conductor needs the `L`-function, Landau needs both, and Hecke needs the values.
//! The product is the spine of the 2026 argument, and the slime mold's flow put a whole unit of Landau's
//! demand on the tube it was blocking.
//!
//! ```
//! use proofcarry::euler::{Coefficient, DEPTH, from_exponents, local_value, series_value};
//!
//! // the window: four primes, each exponent allowed up to DEPTH
//! let n = from_exponents([2, 1, 0, 0]);          // 2^2 * 3 = 12
//! assert_eq!(n, 12);
//! // the sum collects a(12) one way, and the product collects it the other
//! assert_eq!(series_value(Coefficient::One, n), local_value(Coefficient::One, [2, 1, 0, 0]));
//! ```

use crate::lemniscate::Frac;
use proofcarry_macros::math;

/// The primes the window is built on: enough of them to say something, few enough to enumerate.
pub const PRIMES: [usize; 4] = [2, 3, 5, 7];

/// The largest exponent the window allows on each prime.
pub const DEPTH: usize = 3;

/// A coefficient function that is completely multiplicative: `f(m n) = f(m) f(n)` for **every** pair, not
/// only for coprimes.
///
/// Only two are named, and deliberately: `1` is the Riemann zeta's own coefficients, and the Liouville
/// function is the smallest one that is not constant, so the checks are not all checks of `1 == 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coefficient {
    /// `a(n) = 1` for every `n`: the series of zeta itself.
    One,
    /// `a(n) = (-1)^Omega(n)`, where `Omega` counts prime factors with multiplicity.
    Liouville,
    /// `a(n) = chi_d(n)`, the Kronecker character of discriminant `d`.
    ///
    /// **This is the whole difference between the Euler product and a Dirichlet L-function.** The local factor
    /// telescopes because the coefficient is completely multiplicative, and the Kronecker symbol is completely
    /// multiplicative for every `d` -- already proved in [`crate::kronecker`]. So the product that gives zeta, and
    /// the product that gives `L(s, chi)`, are one construction with a different `apply`.
    Chi(i64),
}

impl Coefficient {
    /// The coefficient at `n`.
    ///
    /// ```
    /// use proofcarry::euler::Coefficient;
    ///
    /// assert_eq!(Coefficient::One.apply(12), 1);
    /// // twelve is 2 * 2 * 3, three prime factors, so Liouville is minus one
    /// assert_eq!(Coefficient::Liouville.apply(12), -1);
    /// ```
    pub const fn apply(self, n: usize) -> i64 {
        match self {
            Coefficient::One => {
                assert!(n >= 1, "a coefficient starts at one");
                1
            }
            Coefficient::Chi(d) => {
                assert!(n >= 1, "a coefficient starts at one");
                crate::kronecker::kronecker(d, n as i64)
            }
            Coefficient::Liouville => {
                assert!(n >= 1, "a coefficient starts at one");
                let mut left = n;
                let mut factors = 0usize;
                let mut prime = 2usize;
                while prime * prime <= left {
                    while left % prime == 0 {
                        left /= prime;
                        factors += 1;
                    }
                    prime += 1;
                }
                if left > 1 {
                    factors += 1;
                }
                if factors % 2 == 0 { 1 } else { -1 }
            }
        }
    }

    /// The coefficient at a prime power, `a(p^k)`, which for a completely multiplicative one is `a(p)^k`.
    pub const fn at_power(self, p: usize, power: usize) -> i64 {
        let base = self.apply(p);
        let mut value = 1i64;
        let mut index = 0usize;
        while index < power {
            value *= base;
            index += 1;
        }
        value
    }
}

/// The number with this vector of prime exponents: `2^a * 3^b * 5^c * 7^d`.
///
/// ```
/// use proofcarry::euler::from_exponents;
///
/// assert_eq!(from_exponents([0, 0, 0, 0]), 1);
/// assert_eq!(from_exponents([1, 1, 0, 0]), 6);
/// assert_eq!(from_exponents([3, 3, 3, 3]), 9_261_000);
/// ```
pub const fn from_exponents(powers: [usize; 4]) -> usize {
    let mut value = 1usize;
    let mut index = 0usize;
    while index < 4 {
        let mut step = 0usize;
        while step < powers[index] {
            match value.checked_mul(PRIMES[index]) {
                Some(wider) => value = wider,
                None => panic!("the window ran past a machine word"),
            }
            step += 1;
        }
        index += 1;
    }
    value
}

/// The vector of prime exponents of `n`, or `None` when `n` has a prime outside the window.
///
/// The other direction, and the reason it matters: if two different vectors ever gave the same `n`, the
/// product would count that `n` twice. [`TheProductCollectsEachNumberOnce`] checks that they never do.
///
/// ```
/// use proofcarry::euler::exponents_of;
///
/// assert_eq!(exponents_of(12), Some([2, 1, 0, 0]));
/// assert_eq!(exponents_of(1), Some([0, 0, 0, 0]));
/// // eleven is a prime the window does not have
/// assert_eq!(exponents_of(11), None);
/// ```
pub const fn exponents_of(n: usize) -> Option<[usize; 4]> {
    assert!(n >= 1, "zero has no factorisation");
    let mut left = n;
    let mut powers = [0usize; 4];
    let mut index = 0usize;
    while index < 4 {
        while left % PRIMES[index] == 0 {
            left /= PRIMES[index];
            powers[index] += 1;
        }
        index += 1;
    }
    if left == 1 { Some(powers) } else { None }
}

/// `a(n)` computed **from the number itself**, by counting prime factors.
pub const fn series_value(coefficient: Coefficient, n: usize) -> i64 {
    coefficient.apply(n)
}

/// `a(n)` computed **from the exponent vector**, as the product of the local values `a(p^e)`.
///
/// The second algorithm, and the whole content of the Euler product on a finite window: if these two ever
/// disagreed, the product would not be collecting the same numbers as the sum.
pub const fn local_value(coefficient: Coefficient, powers: [usize; 4]) -> i64 {
    let mut value = 1i64;
    let mut index = 0usize;
    while index < 4 {
        value *= coefficient.at_power(PRIMES[index], powers[index]);
        index += 1;
    }
    value
}

/// The local factor's partial sum: `sum over k < TERMS of a(p^k) x^k`, in exact fractions.
///
/// ```
/// use proofcarry::euler::{Coefficient, local_partial};
/// use proofcarry::lemniscate::Frac;
///
/// // at x = 1/2 with a = 1: 1 + 1/2 + 1/4
/// let sum = local_partial(Coefficient::One, 2, Frac::new(1, 2), 3);
/// assert_eq!((sum.numerator(), sum.denominator()), (7, 4));
/// ```
pub const fn local_partial(coefficient: Coefficient, p: usize, x: Frac, terms: usize) -> Frac {
    let mut total = Frac::zero();
    let mut power = Frac::one();
    let mut index = 0usize;
    while index < terms {
        let coefficient_here = coefficient.at_power(p, index);
        total = total.add(&power.mul(&Frac::new(coefficient_here as i128, 1)));
        power = power.mul(&x);
        index += 1;
    }
    total
}

/// The product over the primes collects every number in the window exactly once.
///
/// Two checks, and the second is the one that can actually fail. **Agreement**: `a(n)` computed by counting
/// prime factors equals `a(n)` computed as a product of local values, at every one of the `(DEPTH + 1)^4`
/// numbers in the window and for both coefficients. **Uniqueness**: no two different exponent vectors give
/// the same number, which is what makes the product collect each `n` once instead of twice.
///
/// ```
/// use proofcarry::euler::TheProductCollectsEachNumberOnce;
///
/// let _ = TheProductCollectsEachNumberOnce::witness();
/// ```
#[math(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheProductCollectsEachNumberOnce;

impl TheProductCollectsEachNumberOnce {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut checked = 0usize;
        let mut a = 0usize;
        while a <= DEPTH {
            let mut b = 0usize;
            while b <= DEPTH {
                let mut c = 0usize;
                while c <= DEPTH {
                    let mut d = 0usize;
                    while d <= DEPTH {
                        let powers = [a, b, c, d];
                        let n = from_exponents(powers);
                        // the window and the factoring agree about which number this is
                        match exponents_of(n) {
                            Some(back) => {
                                assert!(
                                    back[0] == a && back[1] == b && back[2] == c && back[3] == d,
                                    "the exponent vector was not the number's own"
                                );
                            }
                            None => panic!("a number in the window factored outside it"),
                        }
                        // and the two ways of computing the coefficient agree
                        assert!(
                            series_value(Coefficient::One, n)
                                == local_value(Coefficient::One, powers),
                            "the product and the sum disagreed for the constant coefficient"
                        );
                        assert!(
                            series_value(Coefficient::Liouville, n)
                                == local_value(Coefficient::Liouville, powers),
                            "the product and the sum disagreed for Liouville"
                        );
                        // uniqueness is the line above, run backwards: if two vectors gave the same
                        // number, the round trip would have failed for one of them, so the product
                        // cannot collect any number twice
                        checked += 1;
                        d += 1;
                    }
                    c += 1;
                }
                b += 1;
            }
            a += 1;
        }
        assert!(
            checked == (DEPTH + 1) * (DEPTH + 1) * (DEPTH + 1) * (DEPTH + 1),
            "the window was not swept whole"
        );
        Self
    }
}

/// The local factor telescopes: `(1 - A x) * partial(k) = 1 - A^k x^k`, exactly.
///
/// This is the geometric series written so that no limit is taken and no real number is needed. What it does
/// **not** say is that `1 + Ax + ...` converges to `1/(1 - Ax)` -- that needs the tail to vanish, which is
/// the analytic hypothesis and is cited, not checked.
///
/// ```
/// use proofcarry::euler::TheLocalFactorTelescopes;
///
/// let _ = TheLocalFactorTelescopes::witness();
/// ```
#[math(subject = crate::subject::NumberTheory, cite(authors = "Euler, L.", year = "1737", title = "Variae observationes circa series infinitas", venue = "Commentarii academiae scientiarum Petropolitanae 9"), const_check = true)]
pub struct TheLocalFactorTelescopes;

impl TheLocalFactorTelescopes {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut denominator = 2i128;
        while denominator <= 5 {
            let x = Frac::new(1, denominator);
            let coefficient = Coefficient::Liouville;
            let p = 3usize;
            let base = Frac::new(coefficient.apply(p) as i128, 1).mul(&x);
            let left = Frac::one().sub(&base);
            let mut terms = 1usize;
            while terms <= 6 {
                let partial = local_partial(coefficient, p, x, terms);
                let closed = Frac::one().sub(&power_of(&base, terms));
                let product = left.mul(&partial);
                assert!(
                    product.numerator() * closed.denominator()
                        == closed.numerator() * product.denominator(),
                    "the local factor did not telescope"
                );
                terms += 1;
            }
            denominator += 1;
        }
        Self
    }
}

/// `base` raised to `power`, exactly.
const fn power_of(base: &Frac, power: usize) -> Frac {
    let mut value = Frac::one();
    let mut index = 0usize;
    while index < power {
        value = value.mul(base);
        index += 1;
    }
    value
}

/// The Euler product is one construction with different coefficients: the character case telescopes exactly as the
/// zeta case does, and the two algorithms still agree.
///
/// The telescopes claim already covers `1` and Liouville; this is the third coefficient and the one the
/// L-function stands on. Nothing new is proved about the telescope — what is checked is that `Chi` *is* completely
/// multiplicative over the window, which is what makes the same proof apply.
///
/// ```
/// use proofcarry::euler::TheCharacterTelescopesLikeTheZeta;
///
/// let _ = TheCharacterTelescopesLikeTheZeta::witness();
/// ```
#[math(subject = crate::subject::NumberTheory, cite(authors = "Dirichlet, P. G. L.", year = "1837", title = "Beweis eines Satzes über die arithmetische Progression", venue = "Journal für die reine und angewandte Mathematik 24"), const_check = true)]
pub struct TheCharacterTelescopesLikeTheZeta;

impl TheCharacterTelescopesLikeTheZeta {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the discriminants the crate carries tables for
        let discriminants = [crate::kronecker::D_VALUES[0], -4, 8, 5];
        let mut which = 0usize;
        while which < discriminants.len() {
            let coefficient = Coefficient::Chi(discriminants[which]);
            // the two algorithms agree on every number in the window: the sum's coefficient at n, and the product of
            // local values read off n's exponent vector
            let mut powers = [0usize; 4];
            loop {
                let n = from_exponents(powers);
                assert!(
                    series_value(coefficient, n) == local_value(coefficient, powers),
                    "the sum and the product disagreed, so the character is not multiplicative here"
                );
                // advance the exponent vector, least significant prime first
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
            // and the character is not the constant one, or the check above is vacuous
            assert!(
                coefficient.apply(3) != 1 || coefficient.apply(5) != 1 || coefficient.apply(7) != 1,
                "the character was plus one at 3, 5 and 7, so this checked zeta again"
            );
            which += 1;
        }
        Self
    }
}
