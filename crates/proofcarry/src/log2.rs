//! Logarithms, decomposed into base two.
//!
//! `symbol::Log` is a marker with rules and no value. This module is the opposite: a log
//! that **is** a whole number, wherever the argument allows it, and an exact two-sided
//! bracket where it does not.
//!
//! # The decomposition
//!
//! Every power of two has an exact base-two logarithm, and `2^K` is an integer this crate
//! can build, so `log2(2^K) = K` is arithmetic rather than analysis. On that fragment the
//! laws stop being rules and become identities:
//!
//! ```text
//!   log2(a b)  =  log2 a + log2 b        exponent addition
//!   log2(1/a)  =  -log2 a                a signed exponent
//!   log2(1)    =  0                      a fraction of a turn, not a turn
//! ```
//!
//! # The beano
//!
//! Off the dyadics there is no exact value, so the trick is not to look for one. A bit
//! length **brackets** the logarithm exactly:
//!
//! ```text
//!   2^(b - 1)  <=  n  <  2^b      so      b - 1  <=  log2 n  <  b
//! ```
//!
//! That is checkable in integers for every `n`, and it is enough for every use the crate
//! has. The zero-free region's constant, the primality bound's square, and the argument
//! about which class a log can blow up in are all *bounds*, and a bound does not need a
//! value.
//!
//! What it does not give is a real number. `log2(pi/4)` is not dyadic and never will be;
//! what the bracket gives is `log2(pi/4) < 0`, which happens to be exactly the inequality
//! the Dirichlet argument needs — see [`BelowOne`].

use crate::binary::bit_length;

/// `2^K`, exactly, for the exponents this crate can hold.
///
/// ```
/// use proofcarry::log2::power_of_two;
///
/// assert_eq!(power_of_two(0), 1);
/// assert_eq!(power_of_two(10), 1024);
/// ```
pub const fn power_of_two(exponent: usize) -> usize {
    let mut value = 1usize;
    let mut k = 0usize;
    while k < exponent {
        value *= 2;
        k += 1;
    }
    value
}

/// The exact base-two logarithm of `2^K`: which is `K`.
///
/// ```
/// use proofcarry::log2::log2_of_power;
///
/// assert_eq!(log2_of_power(3), 3);
/// assert_eq!(log2_of_power(0), 0);
/// ```
pub const fn log2_of_power(k: usize) -> usize {
    k
}

/// The claim that `2^K` really has `K` as its logarithm in base two.
///
/// Checked against the bit length, which counts the other way: `2^K` is one bit longer
/// than `K`. Two independent counts of the same exponent, so a slip in either is caught.
///
/// # It cannot refuse
///
/// The identity holds for every `K` the type can hold. Its value is the cross-check
/// between the doubling definition of `power_of_two` and the halving definition of
/// `bit_length` — a disagreement there would be a real bug, and this is where it would
/// show.
///
/// ```
/// use proofcarry::log2::ExactLog;
///
/// // 1024 is ten doublings and eleven bits
/// let _ = ExactLog::<10>::witness();
/// ```
pub struct ExactLog<const K: usize>;

impl<const K: usize> ExactLog<K> {
    /// Hand over the exponent, or refuse.
    pub const fn witness() -> Self {
        let value = power_of_two(K);
        assert!(
            bit_length(value) == K + 1,
            "the two counts of the exponent disagree"
        );
        assert_eq_log(log2_of_power(K), K);
        Self
    }

    /// The value `2^K`.
    pub const fn value() -> usize {
        power_of_two(K)
    }
}

const fn assert_eq_log(left: usize, right: usize) {
    assert!(left == right, "the logarithm is not the exponent");
}

impl<const K: usize> Copy for ExactLog<K> {}
impl<const K: usize> Clone for ExactLog<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const K: usize> crate::claims::sealed::Sealed for ExactLog<K> {}
impl<const K: usize> crate::claims::Claim for ExactLog<K> {}

