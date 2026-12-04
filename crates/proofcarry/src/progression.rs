//! Primes in an arithmetic progression, mod four.
//!
//! **Theorem (Dirichlet, 1837).** For coprime `a` and `q`, there are infinitely many
//! primes congruent to `a` modulo `q`. The case `q = 4` splits the odd primes into
//! two classes, and the whole proof is a thin analytic skin over arithmetic this
//! crate already holds:
//!
//! ```text
//!   the character chi mod 4 picks out a class        character::ModFour
//!   its values are 1, 0, -1, 0                       character::ChiValue
//!   the classes' characters are orthogonal           character::Orthogonal
//!   the series chi(1)/1 + chi(2)/2 + ... converges   leibniz::ShrinkingPair
//!   and its sum is pi/4, which is not zero           leibniz::LeibnizAtOne
//! ```
//!
//! The last line is the whole analytic content. If `L(1, chi)` were zero the argument
//! would collapse, and it cannot be zero because it is a quarter of a turn in size —
//! the one place where `pi` earns its keep as a *number* rather than an angle.
//!
//! # What is checked, and what is cited
//!
//! Checked: the character's values, the orthogonality, the shrinking of the series,
//! the partial sums staying away from zero, and — one class at a time — that a prime
//! of the required shape turns up above any bound you care to name in the sweep.
//!
//! Cited: that the reciprocals of the primes in each class **diverge**. That is the
//! step from "a prime turns up" to "primes never stop turning up", and it needs the
//! Euler product and the nonvanishing together. [`engine`] says what it stands on.

use crate::binary::{first_prime_above, is_prime};
use crate::character::ModFour;
use crate::leibniz::partial_sum;

/// Who proved it, and when.
pub const SOURCE: &str = "Dirichlet (1837), for the general modulus; Euler's case q = 4 is older";

/// The theorem, in one sentence.
pub const STATEMENT: &str = "there are infinitely many primes congruent to 1 and to 3 modulo 4";

/// The least prime congruent to `remainder` modulo four strictly above `n`.
///
/// A search, run by the compiler: [`first_prime_above`] climbs, and this skips the
/// primes in the wrong class. It does not terminate for a `remainder` that no odd
/// prime takes, so callers stay on `1` and `3`.
///
/// ```
/// use proofcarry::progression::next_prime_in_class;
///
/// assert_eq!(next_prime_in_class::<1>(2), 5);    // 5 = 1 mod 4
/// assert_eq!(next_prime_in_class::<3>(2), 3);    // 3 = 3 mod 4
/// assert_eq!(next_prime_in_class::<3>(3), 7);    // 7 = 3 mod 4
/// ```
pub const fn next_prime_in_class<const REMAINDER: usize>(n: usize) -> usize {
    let mut candidate = first_prime_above(n);
    while candidate % 4 != REMAINDER {
        candidate = first_prime_above(candidate);
    }
    candidate
}

/// The claim that a prime of class `REMAINDER` exists above `N`.
///
/// The witness comes out of a search rather than being handed over, so this is the
/// same shape as `first_prime_above`: discovery, not introduction.
///
/// # It cannot refuse
///
/// A prime of each odd class exists above every bound, so nothing mathematical makes
/// this fail. What it *does* carry is the arithmetic: the number it found really is
/// prime, really is in the class, and really is above `N`. Its value is that
/// arithmetic, run by the compiler at every bound anyone writes down.
///
/// ```
/// use proofcarry::progression::Progresses;
///
/// // a prime that is 3 mod 4, above a thousand
/// let _found = Progresses::<1000, 3>::witness();
/// assert!(Progresses::<1000, 3>::prime() > 1000);
/// assert_eq!(Progresses::<1000, 3>::prime() % 4, 3);
/// ```
pub struct Progresses<const N: usize, const REMAINDER: usize>;

impl<const N: usize, const REMAINDER: usize> Progresses<N, REMAINDER> {
    /// Hand over the bound and the class, or refuse.
    pub const fn witness() -> Self {
        assert!(
            REMAINDER == 1 || REMAINDER == 3,
            "only the odd classes have primes"
        );
        let prime = next_prime_in_class::<REMAINDER>(N);
        assert!(leaf_is_prime(prime), "the search returned a composite");
        assert!(
            prime % 4 == REMAINDER,
            "the search returned the wrong class"
        );
        assert!(prime > N, "the prime has to be above the bound");
        Self
    }

    /// The prime the search found.
    pub const fn prime() -> usize {
        next_prime_in_class::<REMAINDER>(N)
    }

