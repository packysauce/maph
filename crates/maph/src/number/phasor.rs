//! Phasors at a fixed scale: a point on the circle, and the disc it is certainly inside.
//!
//! Three modules in this crate say the same thing in three ways. [`crate::exp`] refuses to compute
//! `e^(i theta)` — a series with a truncation and an error term is not the exponential. [`crate::turn`]
//! records `sin` and `cos` as relations, exact at the four quarter turns and silent everywhere else.
//! [`crate::double`] lists `sin`, `exp` and `ln` among the calls a `const fn` is not allowed to make.
//! That is one position, not three: **the crate names these functions and does not evaluate them.**
//!
//! This module takes the other side, and it is a table rather than a function because a table is what
//! the refusal leaves room for. A rule may not contain a decimal; a bitstream may contain a table,
//! provided every entry carries the disc it was computed to.
//!
//! # What is borrowed, and what is new
//!
//! Borrowed: the carrier ([`Fix`]), the multiply ([`crate::fix::multiply`]), the division by a whole
//! ([`crate::fix::divide_by_whole`]), and the scale's convention — `2^-FRAC`, floored.
//!
//! New: the first numeric `pi`, `ln`, `sin` and `cos` in the crate. They are private, because
//! [`crate::symbol::pi`] is the *name* of pi and this is a *value* of it, and a name and a value are
//! different claims. The one claim that leaves this module is about the table: the worst row is inside
//! [`TARGET`], which is checked when the crate builds.
//!
//! # The construction
//!
//! Three series, each with an integer remainder bound, all `const fn`:
//!
//! ```text
//!   pi/4      =  4 atan(1/5) - atan(1/239)      Machin; each atan alternates
//!   ln n      =  2 (t + t^3/3 + t^5/5 + ...)    t = (n - 1)/(n + 1); geometric
//!   sin, cos  =  Taylor, after the angle is reduced modulo one turn
//! ```
//!
//! and then the integers' own structure does the rest: `ln(ab) = ln a + ln b`, so
//! `e^(-i d ln n)` factors over the primes. A table of `N` rotations costs `pi(N)` series and
//! `N - pi(N)` complex multiplies, and `pi(64) = 18`.
//!
//! That is the Euler product in the only ring the machine has, and [`crate::zeta`]'s
//! `the_product_collects_each_number_once` is the same statement about the same factors.
//!
//! # What the bound is, and what it is not
//!
//! Every function returns a value and a bound in the same fixed-point units, and the bound is the sum
//! of each series' first omitted term and one unit per rounding: **computed**, never asserted. A table
//! whose bound exceeds [`TARGET`] does not build, which is the crate's grammar applied to a bitstream.
//!
//! It is not a proof of the real number. It is a proof that the table's entry is inside a disc of
//! radius [`TARGET`] of the point it names, and the disc is the smallest claim a table can make.
//!
//! # What it refuses
//!
//! The bound bounds the *arithmetic*. It says nothing about a sigma grid, a truncated Dirichlet
//! series, or a series with no opinion below one — those are [`crate::zeta`]'s rules, and a table
//! cannot settle them by being accurate.

use crate::fix::{Fix, divide_by_whole, multiply};
use maph_macros::maph;

/// The scale. Thirty fractional bits is `2^-30` a unit, and a whole part of thirty-three bits.
pub const FRAC: u32 = 30;

/// One, in bits. The arithmetic works on bits; the public surface is [`Fix`].
const UNIT: i64 = 1i64 << FRAC;

/// One.
pub const ONE: Fix<FRAC> = Fix::from_bits(UNIT);

/// The disc a table entry must be inside: `2^-17` a unit.
///
/// The machine's phasors are eighteen bits, so `2^-17` is half a unit of the table it fills: a bound
/// at or below this one cannot move a stored entry to its neighbour.
pub const TARGET: Fix<FRAC> = Fix::from_bits(1i64 << (FRAC - 17));