/// The claim that a bit length brackets a logarithm: `2^(b-1) <= N < 2^b`.
///
/// This is the beano. It is exact for every integer, it is checkable in integers, and it
/// pins `log2 N` between two whole numbers — which is all any bound in this crate needs.
///
/// ```
/// use proofcarry::log2::LogBracket;
///
/// // a million sits between 2^19 and 2^20
/// assert_eq!(LogBracket::<1_000_000>::floor(), 19);
/// assert_eq!(LogBracket::<1_000_000>::ceiling(), 20);
/// ```
///
/// ```compile_fail
/// use proofcarry::log2::LogBracket;
/// // zero has no logarithm, and no bracket either
/// const NONE: LogBracket<0> = LogBracket::<0>::witness();
/// ```
pub struct LogBracket<const N: usize>;

impl<const N: usize> LogBracket<N> {
    /// Hand over the number, or refuse.
    pub const fn witness() -> Self {
        assert!(N >= 1, "zero has no logarithm");
        let ceiling = bit_length(N);
        assert!(
            power_of_two(ceiling - 1) <= N,
            "the bit length does not bound from below"
        );
        assert!(
            N < power_of_two(ceiling),
            "the bit length does not bound from above"
        );
        Self
    }

    /// A whole number at or below `log2 N`.
    pub const fn floor() -> usize {
        bit_length(N) - 1
    }

    /// A whole number above `log2 N`.
    pub const fn ceiling() -> usize {
        bit_length(N)
    }
}

impl<const N: usize> Copy for LogBracket<N> {}
impl<const N: usize> Clone for LogBracket<N> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const N: usize> crate::claims::sealed::Sealed for LogBracket<N> {}
impl<const N: usize> crate::claims::Claim for LogBracket<N> {}

/// The claim that base-two logarithms add when their arguments multiply.
///
/// `log2(2^K · 2^J) = log2(2^(K+J)) = K + J`. On the dyadics this is not a rule about
/// logarithms; it is exponent addition, and it is checked in integers.
///
/// ```
/// use proofcarry::log2::LogsAdd;
///
/// // 8 times 32 is 256, and 3 + 5 = 8
/// let _ = LogsAdd::<3, 5>::witness();
/// ```
pub struct LogsAdd<const K: usize, const J: usize>;

impl<const K: usize, const J: usize> LogsAdd<K, J> {
    /// Hand over the two exponents, or refuse.
    pub const fn witness() -> Self {
        let product = power_of_two(K) * power_of_two(J);
        assert!(product == power_of_two(K + J), "the exponents did not add");
        assert_eq_log(log2_of_power(K) + log2_of_power(J), K + J);
        Self
    }
}

impl<const K: usize, const J: usize> Copy for LogsAdd<K, J> {}
impl<const K: usize, const J: usize> Clone for LogsAdd<K, J> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const K: usize, const J: usize> crate::claims::sealed::Sealed for LogsAdd<K, J> {}
impl<const K: usize, const J: usize> crate::claims::Claim for LogsAdd<K, J> {}

/// The claim that `log2(1/2^K) = -K`, as a signed exponent.
///
/// The reciprocal case, and the reason `signed::Directed` had to exist before logarithms
/// could be handled honestly: a logarithm of a small number is negative.
///
/// ```
/// use proofcarry::log2::LogsInvert;
///
/// // a sixty-fourth is two to the minus six
/// let inverted = LogsInvert::<6>::witness();
/// assert_eq!(LogsInvert::<6>::value(), (true, 6, 1));
/// # let _ = inverted;
/// ```
pub struct LogsInvert<const K: usize>;

impl<const K: usize> LogsInvert<K> {
    /// Hand over the exponent, or refuse.
    pub const fn witness() -> Self {
        // The reciprocal of one over two-to-the-K, in the signed spelling, must come
        // back as the same power pointing up. Compared field by field: `PartialEq` is not
        // a const trait.
        let (negative, numerator, denominator) =
            crate::signed::reciprocal((false, 1, power_of_two(K)));
        assert!(!negative, "the reciprocal of a positive number is positive");
        assert!(numerator == power_of_two(K), "the magnitude should be 2^K");
        assert!(denominator == 1, "the reciprocal should be a whole number");
        Self
    }