    /// The other odd class, for comparison.
    pub const fn sibling() -> usize {
        if REMAINDER == 1 {
            next_prime_in_class::<3>(N)
        } else {
            next_prime_in_class::<1>(N)
        }
    }
}

/// `is_prime`, inlined so the gate above can call it in a `const` context.
const fn leaf_is_prime(value: usize) -> bool {
    is_prime(value)
}

impl<const N: usize, const REMAINDER: usize> Copy for Progresses<N, REMAINDER> {}
impl<const N: usize, const REMAINDER: usize> Clone for Progresses<N, REMAINDER> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const N: usize, const REMAINDER: usize> crate::claims::sealed::Sealed
    for Progresses<N, REMAINDER>
{
}
impl<const N: usize, const REMAINDER: usize> crate::claims::Claim for Progresses<N, REMAINDER> {}

/// The claim that the character's series never comes near zero.
///
/// `L(1, chi) = pi/4`, so the partial sums have to stay clear of zero on their way
/// there — and they do, because the series alternates with shrinking pairs. Every
/// partial sum of `chi(n)/n` is at least `1/2`, in exact fractions.
///
/// This is the **nonvanishing**, which is the analytic hypothesis Dirichlet's argument
/// needs, in the one case where arithmetic can see it. It cannot refuse either: the
/// partial sums are bounded below by construction. It is worth having anyway, because
/// "bounded below" is precisely the thing the cited step consumes.
///
/// ```
/// use proofcarry::progression::StaysClearOfZero;
///
/// // after one term the sum is 1, and after eleven it is still above a half
/// let _ = StaysClearOfZero::<1>::witness();
/// let _ = StaysClearOfZero::<11>::witness();
/// ```
pub struct StaysClearOfZero<const TERMS: usize>;

impl<const TERMS: usize> StaysClearOfZero<TERMS> {
    /// Hand over the number of terms, or refuse.
    pub const fn witness() -> Self {
        let sum = partial_sum(TERMS);
        assert!(!sum.0, "the partial sum went negative");
        // At least one half, written as `denominator - numerator <= numerator` so the
        // comparison cannot overflow: doubling a numerator near `usize::MAX` would.
        assert!(
            sum.2 - sum.1 <= sum.1,
            "the partial sum dropped below a half"
        );
        Self
    }

    /// The partial sum, as a directed fraction.
    pub const fn value() -> (bool, usize, usize) {
        partial_sum(TERMS)
    }
}

impl<const TERMS: usize> Copy for StaysClearOfZero<TERMS> {}
impl<const TERMS: usize> Clone for StaysClearOfZero<TERMS> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const TERMS: usize> crate::claims::sealed::Sealed for StaysClearOfZero<TERMS> {}
impl<const TERMS: usize> crate::claims::Claim for StaysClearOfZero<TERMS> {}

/// The cited step: the reciprocals of the primes in a class diverge.
///
/// This is the one place the proof leaves arithmetic. Everything before it is checked
/// here; this statement is Euler's and Dirichlet's, and it is what turns "a prime
/// turns up above every bound I tried" into "they never stop".
///
/// # Why the character is in it
///
/// `sum over primes of chi(p)/p` diverges *because* it equals a logarithm of
/// `L(1, chi)`, and `L(1, chi)` is neither zero nor infinite. The principal character
/// supplies the divergence and the other one has to stay finite — that is exactly what
/// `L(1, chi) = pi/4` buys. If the two classes had finitely many primes each the sum
/// would converge, so they do not.
pub const fn engine() -> Rule {
    Rule {
        says: "the reciprocals of the primes in each class modulo four diverge",
        status: "Euler for q = 4; Dirichlet (1837) in general, from L(1, chi) != 0",
    }
}

/// The partial reciprocal sum over one class, as a float — for tests and printing.
///
/// Not a claim: exact rationals overflow long before the sum makes its point, and the
/// point is made by the cited step, not by this. It exists so a sweep can watch both
/// classes climb together.
pub fn reciprocal_sum_in_class(remainder: usize, up_to: usize) -> f64 {
    let mut total = 0.0;
    let mut candidate = 2;
    while candidate <= up_to {
        if candidate % 4 == remainder && is_prime(candidate) {
            total += 1.0 / candidate as f64;
        }
        candidate += 1;
    }
    total
}

/// The character's value at a prime, as the sign it contributes to the sum.
///
/// `1` for primes one above a multiple of four, `-1` for primes three above. The two
/// classes are separated by nothing more than this sign, which is why the argument
/// needs a character at all.
pub fn sign_at(prime: usize) -> i64 {
    let value = ModFour::new().value(prime);
    if value.0 {
        -1
    } else if value.1 == 0 {
        0
    } else {
        1
    }
}

use crate::symbol::Rule;
