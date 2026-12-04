//! The beano in a base that is not two: what stays a bracket, and what becomes a polynomial.
//!
//! # The bracket survives any base
//!
//! `b` digits in base `beta` means
//!
//! ```text
//!   beta^(b - 1)  <=  n  <  beta^b          so      b - 1  <=  log_beta n  <  b
//! ```
//!
//! which is the beano's inequality with `2` replaced. Nothing about the bracket needed the base to be
//! two -- only the *convenience* did, because `2^(b-1)` is a shift.
//!
//! # The count is a step function, and its edges are roots
//!
//! `digits(n, beta)` is not a polynomial in `beta`; it is a staircase. But the **edges of the
//! staircase are roots**: `n` has exactly `d` digits in base `beta` precisely when
//!
//! ```text
//!   beta^(d-1)  <=  n  <  beta^d
//! ```
//!
//! so the boundary between "`d` digits" and "`d + 1` digits" is where `beta^d = n`. Digit-count
//! questions become questions about powers, and a power is a polynomial in the base.
//!
//! # And the digits themselves *are* a polynomial
//!
//! A fixed digit string read in base `beta` is
//!
//! ```text
//!   a0 + a1 beta + a2 beta^2 + ... + ak beta^k
//! ```
//!
//! -- a polynomial in the base whose degree is the length of the string. That is the honest sense in
//! which changing the base makes a polynomial: you are evaluating one.
//!
//! ```
//! use proofcarry::radix::{digits, value_of};
//!
//! // 1000 has four digits in base ten, and only two in base thirty-two, because 32^2 = 1024 > 1000
//! assert_eq!(digits(1000, 10), 4);
//! assert_eq!(digits(1000, 32), 2);
//! assert_eq!(digits(1024, 32), 3);
//! // least significant first, so 1, 0, 0, 0 is the polynomial 1*10^3
//! assert_eq!(value_of(&[0, 0, 0, 1], 10), 1000);
//! assert_eq!(value_of(&[0, 0, 0, 1], 7), 343);
//! ```

/// How many digits `n` has in base `base`, by repeated division.
///
/// ```
/// use proofcarry::radix::digits;
///
/// assert_eq!(digits(0, 10), 1);
/// assert_eq!(digits(9, 10), 1);
/// assert_eq!(digits(10, 10), 2);
/// assert_eq!(digits(255, 2), 8);
/// ```
pub const fn digits(n: u64, base: u64) -> u32 {
    assert!(base >= 2, "a base below two is not a base");
    let mut count = 1u32;
    let mut value = n;
    while value >= base {
        value /= base;
        count += 1;
    }
    count
}

/// `base` to the `exponent`, exactly.
pub const fn power(base: u64, exponent: u32) -> u64 {
    let mut result = 1u64;
    let mut index = 0u32;
    while index < exponent {
        result *= base;
        index += 1;
    }
    result
}

/// The digits of `n` in base `base`, least significant first. Returns the count written, and the
/// digits in a fixed buffer of `MAX` slots.
pub const fn digits_of<const MAX: usize>(n: u64, base: u64) -> (u32, [u8; MAX]) {
    assert!(
        base >= 2 && base <= 256,
        "the buffer holds one byte a digit"
    );
    let mut buffer = [0u8; MAX];
    let mut count = 0u32;
    let mut value = n;
    while (count as usize) < MAX {
        buffer[count as usize] = (value % base) as u8;
        value /= base;
        count += 1;
        if value == 0 {
            break;
        }
    }
    (count, buffer)
}

/// The number a digit string means in base `base`: the polynomial `a0 + a1 beta + ...`.
///
/// Least significant digit first, matching [`digits_of`], so `[0, 0, 0, 1]` in base ten is one
/// thousand and the sum is literally `a0 + a1 beta + a2 beta^2 + ...`.
pub const fn value_of(digit_string: &[u64], base: u64) -> u64 {
    let mut total = 0u64;
    let mut place = 1u64;
    let mut index = 0usize;
    while index < digit_string.len() {
        total += digit_string[index] * place;
        place *= base;
        index += 1;
    }
    total
}