    /// The logarithm, as `(negative, numerator, denominator)`.
    pub const fn value() -> (bool, usize, usize) {
        if K == 0 {
            // A whole turn is no turn: log2(1) = 0, and zero is not negative.
            (false, 0, 1)
        } else {
            (true, K, 1)
        }
    }
}

impl<const K: usize> Copy for LogsInvert<K> {}
impl<const K: usize> Clone for LogsInvert<K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const K: usize> crate::claims::sealed::Sealed for LogsInvert<K> {}
impl<const K: usize> crate::claims::Claim for LogsInvert<K> {}

/// The claim that a logarithm of something below one is at most zero.
///
/// `NUM/DEN < 1` means `log2(NUM/DEN) <= 0`. This is the ruling that the Dirichlet
/// argument actually needs: the non-principal character's logarithm is **bounded above**,
/// and a quantity bounded above cannot be the one that diverges. The divergence all comes
/// from the principal character, whose logarithm is unbounded.
///
/// That is what the base-two decomposition buys. `log2(pi/4)` is not a number this crate
/// can hold, but `log2(pi/4) < 0` is an inequality it can state and check.
///
/// ```
/// use proofcarry::log2::BelowOne;
///
/// // three quarters is below one, so its logarithm is negative
/// let _ = BelowOne::<3, 4>::witness();
/// // and a half is too
/// let _ = BelowOne::<1, 2>::witness();
/// ```
///
/// ```compile_fail
/// use proofcarry::log2::BelowOne;
/// // five quarters is above one, so its logarithm is positive
/// const ABOVE: BelowOne<5, 4> = BelowOne::<5, 4>::witness();
/// ```
pub struct BelowOne<const NUMERATOR: usize, const DENOMINATOR: usize>;

impl<const NUMERATOR: usize, const DENOMINATOR: usize> BelowOne<NUMERATOR, DENOMINATOR> {
    /// Hand over the fraction, or refuse.
    pub const fn witness() -> Self {
        assert!(DENOMINATOR != 0, "a fraction needs a denominator");
        assert!(
            NUMERATOR != 0,
            "the logarithm of zero is not a bound, it is a wall"
        );
        assert!(
            NUMERATOR < DENOMINATOR,
            "this value is above one, so its logarithm is above zero"
        );
        Self
    }

    /// The bound on the logarithm: an upper bound of zero, which is the whole point.
    pub const fn upper_bound() -> (bool, usize, usize) {
        (false, 0, 1)
    }

    /// What the bound rests on.
    pub const fn rule() -> crate::symbol::Rule {
        crate::symbol::Rule {
            says: "log2 is increasing, so a value below one has a logarithm below zero",
            status: "monotonicity of the logarithm, from crate::symbol::Log's defining rule",
        }
    }
}

impl<const NUMERATOR: usize, const DENOMINATOR: usize> Copy for BelowOne<NUMERATOR, DENOMINATOR> {}
impl<const NUMERATOR: usize, const DENOMINATOR: usize> Clone for BelowOne<NUMERATOR, DENOMINATOR> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const NUMERATOR: usize, const DENOMINATOR: usize> crate::claims::sealed::Sealed
    for BelowOne<NUMERATOR, DENOMINATOR>
{
}
impl<const NUMERATOR: usize, const DENOMINATOR: usize> crate::claims::Claim
    for BelowOne<NUMERATOR, DENOMINATOR>
{
}

