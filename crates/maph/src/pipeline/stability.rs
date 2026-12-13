//! Is the step stable? A finite question, answered in integers.
//!
//! The 3D field was abandoned because the update exploded, and the reason is checkable rather than mysterious. The
//! two passes are the same three nodes; what made it grow was a **sign** — feeding the second difference its pair
//! the wrong way round turns `B` from `2 - 4S²sin²(k/2)` into `2 + 4S²sin²(k/2)`, which is above two for every
//! Courant number above zero. That is a property of the assembled schedule, not of any single node, and it is
//! decided exactly by the criterion below.
//!
//! # The amplification, written down
//!
//! On a staggered grid the leapfrog's two steps compose into one quadratic in the time-shift operator `z`:
//!
//! ```text
//!   z² - B z + 1 = 0        B(k) = 2 - 4 S² sin²(k/2)
//! ```
//!
//! Its two roots are reciprocal, so **both** lie in the closed unit disc exactly when `|B| <= 2` — that is the whole
//! criterion, and it is why no eigenvalue library is needed.
//!
//! `sin²(k/2)` is not rational, so substitute `u = 2 cos k`, which runs over `[-2, 2]` as `k` runs over the
//! Brillouin zone, and use `sin²(k/2) = (2 - u) / 4`:
//!
//! ```text
//!   B(u) = 2 - S² (2 - u)
//! ```
//!
//! **`B` is affine in `u`**, so its extreme over `[-2, 2]` is at an endpoint — two evaluations, and the mode that
//! decides stability is `u = -2`, which is `k = pi`: the checkerboard. That is the failure, named.
//!
//! # Why it is exact
//!
//! With `S = n/d` and `B = (2d² - n²(2 - u)) / d²`, the test `|B| <= 2` cross-multiplies to
//!
//! ```text
//!   |2d² - n²(2 - u)| <= 2d²
//! ```
//!
//! so every quantity is an integer. No float enters, and the claim is a `const fn` the compiler evaluates — the same
//! shape as the counting claims in `statistics`, applied to a shader schedule instead of a sample space.

use maph_macros::maph;

/// One half of the amplification's numerator, at a wavenumber: `2d² - n²(2 - u)`, over the denominator `d²`.
///
/// `n/d` is the Courant number and `u = 2 cos k` runs over `[-2, 2]`.
pub const fn amplification_numerator(n: i128, d: i128, u: i128) -> i128 {
    2 * d * d - n * n * (2 - u)
}

/// Is the leapfrog stable at Courant number `n/d`, judged at one wavenumber?
///
/// `|B| <= 2` is `|numerator| <= 2d²`.
pub const fn stable_at(n: i128, d: i128, u: i128) -> bool {
    let magnitude = amplification_numerator(n, d, u);
    let signed = if magnitude < 0 { -magnitude } else { magnitude };
    signed <= 2 * d * d
}

/// Is the leapfrog stable everywhere, judged at the two endpoints `u = ±2`?
///
/// The endpoints suffice because `B` is affine in `u`: an affine function's extreme over an interval is at a boundary.
/// This is the step that turns "for every `k`" into two integer comparisons.
pub const fn stable(n: i128, d: i128) -> bool {
    stable_at(n, d, -2) && stable_at(n, d, 2)
}

/// The amplification of the **sign-flipped** schedule: `2 + S²(2 - u)` instead of `2 - S²(2 - u)`.
///
/// This is the bug that cost the 3D field, written as a function so the claim below can refuse it. The difference
/// between the two is one swapped pair, and one swapped pair is the whole difference between a wave and an overflow.
pub const fn anti_damped_numerator(n: i128, d: i128, u: i128) -> i128 {
    2 * d * d + n * n * (2 - u)
}

/// Is the sign-flipped schedule stable at `n/d`, judged at one wavenumber?
pub const fn anti_damped_stable_at(n: i128, d: i128, u: i128) -> bool {
    let magnitude = anti_damped_numerator(n, d, u);
    let signed = if magnitude < 0 { -magnitude } else { magnitude };
    signed <= 2 * d * d
}

/// The leapfrog is stable exactly when the Courant number is at most one.
///
/// ```
/// use maph::stability::TheLeapfrogIsStableExactlyBelowOne;
///
/// let _ = TheLeapfrogIsStableExactlyBelowOne::witness();
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
pub struct TheLeapfrogIsStableExactlyBelowOne;

impl TheLeapfrogIsStableExactlyBelowOne {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut d = 1i128;
        while d <= 8 {
            let mut n = 0i128;
            while n <= 2 * d {
                // stable iff S <= 1, for every Courant number on the grid
                assert!(
                    stable(n, d) == (n <= d),
                    "the stability boundary is not S = 1"
                );
                n += 1;
            }
            d += 1;
        }
        // and the check is not constant-true: above the limit it refuses, at the Nyquist wavenumber
        assert!(!stable(3, 2), "a Courant number of 3/2 was called stable");
        // ... and the mode that decides it is the checkerboard, not the long wave
        assert!(
            stable_at(3, 2, -2) == false && stable_at(3, 2, 2) == true,
            "the refusal did not come from the Nyquist mode"
        );
        // and the sign-flipped schedule is refused at *every* Courant number above zero, at the Nyquist mode —
        // which is the bug that cost the 3D field, and would have been refused in the first second
        let mut d = 1i128;
        while d <= 8 {
            let mut n = 1i128;
            while n <= 2 * d {
                assert!(
                    !anti_damped_stable_at(n, d, -2),
                    "the sign-flipped schedule was called stable"
                );
                n += 1;
            }
            d += 1;
        }
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_claim_evaluates() {
        let _ = TheLeapfrogIsStableExactlyBelowOne::witness();
    }

    /// `1/sqrt(2)` and `1/sqrt(3)` are *below* one, so the 2D and 3D limits are inside the stable region — and the
    /// classical limits are therefore about the dimension, not about this arithmetic.
    #[test]
    fn the_classical_limits_are_below_one() {
        assert!(stable(7, 10), "1/sqrt(2) was refused");
        assert!(stable(577, 1000), "1/sqrt(3) was refused");
    }

    /// The extremes are at the endpoints because `B` is affine: walking the whole interval finds nothing worse.
    #[test]
    fn the_endpoints_are_the_extremes() {
        let mut u = -2i128;
        while u <= 2 {
            // for a stable Courant number, no interior point is worse than an endpoint
            assert!(stable_at(1, 1, u));
            u += 1;
        }
    }
}
