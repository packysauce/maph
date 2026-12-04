//! The Kronecker symbol, which makes *one* character per `d` instead of one case per modulus.
//!
//! # What it replaces
//!
//! [`crate::quadratic`] has four characters: one for modulus 3, 4, 5 and 8. Each is a table, each is a
//! case, and "the character of a real quadratic field" is not a thing you can write -- it is four things
//! you can write. The Kronecker symbol `chi_d(n) = (d / n)` is that thing:
//!
//! ```text
//!   d  =  -3   gives the character of modulus 3
//!   d  =  -4   gives the character of modulus 4
//!   d  =   5   gives the character of modulus 5
//!   d  =   8   gives the character of modulus 8
//! ```
//!
//! so the four are instances rather than the whole vocabulary, and [`TheFourAreInstances`] checks that the
//! general symbol reproduces all four of the existing tables at every residue. That is the difference
//! between a table that was typed and one that was derived.
//!
//! # The two facts it buys
//!
//! **Complete multiplicativity in `n`**: `chi_d(m n) = chi_d(m) chi_d(n)` for every pair, which is what
//! makes `L(s, chi)` have an Euler product at all. The four tables could not state it; a symbol can.
//!
//! **Multiplicativity across coprime `d`**: `chi_{d1}(n) chi_{d2}(n) = chi_{d1 d2}(n)` when
//! `gcd(d1, d2) = 1`. That is quadratic reciprocity in the only form this crate can hold it exactly: a
//! sweep of small `d` pairs, which is a proof for the pairs swept and a citation for the rest.
//!
//! # And the *twist*, which is the operation the 2026 argument needs
//!
//! [The outline](../docs/alpoge-claude.md) uses `1 - chi_d(n)` to keep only the odd powers of primes
//! *inert* in `Q(sqrt(-d))`, and then needs enough `d` in a fixed class that no twisted zero hides a zero of
//! zeta. Both need `chi_d` as a **function of `d`**, not as one of four cases -- which is why the table's
//! node 26 said "twisted zero density" and nothing could be built under it.
//!
//! ```
//! use proofcarry::kronecker::{D_VALUES, kronecker};
//!
//! // minus three is the character of modulus three, and it agrees with the table
//! assert_eq!(kronecker(-3, 4), 1);
//! assert_eq!(kronecker(-3, 5), -1);
//! // and the symbol is a function of d, so a class of them can be counted
//! assert!(D_VALUES.contains(&-3));
//! ```

use crate::quadratic::{Chi3, Chi4, Chi5, Chi8, is_square};

/// The `d` values the symbol is defined for: the discriminants below a hundred in absolute value.
///
/// A window, not a range: the symbol generalises to any `d`, and every claim here is about this finite set.
pub const D_VALUES: [i64; 12] = [-11, -8, -7, -4, -3, 5, 8, 12, 13, 17, 24, 28];

/// The Kronecker symbol `(d / n)`, for `n` positive.
///
/// Built from the three rules and no table: the value at `2` by the residue modulo 8, the value at an odd
/// prime by Euler's criterion (which is `a^((p-1)/2)` read for its sign), and multiplicativity over `n`.
///
/// ```
/// use proofcarry::kronecker::kronecker;
///
/// // (5 / n) is 1 on the quadratic residues, minus one on the rest, zero on the multiples
/// assert_eq!(kronecker(5, 1), 1);
/// assert_eq!(kronecker(5, 4), 1);
/// assert_eq!(kronecker(5, 2), -1);
/// assert_eq!(kronecker(5, 5), 0);
/// ```
pub const fn kronecker(d: i64, n: i64) -> i64 {
    assert!(n >= 1, "the symbol is defined for positive n here");
    if n == 1 {
        return 1;
    }
    let mut left = n;
    let mut sign = 1i64;
    // the factor at 2
    if left % 2 == 0 {
        let residue = ((d % 8) + 8) % 8;
        // 1 for +-1 mod 8, minus 1 for +-3 mod 8, and zero when d is even
        let two = if residue % 2 == 0 {
            0
        } else if residue == 1 || residue == 7 {
            1
        } else {
            -1
        };
        while left % 2 == 0 {
            left /= 2;
            sign *= two;
        }
    }
    // and the odd primes, by Euler's criterion
    let mut prime = 3i64;
    while prime * prime <= left {
        if left % prime == 0 {
            let mut value = legendre(d, prime);
            while left % prime == 0 {
                left /= prime;
                sign *= value;
            }
            // a repeated factor beyond the first contributes nothing new for a square
            value = 1;
            let _ = value;
        }
        prime += 2;
    }
    if left > 1 {
        sign *= legendre(d, left);
    }
    sign
}