/// A quarter: the default phase step for the series table.
pub const QUARTER: Fix<FRAC> = Fix::from_bits(1i64 << (FRAC - 2));

/// A point, and the radius of the disc it is certainly inside.
#[derive(Clone, Copy)]
pub struct Point {
    /// The real part.
    pub re: Fix<FRAC>,
    /// The imaginary part.
    pub im: Fix<FRAC>,
    /// The radius. Both coordinates are within this of the true point.
    pub bound: Fix<FRAC>,
}

/// `atan(1 / k)`, and the remainder of the series that produced it.
///
/// The alternating series has terms of decreasing magnitude, so the first omitted term bounds the
/// tail; the loop stops when that term is below one unit, and the bound is the roundings plus that
/// unit.
const fn atan_inv(k: u64) -> (Fix<FRAC>, Fix<FRAC>) {
    let one = 1i128 << FRAC;
    let k2 = (k as u128) * (k as u128);
    let mut kpow: u128 = k as u128;
    let mut odd: u128 = 1;
    let mut sum: i128 = 0;
    let mut positive = true;
    let mut roundings: i64 = 0;
    let (value, bound) = loop {
        let term = one / ((odd * kpow) as i128);
        if positive {
            sum += term;
        } else {
            sum -= term;
        }
        roundings += 1;
        let next_odd = odd + 2;
        let next_pow = kpow * k2;
        let next = one / ((next_odd * next_pow) as i128);
        if next == 0 {
            break (sum as i64, roundings + 1);
        }
        odd = next_odd;
        kpow = next_pow;
        positive = !positive;
    };
    (Fix::from_bits(value), Fix::from_bits(bound))
}

/// Pi, by Machin's formula, with the bound the two arctangents give.
///
/// Private. [`crate::symbol::pi`] is the crate's *name* for pi, with rules; this is a value of it, and
/// a value needs a table to be honest about.
pub const fn pi() -> (Fix<FRAC>, Fix<FRAC>) {
    let (fifth, bound_fifth) = atan_inv(5);
    let (over_239, bound_239) = atan_inv(239);
    let quarter = 4 * fifth.bits() - over_239.bits();
    let bound = 4 * (4 * bound_fifth.bits() + bound_239.bits());
    (Fix::from_bits(4 * quarter), Fix::from_bits(bound))
}

/// `ln n`, by the area hyperbolic tangent, with a geometric tail bound.
///
/// `t = (n - 1)/(n + 1)` is at most a third, so `1/(1 - t^2)` is at most nine eighths and the tail is
/// bounded by two and a half times the first omitted term. The three units cover `t`'s own rounding
/// and the derivative `2/(1 - t^2)` acting on it.
pub const fn ln_int(n: u64) -> (Fix<FRAC>, Fix<FRAC>) {
    if n <= 1 {
        return (Fix::from_bits(0), Fix::from_bits(0));
    }
    let t = ((((n - 1) as i128) << FRAC) / ((n + 1) as i128)) as i64;
    let t2 = multiply::<FRAC>(t, t);
    let mut power = t;
    let mut odd: i64 = 1;
    let mut sum: i64 = 0;
    let mut roundings: i64 = 3;
    let (value, bound) = loop {
        sum += divide_by_whole(power, odd);
        roundings += 2;
        let next_power = multiply::<FRAC>(power, t2);
        let next = divide_by_whole(next_power, odd + 2);
        if next == 0 {
            let tail = 2 * next + next / 2 + 3;
            break (2 * sum, 2 * (roundings + tail));
        }
        power = next_power;
        odd += 2;
    };
    (Fix::from_bits(value), Fix::from_bits(bound))
}

