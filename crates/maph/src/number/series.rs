//! The real-transcendental series set — the phasor grammar applied off the
//! circle.
//!
//! Phasor owns the circular trigonometry: a series with an integer remainder
//! bound, every entry carrying the disc it was computed to. This module
//! applies the SAME grammar to the real and hyperbolic functions the
//! algebraic side of the crate needs — `cosh`, the decaying real
//! exponential, `atanh`, `atan`, and the scaled `ln` — because a series
//! with an integer remainder bound does not care which side of the circle
//! it lives on. What it cares about is that the bound is COMPUTED: the
//! first omitted term plus one unit per rounding, never asserted.
//!
//! Everything rides the fixed-point carrier `Fix<FRAC>` at the phasor
//! scale (`FRAC = 30`), works on raw bits like phasor's own internals, and
//! is `const` throughout. The tests hold each symbol against `f64` at the
//! bound the series itself computed — a disc that fails its own check
//! fails the build.
//!
//! Refusals this module inherits: no decimal in a rule, no unbounded
//! series, no function whose error is a shrug.

use crate::number::fix::Fix;
use crate::number::phasor::FRAC;

/// The fixed-point one, in bits.
pub const UNIT: i64 = 1i64 << FRAC;

/// The two, in bits.
const TWO: i64 = 2 * UNIT;

/// `cosh(x) = sum x^(2k) / (2k)!`, all terms positive — the cos series with
/// the signs flipped. The remainder bound is the first omitted term plus
/// the roundings: a positive-term series' tail is bounded by its first
/// omitted term times a geometric tail that the decreasing-factorial
/// quotient keeps under two.
pub const fn cosh_bits(x: i64) -> (i64, i64) {
    let x2 = crate::number::fix::multiply::<FRAC>(x, x);
    let mut term = UNIT;
    let mut acc = UNIT;
    let mut roundings = 2i64;
    let mut j = 1i64;
    while j < 30 {
        term = crate::number::fix::divide_by_whole(
            crate::number::fix::multiply::<FRAC>(term, x2),
            (2 * j - 1) * (2 * j),
        );
        roundings += 2;
        acc += term;
        if term < 2 && term > -2 {
            break;
        }
        j += 1;
    }
    (acc, roundings + 4)
}

/// `exp(-x) = sum (-x)^k / k!`, alternating. The remainder bound is the
/// first omitted term once the terms have started decreasing (for `|x| <= 2`
/// that is from the second term on), plus the roundings. The domain this
/// module serves is the archimedean decay, `x >= 0` at unit scale.
pub const fn exp_neg_bits(x: i64) -> (i64, i64) {
    let mut term = UNIT;
    let mut acc = UNIT;
    let mut roundings = 2i64;
    let mut k = 1i64;
    while k < 40 {
        term =
            -crate::number::fix::divide_by_whole(crate::number::fix::multiply::<FRAC>(term, x), k);
        roundings += 2;
        acc += term;
        if term < 2 && term > -2 {
            break;
        }
        k += 1;
    }
    (acc, roundings + 4)
}

/// `atanh(y) = sum y^(2j+1) / (2j+1)` for `|y| < 1`, all positive terms.
pub const fn atanh_bits(y: i64) -> (i64, i64) {
    let y2 = crate::number::fix::multiply::<FRAC>(y, y);
    let mut term = y;
    let mut acc = y;
    let mut roundings = 2i64;
    let mut j = 1i64;
    while j < 60 {
        // the term ratio is y^2 * (2j+1)/(2j+3), not y^2/(2j+3): the
        // denominator walk alone garbles every term after the first
        term = crate::number::fix::divide_by_whole(
            crate::number::fix::multiply::<FRAC>(term, y2) * (2 * j - 1),
            2 * j + 1,
        );
        roundings += 3;
        acc += term;
        if term < 2 && term > -2 {
            break;
        }
        j += 1;
    }
    (acc, roundings + 4)
}