/// The Legendre symbol `(d / p)`, by Euler's criterion with the sign read off.
///
/// ```
/// use proofcarry::kronecker::legendre;
///
/// assert_eq!(legendre(2, 7), 1);    // 3^2 = 2 mod 7
/// assert_eq!(legendre(3, 7), -1);
/// assert_eq!(legendre(7, 7), 0);
/// ```
pub const fn legendre(d: i64, p: i64) -> i64 {
    assert!(p >= 2, "a prime is at least two");
    let residue = ((d % p) + p) % p;
    if residue == 0 {
        return 0;
    }
    if is_square(residue as usize, p as usize) {
        1
    } else {
        -1
    }
}

/// The general symbol reproduces the four tables the crate already had.
///
/// This is the claim that turns four typed cases into four derived ones. It compares `kronecker(d, n)`
/// against `Chi3`, `Chi4`, `Chi5` and `Chi8` at every residue of each period, so a discrepancy is a failed
/// build and not a stale table.
///
/// ```
/// use proofcarry::kronecker::TheFourAreInstances;
///
/// let _ = TheFourAreInstances::witness();
/// ```
pub struct TheFourAreInstances;

impl TheFourAreInstances {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut n = 1i64;
        while n <= 24 {
            assert!(
                kronecker(-3, n) == Chi3::value(n),
                "the symbol disagreed with the table for modulus three"
            );
            assert!(
                kronecker(-4, n) == Chi4::value(n),
                "the symbol disagreed with the table for modulus four"
            );
            assert!(
                kronecker(5, n) == Chi5::value(n),
                "the symbol disagreed with the table for modulus five"
            );
            assert!(
                kronecker(8, n) == Chi8::value(n),
                "the symbol disagreed with the table for modulus eight"
            );
            n += 1;
        }
        Self
    }
}

/// `chi_d` is completely multiplicative in `n`, which is what gives `L(s, chi_d)` an Euler product.
///
/// ```
/// use proofcarry::kronecker::TheTwistIsCompletelyMultiplicative;
///
/// let _ = TheTwistIsCompletelyMultiplicative::witness();
/// ```
pub struct TheTwistIsCompletelyMultiplicative;

impl TheTwistIsCompletelyMultiplicative {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < D_VALUES.len() {
            let d = D_VALUES[index];
            let mut m = 1i64;
            while m <= 12 {
                let mut n = 1i64;
                while n <= 12 {
                    assert!(
                        kronecker(d, m * n) == kronecker(d, m) * kronecker(d, n),
                        "the symbol was not completely multiplicative"
                    );
                    n += 1;
                }
                m += 1;
            }
            index += 1;
        }
        Self
    }
}

/// Across coprime `d`, the symbols multiply: `chi_{d1} chi_{d2} = chi_{d1 d2}`.
///
/// This is quadratic reciprocity, stated as a product of characters rather than as a symbol of symbols, and
/// it is what lets a class of `d` be *counted* instead of enumerated. Checked for the coprime pairs in the
/// window -- a proof for those pairs, and a citation for the rest.
///
/// ```
/// use proofcarry::kronecker::CoprimeModuliMultiply;
///
/// let _ = CoprimeModuliMultiply::witness();
/// ```
pub struct CoprimeModuliMultiply;

impl CoprimeModuliMultiply {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut one = 0usize;
        let mut pairs = 0usize;
        while one < D_VALUES.len() {
            let mut other = one + 1;
            while other < D_VALUES.len() {
                let d1 = D_VALUES[one];
                let d2 = D_VALUES[other];
                if crate::quadratic::gcd(d1.unsigned_abs() as usize, d2.unsigned_abs() as usize)
                    == 1
                {
                    let mut n = 1i64;
                    while n <= 24 {
                        assert!(
                            kronecker(d1 * d2, n) == kronecker(d1, n) * kronecker(d2, n),
                            "two coprime moduli did not multiply"
                        );
                        n += 1;
                    }
                    pairs += 1;
                }
                other += 1;
            }
            one += 1;
        }
        assert!(pairs > 0, "the window had no coprime pair to check");
        Self
    }
}

