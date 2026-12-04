//! Big exponents by bits, and the divisor count that a competition memory gets wrong.
//!
//! # Two different tricks, often fused in memory
//!
//! **The bit trick is exponentiation by squaring.** An exponent `b` written in binary is read from
//! its top bit: each remaining bit squares the running value, and each set bit multiplies by `x`
//! once more. The cost is `bits(b) + popcount(b) - 2` multiplications -- *logarithmic* in the
//! exponent, and the bit length is exactly the price tag:
//!
//! ```text
//!   b = 13 = 1101      square, mul, square, square, mul      5 multiplications
//!   b = 4096 = 2^12    square, twelve times                 12 multiplications
//! ```
//!
//! **The divisor formula is a different trick, and has no bits in it.** If
//! `N = p1^a1 p2^a2 ... pk^ak` then `N^b = p1^(a1 b) ...`, so
//!
//! ```text
//!   d(N^b)  =  (a1 b + 1)(a2 b + 1) ... (ak b + 1)
//! ```
//!
//! -- a **polynomial in `b`, of degree equal to the number of primes**. That is where the degree comes
//! from, and it is why finitely many values of `b` determine the whole thing.
//!
//! # The claim that does not survive
//!
//! The version people remember -- *"`d(N^3)` determines `d(N)` up to two values"* -- is **false**, and
//! [`AtMostTwoIsFalse`] exhibits it rather than asserting it: three numbers with the same `d(N^3)`
//! and three different `d(N)`.
//!
//! ```
//! use proofcarry::divisors::{divisor_count, pow_by_squaring, multiplications};
//!
//! // 13 read off its bits, five multiplications
//! assert_eq!(pow_by_squaring(3, 13), 1_594_323);
//! assert_eq!(multiplications(13), 5);
//!
//! // N = p q r s gives d(N^3) = 64; N = p q^5 gives d(N^3) = 256
//! assert_eq!(divisor_count(&[1, 1, 1, 1], 3), 256);
//! assert_eq!(divisor_count(&[1, 1, 5], 3), 256);
//! assert_eq!(divisor_count(&[5, 5], 3), 256);
//! ```

/// `x` to the `exponent`, by squaring: the exponent is read as bits.
///
/// ```
/// use proofcarry::divisors::pow_by_squaring;
///
/// assert_eq!(pow_by_squaring(2, 10), 1024);
/// assert_eq!(pow_by_squaring(7, 1), 7);
/// assert_eq!(pow_by_squaring(9, 0), 1);
/// ```
pub const fn pow_by_squaring(base: u64, exponent: u64) -> u64 {
    let mut result = 1u64;
    let mut square = base;
    let mut bits = exponent;
    while bits > 0 {
        if bits & 1 == 1 {
            result *= square;
        }
        square *= square;
        bits >>= 1;
    }
    result
}

/// How many bits an exponent has.
pub const fn bits(exponent: u64) -> u32 {
    let mut count = 0u32;
    let mut value = exponent;
    while value > 0 {
        count += 1;
        value >>= 1;
    }
    count
}

/// How many set bits an exponent has.
pub const fn popcount(exponent: u64) -> u32 {
    let mut count = 0u32;
    let mut value = exponent;
    while value > 0 {
        count += (value & 1) as u32;
        value >>= 1;
    }
    count
}

/// The cost, in multiplications, of squaring one's way to `x^exponent`.
///
/// One squaring per bit after the top one, plus one multiply per set bit after the top one.
pub const fn multiplications(exponent: u64) -> u32 {
    if exponent == 0 {
        return 0;
    }
    bits(exponent) + popcount(exponent) - 2
}

/// `d(N^b)` from the exponents of `N`: the product of `a_i b + 1`.
///
/// ```
/// use proofcarry::divisors::divisor_count;
///
/// // N = p^2 q^3, so d(N) = 3 * 4 = 12 and d(N^2) = 5 * 7 = 35
/// assert_eq!(divisor_count(&[2, 3], 1), 12);
/// assert_eq!(divisor_count(&[2, 3], 2), 35);
/// assert_eq!(divisor_count(&[2, 3], 3), 70);
/// ```
pub const fn divisor_count(exponents: &[u32], power: u32) -> u64 {
    let mut product = 1u64;
    let mut index = 0usize;
    while index < exponents.len() {
        product *= (exponents[index] as u64) * (power as u64) + 1;
        index += 1;
    }
    product
}

/// The claim that `d(N^b)` is a **polynomial of degree equal to the number of primes**.
///
/// The degree is the count of prime factors, and the leading coefficient is their product: both read
/// off the same factorisation that produced the values.
///
/// ```
/// use proofcarry::divisors::DegreeIsThePrimeCount;
///
/// let _ = DegreeIsThePrimeCount::witness();
/// // two primes, so degree two
/// assert_eq!(DegreeIsThePrimeCount::degree_of(&[2, 3]), 2);
/// // and the leading coefficient is 2 * 3 = 6
/// assert_eq!(DegreeIsThePrimeCount::leading_of(&[2, 3]), 6);
/// ```
pub struct DegreeIsThePrimeCount;

impl DegreeIsThePrimeCount {
    /// How many primes: the degree of the divisor polynomial.
    pub const fn degree_of(exponents: &[u32]) -> usize {
        exponents.len()
    }