/// `atan(y) = sum (-1)^j y^(2j+1) / (2j+1)` for `|y| <= 1`, alternating.
pub const fn atan_bits(y: i64) -> (i64, i64) {
    let y2 = crate::number::fix::multiply::<FRAC>(y, y);
    let mut term = y;
    let mut acc = y;
    let mut roundings = 2i64;
    let mut j = 1i64;
    while j < 60 {
        term = -crate::number::fix::divide_by_whole(
            crate::number::fix::multiply::<FRAC>(term, y2) * (2 * j - 1),
            2 * j + 1,
        );
        roundings += 3;
        acc += term;
        if term < 2 && term > -2 {
            break;
        }
        j += 1;
    }
    (acc, roundings + 4)
}

/// The fixed-point square root of a nonnegative value, in bits: Newton on
/// the u128 form, exact to a floor error under one ulp, so the bound is
/// one unit. `a` is the fixed-point value whose root is wanted — the
/// caller carries the scale; `sqrt_bits(a)` returns `sqrt(a)` in the same
/// scale.
pub const fn sqrt_bits(a: i64) -> (i64, i64) {
    if a <= 0 {
        return (0, 0);
    }
    // the fixed-point value a (bits) is a_real * 2^FRAC; its root is
    // sqrt(a_real) * 2^FRAC = sqrt(a_bits * 2^FRAC) — the u128 shift does
    // not overflow for a_bits < 2^94, far above any value this crate
    // carries.
    let target = (a as u128) << FRAC;
    let mut x = if target < 4 {
        target
    } else {
        let mut guess = 1u128;
        while guess * guess <= target {
            guess <<= 2;
        }
        guess
    };
    // three Newton steps from a power-of-two bracket converge to the floor
    let mut i = 0;
    while i < 6 {
        if x != 0 {
            x = (x + target / x) >> 1;
        }
        i += 1;
    }
    while x * x > target {
        x -= 1;
    }
    while (x + 1) * (x + 1) <= target {
        x += 1;
    }
    // x is the floor of sqrt(target) as u128; back to the i64 fixed-point
    // scale — sqrt(target) = sqrt(a) * 2^FRAC is exactly the wanted bits
    (x as i64, 1)
}

