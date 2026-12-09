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
//! what the bracket gives is a whole-number trap around an integer's logarithm, and
//! [`BelowOne`] checks the hypothesis — a fraction below one — whose logarithm monotonicity
//! puts at most zero. That is exactly the inequality the Dirichlet argument needs.

use crate::binary::bit_length;
use maph_macros::maph;

/// `2^K`, exactly, for the exponents this crate can hold.
///
/// ```
/// use maph::log2::power_of_two;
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
/// It takes the **exponent** and hands it back, which is worth saying plainly: a caller holding a *value* and asking
/// for its logarithm wants [`bit_length`](crate::binary::bit_length), which counts by halving. Reading this function
/// as "compute the logarithm of this number" gives the number, not its logarithm, and the answer looks plausible for
/// exactly long enough to be wrong.
///
/// ```
/// use maph::log2::log2_of_power;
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
/// use maph::log2::ExactLog;
///
/// // 1024 is ten doublings and eleven bits
/// let _ = ExactLog::<10>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct ExactLog<const K: usize>;

impl<const K: usize> ExactLog<K> {
    /// Hand over the exponent, or refuse.
    pub const fn witness() -> Self {
        let value = power_of_two(K);
        assert!(
            bit_length(value) == K + 1,
            "the two counts of the exponent disagree"
        );
        Self
    }

    /// The value `2^K`.
    pub const fn value() -> usize {
        power_of_two(K)
    }
}

/// The claim that a bit length brackets a logarithm: `2^(b-1) <= N < 2^b`.
///
/// This is the beano. It is exact for every integer, it is checkable in integers, and it
/// pins `log2 N` between two whole numbers — which is all any bound in this crate needs.
///
/// ```
/// use maph::log2::LogBracket;
///
/// // a million sits between 2^19 and 2^20
/// assert_eq!(LogBracket::<1_000_000>::floor(), 19);
/// assert_eq!(LogBracket::<1_000_000>::ceiling(), 20);
/// ```
///
/// ```compile_fail
/// use maph::log2::LogBracket;
/// // zero has no logarithm, and no bracket either
/// const NONE: LogBracket<0> = LogBracket::<0>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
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

/// The claim that base-two logarithms add when their arguments multiply.
///
/// `log2(2^K · 2^J) = log2(2^(K+J)) = K + J`. On the dyadics this is not a rule about
/// logarithms; it is exponent addition, and it is checked in integers.
///
/// A `fn` rather than a `struct`, because the rule on [`crate::logarithm`] has to **call** it: an edge in the graph
/// is a call, and a `struct` claim's only entry point is `::witness()`, which the rule graph does not read.
///
/// ```
/// use maph::log2::the_logs_add;
///
/// // 8 times 32 is 256, and 3 + 5 = 8
/// the_logs_add::<3, 5>();
/// ```
#[maph(plain = true, subject = crate::subject::Analysis)]
pub const fn the_logs_add<const K: usize, const J: usize>() {
    let product = power_of_two(K) * power_of_two(J);
    assert!(product == power_of_two(K + J), "the exponents did not add");
    // the second count is by **halving**, because the first one was by doubling: `log2_of_power` hands back the
    // exponent it was given, so comparing it with `K + J` would be comparing the answer with itself
    assert!(
        crate::binary::bit_length(product) - 1 == K + J,
        "the doubling count and the halving count disagreed"
    );
}

const _: () = the_logs_add::<0, 0>();
const _: () = the_logs_add::<3, 5>();
const _: () = the_logs_add::<10, 10>();

/// The claim that `log2(1/2^K) = -K`, as a signed exponent.
///
/// The reciprocal case, and the reason `signed::Directed` had to exist before logarithms
/// could be handled honestly: a logarithm of a small number is negative.
///
/// ```
/// use maph::log2::{the_logs_invert, the_logs_inverted_value};
///
/// // a sixty-fourth is two to the minus six
/// the_logs_invert::<6>();
/// assert_eq!(the_logs_inverted_value::<6>(), (true, 6, 1));
/// ```
#[maph(plain = true, subject = crate::subject::Analysis)]
pub const fn the_logs_invert<const K: usize>() {
    // The reciprocal of one over two-to-the-K, in the signed spelling, must come
    // back as the same power pointing up. Compared field by field: `PartialEq` is not
    // a const trait.
    let (negative, numerator, denominator) = crate::signed::reciprocal((false, 1, power_of_two(K)));
    assert!(!negative, "the reciprocal of a positive number is positive");
    assert!(numerator == power_of_two(K), "the magnitude should be 2^K");
    assert!(denominator == 1, "the reciprocal should be a whole number");
}

const _: () = the_logs_invert::<0>();
const _: () = the_logs_invert::<1>();
const _: () = the_logs_invert::<6>();

/// The logarithm `log2(1/2^K)`, as `(negative, numerator, denominator)`.
pub const fn the_logs_inverted_value<const K: usize>() -> (bool, usize, usize) {
    if K == 0 {
        // A whole turn is no turn: log2(1) = 0, and zero is not negative.
        (false, 0, 1)
    } else {
        (true, K, 1)
    }
}