/// The claim that **the digits and the value round trip**, in every base, for every number the sweep
/// reaches.
///
/// ```
/// use proofcarry::radix::DigitsRoundTrip;
///
/// let _ = DigitsRoundTrip::<512, 20>::witness();
/// assert!(DigitsRoundTrip::<512, 20>::holds_everywhere());
/// ```
pub struct DigitsRoundTrip<const UP_TO: u64, const MAX_BASE: u64>;

impl<const UP_TO: u64, const MAX_BASE: u64> DigitsRoundTrip<UP_TO, MAX_BASE> {
    /// Does writing the digits and reading them back return the number, for every base and number?
    pub const fn holds_everywhere() -> bool {
        let mut base = 2u64;
        while base <= MAX_BASE {
            let mut n = 0u64;
            while n < UP_TO {
                let (count, buffer) = digits_of::<64>(n, base);
                // read the digits back, least significant first
                let mut total = 0u64;
                let mut place = 1u64;
                let mut index = 0usize;
                while index < count as usize {
                    total += (buffer[index] as u64) * place;
                    place *= base;
                    index += 1;
                }
                if total != n {
                    return false;
                }
                n += 1;
            }
            base += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(UP_TO >= 2 && MAX_BASE >= 2, "a sweep needs room");
        assert!(
            Self::holds_everywhere(),
            "a number did not survive the round trip through its digits"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "digits are a polynomial in the base, and evaluating it undoes the split"
    }
}

/// The claim that the **bracket holds in every base**: `base^(d-1) <= n < base^d`.
///
/// This is the beano with `2` replaced, and the sweep is over bases as well as numbers -- the point
/// being that nothing about it was special to binary.
///
/// ```
/// use proofcarry::radix::BracketHoldsInEveryBase;
///
/// let _ = BracketHoldsInEveryBase::<256, 16>::witness();
/// assert_eq!(BracketHoldsInEveryBase::<256, 16>::edge_of(4, 10), 10_000);
/// ```
pub struct BracketHoldsInEveryBase<const UP_TO: u64, const MAX_BASE: u64>;

impl<const UP_TO: u64, const MAX_BASE: u64> BracketHoldsInEveryBase<UP_TO, MAX_BASE> {
    /// The edge between `d` and `d + 1` digits in base `base`: `base^d`.
    pub const fn edge_of(d: u32, base: u64) -> u64 {
        power(base, d)
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut base = 2u64;
        while base <= MAX_BASE {
            let mut n = 1u64;
            while n < UP_TO {
                let d = digits(n, base);
                // the count really does bracket the number
                if power(base, d - 1) > n || n >= power(base, d) {
                    panic!("the digit count did not bracket the number");
                }
                // and the edge is exactly where the count steps
                if n == power(base, d) {
                    panic!("a power of the base was counted with the wrong number of digits");
                }
                n += 1;
            }
            base += 1;
        }
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the digit count brackets the logarithm in every base, and the edges are powers"
    }
}

impl<const UP_TO: u64, const MAX_BASE: u64> Copy for DigitsRoundTrip<UP_TO, MAX_BASE> {}
impl<const UP_TO: u64, const MAX_BASE: u64> Clone for DigitsRoundTrip<UP_TO, MAX_BASE> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<const UP_TO: u64, const MAX_BASE: u64> Copy for BracketHoldsInEveryBase<UP_TO, MAX_BASE> {}
impl<const UP_TO: u64, const MAX_BASE: u64> Clone for BracketHoldsInEveryBase<UP_TO, MAX_BASE> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const UP_TO: u64, const MAX_BASE: u64> crate::claims::sealed::Sealed
    for DigitsRoundTrip<UP_TO, MAX_BASE>
{
}
impl<const UP_TO: u64, const MAX_BASE: u64> crate::claims::Claim
    for DigitsRoundTrip<UP_TO, MAX_BASE>
{
}
impl<const UP_TO: u64, const MAX_BASE: u64> crate::claims::sealed::Sealed
    for BracketHoldsInEveryBase<UP_TO, MAX_BASE>
{
}
impl<const UP_TO: u64, const MAX_BASE: u64> crate::claims::Claim
    for BracketHoldsInEveryBase<UP_TO, MAX_BASE>
{
}