    /// The leading coefficient: the product of the exponents.
    pub const fn leading_of(exponents: &[u32]) -> u64 {
        let mut product = 1u64;
        let mut index = 0usize;
        while index < exponents.len() {
            product *= exponents[index] as u64;
            index += 1;
        }
        product
    }

    /// Hand over the claim, or refuse.
    ///
    /// The check: the second difference of a degree-`k` polynomial is a polynomial of degree
    /// `k - 2`, so the `k`-th difference of a degree-`k` polynomial is **constant**. Watched here on
    /// three factorisations of different lengths.
    pub const fn witness() -> Self {
        // one prime: degree one, so the first difference is constant
        let one = [3u32];
        let first = [
            divisor_count(&one, 0),
            divisor_count(&one, 1),
            divisor_count(&one, 2),
            divisor_count(&one, 3),
        ];
        assert!(
            first[1] - first[0] == first[2] - first[1]
                && first[2] - first[1] == first[3] - first[2],
            "a degree-one divisor polynomial did not have a constant first difference"
        );
        // two primes: degree two, so the second difference is constant
        let two = [2u32, 3];
        let second = [
            divisor_count(&two, 0),
            divisor_count(&two, 1),
            divisor_count(&two, 2),
            divisor_count(&two, 3),
        ];
        let d1 = [
            second[1] - second[0],
            second[2] - second[1],
            second[3] - second[2],
        ];
        assert!(
            d1[1] - d1[0] == d1[2] - d1[1],
            "a degree-two divisor polynomial did not have constant second difference"
        );
        // three primes: degree three, so the third difference is constant
        let three = [1u32, 2, 4];
        let third = [
            divisor_count(&three, 0),
            divisor_count(&three, 1),
            divisor_count(&three, 2),
            divisor_count(&three, 3),
            divisor_count(&three, 4),
        ];
        let e1 = [
            third[1] - third[0],
            third[2] - third[1],
            third[3] - third[2],
            third[4] - third[3],
        ];
        let e2 = [e1[1] - e1[0], e1[2] - e1[1], e1[3] - e1[2]];
        assert!(
            e2[1] - e2[0] == e2[2] - e2[1],
            "a degree-three divisor polynomial did not have constant third difference"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "d(N^b) is a polynomial in b whose degree is the number of primes in N"
    }
}

/// The claim that **`d(N^3)` does not determine `d(N)` up to two values** -- it takes three.
///
/// Three exponent tuples, the same `d(N^3)`, three different `d(N)`. Every number below is computed
/// from the tuples; none is typed in.
///
/// ```
/// use proofcarry::divisors::AtMostTwoIsFalse;
///
/// let _ = AtMostTwoIsFalse::witness();
/// assert_eq!(AtMostTwoIsFalse::shared_power_count(), 256);
/// assert_eq!(AtMostTwoIsFalse::distinct_counts(), 3);
/// ```
pub struct AtMostTwoIsFalse;

impl AtMostTwoIsFalse {
    /// The three factorisations, as exponent tuples.
    const CASES: [&'static [u32]; 3] = [&[1, 1, 1, 1], &[1, 1, 5], &[5, 5]];

    /// The `d(N^3)` they all share.
    pub const fn shared_power_count() -> u64 {
        divisor_count(Self::CASES[0], 3)
    }

    /// How many distinct `d(N)` they produce.
    pub const fn distinct_counts() -> usize {
        let counts = [
            divisor_count(Self::CASES[0], 1),
            divisor_count(Self::CASES[1], 1),
            divisor_count(Self::CASES[2], 1),
        ];
        let mut distinct = 0usize;
        let mut index = 0usize;
        while index < counts.len() {
            let mut seen_earlier = false;
            let mut earlier = 0usize;
            while earlier < index {
                if counts[earlier] == counts[index] {
                    seen_earlier = true;
                }
                earlier += 1;
            }
            if !seen_earlier {
                distinct += 1;
            }
            index += 1;
        }
        distinct
    }

    /// Hand over the counterexample, or refuse.
    pub const fn witness() -> Self {
        // all three really do share the same d(N^3)
        assert!(
            divisor_count(Self::CASES[1], 3) == Self::shared_power_count()
                && divisor_count(Self::CASES[2], 3) == Self::shared_power_count(),
            "the three factorisations did not share d(N^3)"
        );
        // and they really do give three different d(N)
        assert!(
            Self::distinct_counts() == 3,
            "fewer than three distinct counts, so the counterexample is not one"
        );
        Self
    }

    /// The three `d(N)` values, in order.
    pub const fn the_three() -> [u64; 3] {
        [
            divisor_count(Self::CASES[0], 1),
            divisor_count(Self::CASES[1], 1),
            divisor_count(Self::CASES[2], 1),
        ]
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "d(N^3) does not determine d(N) up to two values: three is enough to break it"
    }
}

impl Copy for DegreeIsThePrimeCount {}
impl Clone for DegreeIsThePrimeCount {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for AtMostTwoIsFalse {}
impl Clone for AtMostTwoIsFalse {
    fn clone(&self) -> Self {
        *self
    }
}

impl crate::claims::sealed::Sealed for DegreeIsThePrimeCount {}
impl crate::claims::Claim for DegreeIsThePrimeCount {}
impl crate::claims::sealed::Sealed for AtMostTwoIsFalse {}
impl crate::claims::Claim for AtMostTwoIsFalse {}