/// The claim that `NUMERATOR/DENOMINATOR` is **strictly between zero and one** — the
/// hypothesis, not the logarithm.
///
/// `NUM/DEN < 1` is arithmetic, and it is what this type checks. The step from there to
/// `log2(NUM/DEN) < 0` is monotonicity of the logarithm, which is a rule: [`BelowOne::rule`]
/// states it and [`BelowOne::upper_bound`] returns the bound the rule supplies. Nothing here
/// evaluates a logarithm — `log2(3/4)` is not a number this crate can hold.
///
/// That is the ruling the Dirichlet argument needs: the non-principal character's logarithm is
/// **bounded above**, so a quantity bounded above cannot be the one that diverges. The
/// divergence comes from the principal character, whose logarithm is unbounded.
///
/// ```
/// use maph::log2::BelowOne;
///
/// // three quarters is below one, so monotonicity puts its logarithm below zero
/// let _ = BelowOne::<3, 4>::witness();
/// // and a half is too
/// let _ = BelowOne::<1, 2>::witness();
/// ```
///
/// ```compile_fail
/// use maph::log2::BelowOne;
/// // five quarters is above one, so the hypothesis fails
/// const ABOVE: BelowOne<5, 4> = BelowOne::<5, 4>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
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
            "this value is above one, so the hypothesis fails"
        );
        Self
    }

    /// The logarithmic bound the rule supplies: zero, loose but universal.
    ///
    /// This is not a computed value. The checked part is the hypothesis, and the bound is
    /// monotonicity's; the call to [`BelowOne::witness`] is what stops the bound from being
    /// handed out for a fraction that never passed it.
    pub const fn upper_bound() -> (bool, usize, usize) {
        Self::witness();
        (false, 0, 1)
    }

    /// What the bound rests on.
    pub const fn rule() -> crate::symbol::Rule {
        crate::symbol::Rule {
            says: "log2 is increasing, so a value below one has a logarithm below zero",
            status: "monotonicity of the logarithm, from crate::symbol::Log's defining rule",
            claim: "",
        }
    }
}

/// The claim that a term **bounded above** cannot be the one that supplies a total.
///
/// The inputs are the total, the bound on the bounded term, and the free term itself. If the
/// free term plus the bound clears the total, then the free term alone is above
/// `TOTAL - BOUND`. All three numbers are inputs, so the conclusion is about a term the gate
/// has actually seen.
///
/// With [`BelowOne`] supplying the bound at zero, the arrangement reads: *the bounded
/// contributor can supply at most zero, so anything the total demands above zero has to come
/// from the free term — which is therefore the factor that diverges.*
///
/// The gate refuses a total that does not exceed the bound — then the lower bound is not
/// positive and the conclusion says nothing — and a free term that does not clear the total
/// together with the bound.
///
/// ```
/// use maph::log2::FreeTermMust;
///
/// // a total of one, a term capped at a quarter, and a free term of one:
/// // 1 + 1/4 > 1, so the free term alone is above three quarters
/// let _ = FreeTermMust::<1, 1, 1, 4, 1, 1>::witness();
/// assert_eq!(FreeTermMust::<1, 1, 1, 4, 1, 1>::lower_bound(), (3, 4));
/// ```
///
/// ```compile_fail
/// use maph::log2::FreeTermMust;
/// // a total of a half does not exceed a bound of three quarters, so nothing follows
/// const NOTHING_FOLLOWS: FreeTermMust<1, 2, 3, 4, 1, 1> =
///     FreeTermMust::<1, 2, 3, 4, 1, 1>::witness();
/// ```
///
/// ```compile_fail
/// use maph::log2::FreeTermMust;
/// // a free term of a half with a bound of a quarter is short of a total of one
/// const SHORT: FreeTermMust<1, 1, 1, 4, 1, 2> = FreeTermMust::<1, 1, 1, 4, 1, 2>::witness();
/// ```
#[maph(subject = crate::subject::Analysis)]
pub struct FreeTermMust<
    const TOTAL_N: usize,
    const TOTAL_D: usize,
    const BOUND_N: usize,
    const BOUND_D: usize,
    const FREE_N: usize,
    const FREE_D: usize,
>;

impl<
    const TOTAL_N: usize,
    const TOTAL_D: usize,
    const BOUND_N: usize,
    const BOUND_D: usize,
    const FREE_N: usize,
    const FREE_D: usize,
> FreeTermMust<TOTAL_N, TOTAL_D, BOUND_N, BOUND_D, FREE_N, FREE_D>
{
    /// Hand over the total, the bound and the free term, or refuse.
    pub const fn witness() -> Self {
        assert!(
            TOTAL_D != 0 && BOUND_D != 0 && FREE_D != 0,
            "a fraction needs a denominator"
        );
        assert!(
            TOTAL_N * BOUND_D > BOUND_N * TOTAL_D,
            "the total does not exceed the bound, so the free term is unconstrained"
        );
        // free + bound > total, cross-multiplied against positive denominators:
        // (FREE_N/BOUND_D + BOUND_N/FREE_D) / (FREE_D*BOUND_D) > TOTAL_N / TOTAL_D.
        assert!(
            (FREE_N * BOUND_D + BOUND_N * FREE_D) * TOTAL_D > TOTAL_N * FREE_D * BOUND_D,
            "the free term does not clear the total with the bound, so nothing follows"
        );
        Self
    }

    /// What the free term must exceed: `TOTAL - BOUND`, exactly.
    ///
    /// ```
    /// use maph::log2::FreeTermMust;
    ///
    /// assert_eq!(FreeTermMust::<1, 1, 0, 1, 2, 1>::lower_bound(), (1, 1));
    /// ```
    pub const fn lower_bound() -> (usize, usize) {
        Self::witness();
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
            says: "a free term that clears a total with a bounded term is itself above the total minus the bound",
            status: "arithmetic: if a <= u and a + b > t then b > t - u",
            claim: "",
        }
    }
}

/// What the decomposition does and does not reach, in one place.
pub const VERDICT: &str =
    "exact on powers of two, bracketed everywhere else, and never a real number";