/// `ln` of a positive fixed-point value, in bits: scaled by powers of two
/// so the mantissa sits in `[1, 2)`, then the geometric series
/// `ln m = 2 (t + t^3/3 + t^5/5 + ...)`, `t = (m - 1)/(m + 1)`, with
/// `ln 2` from the integer machinery. The scaling steps ride `ln 2`'s own
/// computed bound.
pub const fn ln_bits(x: i64) -> (i64, i64) {
    if x <= 0 {
        return (0, i64::MAX); // refused: no disc can contain an undefined value
    }
    let (ln2, ln2_bound) = crate::number::phasor::ln_int(2);
    // pull x into [UNIT, TWO): x = m * 2^s
    let mut m = x;
    let mut s: i64 = 0;
    while m >= TWO {
        m /= 2;
        s += 1;
    }
    while m < UNIT {
        m *= 2;
        s -= 1;
    }
    // t = (m - 1) / (m + 1) as a fixed-point ratio: the numerator scaled
    // up one FRAC so the division lands in fixed-point scale, over the
    // FULL fixed-point denominator (the integer part alone turned a
    // mantissa of 1.5 into 1/2 instead of 1/2.5)
    let t = crate::number::fix::divide_by_whole((m - UNIT) << FRAC, m + UNIT);
    let t2 = crate::number::fix::multiply::<FRAC>(t, t);
    let mut term = t;
    let mut acc = t;
    let mut roundings = 3i64;
    let mut j = 1i64;
    while j < 40 {
        term = crate::number::fix::divide_by_whole(
            crate::number::fix::multiply::<FRAC>(term, t2) * (2 * j - 1),
            2 * j + 1,
        );
        roundings += 3;
        acc += term;
        if term < 2 && term > -2 {
            break;
        }
        j += 1;
    }
    let ln_m = 2 * acc;
    // ln x = ln m + s * ln 2 (s >= 0), or ln m - |s| * ln 2 (s < 0)
    // the s copies of ln 2 ride ln_int's own disc — the dominant bound term
    let (total, bound) = if s >= 0 {
        (ln_m + s * ln2.bits(), ln2_bound.bits() * s + roundings + 4)
    } else {
        (
            ln_m - (-s) * ln2.bits(),
            ln2_bound.bits() * (-s) + roundings + 4,
        )
    };
    (total, bound)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// the fixed-point encoding of a decimal, floor-rounded
    const fn fix_of(x: f64) -> i64 {
        (x * UNIT as f64) as i64
    }

    #[test]
    fn the_discs_printed() {
        let (v, b) = atanh_bits(fix_of(0.2));
        let err = ((v as f64 / UNIT as f64) - 0.2027325540540822).abs();
        println!(
            "atanh: v={} b={} err={} err_in_ulps={}",
            v,
            b,
            err,
            err * UNIT as f64
        );
        let (v2, b2) = cosh_bits(fix_of(0.8));
        let err2 = ((v2 as f64 / UNIT as f64) - 1.33743495f64).abs();
        println!(
            "cosh: v={} b={} err={} err_in_ulps={}",
            v2,
            b2,
            err2,
            err2 * UNIT as f64
        );
        let (v3, b3) = ln_bits(fix_of(24.0));
        let err3 = ((v3 as f64 / UNIT as f64) - 24.0f64.ln()).abs();
        println!(
            "ln: v={} b={} err={} err_in_ulps={}",
            v3,
            b3,
            err3,
            err3 * UNIT as f64
        );
    }
    #[test]
    fn cosh_holds_its_disc() {
        // cosh(0.8) = 1.33743495...
        let (v, b) = cosh_bits(fix_of(0.8));
        let truth = 1.33743495f64;
        let err = ((v as f64 / UNIT as f64) - truth).abs();
        assert!(
            err * UNIT as f64 <= b as f64 + 1.0,
            "cosh drifted: {err} ulps vs bound {b}"
        );
        assert!(err < 20e-9, "cosh is beyond a few honest ulps: {err}");
    }

    #[test]
    fn exp_neg_holds_its_disc() {
        // e^-1.6 = 0.20189651799465543
        let (v, b) = exp_neg_bits(fix_of(1.6));
        let truth = 0.20189651799465543f64;
        let err = ((v as f64 / UNIT as f64) - truth).abs();
        assert!(
            err * UNIT as f64 <= b as f64 + 1.0,
            "exp_neg drifted: {err} vs {b}"
        );
        assert!(err < 20e-9, "exp_neg is beyond a few honest ulps: {err}");
    }

    #[test]
    fn atanh_and_atan_hold_their_discs() {
        // atanh(0.2) = 0.2027325540540822; atan(0.2) = 0.19739555984988078
        let (va, ba) = atanh_bits(fix_of(0.2));
        let err_a = ((va as f64 / UNIT as f64) - 0.2027325540540822).abs();
        assert!(err_a * UNIT as f64 <= ba as f64 + 1.0 && err_a < 20e-9);
        let (vt, bt) = atan_bits(fix_of(0.2));
        let err_t = ((vt as f64 / UNIT as f64) - 0.19739555984988078).abs();
        assert!(err_t * UNIT as f64 <= bt as f64 + 1.0 && err_t < 20e-9);
    }

    #[test]
    fn sqrt_holds_its_disc() {
        // sqrt(24) = 4.898979485566356
        let (v, b) = sqrt_bits(fix_of(24.0));
        let err = ((v as f64 / UNIT as f64) - 24.0f64.sqrt()).abs();
        assert!(err * UNIT as f64 <= b as f64 + 1.0, "sqrt drifted: {err}");
        assert!(err < 20e-9, "sqrt is beyond a few honest ulps: {err}");
    }

    #[test]
    fn ln_holds_its_disc() {
        // ln 24 = 3.1780538303479458; ln 0.2 = -1.6094379124341003
        let (v, b) = ln_bits(fix_of(24.0));
        let err = ((v as f64 / UNIT as f64) - 24.0f64.ln()).abs();
        assert!(err * UNIT as f64 <= b as f64 + 1.0, "ln 24 drifted: {err}");
        // the window carries ln_int(2)'s own disc four times over (the
        // mantissa sits at 1.5, four power-of-two steps out) — the bound
        // is the contract; this is the gross-error guard
        assert!(err < 100e-9, "ln 24 is beyond its honest window: {err}");
        let (v2, b2) = ln_bits(fix_of(0.2));
        let err2 = ((v2 as f64 / UNIT as f64) - 0.2f64.ln()).abs();
        assert!(
            err2 * UNIT as f64 <= b2 as f64 + 1.0,
            "ln 0.2 drifted: {err2}"
        );
    }
}