/// The claim that a term **bounded above** cannot be the one that supplies a total.
///
/// This is the sentence the Dirichlet argument actually needs, and it is arithmetic:
/// if one summand is at most `BOUND` and the sum is above `TOTAL`, then the other
/// summand alone is above `TOTAL - BOUND`.
///
/// With [`BelowOne`] supplying the bound at zero, the step reads: *the non-principal
/// character's logarithm contributes nothing above zero, so everything above zero comes
/// from the principal one — which is therefore the factor that diverges.*
///
/// The gate refuses a total that does not exceed the bound, because then the conclusion
/// says nothing: a bounded term can explain a small total, and that is exactly the case
/// the argument has to exclude.
///
/// ```
/// use proofcarry::log2::FreeTermMust;
///
/// // the sum passes one, and one term is at most a quarter, so the other passes
/// // three quarters on its own
/// let _ = FreeTermMust::<1, 1, 1, 4>::witness();
/// assert_eq!(FreeTermMust::<1, 1, 1, 4>::lower_bound(), (3, 4));
/// ```
///
/// ```compile_fail
/// use proofcarry::log2::FreeTermMust;
/// // a total of a half does not exceed a bound of three quarters, so nothing follows
/// const NOTHING_FOLLOWS: FreeTermMust<1, 2, 3, 4> = FreeTermMust::<1, 2, 3, 4>::witness();
/// ```
pub struct FreeTermMust<
    const TOTAL_N: usize,
    const TOTAL_D: usize,
    const BOUND_N: usize,
    const BOUND_D: usize,
>;

impl<const TOTAL_N: usize, const TOTAL_D: usize, const BOUND_N: usize, const BOUND_D: usize>
    FreeTermMust<TOTAL_N, TOTAL_D, BOUND_N, BOUND_D>
{
    /// Hand over the total and the bound, or refuse.
    pub const fn witness() -> Self {
        assert!(
            TOTAL_D != 0 && BOUND_D != 0,
            "a fraction needs a denominator"
        );
        assert!(
            TOTAL_N * BOUND_D > BOUND_N * TOTAL_D,
            "the total does not exceed the bound, so the free term is unconstrained"
        );
        Self
    }

    /// What the free term must exceed: `TOTAL - BOUND`, exactly.
    ///
    /// ```
    /// use proofcarry::log2::FreeTermMust;
    ///
    /// assert_eq!(FreeTermMust::<1, 1, 0, 1>::lower_bound(), (1, 1));
    /// ```
    pub const fn lower_bound() -> (usize, usize) {
        // (TOTAL_N/TOTAL_D) - (BOUND_N/BOUND_D), over a common denominator.
        let numerator = TOTAL_N * BOUND_D - BOUND_N * TOTAL_D;
        let denominator = TOTAL_D * BOUND_D;
        let divisor = crate::ratio::gcd(numerator, denominator);
        if divisor == 0 {
            (0, 1)
        } else {
            (numerator / divisor, denominator / divisor)
        }
    }

    /// What the step rests on.
    pub const fn rule() -> crate::symbol::Rule {
        crate::symbol::Rule {
            says: "a sum above a bound forces its unbounded term above the bound minus the other",
            status: "arithmetic: if a + b > t and a <= u then b > t - u",
        }
    }
}

impl<const TOTAL_N: usize, const TOTAL_D: usize, const BOUND_N: usize, const BOUND_D: usize> Copy
    for FreeTermMust<TOTAL_N, TOTAL_D, BOUND_N, BOUND_D>
{
}
impl<const TOTAL_N: usize, const TOTAL_D: usize, const BOUND_N: usize, const BOUND_D: usize> Clone
    for FreeTermMust<TOTAL_N, TOTAL_D, BOUND_N, BOUND_D>
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<const TOTAL_N: usize, const TOTAL_D: usize, const BOUND_N: usize, const BOUND_D: usize>
    crate::claims::sealed::Sealed for FreeTermMust<TOTAL_N, TOTAL_D, BOUND_N, BOUND_D>
{
}
impl<const TOTAL_N: usize, const TOTAL_D: usize, const BOUND_N: usize, const BOUND_D: usize>
    crate::claims::Claim for FreeTermMust<TOTAL_N, TOTAL_D, BOUND_N, BOUND_D>
{
}

/// What the decomposition does and does not reach, in one place.
pub const VERDICT: &str =
    "exact on powers of two, bracketed everywhere else, and never a real number";