/// The twist is an operation: `(chi * psi)(n) = chi(n) psi(n)`, and it stays a character.
///
/// The 2026 argument builds `1 - chi_d(n)` and needs it to be the **difference of two characters** rather
/// than two tables. Twisting keeps complete multiplicativity, which is exactly the property a twisted
/// `L`-function needs, and the claim checks it on the product of every pair in the window.
///
/// ```
/// use proofcarry::kronecker::ATwistOfTwoCharactersIsACharacter;
///
/// let _ = ATwistOfTwoCharactersIsACharacter::witness();
/// ```
pub struct ATwistOfTwoCharactersIsACharacter;

/// The pointwise product of two symbols, which is the twist.
pub const fn twist(d1: i64, d2: i64, n: i64) -> i64 {
    kronecker(d1, n) * kronecker(d2, n)
}

impl ATwistOfTwoCharactersIsACharacter {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut one = 0usize;
        while one < D_VALUES.len() {
            let d1 = D_VALUES[one];
            let mut other = 0usize;
            while other < D_VALUES.len() {
                let d2 = D_VALUES[other];
                let mut m = 1i64;
                while m <= 8 {
                    let mut n = 1i64;
                    while n <= 8 {
                        assert!(
                            twist(d1, d2, m * n) == twist(d1, d2, m) * twist(d1, d2, n),
                            "a twist of two characters was not a character"
                        );
                        n += 1;
                    }
                    m += 1;
                }
                other += 1;
            }
            one += 1;
        }
        Self
    }
}

impl Copy for TheFourAreInstances {}
impl Clone for TheFourAreInstances {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheFourAreInstances {}
impl crate::claims::Claim for TheFourAreInstances {}

impl Copy for TheTwistIsCompletelyMultiplicative {}
impl Clone for TheTwistIsCompletelyMultiplicative {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheTwistIsCompletelyMultiplicative {}
impl crate::claims::Claim for TheTwistIsCompletelyMultiplicative {}

impl Copy for CoprimeModuliMultiply {}
impl Clone for CoprimeModuliMultiply {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for CoprimeModuliMultiply {}
impl crate::claims::Claim for CoprimeModuliMultiply {}

impl Copy for ATwistOfTwoCharactersIsACharacter {}
impl Clone for ATwistOfTwoCharactersIsACharacter {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ATwistOfTwoCharactersIsACharacter {}
impl crate::claims::Claim for ATwistOfTwoCharactersIsACharacter {}

/// There is no **value** of the Chowla--Selberg period in this crate, and this type is that statement.
///
/// It is the weaker half of the truth. The period is not a number here for the same reason `pi` is not: it
/// is transcendental, so no `Frac` holds it and no cyclotomic integer does either. But **a symbol with
/// rules** is enough, exactly as it is for `pi` -- see [`crate::period`], which carries it with a
/// multiplication law and a cancellation law and no value at all. So this type says "no value", and it does
/// **not** say "the argument cannot be built".
///
/// The period is a product of `Gamma` at rational arguments with rational exponents. It is transcendental:
/// not rational, not a cyclotomic integer, not algebraic by any argument this crate can make. What is exact
/// about it is always a **ratio** -- ratios of periods are algebraic for suitable pairs -- and this crate
/// has a type for rationals ([`crate::lemniscate::Frac`]) and a type for cyclotomic integers
/// ([`crate::gauss::CyclotomicField`]), and neither holds an algebraic number that is not rational.
///
/// So the honest row is a **refusal with a name**, like `claims::False`: this type is uninhabited, there is
/// no `witness`, and it cannot be quietly filled in later by someone who did not read this comment.
///
/// ```compile_fail
/// use proofcarry::kronecker::ThePeriodIsTranscendental;
///
/// // there is no value of this type to write down, which is the whole point
/// let nothing: ThePeriodIsTranscendental = ThePeriodIsTranscendental::Missing;
/// ```
///
/// What stands in its place is a symbol plus a citation: [`crate::period::Period`] carries the period, and
/// the fact that the constant `L'/L(1, chi_d) - gamma` the prime-sum side needs **is** that period is
/// Chowla--Selberg, cited and not checked. [`crate::toolbox`] carries it as a node that is **partly built**,
/// which is the honest row: rules yes, value no.
pub enum ThePeriodIsTranscendental {}