/// `sin` and `cos` of an angle, and the bound on the pair.
///
/// The angle is reduced modulo one turn first, so the Taylor sums only ever see `|r| <= pi`, where the
/// terms are decreasing by the fourth term and the first omitted one bounds the tail.
pub const fn sin_cos(
    theta: Fix<FRAC>,
    theta_bound: Fix<FRAC>,
) -> (Fix<FRAC>, Fix<FRAC>, Fix<FRAC>) {
    let (turn, turn_bound) = pi();
    let two_pi = 2 * turn.bits();
    let quotient = divide_by_whole(theta.bits() + turn.bits(), two_pi);
    let whole_turns = quotient >> FRAC;
    let r = theta.bits() - whole_turns * two_pi;
    let moved = if whole_turns < 0 {
        -whole_turns
    } else {
        whole_turns
    };
    let input = theta_bound.bits() + moved * 2 * turn_bound.bits() + 2;

    let r2 = multiply::<FRAC>(r, r);
    let mut roundings: i64 = 2;

    let mut term = UNIT;
    let mut cos = UNIT;
    let mut j: i64 = 0;
    while j < 24 {
        j += 1;
        term = -divide_by_whole(multiply::<FRAC>(term, r2), (2 * j - 1) * (2 * j));
        roundings += 2;
        cos += term;
        if term < 2 && term > -2 {
            break;
        }
    }

    let mut term = r;
    let mut sin = r;
    let mut k: i64 = 1;
    while k < 24 {
        term = -divide_by_whole(multiply::<FRAC>(term, r2), (2 * k) * (2 * k + 1));
        roundings += 2;
        sin += term;
        if term < 2 && term > -2 {
            break;
        }
        k += 1;
    }

    let bound = Fix::from_bits(input + roundings + 2);
    (Fix::from_bits(sin), Fix::from_bits(cos), bound)
}

/// The point `e^(-i delta ln n)`, and the disc it is inside.
pub const fn rotation(n: u64, delta: Fix<FRAC>, delta_bound: Fix<FRAC>) -> Point {
    if n <= 1 {
        return Point {
            re: ONE,
            im: Fix::from_bits(0),
            bound: Fix::from_bits(0),
        };
    }
    let (logarithm, log_bound) = ln_int(n);
    let theta = Fix::from_bits(-multiply::<FRAC>(delta.bits(), logarithm.bits()));
    let abs_delta = if delta.bits() < 0 {
        -delta.bits()
    } else {
        delta.bits()
    };
    let abs_log = if logarithm.bits() < 0 {
        -logarithm.bits()
    } else {
        logarithm.bits()
    };
    let theta_bound = Fix::from_bits(
        multiply::<FRAC>(abs_delta, log_bound.bits())
            + multiply::<FRAC>(abs_log, delta_bound.bits())
            + 2,
    );
    let (sin, cos, bound) = sin_cos(theta, theta_bound);
    Point {
        re: cos,
        im: sin,
        bound,
    }
}

/// A table of rotations, one per whole number up to `N`, with each entry's bound.
///
/// `bound` is the largest entry bound: the table is only as good as its worst row.
pub struct Table<const N: usize> {
    /// The real parts.
    pub re: [Fix<FRAC>; N],
    /// The imaginary parts.
    pub im: [Fix<FRAC>; N],
    /// Each entry's disc radius.
    pub error: [Fix<FRAC>; N],
    /// The largest of [`Table::error`].
    pub bound: Fix<FRAC>,
}

const fn smallest_factor(n: u64) -> u64 {
    let mut p = 2u64;
    while p * p <= n {
        if n.is_multiple_of(p) {
            return p;
        }
        p += 1;
    }
    n
}

/// Build the table for `e^(-i delta ln n)`, `n` from one to `N`.
///
/// Primes are evaluated; composites are products of an entry already computed, which is why the loop
/// runs upward and why `n / smallest_factor(n) < n`.
pub const fn rotations<const N: usize>(delta: Fix<FRAC>, delta_bound: Fix<FRAC>) -> Table<N> {
    let mut table = Table {
        re: [Fix::from_bits(0); N],
        im: [Fix::from_bits(0); N],
        error: [Fix::from_bits(0); N],
        bound: Fix::from_bits(0),
    };
    let mut n = 1u64;
    while n <= N as u64 {
        let at = n as usize - 1;
        if n == 1 {
            table.re[at] = ONE;
            table.im[at] = Fix::from_bits(0);
            table.error[at] = Fix::from_bits(0);
        } else {
            let factor = smallest_factor(n);
            if factor == n {
                let point = rotation(n, delta, delta_bound);
                table.re[at] = point.re;
                table.im[at] = point.im;
                table.error[at] = point.bound;
            } else {
                let left = factor as usize - 1;
                let right = (n / factor) as usize - 1;
                let (al, bl) = (table.re[left].bits(), table.im[left].bits());
                let (ar, br) = (table.re[right].bits(), table.im[right].bits());
                table.re[at] = Fix::from_bits(multiply::<FRAC>(al, ar) - multiply::<FRAC>(bl, br));
                table.im[at] = Fix::from_bits(multiply::<FRAC>(al, br) + multiply::<FRAC>(bl, ar));
                table.error[at] =
                    Fix::from_bits(table.error[left].bits() + table.error[right].bits() + 2);
            }
        }
        if table.error[at].bits() > table.bound.bits() {
            table.bound = table.error[at];
        }
        n += 1;
    }
    table
}

/// A table fixed at the machine's size, so the bound is checked when the crate builds.
pub const TABLE_64: Table<64> = rotations::<64>(QUARTER, Fix::from_bits(0));

const _: () = assert!(
    TABLE_64.bound.bits() <= TARGET.bits(),
    "the rotation table's error exceeds half a unit of an eighteen-bit phasor"
);

/// The table's error is inside the target it was built for.
///
/// The claim is the assertion above, named. `pi(64)` series build sixty-four rows, and the worst row
/// is a prime, where the error is a series' own rather than a product's.
#[maph]
fn the_rotation_table_meets_its_target() {
    let table = rotations::<64>(QUARTER, Fix::from_bits(0));
    assert!(
        table.bound.bits() <= TARGET.bits(),
        "the rotation table's error exceeds half a unit of an eighteen-bit phasor"
    );
    assert!(
        table.bound.bits() > 0,
        "a bound of zero would be a claim of exactness"
    );
}

/// The point at zero is exactly one, which is the one entry a table must not approximate.
#[maph]
fn the_first_rotation_is_exact() {
    let table = rotations::<64>(QUARTER, Fix::from_bits(0));
    assert!(table.re[0].bits() == UNIT, "the first row is not one");
    assert!(
        table.im[0].bits() == 0,
        "the first row is not on the real axis"
    );
    assert!(
        table.error[0].bits() == 0,
        "the first row was given an error it cannot have"
    );
}

/// A rotation table is a table of **unit** points: every row is within its bound of the circle.
///
/// A point inside a disc of radius `e` around a unit point has squared modulus within `2e` of one, so
/// `3e` covers the two multiplies' rounding as well.
#[maph]
fn every_rotation_is_on_the_circle() {
    let table = rotations::<64>(QUARTER, Fix::from_bits(0));
    let mut n = 0usize;
    while n < 64 {
        let (re, im) = (table.re[n].bits(), table.im[n].bits());
        let squared = multiply::<FRAC>(re, re) + multiply::<FRAC>(im, im);
        let slack = UNIT - squared;
        let allowed = 3 * table.error[n].bits() + 2;
        assert!(
            slack <= allowed && -slack <= allowed,
            "a rotation is off the circle by more than its own bound"
        );
        n += 1;
    }
}

/// The scale is the carrier's, and it is wide enough to hold pi without the products leaving `i128`.
const _: () = assert!(FRAC >= 18 && FRAC < 40, "the scale is outside the carrier");
